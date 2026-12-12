#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;
use alloc::string::String;
use alloc::vec::Vec;

// The ONLY place the kernel touches user memory. Every access is range-checked page by page against the
// *current* address space (present + user-accessible) and copied through a kernel buffer; syscalls never
// hold references into user memory. This is the audited seam for user pointers (KERNEL-QUALITY.md).
// Writes additionally require the page to be writable.

const USER_LO: u64 = 0x4000_0000;
const USER_HI: u64 = 0x8000_0000;

/// Is [ptr, ptr+len) mapped, user-accessible (and writable if `write`) in the current address space?
pub fn user_check(ptr: u64, len: u64, write: bool) -> bool { range_ok(ptr, len, write) }

fn range_ok(ptr: u64, len: u64, write: bool) -> bool {
    if len == 0 { return true; }
    let end = match ptr.checked_add(len) { Some(e) => e, None => return false };
    if ptr < USER_LO || end > USER_HI { return false; }
    let mut page = ptr & !0xfff;
    while page < end {
        if !is_user_flags(page, write) { return false; }
        page += 4096;
    }
    true
}

/// Copy `dst.len()` bytes from user address `ptr`. False if any page is not readable user memory.
pub fn copy_from_user(ptr: u64, dst: &mut [u8]) -> bool {
    if !range_ok(ptr, dst.len() as u64, false) { return false; }
    // SAFETY: range_ok proved [ptr, ptr+len) is mapped user memory in the current address space,
    // and we are on one CPU with interrupts off inside the syscall, so the mapping cannot change.
    unsafe { core::ptr::copy_nonoverlapping(ptr as *const u8, dst.as_mut_ptr(), dst.len()); }
    true
}

/// Copy `src` to user address `ptr`. False if any page is not writable user memory.
pub fn copy_to_user(ptr: u64, src: &[u8]) -> bool {
    if !range_ok(ptr, src.len() as u64, true) { return false; }
    // SAFETY: as above, and range_ok(write=true) proved the pages are writable.
    unsafe { core::ptr::copy_nonoverlapping(src.as_ptr(), ptr as *mut u8, src.len()); }
    true
}

pub fn user_write_u32(ptr: u64, v: u32) -> bool { copy_to_user(ptr, &v.to_le_bytes()) }

/// Owned copy of a user byte string (len <= `max`).
pub fn user_bytes(ptr: u64, len: u64, max: u64) -> Option<Vec<u8>> {
    if len > max { return None; }
    let mut v = alloc::vec![0u8; len as usize];
    if copy_from_user(ptr, &mut v) { Some(v) } else { None }
}

/// Owned UTF-8 string from user memory (len <= 128).
pub fn user_string(ptr: u64, len: u64) -> Option<String> {
    String::from_utf8(user_bytes(ptr, len, 128)?).ok()
}
