use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use sysinfo::System;
use tauri::State;

use crate::android::adb::Adb;
use crate::android::sdk::{AndroidSdk, SystemImage};
use crate::core::config::Settings;
use crate::core::error::{Error, Result};
use crate::emulator::configuration::DeviceConfig;
use crate::emulator::device::DeviceStore;
use crate::emulator::session::{DeviceStatus, SessionManager};
use crate::flutter::sdk_detection;
use crate::hardware::host_detection::{host_info, HostInfo};
use crate::virtualization::android_emulator::{AndroidEmulator, ID as ANDROID_EMULATOR};
use crate::virtualization::backend::VirtualizationBackend;
use crate::virtualization::qemu;

pub struct AppState {
    pub sessions: SessionManager,
    settings: Mutex<Settings>,
    system: Mutex<System>,
}

impl AppState {
    pub fn load(sessions: SessionManager) -> Self {
        let settings = Settings::load(&Settings::file()).unwrap_or_else(|e| {
            tracing::warn!("using default settings: {e}");
            Settings::default()
        });
        Self { sessions, settings: Mutex::new(settings), system: Mutex::new(System::new()) }
    }

    fn settings(&self) -> MutexGuard<'_, Settings> {
        self.settings.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn store(&self) -> DeviceStore {
        DeviceStore::new(&self.settings().data_dir())
    }

    fn sdk(&self) -> Result<AndroidSdk> {
        AndroidSdk::detect(self.settings().android_sdk.as_deref()).ok_or(Error::SdkMissing)
    }

    fn host(&self) -> HostInfo {
        let data_dir = self.settings().data_dir();
        let mut system = self.system.lock().unwrap_or_else(|e| e.into_inner());
        host_info(&mut system, &data_dir)
    }
}

#[derive(Serialize)]
pub struct Environment {
    android_sdk: Option<PathBuf>,
    emulator: bool,
    adb: bool,
    flutter_sdk: Option<PathBuf>,
    qemu: Option<PathBuf>,
    acceleration: std::result::Result<String, String>,
    data_dir: PathBuf,
}

#[tauri::command]
pub async fn get_environment(state: State<'_, AppState>) -> Result<Environment> {
    let settings = state.settings().clone();
    let sdk = AndroidSdk::detect(settings.android_sdk.as_deref());
    let acceleration = match &sdk {
        Some(sdk) => AndroidEmulator { sdk: sdk.clone() }
            .check_acceleration()
            .await
            .map_err(|e| e.to_string()),
        None => Err(Error::SdkMissing.to_string()),
    };
    Ok(Environment {
        emulator: sdk.as_ref().is_some_and(|s| s.emulator().is_file()),
        adb: sdk.as_ref().is_some_and(|s| s.adb().is_file()),
        android_sdk: sdk.map(|s| s.root),
        flutter_sdk: sdk_detection::detect(settings.flutter_sdk.as_deref()),
        qemu: qemu::detect(),
        acceleration,
        data_dir: settings.data_dir(),
    })
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings().clone()
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<()> {
    for path in [&settings.android_sdk, &settings.flutter_sdk].into_iter().flatten() {
        if !path.is_dir() {
            return Err(Error::invalid(format!("{} is not a folder", path.display())));
        }
    }
    if settings.data_dir.as_ref().is_some_and(|p| !p.is_absolute()) {
        return Err(Error::invalid("the data folder must be an absolute path"));
    }
    if state.sessions.has_active() {
        return Err(Error::invalid("stop all devices before changing settings"));
    }
    settings.save(&Settings::file())?;
    *state.settings() = settings;
    Ok(())
}

#[tauri::command]
pub async fn get_host_info(state: State<'_, AppState>) -> Result<HostInfo> {
    Ok(state.host())
}

#[tauri::command]
pub async fn list_images(state: State<'_, AppState>) -> Result<Vec<SystemImage>> {
    Ok(state.sdk()?.images())
}

#[derive(Serialize)]
pub struct DeviceView {
    config: DeviceConfig,
    status: Option<DeviceStatus>,
}

#[tauri::command]
pub async fn list_devices(state: State<'_, AppState>) -> Result<Vec<DeviceView>> {
    let devices = state.store().list()?;
    Ok(devices
        .into_iter()
        .map(|config| DeviceView { status: state.sessions.status(&config.device.id), config })
        .collect())
}

/// Returns validation warnings.
#[tauri::command]
pub async fn save_device(state: State<'_, AppState>, config: DeviceConfig) -> Result<Vec<String>> {
    if config.virtualization.backend != ANDROID_EMULATOR {
        return Err(Error::invalid("only the Android Emulator backend is available"));
    }
    if state.sessions.is_active(&config.device.id) {
        return Err(Error::invalid("stop the device before editing it"));
    }
    let warnings = config.validate(&state.host())?;
    state.store().save(config)?;
    Ok(warnings)
}

#[tauri::command]
pub async fn clone_device(state: State<'_, AppState>, id: String) -> Result<()> {
    state.store().clone_config(&id)?;
    Ok(())
}

#[tauri::command]
pub async fn delete_device(state: State<'_, AppState>, id: String) -> Result<()> {
    if state.sessions.is_active(&id) {
        return Err(Error::invalid("stop the device before deleting it"));
    }
    state.store().delete(&id)
}

#[tauri::command]
pub async fn start_device(state: State<'_, AppState>, id: String) -> Result<()> {
    let store = state.store();
    let config = store.get(&id)?;
    let host = state.host();
    config.validate(&host)?;
    let needed = config.hardware.disk_needed_gb();
    if let Some(free) = host.free_disk_gb.filter(|free| *free < needed && !store.has_disk(&id).unwrap_or(false)) {
        return Err(Error::invalid(format!(
            "Not enough disk space: a {} GB virtual disk needs about {needed} GB free, but only {free} GB is. \
             Edit the device to use less storage, or free some space.",
            config.hardware.storage_gb
        )));
    }
    let sdk = state.sdk()?;
    let adb = Adb::new(sdk.adb());
    state
        .sessions
        .start(&AndroidEmulator { sdk }, adb, &config, store.dir(&id)?)
        .await
}

#[tauri::command]
pub async fn stop_device(state: State<'_, AppState>, id: String) -> Result<()> {
    state.sessions.request_stop(&id)
}

#[tauri::command]
pub async fn read_logcat(state: State<'_, AppState>, id: String, priority: char) -> Result<String> {
    let serial = state.sessions.running_serial(&id)?;
    Adb::new(state.sdk()?.adb()).logcat(&serial, priority, 500).await
}

#[tauri::command]
pub async fn install_apk(state: State<'_, AppState>, id: String, path: PathBuf) -> Result<String> {
    let serial = state.sessions.running_serial(&id)?;
    Adb::new(state.sdk()?.adb()).install(&serial, &path).await
}
