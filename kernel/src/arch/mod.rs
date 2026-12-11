pub mod gdt;
pub mod idt;

pub use gdt::{init_gdt, DOUBLE_FAULT_IST_INDEX};
pub use idt::init_idt;
