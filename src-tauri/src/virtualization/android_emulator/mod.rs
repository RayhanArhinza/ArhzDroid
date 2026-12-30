mod configuration;

use std::path::Path;
use std::time::Duration;

use tokio::process::Command;

use super::backend::{LaunchSpec, VirtualizationBackend};
use crate::android::sdk::AndroidSdk;
use crate::core::error::{Error, Result};
use crate::emulator::configuration::{DeviceConfig, GpuMode};
use crate::platform;

pub const ID: &str = "android-emulator";

pub struct AndroidEmulator {
    pub sdk: AndroidSdk,
}

impl VirtualizationBackend for AndroidEmulator {
    async fn check_acceleration(&self) -> Result<String> {
        let mut cmd = Command::new(self.sdk.emulator());
        cmd.arg("-accel-check").kill_on_drop(true);
        platform::prepare(&mut cmd);
        let out = tokio::time::timeout(Duration::from_secs(20), cmd.output())
            .await
            .map_err(|_| Error::invalid("acceleration check timed out"))?
            .map_err(|e| Error::invalid(format!("cannot run the Android emulator: {e}")))?;
        let text = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("accel") && l.parse::<i32>().is_err())
            .collect::<Vec<_>>()
            .join(" ");
        if out.status.success() {
            Ok(text)
        } else {
            Err(Error::invalid(format!("Hardware acceleration is unavailable: {text}")))
        }
    }

    fn prepare(&self, config: &DeviceConfig, device_dir: &Path, port: u16) -> Result<LaunchSpec> {
        let image = self
            .sdk
            .images()
            .into_iter()
            .find(|i| i.id == config.device.image)
            .ok_or_else(|| {
                Error::invalid(format!("Android image {} is not installed", config.device.image))
            })?;
        let avd_home = device_dir.join("avd");
        configuration::write_avd(&avd_home, config, &image, &self.sdk.root)?;

        let gpu = match config.gpu.mode {
            GpuMode::Auto => "auto",
            GpuMode::Hardware => "host",
            GpuMode::Software => "swiftshader_indirect",
        };
        let args = [
            "-avd", &config.device.id,
            "-port", &port.to_string(),
            "-gpu", gpu,
            "-memory", &config.hardware.ram_mb.to_string(),
            "-cores", &config.hardware.cpu_cores.to_string(),
            "-no-boot-anim",
        ]
        .map(String::from)
        .to_vec();

        Ok(LaunchSpec {
            program: self.sdk.emulator(),
            args,
            env: vec![
                ("ANDROID_AVD_HOME".into(), avd_home),
                ("ANDROID_SDK_ROOT".into(), self.sdk.root.clone()),
                ("ANDROID_HOME".into(), self.sdk.root.clone()),
            ],
        })
    }
}
