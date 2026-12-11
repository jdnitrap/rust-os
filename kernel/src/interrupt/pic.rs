use pic8259::ChainedPics;
use spin::Mutex;
use lazy_static::lazy_static;

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = 40;

lazy_static! {
    pub static ref PICS: Mutex<ChainedPics> = {
        let pics = unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) };
        Mutex::new(pics)
    };
}

pub fn init() {
    unsafe {
        PICS.lock().initialize();
    }
    println!("PIC initialized");
}
