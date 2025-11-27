<template>
  <div class="bg-white rounded-xl shadow-md p-6 border border-slate-200">
    <div
      class="border-2 border-dashed border-slate-300 rounded-xl p-6 text-center cursor-pointer hover:border-blue-500 transition">
      <input type="file" accept="image/*" class="hidden" ref="fileInput" @change="onFileChange" />
      <div @click="triggerFileInput">
        <p class="font-semibold mb-1">Choose an image to compress</p>
        <p class="text-xs text-slate-500">
          Client-side compression via Rust WebAssembly
        </p>
      </div>
    </div>
    <select v-model="format" class="mt-2 border rounded p-2">
      <option value="jpeg">JPEG</option>
      <option value="png">PNG</option>
      <!-- <option value="webp">WebP</option> -->
    </select>


    <div v-if="loading" class="mt-4 text-sm text-slate-600">
      Compressing image...
    </div>

    <div v-if="error" class="mt-4 text-sm text-red-600">
      {{ error }}
    </div>

    <div v-if="stats" class="mt-6 space-y-2 text-sm">
      <div class="flex justify-between">
        <span class="font-medium">Original size:</span>
        <span>{{ formatSize(stats.originalSize) }}</span>
      </div>
      <div class="flex justify-between">
        <span class="font-medium">Compressed size:</span>
        <span>{{ formatSize(stats.compressedSize) }}</span>
      </div>
      <div class="flex justify-between">
        <span class="font-medium text-green-600">Saved:</span>
        <span class="text-green-600">
          {{ stats.reductionPercent.toFixed(2) }}%
        </span>
      </div>

      <button v-if="compressedBlob" @click="downloadCompressed"
        class="mt-4 inline-flex items-center justify-center rounded-lg px-4 py-2 text-sm font-semibold bg-blue-600 text-white hover:bg-blue-700">
        Download Compressed Image
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { initWasm, compressFile } from '../wasm';
import { formatSize } from '../utils/fileUtils';

const format = ref<'jpeg' | 'png'>('jpeg');

const fileInput = ref<HTMLInputElement | null>(null);
const loading = ref(false);
const error = ref('');
const stats = ref<null | {
  originalSize: number;
  compressedSize: number;
  reductionPercent: number;
}>(null);
const compressedBlob = ref<Blob | null>(null);

function triggerFileInput() {
  fileInput.value?.click();
}

async function onFileChange(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  loading.value = true;
  error.value = '';
  stats.value = null;
  compressedBlob.value = null;

  try {
    await initWasm();
    const result = await compressFile(file, 75, format.value);
    stats.value = {
      originalSize: result.originalSize,
      compressedSize: result.compressedSize,
      reductionPercent: result.reductionPercent,
    };
    compressedBlob.value = result.blob;
  } catch (e: any) {
    console.error(e);
    error.value = 'Failed to compress image. Check the console for details.';
  } finally {
    loading.value = false;
    // reset input so same file can be re-selected
    if (fileInput.value) fileInput.value.value = '';
  }
}

function downloadCompressed() {
  if (!compressedBlob.value) return;
  const url = URL.createObjectURL(compressedBlob.value);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'compressed.jpg';
  a.click();
  URL.revokeObjectURL(url);
}
</script>
