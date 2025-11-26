# Vue + Rust (WASM) Image Compressor – Starter

This is a minimal starter repository that wires together:

- Vue 3 + TypeScript
- TailwindCSS
- Rust compiled to WebAssembly (via `wasm-bindgen` / `wasm-pack`)

The app performs client-side image compression using Rust and shows basic
statistics about how much size was saved.

## Prerequisites

- Node.js (LTS)
- pnpm / npm / yarn
- Rust toolchain
- `wasm-pack` (`cargo install wasm-pack`)

## Build Rust to WebAssembly

From the `rust-image-processor` directory:

```bash
cd rust-image-processor
wasm-pack build --target web --out-dir ../rust-image-processor/pkg
```

This generates the WebAssembly and JS bindings in `rust-image-processor/pkg`,
which are imported by the Vue app (`src/wasm/index.ts`).

## Install JS dependencies

From the project root:

```bash
pnpm install   # or npm install / yarn
```

## Run dev server

```bash
pnpm dev
```

Open the printed localhost URL in your browser.
