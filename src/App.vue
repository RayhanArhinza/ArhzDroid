<script setup lang="ts">
import { onMounted, onUnmounted, shallowRef } from "vue";
// Inlined as a data: URI it would be blocked by the CSP in tauri.conf.json.
import logo from "../app-icon.svg?no-inline";
import { useApp } from "./stores/app";
import Dashboard from "./views/Dashboard.vue";
import Devices from "./views/Devices.vue";
import Logcat from "./views/Logcat.vue";
import Settings from "./views/Settings.vue";

const app = useApp();
const views = { Dashboard, "Virtual Devices": Devices, Logcat, Settings };
const current = shallowRef<keyof typeof views>("Dashboard");

let timer: number;
onMounted(() => {
  app.init();
  // Host usage has no change events; poll only while the window is visible.
  timer = window.setInterval(() => document.hidden || app.refreshHost(), 3000);
});
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <div class="flex h-screen">
    <nav class="w-44 shrink-0 border-r border-zinc-800 p-3">
      <h1 class="mb-4 flex items-center gap-2 px-2 text-lg font-semibold text-emerald-400">
        <img :src="logo" alt="" class="size-7" />
        ArhzDroid
      </h1>
      <button
        v-for="(_, name) in views"
        :key="name"
        class="block w-full rounded-md px-2 py-1.5 text-left hover:bg-zinc-800"
        :class="current === name && 'bg-zinc-800 text-white'"
        @click="current = name"
      >
        {{ name }}
      </button>
    </nav>
    <main class="flex-1 overflow-auto p-5">
      <p v-if="app.error" class="mb-4 whitespace-pre-wrap rounded-md border border-red-800 bg-red-950 p-3 text-red-200" @click="app.error = ''">
        {{ app.error }}
      </p>
      <p v-if="app.notice" class="mb-4 whitespace-pre-wrap rounded-md border border-amber-800 bg-amber-950 p-3 text-amber-200" @click="app.notice = ''">
        {{ app.notice }}
      </p>
      <component :is="views[current]" />
    </main>
  </div>
</template>
