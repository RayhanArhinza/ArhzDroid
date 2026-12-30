use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::platform::EXE_SUFFIX;

#[derive(Debug, Clone)]
pub struct AndroidSdk {
    pub root: PathBuf,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SystemImage {
    /// `<platform>/<tag>/<abi>`, the path below `system-images`.
    pub id: String,
    pub api_level: u32,
    pub tag: String,
    pub abi: String,
}

impl AndroidSdk {
    pub fn detect(configured: Option<&Path>) -> Option<Self> {
        let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
        let default = if cfg!(windows) {
            dirs::data_local_dir().map(|d| d.join("Android").join("Sdk"))
        } else {
            dirs::home_dir().map(|d| d.join("Android").join("Sdk"))
        };
        let candidates = match configured {
            // An explicit setting is never silently replaced by another SDK.
            Some(p) => vec![Some(p.to_path_buf())],
            None => vec![env("ANDROID_HOME"), env("ANDROID_SDK_ROOT"), default],
        };
        candidates
            .into_iter()
            .flatten()
            .find(|p| p.join("platform-tools").is_dir() || p.join("emulator").is_dir())
            .map(|root| Self { root })
    }

    pub fn emulator(&self) -> PathBuf {
        self.root.join("emulator").join(format!("emulator{EXE_SUFFIX}"))
    }

    pub fn adb(&self) -> PathBuf {
        self.root.join("platform-tools").join(format!("adb{EXE_SUFFIX}"))
    }

    pub fn images(&self) -> Vec<SystemImage> {
        let base = self.root.join("system-images");
        let mut images = Vec::new();
        for platform in subdirs(&base) {
            for tag in subdirs(&base.join(&platform)) {
                for abi in subdirs(&base.join(&platform).join(&tag)) {
                    let dir = base.join(&platform).join(&tag).join(&abi);
                    if !dir.join("system.img").is_file() {
                        continue;
                    }
                    images.push(SystemImage {
                        id: format!("{platform}/{tag}/{abi}"),
                        api_level: api_level(&platform),
                        tag: tag.clone(),
                        abi,
                    });
                }
            }
        }
        images.sort_by(|a, b| b.api_level.cmp(&a.api_level).then(a.id.cmp(&b.id)));
        images
    }
}

fn subdirs(path: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(path) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect()
}

/// `android-37.2` -> 37
fn api_level(platform: &str) -> u32 {
    platform
        .trim_start_matches("android-")
        .split(['.', '-'])
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_api_level() {
        assert_eq!(api_level("android-37.2"), 37);
        assert_eq!(api_level("android-35"), 35);
        assert_eq!(api_level("android-Baklava"), 0);
    }
}
