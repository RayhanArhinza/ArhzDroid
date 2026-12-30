use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::process::Command;

use crate::core::error::{Error, Result};
use crate::platform;

#[derive(Debug, Clone)]
pub struct Adb {
    exe: PathBuf,
}

impl Adb {
    pub fn new(exe: PathBuf) -> Self {
        Self { exe }
    }

    /// Runs `adb -s <serial> <args>`. Arguments are passed as an array, never through a host shell.
    async fn run(&self, serial: &str, args: &[&str], timeout: Duration) -> Result<String> {
        let mut cmd = Command::new(&self.exe);
        cmd.args(["-s", serial]).args(args).kill_on_drop(true);
        platform::prepare(&mut cmd);
        let out = tokio::time::timeout(timeout, cmd.output())
            .await
            .map_err(|_| Error::invalid("adb timed out"))??;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr);
            return Err(Error::invalid(format!("adb failed: {}", msg.trim())));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub async fn boot_completed(&self, serial: &str) -> bool {
        self.run(serial, &["shell", "getprop", "sys.boot_completed"], Duration::from_secs(5))
            .await
            .is_ok_and(|s| s.trim() == "1")
    }

    pub async fn emu_kill(&self, serial: &str) -> Result<()> {
        self.run(serial, &["emu", "kill"], Duration::from_secs(10)).await?;
        Ok(())
    }

    pub async fn logcat(&self, serial: &str, priority: char, lines: u32) -> Result<String> {
        if !"VDIWEF".contains(priority) {
            return Err(Error::invalid("unknown log priority"));
        }
        let lines = lines.clamp(1, 5000).to_string();
        let filter = format!("*:{priority}");
        self.run(serial, &["logcat", "-d", "-t", &lines, &filter], Duration::from_secs(30))
            .await
    }

    pub async fn install(&self, serial: &str, apk: &Path) -> Result<String> {
        let is_apk = apk.extension().is_some_and(|e| e.eq_ignore_ascii_case("apk"));
        let Some(path) = apk.to_str().filter(|_| is_apk && apk.is_file()) else {
            return Err(Error::invalid("choose an existing .apk file"));
        };
        self.run(serial, &["install", "-r", path], Duration::from_secs(300)).await
    }
}
