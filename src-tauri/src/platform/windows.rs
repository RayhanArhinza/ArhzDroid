use std::os::windows::process::CommandExt;

use tokio::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const EXE_SUFFIX: &str = ".exe";

/// Stops console windows from flashing up for helper processes.
pub fn prepare(cmd: &mut Command) {
    cmd.as_std_mut().creation_flags(CREATE_NO_WINDOW);
}

/// The emulator launcher spawns a QEMU child, so the whole tree has to go.
pub async fn kill_tree(pid: u32) {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/T", "/F", "/PID", &pid.to_string()]);
    prepare(&mut cmd);
    if let Err(e) = cmd.output().await {
        tracing::warn!("taskkill failed: {e}");
    }
}
