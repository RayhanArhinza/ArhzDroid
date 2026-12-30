use std::os::unix::process::CommandExt;

use tokio::process::Command;

pub const EXE_SUFFIX: &str = "";

/// Gives each child its own process group so it can be killed as a unit.
pub fn prepare(cmd: &mut Command) {
    cmd.as_std_mut().process_group(0);
}

pub async fn kill_tree(pid: u32) {
    if let Err(e) = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .output()
        .await
    {
        tracing::warn!("kill failed: {e}");
    }
}
