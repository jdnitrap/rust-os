pub mod pic;

use crate::println;

pub fn init() {
    // Initialize IDT and other exception handlers
    crate::arch::init_idt();
    println!("[M2+M4] Exception handling and IRQ infrastructure ready");
}
