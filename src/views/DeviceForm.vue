<script setup lang="ts">
import { computed, reactive, ref, watch } from "vue";
import { api } from "../api";
import models from "../device-models.json";
import { useApp } from "../stores/app";
import type { DeviceConfig } from "../types";

const props = defineProps<{ initial: DeviceConfig }>();
const emit = defineEmits<{ saved: []; cancel: [] }>();
const app = useApp();
const config = reactive<DeviceConfig>(JSON.parse(JSON.stringify(props.initial)));
const isNew = !props.initial.device.id;

const brands = [...new Set(models.map((m) => m.brand))];
const search = ref("");
const matches = computed(() => {
  const q = search.value.trim().toLowerCase();
  return models.filter((m) => `${m.brand} ${m.name}`.toLowerCase().includes(q));
});
// Shows which model the current screen settings correspond to.
const model = computed({
  get: () => {
    const d = config.display;
    const same = (m: (typeof models)[number]) => m.width === d.width && m.height === d.height && m.dpi === d.dpi;
    return (models.find((m) => same(m) && m.name === config.device.name) ?? models.find(same))?.name ?? "";
  },
  set: (name: string) => {
    const m = models.find((m) => m.name === name);
    if (!m) return;
    // Follow the model's name unless the user typed their own.
    if (config.device.name === "My device" || models.some((x) => x.name === config.device.name)) {
      config.device.name = m.name;
    }
    Object.assign(config.display, { width: m.width, height: m.height, dpi: m.dpi, skin: m.skin ?? null });
    if (app.host) {
      // A phone's full RAM would starve the PC, so cap it at about a quarter of the host's.
      const capGb = Math.max(2, Math.round(app.host.total_ram_mb / 4096));
      config.hardware.ram_mb = Math.min(m.ram_gb, capGb) * 1024;
      config.hardware.cpu_cores = Math.min(4, app.host.cpu_cores);
    }
  },
});

const selected = computed(() => models.find((m) => m.name === model.value));
// The emulator preallocates 1.2x the virtual disk size on first boot.
const neededGb = computed(() => Math.ceil(config.hardware.storage_gb * 1.2));

// A frame only fits the screen it was drawn for.
watch(
  () => [config.display.width, config.display.height],
  ([width, height]) => {
    const skin = config.display.skin;
    if (skin && !models.some((m) => m.skin === skin && m.width === width && m.height === height)) {
      config.display.skin = null;
    }
  },
);

const profiles = [
  ["Lightweight", 2, 1024, 8],
  ["Basic", 2, 2048, 16],
  ["Standard", 4, 4096, 32],
  ["Performance", 6, 8192, 64],
] as const;

function apply(cpu_cores: number, ram_mb: number, storage_gb: number) {
  Object.assign(config.hardware, { cpu_cores, ram_mb, storage_gb });
}

async function save() {
  const warnings = await app.run(() => api.saveDevice(JSON.parse(JSON.stringify(config))));
  if (warnings === undefined) return;
  app.notice = warnings.join("\n");
  emit("saved");
}
</script>

<template>
  <form class="card max-w-2xl" @submit.prevent="save">
    <h2 class="mb-3 text-base font-semibold">{{ isNew ? "Create device" : "Edit device" }}</h2>
    <div class="mb-3 grid grid-cols-3 gap-3">
      <label>Search model<input v-model="search" class="input" placeholder="galaxy, ipad…" /></label>
      <label class="col-span-2">
        Device model ({{ matches.length }})
        <select v-model="model" class="input">
          <option value="" disabled>Custom screen</option>
          <template v-for="brand in brands" :key="brand">
            <optgroup v-if="matches.some((m) => m.brand === brand)" :label="brand">
              <option v-for="m in matches.filter((m) => m.brand === brand)" :key="m.name" :value="m.name">
                {{ m.name }} — {{ m.width }}×{{ m.height }}
              </option>
            </optgroup>
          </template>
        </select>
      </label>
    </div>
    <p class="mb-3 text-zinc-500">
      A model sets the screen, RAM and vCPU<template v-if="selected"> (the real device has {{ selected.ram_gb }} GB RAM)</template>.
      {{ config.display.skin ? "It is shown with its device frame." : "No device frame is available for this screen." }}
      Every entry runs stock Android, not One UI, HyperOS or iOS.
    </p>
    <div class="mb-3 flex flex-wrap gap-2">
      <button v-for="[name, cpu, ram, storage] in profiles" :key="name" type="button" class="btn" @click="apply(cpu, ram, storage)">
        {{ name }}
      </button>
    </div>
    <div class="grid grid-cols-3 gap-3">
      <label class="col-span-3">Name<input v-model="config.device.name" class="input" required maxlength="64" /></label>
      <label class="col-span-3">
        Android image
        <select v-model="config.device.image" class="input" :disabled="!isNew" required>
          <option v-for="i in app.images" :key="i.id" :value="i.id">API {{ i.api_level }} · {{ i.tag }} · {{ i.abi }}</option>
        </select>
      </label>
      <label>vCPU<input v-model.number="config.hardware.cpu_cores" type="number" min="1" :max="app.host?.cpu_cores" class="input" required /></label>
      <label>RAM (MB)<input v-model.number="config.hardware.ram_mb" type="number" min="512" class="input" required /></label>
      <label>Storage (GB)<input v-model.number="config.hardware.storage_gb" type="number" min="8" max="1024" class="input" required /></label>
      <label>Width<input v-model.number="config.display.width" type="number" min="240" max="4096" class="input" required /></label>
      <label>Height<input v-model.number="config.display.height" type="number" min="240" max="4096" class="input" required /></label>
      <label>DPI<input v-model.number="config.display.dpi" type="number" min="120" max="640" class="input" required /></label>
      <label>
        GPU
        <select v-model="config.gpu.mode" class="input">
          <option value="auto">Automatic</option>
          <option value="hardware">Hardware (host GPU)</option>
          <option value="software">Software (slow)</option>
        </select>
      </label>
    </div>
    <p v-if="app.host?.free_disk_gb != null" class="mt-3" :class="neededGb > app.host.free_disk_gb ? 'text-red-300' : 'text-zinc-500'">
      A new {{ config.hardware.storage_gb }} GB disk needs about {{ neededGb }} GB free; this drive has {{ app.host.free_disk_gb }} GB.
    </p>
    <p class="mt-3 text-zinc-500">
      The Android Emulator may raise RAM to the image's minimum. Changing storage does not resize a disk that already exists.
    </p>
    <div class="mt-3 flex gap-2">
      <button class="btn btn-primary">Save</button>
      <button type="button" class="btn" @click="emit('cancel')">Cancel</button>
    </div>
  </form>
</template>
