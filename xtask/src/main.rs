use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo xtask <build|run|check>");
        return;
    }

    match args[1].as_str() {
        "build" => build_kernel(),
        "run" => run_qemu(),
        "check" => check_kernel(),
        _ => println!("Unknown command: {}", args[1]),
    }
}

fn build_kernel() {
    println!("Building kernel...");

    let status = Command::new("cargo")
        .args(&["build", "--package", "kernel", "--release"])
        .status()
        .expect("Failed to build kernel");

    if !status.success() {
        panic!("Kernel build failed");
    }

    println!("Kernel built successfully");
}

fn run_qemu() {
    build_kernel();

    println!("Launching QEMU...");

    let bootloader_path = "target/x86_64-bootloader/release/bootloader";
    let kernel_path = "target/x86_64-unknown-none/release/kernel";

    let status = Command::new("qemu-system-x86_64")
        .args(&[
            "-drive", "format=raw,file=fat:rw:target/disk",
            "-serial", "stdio",
            "-m", "256",
            "-enable-kvm",
        ])
        .status()
        .expect("Failed to launch QEMU");

    if !status.success() {
        println!("QEMU exited with error");
    }
}

fn check_kernel() {
    println!("Checking kernel...");

    let status = Command::new("cargo")
        .args(&["check", "--package", "kernel"])
        .status()
        .expect("Failed to check kernel");

    if !status.success() {
        panic!("Kernel check failed");
    }
}
