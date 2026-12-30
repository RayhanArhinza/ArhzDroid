<script setup lang="ts">
import { computed, ref, watchEffect } from "vue";
import { api } from "../api";
import { useApp } from "../stores/app";

const app = useApp();
const ready = computed(() => app.devices.filter((d) => d.status?.state === "RUNNING"));
const selected = ref("");
const priority = ref("I");
const search = ref("");
const log = ref("");

watchEffect(() => {
  if (!ready.value.some((d) => d.config.device.id === selected.value)) {
    selected.value = ready.value[0]?.config.device.id ?? "";
  }
});

const shown = computed(() => {
  const q = search.value.toLowerCase();
  return log.value.split("\n").filter((l) => l.toLowerCase().includes(q)).join("\n");
});

async function load() {
  const out = await app.run(() => api.logcat(selected.value, priority.value));
  if (out !== undefined) log.value = out;
}
</script>

<template>
  <div class="mb-3 flex gap-2">
    <select v-model="selected" class="input max-w-56">
      <option v-for="d in ready" :key="d.config.device.id" :value="d.config.device.id">{{ d.config.device.name }}</option>
    </select>
    <select v-model="priority" class="input max-w-32">
      <option value="V">Verbose</option>
      <option value="D">Debug</option>
      <option value="I">Info</option>
      <option value="W">Warning</option>
      <option value="E">Error</option>
    </select>
    <input v-model="search" class="input" placeholder="Search" />
    <button class="btn shrink-0" :disabled="!selected" @click="load">Load last 500 lines</button>
  </div>
  <p v-if="!ready.length" class="text-zinc-400">Start a device to read its logs.</p>
  <pre v-else class="card overflow-auto text-xs">{{ shown }}</pre>
</template>
