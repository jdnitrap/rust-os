#![allow(unused_imports, static_mut_refs, dead_code)]
use super::*;

// Week 29: Enhanced Activity Graph + Capability Chips
// Real-time system metrics for transparency: CPU per-core, memory breakdown, disk I/O, network bandwidth

#[derive(Clone, Copy, Debug)]
pub struct CpuMetrics {
    pub core_usage: [u32; 8],  // Per-core usage percentage (0-100)
    pub total_usage: u32,       // Overall CPU usage (0-100)
}

#[derive(Clone, Copy, Debug)]
pub struct MemoryMetrics {
    pub used_kb: u64,
    pub available_kb: u64,
    pub cached_kb: u64,
    pub total_kb: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct DiskMetrics {
    pub read_bps: u64,  // bytes per second
    pub write_bps: u64,
    pub total_reads: u64,
    pub total_writes: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct NetworkMetrics {
    pub upload_bps: u64,   // bytes per second
    pub download_bps: u64,
    pub total_sent: u64,
    pub total_recv: u64,
}

pub struct ActivityGraph {
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub disk: DiskMetrics,
    pub network: NetworkMetrics,
    pub timestamp: u64,
}

impl ActivityGraph {
    pub fn new() -> Self {
        ActivityGraph {
            cpu: CpuMetrics {
                core_usage: [0; 8],
                total_usage: 0,
            },
            memory: MemoryMetrics {
                used_kb: 0,
                available_kb: 0,
                cached_kb: 0,
                total_kb: 0,
            },
            disk: DiskMetrics {
                read_bps: 0,
                write_bps: 0,
                total_reads: 0,
                total_writes: 0,
            },
            network: NetworkMetrics {
                upload_bps: 0,
                download_bps: 0,
                total_sent: 0,
                total_recv: 0,
            },
            timestamp: 0,
        }
    }

    pub fn update(&mut self) {
        self.timestamp = ticks();

        // Update CPU metrics: estimate from task scheduling
        let tasks = tasks();
        let total_live = tasks.iter().filter(|t| t.state != T_DEAD && t.state != T_REAPED).count();
        let total_usage = if total_live > 0 { (total_live as u32 * 100) / 256 } else { 0 };
        self.cpu.total_usage = total_usage.min(100);

        // Per-core usage (simplified: distribute tasks across cores)
        let cpus = smp::cpus_online() as usize;
        for i in 0..8 {
            if i < cpus {
                // Rough estimate: tasks / cpus gives a base, then add some variance
                let core_tasks = if total_live > 0 { (total_live / cpus) + (total_live % cpus) } else { 0 };
                self.cpu.core_usage[i] = (core_tasks as u32 * 100) / 256;
            } else {
                self.cpu.core_usage[i] = 0;
            }
        }

        // Update memory metrics
        self.memory.used_kb = (unsafe { HEAP_USED } / 1024) as u64;
        self.memory.available_kb = (heap_free_bytes() / 1024) as u64;
        self.memory.total_kb = (unsafe { TOTAL_RAM } / 1024) as u64;
        self.memory.cached_kb = 0;  // Could track page cache if implemented

        // Update disk metrics (placeholder for now)
        // In a real implementation, would track actual I/O operations
        self.disk.read_bps = 0;
        self.disk.write_bps = 0;

        // Update network metrics (placeholder for now)
        // In a real implementation, would track actual network bytes
        self.network.upload_bps = 0;
        self.network.download_bps = 0;
    }
}

static ACTIVITY: SpinLock<ActivityGraph> = SpinLock::new(ActivityGraph {
    cpu: CpuMetrics {
        core_usage: [0; 8],
        total_usage: 0,
    },
    memory: MemoryMetrics {
        used_kb: 0,
        available_kb: 0,
        cached_kb: 0,
        total_kb: 0,
    },
    disk: DiskMetrics {
        read_bps: 0,
        write_bps: 0,
        total_reads: 0,
        total_writes: 0,
    },
    network: NetworkMetrics {
        upload_bps: 0,
        download_bps: 0,
        total_sent: 0,
        total_recv: 0,
    },
    timestamp: 0,
});

pub fn activity_update() {
    let mut g = ACTIVITY.lock();
    g.update();
}

pub fn activity_get_metrics() -> (CpuMetrics, MemoryMetrics, DiskMetrics, NetworkMetrics) {
    let g = ACTIVITY.lock();
    (g.cpu, g.memory, g.disk, g.network)
}

pub fn activity_format_cpu() -> alloc::string::String {
    let g = ACTIVITY.lock();
    let cpus = smp::cpus_online() as usize;
    let mut s = alloc::string::String::new();
    s.push_str(&alloc::format!("CPU Total: {}%\n", g.cpu.total_usage));
    for i in 0..cpus {
        s.push_str(&alloc::format!("  Core {}: {}%\n", i, g.cpu.core_usage[i]));
    }
    s
}

pub fn activity_format_memory() -> alloc::string::String {
    let g = ACTIVITY.lock();
    let used_pct = if g.memory.total_kb > 0 {
        (g.memory.used_kb * 100) / g.memory.total_kb
    } else {
        0
    };
    alloc::format!(
        "Memory: {} / {} KiB ({}%) available {} KiB",
        g.memory.used_kb, g.memory.total_kb, used_pct, g.memory.available_kb
    )
}

pub fn activity_format_disk() -> alloc::string::String {
    let g = ACTIVITY.lock();
    alloc::format!("Disk I/O: Read {} B/s Write {} B/s", g.disk.read_bps, g.disk.write_bps)
}

pub fn activity_format_network() -> alloc::string::String {
    let g = ACTIVITY.lock();
    alloc::format!(
        "Network: Up {} B/s Down {} B/s",
        g.network.upload_bps, g.network.download_bps
    )
}
