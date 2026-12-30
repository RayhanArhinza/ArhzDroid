<script setup lang="ts">
import { onMounted, ref } from "vue";
import { api } from "../api";
import { useApp } from "../stores/app";
import type { Settings } from "../types";

const app = useApp();
const settings = ref<Settings | null>(null);
const fields = [
  ["android_sdk", "Android SDK folder"],
  ["flutter_sdk", "Flutter SDK folder"],
  ["data_dir", "ArhzDroid data folder (existing devices are not moved)"],
] as const;

onMounted(() =>
  app.run(async () => {
    settings.value = await api.settings();
  }),
);

async function save() {
  const s = settings.value!;
  for (const [key] of fields) s[key] = s[key]?.trim() || null;
  await app.run(() => api.saveSettings({ ...s }));
  if (app.error) return;
  await Promise.all([app.refreshEnvironment(), app.refreshDevices(), app.refreshHost()]);
}
</script>

<template>
  <form v-if="settings" class="card flex max-w-2xl flex-col gap-3" @submit.prevent="save">
    <label v-for="[key, label] in fields" :key="key">
      {{ label }}
      <input v-model="settings[key]" class="input" placeholder="Auto-detect" />
    </label>
    <div><button class="btn btn-primary">Save</button></div>
  </form>
</template>
