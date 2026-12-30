use std::collections::HashMap;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use tokio::process::{Child, Command};
use tokio::sync::watch;
use tokio::time::Instant;

use super::configuration::DeviceConfig;
use crate::android::adb::Adb;
use crate::core::error::{Error, Result};
use crate::platform;
use crate::virtualization::backend::{LaunchSpec, VirtualizationBackend};

const BOOT_TIMEOUT: Duration = Duration::from_secs(360);
const BOOT_POLL: Duration = Duration::from_secs(2);
const SHUTDOWN_GRACE: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DeviceState {
    Stopped,
    Starting,
    Booting,
    Running,
    Stopping,
    Error,
}

impl DeviceState {
    pub fn is_active(self) -> bool {
        !matches!(self, Self::Stopped | Self::Error)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceStatus {
    pub id: String,
    pub state: DeviceState,
    pub serial: Option<String>,
    pub message: Option<String>,
    pub boot_seconds: Option<f32>,
}

struct Session {
    status: DeviceStatus,
    port: Option<u16>,
    stop: watch::Sender<bool>,
}

type Listener = Arc<dyn Fn(DeviceStatus) + Send + Sync>;

#[derive(Clone)]
pub struct SessionManager {
    sessions: Arc<Mutex<HashMap<String, Session>>>,
    listener: Listener,
}

impl SessionManager {
    pub fn new(listener: Listener) -> Self {
        Self { sessions: Arc::default(), listener }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Session>> {
        self.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn status(&self, id: &str) -> Option<DeviceStatus> {
        self.lock().get(id).map(|s| s.status.clone())
    }

    pub fn is_active(&self, id: &str) -> bool {
        self.status(id).is_some_and(|s| s.state.is_active())
    }

    pub fn has_active(&self) -> bool {
        self.lock().values().any(|s| s.status.state.is_active())
    }

    pub fn running_serial(&self, id: &str) -> Result<String> {
        self.status(id)
            .filter(|s| s.state == DeviceState::Running)
            .and_then(|s| s.serial)
            .ok_or_else(|| Error::invalid("the device is not running"))
    }

    fn update(&self, id: &str, change: impl FnOnce(&mut DeviceStatus)) {
        let status = {
            let mut sessions = self.lock();
            let Some(session) = sessions.get_mut(id) else { return };
            change(&mut session.status);
            session.status.clone()
        };
        (self.listener)(status);
    }

    fn set_state(&self, id: &str, state: DeviceState, message: Option<String>) {
        self.update(id, |s| {
            s.state = state;
            s.message = message;
        });
    }

    /// Returns once the process is spawned; boot progress arrives through the listener.
    pub async fn start<B: VirtualizationBackend>(
        &self,
        backend: &B,
        adb: Adb,
        config: &DeviceConfig,
        device_dir: PathBuf,
    ) -> Result<()> {
        let id = config.device.id.clone();
        let (stop, stop_rx) = watch::channel(false);
        {
            // Claim the slot before the first await so a double click cannot start twice.
            let mut sessions = self.lock();
            if sessions.get(&id).is_some_and(|s| s.status.state.is_active()) {
                return Err(Error::invalid("the device is already active"));
            }
            sessions.insert(
                id.clone(),
                Session {
                    status: DeviceStatus {
                        id: id.clone(),
                        state: DeviceState::Starting,
                        serial: None,
                        message: None,
                        boot_seconds: None,
                    },
                    port: None,
                    stop,
                },
            );
        }
        self.set_state(&id, DeviceState::Starting, None);

        match self.launch(backend, config, &device_dir).await {
            Ok((child, serial, log)) => {
                self.update(&id, |s| {
                    s.state = DeviceState::Booting;
                    s.serial = Some(serial.clone());
                });
                let this = self.clone();
                tokio::spawn(async move { this.supervise(id, child, adb, serial, log, stop_rx).await });
                Ok(())
            }
            Err(e) => {
                self.set_state(&id, DeviceState::Error, Some(e.to_string()));
                Err(e)
            }
        }
    }

    async fn launch<B: VirtualizationBackend>(
        &self,
        backend: &B,
        config: &DeviceConfig,
        device_dir: &std::path::Path,
    ) -> Result<(Child, String, PathBuf)> {
        backend.check_acceleration().await?;
        let port = self.reserve_port(&config.device.id)?;
        let LaunchSpec { program, args, env } = backend.prepare(config, device_dir, port)?;

        let log_dir = device_dir.join("logs");
        std::fs::create_dir_all(&log_dir)?;
        let log = log_dir.join("emulator.log");
        let file = std::fs::File::create(&log)?;

        let mut cmd = Command::new(program);
        cmd.args(args)
            .envs(env)
            .stdin(Stdio::null())
            .stdout(file.try_clone()?)
            .stderr(file);
        platform::prepare(&mut cmd);
        let child = cmd
            .spawn()
            .map_err(|e| Error::invalid(format!("cannot start the emulator: {e}")))?;
        Ok((child, format!("emulator-{port}"), log))
    }

    /// Emulator consoles use an even port, with ADB on the next one.
    fn reserve_port(&self, id: &str) -> Result<u16> {
        let mut sessions = self.lock();
        let taken: Vec<u16> = sessions
            .values()
            .filter(|s| s.status.state.is_active())
            .filter_map(|s| s.port)
            .collect();
        let free = |p: u16| TcpListener::bind(("127.0.0.1", p)).is_ok();
        let port = (5554..=5682)
            .step_by(2)
            .find(|p| !taken.contains(p) && free(*p) && free(p + 1))
            .ok_or_else(|| Error::invalid("no free emulator port between 5554 and 5683"))?;
        if let Some(s) = sessions.get_mut(id) {
            s.port = Some(port);
        }
        Ok(port)
    }

    async fn supervise(
        &self,
        id: String,
        mut child: Child,
        adb: Adb,
        serial: String,
        log: PathBuf,
        mut stop: watch::Receiver<bool>,
    ) {
        let started = Instant::now();
        let mut booted = false;
        let mut tick = tokio::time::interval(BOOT_POLL);
        loop {
            tokio::select! {
                exit = child.wait() => {
                    // Closing the emulator window is a normal stop; a failed boot is not.
                    let clean = booted && exit.as_ref().is_ok_and(|s| s.success());
                    if clean {
                        self.set_state(&id, DeviceState::Stopped, None);
                    } else {
                        let reason = format!("The emulator exited unexpectedly. {}", log_tail(&log));
                        self.set_state(&id, DeviceState::Error, Some(reason));
                    }
                    return;
                }
                _ = stopped(&mut stop) => {
                    self.set_state(&id, DeviceState::Stopping, None);
                    shutdown(&mut child, &adb, &serial).await;
                    self.set_state(&id, DeviceState::Stopped, None);
                    return;
                }
                _ = tick.tick(), if !booted => {
                    if adb.boot_completed(&serial).await {
                        booted = true;
                        let secs = started.elapsed().as_secs_f32();
                        self.update(&id, |s| {
                            s.state = DeviceState::Running;
                            s.boot_seconds = Some(secs);
                        });
                    } else if started.elapsed() > BOOT_TIMEOUT {
                        shutdown(&mut child, &adb, &serial).await;
                        let reason = format!("Android did not finish booting in time. {}", log_tail(&log));
                        self.set_state(&id, DeviceState::Error, Some(reason));
                        return;
                    }
                }
            }
        }
    }

    pub fn request_stop(&self, id: &str) -> Result<()> {
        let sessions = self.lock();
        let session = sessions
            .get(id)
            .filter(|s| s.status.state.is_active())
            .ok_or_else(|| Error::invalid("the device is not active"))?;
        let _ = session.stop.send(true);
        Ok(())
    }

    pub async fn stop_all(&self) {
        for session in self.lock().values() {
            let _ = session.stop.send(true);
        }
        let deadline = Instant::now() + SHUTDOWN_GRACE + Duration::from_secs(10);
        while self.has_active() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }
}

/// Drops the watch guard here so the supervising future stays `Send`.
async fn stopped(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|s| *s).await;
}

/// Asks the guest to quit so its disk stays consistent, then forces it.
async fn shutdown(child: &mut Child, adb: &Adb, serial: &str) {
    let asked = adb.emu_kill(serial).await.is_ok();
    if asked && tokio::time::timeout(SHUTDOWN_GRACE, child.wait()).await.is_ok() {
        return;
    }
    if let Some(pid) = child.id() {
        platform::kill_tree(pid).await;
    }
    let _ = child.kill().await;
}

fn log_tail(path: &std::path::Path) -> String {
    let bytes = std::fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    // The fatal line says why; the rest of the tail is mostly noise.
    let fatal: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| l.starts_with("FATAL") || l.starts_with("ERROR"))
        .collect();
    let shown = if fatal.is_empty() { &lines } else { &fatal };
    shown[shown.len().saturating_sub(6)..].join("\n")
}
