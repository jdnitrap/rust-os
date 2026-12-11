use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};
use x86_64::structures::idt::PageFaultErrorCode;
use lazy_static::lazy_static;
use crate::arch::gdt::DOUBLE_FAULT_IST_INDEX;
use crate::println;

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        unsafe {
            idt.double_fault.set_handler_fn(double_fault_handler)
                .set_stack_index(DOUBLE_FAULT_IST_INDEX);
        }
        idt.page_fault.set_handler_fn(page_fault_handler);

        // Hardware IRQs
        idt[32].set_handler_fn(timer_interrupt_handler);
        idt[33].set_handler_fn(keyboard_interrupt_handler);

        idt
    };
}

pub fn init_idt() {
    IDT.load();
    println!("[M2] IDT loaded - exception handling active");
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("BREAKPOINT: {:?}", stack_frame);
}

extern "x86-interrupt" fn double_fault_handler(stack_frame: InterruptStackFrame, _error_code: u64) -> ! {
    panic!("DOUBLE FAULT: {:?}", stack_frame);
}

extern "x86-interrupt" fn page_fault_handler(stack_frame: InterruptStackFrame, error_code: PageFaultErrorCode) {
    println!("PAGE FAULT: {:?}", stack_frame);
    println!("Error code: {:?}", error_code);
}

extern "x86-interrupt" fn timer_interrupt_handler(_stack_frame: InterruptStackFrame) {
    // M4: Timer interrupt (PIC IRQ 0) - will implement timer
    // For now, acknowledge the interrupt to avoid system hang
    if let Some(mut pics) = crate::interrupt::pic::PICS.try_lock() {
        unsafe { pics.notify_end_of_interrupt(32); }
    }
}

extern "x86-interrupt" fn keyboard_interrupt_handler(_stack_frame: InterruptStackFrame) {
    // M4: Keyboard interrupt (PIC IRQ 1) - will implement PS/2
    if let Some(mut pics) = crate::interrupt::pic::PICS.try_lock() {
        unsafe { pics.notify_end_of_interrupt(33); }
    }
}
