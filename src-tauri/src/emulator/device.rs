use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::configuration::DeviceConfig;
use crate::core::error::{Error, Result};

/// Each device owns `<data>/virtual-devices/<id>/`.
pub struct DeviceStore {
    root: PathBuf,
}

impl DeviceStore {
    pub fn new(data_dir: &Path) -> Self {
        Self { root: data_dir.join("virtual-devices") }
    }

    /// Ids are generated here; anything else is refused so it can never escape `root`.
    pub fn dir(&self, id: &str) -> Result<PathBuf> {
        let ok = id
            .strip_prefix("device-")
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_hexdigit()));
        if !ok {
            return Err(Error::invalid("invalid device id"));
        }
        Ok(self.root.join(id))
    }

    pub fn list(&self) -> Result<Vec<DeviceConfig>> {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut devices = Vec::new();
        for entry in entries.flatten() {
            let id = entry.file_name().to_string_lossy().into_owned();
            match self.get(&id) {
                Ok(d) => devices.push(d),
                Err(e) => tracing::warn!("skipping {id}: {e}"),
            }
        }
        devices.sort_by_key(|d| d.device.name.to_lowercase());
        Ok(devices)
    }

    pub fn get(&self, id: &str) -> Result<DeviceConfig> {
        let text = std::fs::read_to_string(self.dir(id)?.join("config.toml"))?;
        let mut config: DeviceConfig = toml::from_str(&text)?;
        config.device.id = id.to_owned();
        Ok(config)
    }

    /// The emulator creates the data disk on first boot.
    pub fn has_disk(&self, id: &str) -> Result<bool> {
        let avd = self.dir(id)?.join("avd").join(format!("{id}.avd"));
        Ok(["userdata-qemu.img", "userdata-qemu.img.qcow2"].iter().any(|f| avd.join(f).is_file()))
    }

    /// Creates the device when the id is empty, otherwise updates it.
    pub fn save(&self, mut config: DeviceConfig) -> Result<DeviceConfig> {
        if config.device.id.is_empty() {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            config.device.id = format!("device-{nanos:x}");
        } else if self.get(&config.device.id)?.device.image != config.device.image {
            // The existing user data would not boot on a different system image.
            return Err(Error::invalid("the Android image of an existing device cannot change"));
        }
        let dir = self.dir(&config.device.id)?;
        std::fs::create_dir_all(&dir)?;
        let tmp = dir.join("config.toml.tmp");
        std::fs::write(&tmp, toml::to_string_pretty(&config)?)?;
        std::fs::rename(tmp, dir.join("config.toml"))?;
        Ok(config)
    }

    /// Copies the hardware configuration; the clone starts with a fresh disk.
    pub fn clone_config(&self, id: &str) -> Result<DeviceConfig> {
        let mut config = self.get(id)?;
        config.device.id.clear();
        config.device.name = format!("{} copy", config.device.name.chars().take(59).collect::<String>());
        self.save(config)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        std::fs::remove_dir_all(self.dir(id)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emulator::configuration::tests::sample;

    fn store(name: &str) -> (PathBuf, DeviceStore) {
        let dir = std::env::temp_dir().join(format!("arhz-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = DeviceStore::new(&dir);
        (dir, store)
    }

    #[test]
    fn create_clone_delete() {
        let (dir, store) = store("crud");
        let a = store.save(sample()).unwrap();
        let b = store.clone_config(&a.device.id).unwrap();
        assert_ne!(a.device.id, b.device.id);
        assert_eq!(store.list().unwrap().len(), 2);
        store.delete(&a.device.id).unwrap();
        assert_eq!(store.list().unwrap(), vec![b]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refuses_path_traversal() {
        let (_, store) = store("traversal");
        for id in ["..", "../x", "device-", "device-../..", "C:\\Windows"] {
            assert!(store.delete(id).is_err(), "{id}");
        }
    }

    #[test]
    fn image_is_immutable() {
        let (dir, store) = store("image");
        let mut a = store.save(sample()).unwrap();
        a.device.image = "android-34/google_apis/x86_64".into();
        assert!(store.save(a).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
