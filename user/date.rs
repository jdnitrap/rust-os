#![allow(dead_code)]
#![no_std]
#![no_main]
#[path = "ulib.rs"]
mod ulib;
use ulib::*;

fn two(v: u64) { if v < 10 { write("0"); } write_dec(v); }
fn main() {
    let t = time();
    write_dec(t); write(" ");
    // civil-from-days
    let days = (t / 86400) as i64; let rem = t % 86400;
    let z = days + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    write_dec(y as u64); write("-"); two(m as u64); write("-"); two(d as u64); write(" ");
    two(rem / 3600); write(":"); two((rem % 3600) / 60); write(":"); two(rem % 60); write(" UTC\n");
}
