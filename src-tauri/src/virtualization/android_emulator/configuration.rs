use std::path::Path;

use crate::android::sdk::SystemImage;
use crate::core::error::Result;
use crate::emulator::configuration::DeviceConfig;

/// Writes the AVD definition. User data images next to it are left untouched.
pub fn write_avd(
    avd_home: &Path,
    config: &DeviceConfig,
    image: &SystemImage,
    sdk_root: &Path,
) -> Result<()> {
    let id = &config.device.id;
    let avd_dir = avd_home.join(format!("{id}.avd"));
    std::fs::create_dir_all(&avd_dir)?;
    let mut ini = config_ini(config, image);
    // Without the skin files the device still boots, just with no frame.
    if let Some(name) = &config.display.skin {
        let skin = sdk_root.join("skins").join(name);
        if skin.join("layout").is_file() {
            ini += &format!(
                "skin.name={name}\nskin.path={}\nskin.dynamic=yes\nshowDeviceFrame=yes\n",
                skin.display()
            );
        }
    }
    std::fs::write(avd_dir.join("config.ini"), ini)?;
    std::fs::write(
        avd_home.join(format!("{id}.ini")),
        format!(
            "avd.ini.encoding=UTF-8\npath={}\ntarget=android-{}\n",
            avd_dir.display(),
            image.api_level
        ),
    )?;
    Ok(())
}

fn config_ini(c: &DeviceConfig, image: &SystemImage) -> String {
    let arch = match image.abi.as_str() {
        "arm64-v8a" => "arm64",
        other => other,
    };
    let sep = std::path::MAIN_SEPARATOR_STR;
    let sysdir = format!("system-images{sep}{}{sep}", image.id.replace('/', sep));
    let entries = [
        ("AvdId", c.device.id.clone()),
        ("avd.ini.displayname", c.device.name.clone()),
        ("avd.ini.encoding", "UTF-8".into()),
        ("image.sysdir.1", sysdir),
        ("abi.type", image.abi.clone()),
        ("hw.cpu.arch", arch.into()),
        ("tag.id", image.tag.clone()),
        ("PlayStore.enabled", image.tag.contains("playstore").to_string()),
        ("hw.cpu.ncore", c.hardware.cpu_cores.to_string()),
        ("hw.ramSize", c.hardware.ram_mb.to_string()),
        ("disk.dataPartition.size", format!("{}G", c.hardware.storage_gb)),
        ("hw.lcd.width", c.display.width.to_string()),
        ("hw.lcd.height", c.display.height.to_string()),
        ("hw.lcd.density", c.display.dpi.to_string()),
        ("hw.gpu.enabled", "yes".into()),
        ("hw.keyboard", "yes".into()),
    ];
    entries.iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emulator::configuration::tests::sample;

    #[test]
    fn maps_hardware_settings() {
        let image = SystemImage {
            id: "android-35/google_apis/x86_64".into(),
            api_level: 35,
            tag: "google_apis".into(),
            abi: "x86_64".into(),
        };
        let ini = config_ini(&sample(), &image);
        for line in ["hw.ramSize=4096\n", "hw.cpu.ncore=4\n", "disk.dataPartition.size=16G\n", "PlayStore.enabled=false\n"] {
            assert!(ini.contains(line), "missing {line}");
        }
    }
}
