export type DeviceState = "STOPPED" | "STARTING" | "BOOTING" | "RUNNING" | "STOPPING" | "ERROR";
export type GpuMode = "auto" | "hardware" | "software";

export interface DeviceConfig {
  device: { id: string; name: string; image: string };
  hardware: { cpu_cores: number; ram_mb: number; storage_gb: number };
  display: { width: number; height: number; dpi: number; skin?: string | null };
  gpu: { mode: GpuMode };
  virtualization: { backend: string };
}

export interface DeviceStatus {
  id: string;
  state: DeviceState;
  serial: string | null;
  message: string | null;
  boot_seconds: number | null;
}

export interface Device {
  config: DeviceConfig;
  status: DeviceStatus | null;
}

export interface SystemImage {
  id: string;
  api_level: number;
  tag: string;
  abi: string;
}

export interface HostInfo {
  cpu_cores: number;
  cpu_usage: number;
  total_ram_mb: number;
  available_ram_mb: number;
  free_disk_gb: number | null;
}

export interface Environment {
  android_sdk: string | null;
  emulator: boolean;
  adb: boolean;
  flutter_sdk: string | null;
  qemu: string | null;
  acceleration: { Ok: string } | { Err: string };
  data_dir: string;
}

export interface Settings {
  android_sdk: string | null;
  flutter_sdk: string | null;
  data_dir: string | null;
}
