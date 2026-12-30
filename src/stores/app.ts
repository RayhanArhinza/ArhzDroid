import { listen } from "@tauri-apps/api/event";
import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { api } from "../api";
import type { Device, DeviceStatus, Environment, HostInfo, SystemImage } from "../types";

export const isActive = (d: Device) =>
  d.status !== null && d.status.state !== "STOPPED" && d.status.state !== "ERROR";

export const useApp = defineStore("app", () => {
  const devices = ref<Device[]>([]);
  const images = ref<SystemImage[]>([]);
  const environment = ref<Environment | null>(null);
  const host = ref<HostInfo | null>(null);
  const error = ref("");
  const notice = ref("");

  const running = computed(() => devices.value.filter(isActive));

  /** Runs a backend call, surfacing its error instead of dropping it. */
  async function run<T>(task: () => Promise<T>): Promise<T | undefined> {
    error.value = "";
    try {
      return await task();
    } catch (e) {
      error.value = String(e);
    }
  }

  async function refreshDevices() {
    await run(async () => {
      devices.value = await api.devices();
    });
  }

  async function refreshEnvironment() {
    await run(async () => {
      environment.value = await api.environment();
      images.value = environment.value.android_sdk ? await api.images() : [];
    });
  }

  async function refreshHost() {
    try {
      host.value = await api.hostInfo();
    } catch (e) {
      error.value = String(e);
    }
  }

  async function init() {
    await listen<DeviceStatus>("device-status", ({ payload }) => {
      const device = devices.value.find((d) => d.config.device.id === payload.id);
      if (device) device.status = payload;
    });
    await Promise.all([refreshDevices(), refreshEnvironment(), refreshHost()]);
  }

  return { devices, images, environment, host, error, notice, running, run, init, refreshDevices, refreshEnvironment, refreshHost };
});
