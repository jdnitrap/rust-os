use pic8259::ChainedPics;
use spin::Mutex;
use lazy_static::lazy_static;
use crate::println;

/// Primary PIC offset
pub const PIC_1_OFFSET: u8 = 32;
/// Secondary PIC offset
pub const PIC_2_OFFSET: u8 = 40;

/// Global PIC instances for interrupt handling
lazy_static! {
    pub static ref PICS: Mutex<ChainedPics> = {
        let pics = unsafe {
            ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET)
        };
        Mutex::new(pics)
    };
}

/// Initialize 8259 Programmable Interrupt Controller
///
/// SAFETY: Must be called once during boot before enabling interrupts.
/// Sets up interrupt vector offsets to avoid conflicts with CPU exceptions (0-31).
pub fn init() {
    unsafe {
        PICS.lock().initialize();
    }
    println!("[M4] 8259 PIC initialized");
    println!("     IRQ 0-7 -> vectors {}-{}", PIC_1_OFFSET, PIC_1_OFFSET + 7);
    println!("     IRQ 8-15 -> vectors {}-{}", PIC_2_OFFSET, PIC_2_OFFSET + 7);
}
