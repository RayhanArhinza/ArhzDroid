//! Boots a real Android guest. Run with:
//! `cargo test --test boot -- --ignored --nocapture`

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use arhzdroid_lib::android::{adb::Adb, sdk::AndroidSdk};
use arhzdroid_lib::core::error::Result;
use arhzdroid_lib::emulator::configuration::*;
use arhzdroid_lib::emulator::device::DeviceStore;
use arhzdroid_lib::emulator::session::{DeviceState, SessionManager};
use arhzdroid_lib::flutter::sdk_detection;
use arhzdroid_lib::virtualization::android_emulator::{AndroidEmulator, ID};
use arhzdroid_lib::virtualization::backend::{LaunchSpec, VirtualizationBackend};

struct Headless(AndroidEmulator);

impl VirtualizationBackend for Headless {
    async fn check_acceleration(&self) -> Result<String> {
        self.0.check_acceleration().await
    }

    fn prepare(&self, config: &DeviceConfig, dir: &Path, port: u16) -> Result<LaunchSpec> {
        let mut spec = self.0.prepare(config, dir, port)?;
        spec.args.extend(["-no-window", "-no-audio", "-no-snapshot"].map(String::from));
        Ok(spec)
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Android SDK, a system image and hardware acceleration"]
async fn boots_lists_and_stops_a_device() {
    let sdk = AndroidSdk::detect(None).expect("Android SDK");
    let image = sdk.images().into_iter().next().expect("a system image");
    let data = std::env::temp_dir().join(format!("arhz-boot-{}", std::process::id()));
    let store = DeviceStore::new(&data);
    let config = store
        .save(DeviceConfig {
            device: DeviceSection { id: String::new(), name: "Boot test".into(), image: image.id },
            hardware: HardwareSection { cpu_cores: 4, ram_mb: 4096, storage_gb: 8 },
            display: DisplaySection { width: 1080, height: 2400, dpi: 420, skin: Some("pixel_8".into()) },
            gpu: GpuSection { mode: GpuMode::Auto },
            virtualization: VirtualizationSection { backend: ID.into() },
        })
        .unwrap();
    let id = config.device.id.clone();

    let sessions = SessionManager::new(Arc::new(|s| println!("state: {:?}", s.state)));
    let adb_path = sdk.adb();
    let adb = Adb::new(adb_path.clone());
    sessions
        .start(&Headless(AndroidEmulator { sdk }), adb.clone(), &config, store.dir(&id).unwrap())
        .await
        .unwrap();

    let started = Instant::now();
    while matches!(sessions.status(&id).unwrap().state, DeviceState::Booting) {
        assert!(started.elapsed() < Duration::from_secs(400), "boot hung");
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    // Collect results first so the guest is always stopped before asserting.
    let status = sessions.status(&id).unwrap();
    let logcat = match sessions.running_serial(&id) {
        Ok(serial) => adb.logcat(&serial, 'I', 20).await.map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    let screen = status.serial.as_deref().map(|serial| {
        let out = std::process::Command::new(&adb_path)
            .args(["-s", serial, "shell", "wm size; wm density"])
            .output();
        out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
    });
    let flutter = sdk_detection::detect(None).map(|root| {
        let bat = if cfg!(windows) { "flutter.bat" } else { "flutter" };
        let out = std::process::Command::new(root.join("bin").join(bat)).arg("devices").output();
        out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
    });
    sessions.stop_all().await;

    println!("boot: {:?} s", status.boot_seconds);
    println!("screen: {screen:?}");
    println!("flutter devices:\n{}", flutter.as_deref().unwrap_or("(flutter not found)"));
    assert_eq!(status.state, DeviceState::Running, "{:?}", status.message);
    assert!(!logcat.expect("logcat").is_empty());
    let screen = screen.expect("screen size");
    assert!(screen.contains("1080x2400") && screen.contains("420"), "{screen}");
    if let Some(list) = flutter {
        assert!(list.contains(status.serial.as_deref().unwrap()), "flutter did not list the device");
    }
    assert_eq!(sessions.status(&id).unwrap().state, DeviceState::Stopped);
    std::fs::remove_dir_all(data).unwrap();
}
