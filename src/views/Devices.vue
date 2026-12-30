<script setup lang="ts">
import { ref } from "vue";
import { api } from "../api";
import { isActive, useApp } from "../stores/app";
import type { Device, DeviceConfig } from "../types";
import DeviceForm from "./DeviceForm.vue";

const app = useApp();
const editing = ref<DeviceConfig | null>(null);
const confirmDelete = ref("");
const apk = ref<Record<string, string>>({});
const installing = ref("");

function create() {
  app.error = "";
  editing.value = {
    device: { id: "", name: "My device", image: app.images[0]?.id ?? "" },
    hardware: { cpu_cores: 4, ram_mb: 4096, storage_gb: 16 },
    display: { width: 1080, height: 2400, dpi: 420 },
    gpu: { mode: "auto" },
    virtualization: { backend: "android-emulator" },
  };
}

const edit = (d: Device) => (editing.value = JSON.parse(JSON.stringify(d.config)));

async function saved() {
  editing.value = null;
  await app.refreshDevices();
}

async function act(task: () => Promise<unknown>) {
  await app.run(task);
}

async function changeList(task: () => Promise<unknown>) {
  await app.run(task);
  confirmDelete.value = "";
  // Keep a failure visible: refreshing clears the error banner.
  if (!app.error) await app.refreshDevices();
}

async function install(id: string) {
  installing.value = id;
  const out = await app.run(() => api.installApk(id, apk.value[id].trim().replace(/^"|"$/g, "")));
  if (out !== undefined) app.notice = out;
  installing.value = "";
}
</script>

<template>
  <DeviceForm v-if="editing" :initial="editing" @saved="saved" @cancel="editing = null" />
  <template v-else>
    <div class="mb-4 flex items-center justify-between">
      <h2 class="text-base font-semibold">Virtual Devices</h2>
      <button class="btn btn-primary" :disabled="!app.images.length" @click="create">Create device</button>
    </div>
    <p v-if="!app.images.length" class="card mb-3">No Android system image found in the SDK.</p>
    <p v-if="!app.devices.length" class="text-zinc-400">No virtual devices yet.</p>

    <div v-for="d in app.devices" :key="d.config.device.id" class="card mb-3">
      <div class="flex items-center justify-between gap-3">
        <div class="font-semibold">{{ d.config.device.name }}</div>
        <span class="rounded-full border border-zinc-700 px-2 text-xs">
          {{ d.status?.state ?? "STOPPED" }}<template v-if="d.status?.state === 'RUNNING' && d.status.boot_seconds"> · booted in {{ d.status.boot_seconds.toFixed(0) }}s</template>
        </span>
      </div>
      <div class="mt-1 text-zinc-400">
        {{ d.config.device.image }} · {{ d.config.hardware.cpu_cores }} CPU · {{ d.config.hardware.ram_mb }} MB ·
        {{ d.config.hardware.storage_gb }} GB · {{ d.config.display.width }}×{{ d.config.display.height }} ·
        GPU {{ d.config.gpu.mode }}<template v-if="d.status?.serial && isActive(d)"> · {{ d.status.serial }}</template>
      </div>
      <pre v-if="d.status?.state === 'ERROR'" class="mt-2 whitespace-pre-wrap text-xs text-red-300">{{ d.status.message }}</pre>

      <div class="mt-3 flex flex-wrap gap-2">
        <button v-if="!isActive(d)" class="btn btn-primary" @click="act(() => api.startDevice(d.config.device.id))">Start</button>
        <button v-else class="btn" :disabled="d.status?.state === 'STOPPING'" @click="act(() => api.stopDevice(d.config.device.id))">Stop</button>
        <button class="btn" :disabled="isActive(d)" @click="edit(d)">Edit</button>
        <button class="btn" @click="changeList(() => api.cloneDevice(d.config.device.id))">Clone</button>
        <button v-if="confirmDelete !== d.config.device.id" class="btn" :disabled="isActive(d)" @click="confirmDelete = d.config.device.id">Delete</button>
        <template v-else>
          <button class="btn border-red-700 text-red-300" @click="changeList(() => api.deleteDevice(d.config.device.id))">Delete including its data</button>
          <button class="btn" @click="confirmDelete = ''">Keep</button>
        </template>
      </div>

      <form v-if="d.status?.state === 'RUNNING'" class="mt-3 flex gap-2" @submit.prevent="install(d.config.device.id)">
        <input v-model="apk[d.config.device.id]" class="input" placeholder="Path to an .apk file" />
        <button class="btn shrink-0" :disabled="!apk[d.config.device.id] || installing !== ''">
          {{ installing === d.config.device.id ? "Installing…" : "Install APK" }}
        </button>
      </form>
    </div>
  </template>
</template>
