use std::path::{Path, PathBuf};

use crate::core::error::Result;
use crate::emulator::configuration::DeviceConfig;

/// Everything needed to spawn a virtual machine process.
#[derive(Debug)]
pub struct LaunchSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, PathBuf)>,
}

pub trait VirtualizationBackend: Send + Sync {
    /// Fails with a readable reason when hardware acceleration is unusable.
    fn check_acceleration(&self) -> impl std::future::Future<Output = Result<String>> + Send;

    /// Writes backend-specific files into `device_dir` and returns how to launch it.
    fn prepare(&self, config: &DeviceConfig, device_dir: &Path, port: u16) -> Result<LaunchSpec>;
}
