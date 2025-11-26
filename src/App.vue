<template>
  <div class="min-h-screen flex items-center justify-center">
    <div class="max-w-3xl w-full mx-auto p-6">
      <h1 class="text-2xl font-bold mb-4 text-center">
        Vue + Rust (WASM) Image Compressor
      </h1>
      <p class="text-center text-slate-600 mb-6">
        Starter project – Rust WebAssembly core with a Vue 3 + TailwindCSS UI.
      </p>
      <ImageCompressor />
    </div>
  </div>
</template>

<script setup lang="ts">
import ImageCompressor from './components/ImageCompressor.vue';
</script>
