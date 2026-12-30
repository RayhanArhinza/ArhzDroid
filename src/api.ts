import { invoke } from "@tauri-apps/api/core";
import type { Device, DeviceConfig, Environment, HostInfo, Settings, SystemImage } from "./types";

export const api = {
  environment: () => invoke<Environment>("get_environment"),
  settings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  hostInfo: () => invoke<HostInfo>("get_host_info"),
  images: () => invoke<SystemImage[]>("list_images"),
  devices: () => invoke<Device[]>("list_devices"),
  saveDevice: (config: DeviceConfig) => invoke<string[]>("save_device", { config }),
  cloneDevice: (id: string) => invoke<void>("clone_device", { id }),
  deleteDevice: (id: string) => invoke<void>("delete_device", { id }),
  startDevice: (id: string) => invoke<void>("start_device", { id }),
  stopDevice: (id: string) => invoke<void>("stop_device", { id }),
  logcat: (id: string, priority: string) => invoke<string>("read_logcat", { id, priority }),
  installApk: (id: string, path: string) => invoke<string>("install_apk", { id, path }),
};
