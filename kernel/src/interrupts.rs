use pic8259::ChainedPics;
use spin::Mutex;
use lazy_static::lazy_static;
use pc_keyboard::{Keyboard, layouts, DecodedKey, HandleControl};

pub const PIC_1_OFFSET: u8 = 32;
pub const PIC_2_OFFSET: u8 = 40;

lazy_static! {
    pub static ref PICS: Mutex<ChainedPics> = {
        let pics = unsafe { ChainedPics::new(PIC_1_OFFSET, PIC_2_OFFSET) };
        Mutex::new(pics)
    };
}

lazy_static! {
    static ref KEYBOARD: Mutex<Keyboard<layouts::Us104Key, HandleControl>> = {
        Mutex::new(Keyboard::new(layouts::Us104Key, HandleControl::Ignore))
    };
}

pub fn init() {
    crate::arch::init_gdt();
    crate::arch::init_idt();

    unsafe {
        PICS.lock().initialize();
    }

    x86_64::instructions::interrupts::enable();

    println!("Interrupts initialized");
}

pub fn handle_keyboard() {
    use x86_64::instructions::port::Port;

    let mut port = Port::new(0x60);
    let scancode: u8 = unsafe { port.read() };

    let mut keyboard = KEYBOARD.lock();
    if let Ok(Some(key_event)) = keyboard.add_byte(scancode) {
        if let Some(key) = keyboard.process_keyevent(key_event) {
            match key {
                DecodedKey::Unicode(ch) => {
                    print!("{}", ch);
                }
                DecodedKey::RawKey(key) => {
                    println!("RawKey: {:?}", key);
                }
            }
        }
    }
}
