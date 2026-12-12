#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

// RustOS user shell (no_std, no allocator: fixed buffers everywhere).
//   line editing   arrows, Home/End, Ctrl-A/E/B/F/K/U/W/L/D, Backspace/Delete, insert anywhere
//   history        Up/Down (or Ctrl-P/N), 16 lines in memory, persisted to /home/.history
//   completion     Tab: command names (first word) and paths
//   words          'single' and "double" quotes, $VAR, ${VAR}, $?, `*` globbing, NAME=value, # comments
//   control        a ; b   a && b   a || b   a | b | c   > file   >> file   trailing &
//   scripting      `sh file`, `source file` (. file)
//   builtins       cd pwd exit [n] help history set unset source

const LINE: usize = 160;
const HIST: usize = 16;
const MAXV: usize = 16;

struct Shell {
    status: u64,
    depth: u32,
    interactive: bool,
    vn: [[u8; 16]; MAXV], vnl: [usize; MAXV],
    vv: [[u8; 64]; MAXV], vvl: [usize; MAXV],
    nvars: usize,
    hist: [[u8; LINE]; HIST], hlen: [usize; HIST], hcount: usize,
}

fn s(b: &[u8]) -> &str { core::str::from_utf8(b).unwrap_or("") }
fn is_ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' }
fn is_ident(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' }

/// Index of the first `pat` byte outside quotes.
fn find_unquoted(line: &[u8], pat: u8) -> Option<usize> {
    let mut q = 0u8;
    for (i, &c) in line.iter().enumerate() {
        if q != 0 { if c == q { q = 0; } continue; }
        if c == b'\'' || c == b'"' { q = c; continue; }
        if c == pat { return Some(i); }
    }
    None
}

/// Append `src` to `out` at `*n` (truncating silently when full).
fn push(out: &mut [u8], n: &mut usize, src: &[u8]) {
    for &c in src { if *n < out.len() { out[*n] = c; *n += 1; } }
}

fn glob_match(pat: &[u8], name: &[u8]) -> bool {
    match pat.iter().position(|&c| c == b'*') {
        None => pat == name,
        Some(i) => {
            if name.len() < i || &name[..i] != &pat[..i] { return false; }
            let rest = &pat[i + 1..];
            let name = &name[i..];
            // try every split point for the star
            for k in 0..=name.len() { if glob_match(rest, &name[k..]) { return true; } }
            false
        }
    }
}

impl Shell {
    fn new() -> Shell {
        Shell {
            status: 0, depth: 0, interactive: true,
            vn: [[0; 16]; MAXV], vnl: [0; MAXV], vv: [[0; 64]; MAXV], vvl: [0; MAXV], nvars: 0,
            hist: [[0; LINE]; HIST], hlen: [0; HIST], hcount: 0,
        }
    }

    // ---------------- variables ----------------
    fn var_get(&self, k: &[u8]) -> Option<&[u8]> {
        for i in 0..self.nvars { if &self.vn[i][..self.vnl[i]] == k { return Some(&self.vv[i][..self.vvl[i]]); } }
        None
    }
    fn var_set(&mut self, k: &[u8], v: &[u8]) {
        let mut idx = self.nvars;
        for i in 0..self.nvars { if &self.vn[i][..self.vnl[i]] == k { idx = i; break; } }
        if idx == self.nvars {
            if idx >= MAXV { write("sh: too many variables\n"); return; }
            self.nvars += 1;
        }
        let kl = k.len().min(16); let vl = v.len().min(64);
        self.vn[idx][..kl].copy_from_slice(&k[..kl]); self.vnl[idx] = kl;
        self.vv[idx][..vl].copy_from_slice(&v[..vl]); self.vvl[idx] = vl;
    }
    fn var_unset(&mut self, k: &[u8]) {
        for i in 0..self.nvars {
            if &self.vn[i][..self.vnl[i]] == k {
                let last = self.nvars - 1;
                self.vn[i] = self.vn[last]; self.vnl[i] = self.vnl[last];
                self.vv[i] = self.vv[last]; self.vvl[i] = self.vvl[last];
                self.nvars -= 1;
                return;
            }
        }
    }

    // ---------------- word expansion ----------------
    /// Expand one raw segment ("echo "a b" $X *.txt") into the final command string (quotes removed,
    /// variables substituted, globs expanded). Returns the length written to `out`.
    fn expand(&self, raw: &[u8], out: &mut [u8]) -> usize {
        let mut n = 0usize;
        let mut i = 0usize;
        let mut first_word = true;
        while i < raw.len() {
            while i < raw.len() && raw[i] == b' ' { i += 1; }
            if i >= raw.len() { break; }
            // one word
            let mut word = [0u8; 160];
            let mut wl = 0usize;
            let mut has_glob = false;
            let mut quoted_any = false;
            let mut q = 0u8;
            while i < raw.len() && (q != 0 || raw[i] != b' ') {
                let c = raw[i];
                if q == 0 && (c == b'\'' || c == b'"') { q = c; quoted_any = true; i += 1; continue; }
                if q != 0 && c == q { q = 0; i += 1; continue; }
                if c == b'$' && q != b'\'' && i + 1 < raw.len() {
                    // $?  ${NAME}  $NAME
                    let mut j = i + 1;
                    if raw[j] == b'?' {
                        let mut tmp = [0u8; 20]; let k = dec(self.status, &mut tmp);
                        push(&mut word, &mut wl, &tmp[tmp.len() - k..]);
                        i = j + 1; continue;
                    }
                    let braced = raw[j] == b'{';
                    if braced { j += 1; }
                    let st = j;
                    while j < raw.len() && is_ident(raw[j]) { j += 1; }
                    if j > st {
                        let name = &raw[st..j];
                        if braced && j < raw.len() && raw[j] == b'}' { j += 1; }
                        if let Some(v) = self.var_get(name) { push(&mut word, &mut wl, v); }
                        i = j; continue;
                    }
                }
                if c == b'*' && q == 0 { has_glob = true; }
                push(&mut word, &mut wl, &[c]);
                i += 1;
            }
            if n > 0 { push(out, &mut n, b" "); }
            if has_glob && !first_word {
                if !self.glob(&word[..wl], out, &mut n) { push(out, &mut n, &word[..wl]); }
            } else {
                push(out, &mut n, &word[..wl]);
            }
            let _ = quoted_any;
            first_word = false;
        }
        n
    }

    /// Expand a pattern like "dir/a*.txt" into "dir/a1.txt dir/a2.txt". Returns false if nothing matched.
    fn glob(&self, pat: &[u8], out: &mut [u8], n: &mut usize) -> bool {
        let (dir, base) = match pat.iter().rposition(|&c| c == b'/') { Some(i) => (&pat[..i + 1], &pat[i + 1..]), None => (&pat[..0], pat) };
        let dirstr = if dir.is_empty() { "" } else { s(&dir[..dir.len()]) };
        let mut any = false;
        let mut e = [0u8; 96];
        let mut idx = 0u64;
        while let Some(k) = readdir2(dirstr, idx, &mut e) {
            idx += 1;
            let line = &e[..k];
            // "d|f size name"
            let name = match line.iter().enumerate().filter(|(_, &c)| c == b' ').nth(1) { Some((p, _)) => &line[p + 1..], None => continue };
            if name.first() == Some(&b'.') && base.first() != Some(&b'.') { continue; }
            if glob_match(base, name) {
                if any { push(out, n, b" "); }
                push(out, n, dir); push(out, n, name);
                any = true;
            }
        }
        any
    }

    // ---------------- line editor ----------------
    fn redraw(&self, prompt: &[u8], buf: &[u8], len: usize, pos: usize, prev_len: usize) {
        write("\r"); write_bytes(prompt); write_bytes(&buf[..len]);
        for _ in len..prev_len { write(" "); }
        for _ in len..prev_len { write("\x08"); }
        for _ in pos..len { write("\x08"); }
    }

    fn load_hist(&mut self, buf: &mut [u8; LINE], len: &mut usize, pos: &mut usize, idx: usize, scratch: &[u8; LINE], slen: usize) {
        if idx >= self.hcount { buf[..slen].copy_from_slice(&scratch[..slen]); *len = slen; }
        else {
            let k = idx % HIST;
            let l = self.hlen[k];
            buf[..l].copy_from_slice(&self.hist[k][..l]); *len = l;
        }
        *pos = *len;
    }

    /// Returns None on EOF (Ctrl-D on an empty line, or stdin closed).
    fn readline(&mut self, prompt: &[u8], buf: &mut [u8; LINE]) -> Option<usize> {
        let mut len = 0usize;
        let mut pos = 0usize;
        let mut hidx = self.hcount;
        let mut scratch = [0u8; LINE];
        let mut slen = 0usize;
        write_bytes(prompt);
        loop {
            let mut c = [0u8; 1];
            if read(0, &mut c) != Some(1) { return if len == 0 { None } else { Some(len) }; }
            let prev = len;
            let mut fast: u8 = 0; // 1 = plain char appended at the end, 2 = backspace at the end (no redraw needed)
            match c[0] {
                b'\r' | b'\n' => { write("\n"); return Some(len); }
                0x04 => { if len == 0 { write("\n"); return None; } if pos < len { buf.copy_within(pos + 1..len, pos); len -= 1; } }
                0x01 => pos = 0,
                0x05 => pos = len,
                0x02 => { if pos > 0 { pos -= 1; } }
                0x06 => { if pos < len { pos += 1; } }
                0x0b => len = pos,
                0x15 => { buf.copy_within(pos..len, 0); len -= pos; pos = 0; }
                0x17 => {
                    let mut st = pos;
                    while st > 0 && buf[st - 1] == b' ' { st -= 1; }
                    while st > 0 && buf[st - 1] != b' ' { st -= 1; }
                    buf.copy_within(pos..len, st); len -= pos - st; pos = st;
                }
                0x0c => {}
                0x10 => { if hidx > 0 { if hidx == self.hcount { scratch[..len].copy_from_slice(&buf[..len]); slen = len; } hidx -= 1; self.load_hist(buf, &mut len, &mut pos, hidx, &scratch, slen); } }
                0x0e => { if hidx < self.hcount { hidx += 1; self.load_hist(buf, &mut len, &mut pos, hidx, &scratch, slen); } }
                8 | 0x7f => { if pos > 0 { if pos == len { fast = 2; } buf.copy_within(pos..len, pos - 1); pos -= 1; len -= 1; } }
                b'\t' => { self.complete(prompt, buf, &mut len, &mut pos); }
                0x1b => {
                    // ESC [ A/B/C/D/H/F or ESC [ 3 ~
                    let mut b1 = [0u8; 1]; let mut b2 = [0u8; 1];
                    if read(0, &mut b1) != Some(1) { continue; }
                    if b1[0] != b'[' && b1[0] != b'O' { continue; }
                    if read(0, &mut b2) != Some(1) { continue; }
                    match b2[0] {
                        b'A' => { if hidx > 0 { if hidx == self.hcount { scratch[..len].copy_from_slice(&buf[..len]); slen = len; } hidx -= 1; self.load_hist(buf, &mut len, &mut pos, hidx, &scratch, slen); } }
                        b'B' => { if hidx < self.hcount { hidx += 1; self.load_hist(buf, &mut len, &mut pos, hidx, &scratch, slen); } }
                        b'C' => { if pos < len { pos += 1; } }
                        b'D' => { if pos > 0 { pos -= 1; } }
                        b'H' => pos = 0,
                        b'F' => pos = len,
                        b'3' => { let mut t = [0u8; 1]; let _ = read(0, &mut t); if pos < len { buf.copy_within(pos + 1..len, pos); len -= 1; } }
                        b'1' | b'7' => { let mut t = [0u8; 1]; let _ = read(0, &mut t); pos = 0; }
                        b'4' | b'8' => { let mut t = [0u8; 1]; let _ = read(0, &mut t); pos = len; }
                        _ => {}
                    }
                }
                ch if ch >= 0x20 && ch < 0x7f && len < LINE - 1 => {
                    if pos == len { fast = 1; }
                    buf.copy_within(pos..len, pos + 1);
                    buf[pos] = ch; pos += 1; len += 1;
                }
                _ => {}
            }
            match fast {
                1 => write_bytes(&[buf[len - 1]]),
                2 => write("\x08 \x08"),
                _ => self.redraw(prompt, buf, len, pos, prev.max(len)),
            }
        }
    }

    // ---------------- tab completion ----------------
    fn complete(&mut self, _prompt: &[u8], buf: &mut [u8; LINE], len: &mut usize, pos: &mut usize) {
        let mut st = *pos;
        while st > 0 && buf[st - 1] != b' ' { st -= 1; }
        let first_word = buf[..st].iter().all(|&c| c == b' ');
        let tok_len = *pos - st;
        let mut tok = [0u8; 96];
        if tok_len > 95 { return; }
        tok[..tok_len].copy_from_slice(&buf[st..*pos]);
        let tok = &tok[..tok_len];
        let (dirpart, base): (&[u8], &[u8]) = match tok.iter().rposition(|&c| c == b'/') { Some(i) => (&tok[..i + 1], &tok[i + 1..]), None => (&tok[..0], tok) };
        // candidates
        let mut cand = [[0u8; 40]; 24];
        let mut cl = [0usize; 24];
        let mut cdir = [false; 24];
        let mut nc = 0usize;
        let search_bin = first_word && dirpart.is_empty();
        let listdir = if search_bin { "bin" } else if dirpart.is_empty() { "" } else { s(dirpart) };
        let mut e = [0u8; 96];
        let mut idx = 0u64;
        while let Some(k) = readdir2(listdir, idx, &mut e) {
            idx += 1;
            let line = &e[..k];
            let name = match line.iter().enumerate().filter(|(_, &c)| c == b' ').nth(1) { Some((p, _)) => &line[p + 1..], None => continue };
            let is_dir = line.first() == Some(&b'd');
            if name.len() >= base.len() && &name[..base.len()] == base && nc < 24 && name.len() <= 40 {
                if name.first() == Some(&b'.') && base.first() != Some(&b'.') { continue; }
                cand[nc][..name.len()].copy_from_slice(name); cl[nc] = name.len(); cdir[nc] = is_dir; nc += 1;
            }
        }
        if first_word && dirpart.is_empty() {
            for b in ["cd", "pwd", "exit", "help", "history", "set", "unset", "source"] {
                let bb = b.as_bytes();
                if bb.len() >= base.len() && &bb[..base.len()] == base && nc < 24 { cand[nc][..bb.len()].copy_from_slice(bb); cl[nc] = bb.len(); cdir[nc] = false; nc += 1; }
            }
        }
        if nc == 0 { return; }
        // longest common prefix
        let mut common = cl[0];
        for i in 1..nc { let mut k = 0; while k < common && k < cl[i] && cand[i][k] == cand[0][k] { k += 1; } common = k; }
        let mut ins = [0u8; 48];
        let mut il = 0;
        if common > base.len() { let add = &cand[0][base.len()..common]; ins[..add.len()].copy_from_slice(add); il = add.len(); }
        if nc == 1 && il + 1 < ins.len() { ins[il] = if cdir[0] { b'/' } else { b' ' }; il += 1; }
        if il > 0 && *len + il < LINE - 1 {
            buf.copy_within(*pos..*len, *pos + il);
            buf[*pos..*pos + il].copy_from_slice(&ins[..il]);
            *pos += il; *len += il;
        } else if nc > 1 {
            write("\n");
            for i in 0..nc { write_bytes(&cand[i][..cl[i]]); if cdir[i] { write("/"); } write("  "); }
            write("\n");
        }
    }

    // ---------------- history ----------------
    fn hist_add(&mut self, line: &[u8]) {
        if line.is_empty() { return; }
        if self.hcount > 0 { let k = (self.hcount - 1) % HIST; if &self.hist[k][..self.hlen[k]] == line { return; } }
        let k = self.hcount % HIST;
        let l = line.len().min(LINE);
        self.hist[k][..l].copy_from_slice(&line[..l]); self.hlen[k] = l; self.hcount += 1;
        if let Some(f) = open("home/.history", O_APPEND) { write_fd(f, &line[..l]); write_fd(f, b"\n"); close(f); }
    }
    fn hist_load(&mut self) {
        if let Some(f) = open("home/.history", O_READ) {
            let mut data = [0u8; 2048];
            let mut got = 0;
            while got < data.len() { match read(f, &mut data[got..]) { Some(0) | None => break, Some(k) => got += k } }
            close(f);
            for line in data[..got].split(|&c| c == b'\n') {
                if !line.is_empty() && line.len() < LINE {
                    let k = self.hcount % HIST;
                    self.hist[k][..line.len()].copy_from_slice(line); self.hlen[k] = line.len(); self.hcount += 1;
                }
            }
        }
    }

    // ---------------- execution ----------------
    /// Run one pipeline "a x | b y > f" (raw, unexpanded). Returns the exit status of the last stage.
    fn run_pipeline(&mut self, line: &[u8], bg: bool) -> u64 {
        let mut pids = [0u64; 8];
        let mut np = 0;
        let mut prev_r: Option<u64> = None;
        // split on unquoted '|'
        let mut stages = [(0usize, 0usize); 8];
        let mut ns = 0;
        let mut st = 0;
        loop {
            let rest = &line[st..];
            let end = match find_unquoted(rest, b'|') { Some(p) => st + p, None => line.len() };
            if ns < 8 { stages[ns] = (st, end); ns += 1; }
            if end >= line.len() { break; }
            st = end + 1;
        }
        let mut status = 0u64;
        for si in 0..ns {
            let stage = &line[stages[si].0..stages[si].1];
            let last = si + 1 == ns;
            let (cmdraw, redir): (&[u8], Option<(&[u8], u64)>) = match find_unquoted(stage, b'>') {
                Some(p) => {
                    if p + 1 < stage.len() && stage[p + 1] == b'>' { (&stage[..p], Some((&stage[p + 2..], O_APPEND))) }
                    else { (&stage[..p], Some((&stage[p + 1..], O_WRITE))) }
                }
                None => (stage, None),
            };
            let mut cmdbuf = [0u8; 512];
            let cl = self.expand(cmdraw, &mut cmdbuf);
            let cmdline = s(&cmdbuf[..cl]).trim();
            let (cmd, args) = match cmdline.find(' ') { Some(k) => (&cmdline[..k], cmdline[k + 1..].trim()), None => (cmdline, "") };
            if cmd.is_empty() { write("sh: empty command\n"); return 2; }
            let mut out_fd = INHERIT;
            let mut pipe_w = None;
            let mut file_fd = None;
            if !last {
                match pipe() { Some((r, w)) => { out_fd = w; pipe_w = Some((r, w)); } None => { write("sh: pipe failed\n"); return 1; } }
            } else if let Some((f, mode)) = redir {
                let mut fb = [0u8; 160];
                let fl = self.expand(f, &mut fb);
                let fname = s(&fb[..fl]).trim();
                match open(fname, mode) { Some(fd) => { out_fd = fd; file_fd = Some(fd); } None => { write("sh: cannot open "); write(fname); write("\n"); return 1; } }
            }
            let in_fd = prev_r.unwrap_or(INHERIT);
            match spawn_io(cmd, args, in_fd, out_fd) {
                Some(pid) => { pids[np] = pid; np += 1; }
                None => { write("sh: "); write(cmd); write(": not found\n"); status = 127; }
            }
            if let Some(r) = prev_r.take() { close(r); }
            if let Some((r, w)) = pipe_w { close(w); prev_r = Some(r); }
            if let Some(f) = file_fd { close(f); }
        }
        if let Some(r) = prev_r { close(r); }
        if bg { write("[bg started]\n"); return 0; }
        for i in 0..np { let c = wait(pids[i]); if i + 1 == np { status = c; } }
        status
    }

    /// Execute one logical line: statements joined by ; && ||.
    fn exec_line(&mut self, line: &[u8]) {
        // strip comments (# outside quotes, at word start)
        let mut end = line.len();
        let mut q = 0u8;
        for (i, &c) in line.iter().enumerate() {
            if q != 0 { if c == q { q = 0; } continue; }
            if c == b'\'' || c == b'"' { q = c; continue; }
            if c == b'#' && (i == 0 || line[i - 1] == b' ') { end = i; break; }
        }
        let line = &line[..end];
        let mut i = 0;
        let mut cond = 0u8; // 0 always, 1 only if previous ok (&&), 2 only if previous failed (||)
        loop {
            // find next separator outside quotes
            let mut q = 0u8; let mut j = i; let mut sep = 0u8; let mut seplen = 0;
            while j < line.len() {
                let c = line[j];
                if q != 0 { if c == q { q = 0; } j += 1; continue; }
                if c == b'\'' || c == b'"' { q = c; j += 1; continue; }
                if c == b';' { sep = 1; seplen = 1; break; }
                if c == b'&' && j + 1 < line.len() && line[j + 1] == b'&' { sep = 2; seplen = 2; break; }
                if c == b'|' && j + 1 < line.len() && line[j + 1] == b'|' { sep = 3; seplen = 2; break; }
                j += 1;
            }
            let seg = &line[i..j];
            let run = match cond { 0 => true, 1 => self.status == 0, _ => self.status != 0 };
            if run { self.exec_segment(seg); }
            if j >= line.len() { break; }
            cond = match sep { 2 => 1, 3 => 2, _ => 0 };
            i = j + seplen;
        }
    }

    fn exec_segment(&mut self, seg: &[u8]) {
        let mut a = 0; let mut b = seg.len();
        while a < b && seg[a] == b' ' { a += 1; }
        while b > a && seg[b - 1] == b' ' { b -= 1; }
        let seg = &seg[a..b];
        if seg.is_empty() { return; }
        // NAME=value
        if let Some(eq) = seg.iter().position(|&c| c == b'=') {
            if eq > 0 && is_ident_start(seg[0]) && seg[..eq].iter().all(|&c| is_ident(c)) {
                let mut vb = [0u8; 160];
                let vl = self.expand(&seg[eq + 1..], &mut vb);
                let mut name = [0u8; 16]; let nl = eq.min(16); name[..nl].copy_from_slice(&seg[..nl]);
                let (n2, v2) = (name, vb);
                self.var_set(&n2[..nl], &v2[..vl]);
                self.status = 0;
                return;
            }
        }
        let (seg, bg) = if seg.last() == Some(&b'&') { (&seg[..seg.len() - 1], true) } else { (seg, false) };
        let mut eb = [0u8; 512];
        // builtins: decide on the expanded first word(s)
        let n = self.expand(seg, &mut eb);
        let ex = s(&eb[..n]).trim();
        let (cmd, arg) = match ex.find(' ') { Some(k) => (&ex[..k], ex[k + 1..].trim()), None => (ex, "") };
        match cmd {
            "exit" => { let code = arg.bytes().filter(|c| c.is_ascii_digit()).fold(0u64, |a, c| a * 10 + (c - b'0') as u64); exit_code(code); }
            "cd" => { self.status = if chdir(if arg.is_empty() { "/" } else { arg }) { 0 } else { write("cd: no such directory\n"); 1 }; }
            "pwd" => { let mut b = [0u8; 64]; let k = getcwd(&mut b); write_bytes(&b[..k]); write("\n"); self.status = 0; }
            "help" => { write("builtins: help exit cd pwd history set unset source | programs: ls mkdir rmdir touch cp mv cat echo pid hello count seq wc upper rm memtest spin status dmesg | use > >> | ; && || & 'quotes' $VAR $? * | keys: arrows, Tab, Ctrl-A/E/U/K/W, Ctrl-D\n"); self.status = 0; }
            "history" => {
                let start = self.hcount.saturating_sub(HIST);
                for i in start..self.hcount { let k = i % HIST; write_dec((i + 1) as u64); write("  "); write_bytes(&self.hist[k][..self.hlen[k]]); write("\n"); }
                self.status = 0;
            }
            "set" => {
                for i in 0..self.nvars { write_bytes(&self.vn[i][..self.vnl[i]]); write("="); write_bytes(&self.vv[i][..self.vvl[i]]); write("\n"); }
                self.status = 0;
            }
            "unset" => { self.var_unset(arg.as_bytes()); self.status = 0; }
            "source" | "." => { self.source(arg); }
            _ => { let st = self.run_pipeline(seg, bg); self.status = st; }
        }
    }

    fn source(&mut self, path: &str) {
        if self.depth >= 4 { write("sh: source nested too deeply\n"); self.status = 1; return; }
        let f = match open(path, O_READ) { Some(f) => f, None => { write("sh: cannot open "); write(path); write("\n"); self.status = 1; return; } };
        let mut data = [0u8; 2048];
        let mut got = 0;
        while got < data.len() { match read(f, &mut data[got..]) { Some(0) | None => break, Some(k) => got += k } }
        close(f);
        self.depth += 1;
        let saved = self.interactive;
        self.interactive = false;
        for line in data[..got].split(|&c| c == b'\n') {
            let mut l = [0u8; LINE];
            let n = line.len().min(LINE);
            l[..n].copy_from_slice(&line[..n]);
            self.exec_line(&l[..n]);
        }
        self.interactive = saved;
        self.depth -= 1;
    }
}

fn dec(mut v: u64, out: &mut [u8; 20]) -> usize {
    let mut i = 20;
    if v == 0 { out[19] = b'0'; return 1; }
    while v > 0 { i -= 1; out[i] = b'0' + (v % 10) as u8; v /= 10; }
    20 - i
}

fn main() {
    let mut sh = Shell::new();
    let mut a = [0u8; 64];
    let n = getarg(&mut a);
    if n > 0 {
        // non-interactive: sh script
        sh.interactive = false;
        let path = s(&a[..n]).trim();
        sh.source(path);
        exit_code(sh.status);
    }
    write("RustOS user shell (type help)\n");
    if let Some(f) = open("etc/motd", O_READ) {
        let mut m = [0u8; 160];
        if let Some(k) = read(f, &mut m) { write_bytes(&m[..k]); }
        close(f);
    }
    sh.hist_load();
    let mut buf = [0u8; LINE];
    loop {
        // prompt: "<cwd> $ "
        let mut prompt = [0u8; 80];
        let mut pl = 0;
        let mut cwd = [0u8; 64];
        let cl = getcwd(&mut cwd);
        push(&mut prompt, &mut pl, &cwd[..cl.min(64)]);
        push(&mut prompt, &mut pl, b" $ ");
        let len = match sh.readline(&prompt[..pl], &mut buf) { Some(l) => l, None => return };
        let line = &buf[..len];
        let t = s(line).trim();
        if t.is_empty() { continue; }
        let mut copy = [0u8; LINE];
        let tl = t.len();
        copy[..tl].copy_from_slice(t.as_bytes());
        sh.hist_add(&copy[..tl]);
        sh.exec_line(&copy[..tl]);
    }
}
