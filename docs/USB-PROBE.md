# Live USB probe reports (metal bring-up idea)

**Status:** future idea for **M8** metal smoke — not current free rein (QEMU polish / feels-real / shell-feel).  
**Purpose:** track how far each spare-PC boot gets **until** a better boot reliably survives the hardware. No internal-disk install required.

## Idea

Boot RustOS from a **live USB**. Whatever managed to run writes a short **text report onto the stick itself**. Unplug → mount on the host (zenbook) → hand the file to review (Grok/Claude/John). Serial UART remains useful in the lab; the stick file is the durable trail when nobody is watching the console.

## Why the stick

- Easier than networking or an installer for early metal.
- Same media you already carry for live boot.
- Progress is an artifact (`probe.txt` / `boot-N.txt`), not only memory of “it hung.”
- Avoids writing the spare’s **internal** disk until John explicitly opens that.

## Suggested layout on the stick

| Region | Role |
|--------|------|
| Live system (ISO / ESP + kernel) | Read-only boot |
| Small **RW** partition or labeled volume (e.g. `RUSTOS-REPORT`) | Probe output only |

Do not auto-select or write the internal HDD for reports.

## What a report can contain (as capability allows)

- Probe / image version string  
- `[READY]` / hostname / generation / profile (if that far)  
- `status` (or a subset)  
- `dmesg` if `log` is allowed  
- PCI / blk / net one-liners (present? DHCP? fail reason?)  
- Last milestone line: `probe: reached=banner|pci|blk|net|shell|…`

Partial boots still help: a tiny early stub that only appends `reached=early` is useful.

## Caps / profile

Probe path should work under a practical profile (needs `fs`; `log` / `sync` as designed). Prefer a dedicated probe command or `init` hook over ad-hoc shell only — still fine to start as a shell script on the stick’s RW volume.

## QEMU rehearsal (before metal)

Second drive as the “report disk,” prove `probe.txt` appears, then reuse the same userspace on the spare USB layout. Keeps CI possible without hardware.

## Exit criteria for this idea

- Several spare boots leave readable reports on the stick.  
- Reports show advancing `reached=` over time.  
- When metal boot is boringly reliable, graduate to on-disk generations / installer; keep the stick as live media + optional report volume.

## Related

- `milestones.md` — M8 (USB/metal smoke), M9 (real disk / AHCI later)  
- `FEELS-REAL.md` — QEMU bar (stay green; metal is additive)  
- `desktop_environment.md` — unrelated; install/probe stay text/serial-first  
- Strategy: spare PC only; no disk wipe; USB + serial preferred for bring-up  
