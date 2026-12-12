#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn main() {
    let before = getcaps();
    write("caps="); write_dec(before); write("\n");
    let after = setcaps(0xffff_ffff); // try to set every bit (including ones we never had): must be a no-op
    write("after setcaps(all)="); write_dec(after); write(if after == before { " (caps cannot grow)\n" } else { " (BUG: caps grew)\n" });
    let r = setcaps(CAP_FS);
    write("dropped to fs only: "); write_dec(r); write("\n");
    let t = open("tmp/captest.txt", O_WRITE);
    write(if t.is_some() { "write allowed (fs kept)\n" } else { "write denied\n" });
    if let Some(f) = t { close(f); unlink("tmp/captest.txt"); }
    write(if ping(0x0a000202, 50).is_some() { "net allowed\n" } else { "net denied\n" });
    write(if fork().is_some() { "spawn allowed\n" } else { "spawn denied\n" });

    // Capabilities are enforced when an fd is *used*, not only when it is opened:
    // open a file for writing, write once, drop `fs`, then write again / open another for writing.
    let wf = open("tmp/captest-fd.txt", O_WRITE);
    let w1 = wf.map_or(false, |f| write_fd(f, b"before").is_some());
    write(if w1 { "fd write before drop: ok\n" } else { "fd write before drop: FAILED\n" });
    setcaps(0); // drop everything, including fs
    let w2 = wf.map_or(true, |f| write_fd(f, b"after").is_some());
    write(if w2 { "fd write after drop: STILL ALLOWED (hole)\n" } else { "fd write after drop: denied\n" });
    let o2 = open("tmp/captest-fd2.txt", O_WRITE);
    write(if o2.is_some() { "open-for-write after drop: STILL ALLOWED (hole)\n" } else { "open-for-write after drop: denied\n" });
}
