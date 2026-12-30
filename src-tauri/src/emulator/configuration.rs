use serde::{Deserialize, Serialize};

use crate::core::error::{Error, Result};
use crate::hardware::host_detection::HostInfo;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceConfig {
    pub device: DeviceSection,
    pub hardware: HardwareSection,
    pub display: DisplaySection,
    pub gpu: GpuSection,
    pub virtualization: VirtualizationSection,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeviceSection {
    #[serde(default)]
    pub id: String,
    pub name: String,
    /// `<platform>/<tag>/<abi>` below the SDK's `system-images`.
    pub image: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HardwareSection {
    pub cpu_cores: u32,
    pub ram_mb: u64,
    pub storage_gb: u64,
}

impl HardwareSection {
    /// The emulator wants 1.2x the virtual disk size free before creating it.
    pub fn disk_needed_gb(&self) -> u64 {
        (self.storage_gb * 12).div_ceil(10)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DisplaySection {
    pub width: u32,
    pub height: u32,
    pub dpi: u32,
    /// Device frame from the SDK's `skins` folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum GpuMode {
    Auto,
    Hardware,
    Software,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GpuSection {
    pub mode: GpuMode,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VirtualizationSection {
    pub backend: String,
}

impl DeviceConfig {
    /// Rejects settings the host cannot satisfy. Returns non-fatal warnings.
    pub fn validate(&self, host: &HostInfo) -> Result<Vec<String>> {
        let fail = |m: String| Err(Error::Invalid(m));
        let name = self.device.name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return fail("name must be 1-64 printable characters".into());
        }
        let hw = &self.hardware;
        if hw.cpu_cores == 0 || hw.cpu_cores > host.cpu_cores {
            return fail(format!("CPU cores must be between 1 and {}", host.cpu_cores));
        }
        if hw.ram_mb < 512 || hw.ram_mb >= host.total_ram_mb {
            return fail(format!(
                "RAM must be at least 512 MB and below the host's {} MB",
                host.total_ram_mb
            ));
        }
        if !(8..=1024).contains(&hw.storage_gb) {
            return fail("storage must be between 8 and 1024 GB".into());
        }
        let d = &self.display;
        if !(240..=4096).contains(&d.width) || !(240..=4096).contains(&d.height) {
            return fail("width and height must be between 240 and 4096".into());
        }
        if !(120..=640).contains(&d.dpi) {
            return fail("DPI must be between 120 and 640".into());
        }

        let safe = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if d.skin.as_deref().is_some_and(|s| !safe(s)) {
            return fail("invalid device frame name".into());
        }

        let mut warnings = Vec::new();
        if hw.ram_mb > host.available_ram_mb {
            warnings.push(format!(
                "Guest RAM ({} MB) is more than the host has free ({} MB).",
                hw.ram_mb, host.available_ram_mb
            ));
        }
        if host.free_disk_gb.is_some_and(|free| hw.disk_needed_gb() > free) {
            warnings.push(format!(
                "A new disk needs about {} GB free. Free some space or lower the storage size.",
                hw.disk_needed_gb()
            ));
        }
        if self.gpu.mode == GpuMode::Software {
            warnings.push("Software rendering is selected and will be slow.".into());
        }
        Ok(warnings)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn sample() -> DeviceConfig {
        DeviceConfig {
            device: DeviceSection {
                id: String::new(),
                name: "Test".into(),
                image: "android-35/google_apis/x86_64".into(),
            },
            hardware: HardwareSection { cpu_cores: 4, ram_mb: 4096, storage_gb: 16 },
            display: DisplaySection { width: 1080, height: 2400, dpi: 420, skin: None },
            gpu: GpuSection { mode: GpuMode::Auto },
            virtualization: VirtualizationSection { backend: "android-emulator".into() },
        }
    }

    pub(crate) fn host() -> HostInfo {
        HostInfo {
            cpu_cores: 8,
            cpu_usage: 0.0,
            total_ram_mb: 16384,
            available_ram_mb: 8192,
            free_disk_gb: Some(100),
        }
    }

    #[test]
    fn accepts_a_reasonable_device() {
        assert!(sample().validate(&host()).unwrap().is_empty());
    }

    #[test]
    fn rejects_more_than_the_host_has() {
        let mut c = sample();
        c.hardware.cpu_cores = 9;
        assert!(c.validate(&host()).is_err());
        let mut c = sample();
        c.hardware.ram_mb = 16384;
        assert!(c.validate(&host()).is_err());
    }

    #[test]
    fn rejects_names_that_could_inject_config_lines() {
        let mut c = sample();
        c.device.name = "a\nhw.ramSize=99999".into();
        assert!(c.validate(&host()).is_err());
    }

    #[test]
    fn every_device_model_is_valid() {
        #[derive(Deserialize)]
        struct Model {
            name: String,
            width: u32,
            height: u32,
            dpi: u32,
            skin: Option<String>,
        }
        let models: Vec<Model> =
            serde_json::from_str(include_str!("../../../src/device-models.json")).unwrap();
        let mut names = std::collections::HashSet::new();
        for m in models {
            let mut c = sample();
            c.display = DisplaySection { width: m.width, height: m.height, dpi: m.dpi, skin: m.skin };
            assert!(c.validate(&host()).is_ok(), "{}", m.name);
            assert!(names.insert(m.name.clone()), "duplicate {}", m.name);
        }
    }

    #[test]
    fn warns_on_memory_pressure() {
        let mut c = sample();
        c.hardware.ram_mb = 10000;
        assert_eq!(c.validate(&host()).unwrap().len(), 1);
    }
}
