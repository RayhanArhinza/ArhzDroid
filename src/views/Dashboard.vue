<script setup lang="ts">
import { computed } from "vue";
import { useApp } from "../stores/app";

const app = useApp();
const gb = (mb: number) => (mb / 1024).toFixed(1);

const stats = computed(() => [
  ["Virtual devices", app.devices.length],
  ["Running", app.running.length],
  ["Host CPU", app.host ? `${app.host.cpu_usage.toFixed(0)}% of ${app.host.cpu_cores} threads` : "…"],
  ["Host RAM free", app.host ? `${gb(app.host.available_ram_mb)} / ${gb(app.host.total_ram_mb)} GB` : "…"],
]);

const checks = computed(() => {
  const e = app.environment;
  if (!e) return [];
  const accel = "Ok" in e.acceleration;
  return [
    { name: "Android SDK", ok: !!e.android_sdk, detail: e.android_sdk ?? "not found" },
    { name: "Android Emulator", ok: e.emulator, detail: e.emulator ? "installed" : "install it with sdkmanager" },
    { name: "ADB", ok: e.adb, detail: e.adb ? "installed" : "install platform-tools" },
    { name: "Hardware acceleration", ok: accel, detail: "Ok" in e.acceleration ? e.acceleration.Ok : e.acceleration.Err },
    { name: "Flutter SDK", ok: !!e.flutter_sdk, detail: e.flutter_sdk ?? "not found" },
    { name: "QEMU backend", ok: false, detail: "not implemented yet" },
  ];
});
</script>

<template>
  <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
    <div v-for="[label, value] in stats" :key="label" class="card">
      <div class="text-zinc-400">{{ label }}</div>
      <div class="mt-1 text-lg font-semibold">{{ value }}</div>
    </div>
  </div>
  <div class="card mt-4">
    <div class="mb-2 flex items-center justify-between">
      <h2 class="font-semibold">Environment</h2>
      <button class="btn" @click="app.refreshEnvironment()">Re-check</button>
    </div>
    <div v-for="c in checks" :key="c.name" class="flex gap-3 border-t border-zinc-800 py-2">
      <span :class="c.ok ? 'text-emerald-400' : 'text-amber-400'">{{ c.ok ? "●" : "○" }}</span>
      <span class="w-44 shrink-0">{{ c.name }}</span>
      <span class="break-all text-zinc-400">{{ c.detail }}</span>
    </div>
  </div>
</template>
