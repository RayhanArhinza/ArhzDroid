use std::path::Path;

use serde::Serialize;
use sysinfo::{Disks, System};

#[derive(Debug, Clone, Serialize)]
pub struct HostInfo {
    pub cpu_cores: u32,
    pub cpu_usage: f32,
    pub total_ram_mb: u64,
    pub available_ram_mb: u64,
    pub free_disk_gb: Option<u64>,
}

/// `system` is kept between calls so CPU usage is measured since the previous one.
pub fn host_info(system: &mut System, data_dir: &Path) -> HostInfo {
    system.refresh_memory();
    system.refresh_cpu_usage();
    let disks = Disks::new_with_refreshed_list();
    let free_disk_gb = disks
        .list()
        .iter()
        .filter(|d| data_dir.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space() >> 30);

    HostInfo {
        cpu_cores: std::thread::available_parallelism().map_or(1, |n| n.get() as u32),
        cpu_usage: system.global_cpu_usage(),
        total_ram_mb: system.total_memory() >> 20,
        available_ram_mb: system.available_memory() >> 20,
        free_disk_gb,
    }
}
