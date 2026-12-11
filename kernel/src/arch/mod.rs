pub mod gdt;
pub mod idt;

pub use gdt::init_gdt;
pub use idt::init_idt;
