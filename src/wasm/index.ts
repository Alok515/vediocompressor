// WASM loader for the Rust image processor.
// After building the Rust crate with `wasm-pack build --target web`,
// its JS bindings will live in `../rust-image-processor/pkg`.
import init, { compress_image, compression_stats } from '../../rust-image-processor/pkg';

let initialized: Promise<void> | null = null;

export function initWasm() {
  if (!initialized) {
    initialized = init().then(() => {});
  }
  return initialized;
}

export async function compressFile(file: File, quality: number) {
  const inputBuffer = new Uint8Array(await file.arrayBuffer());
  const compressedBuffer = compress_image(inputBuffer, quality);

  const reductionPercent = compression_stats(
    inputBuffer.byteLength,
    compressedBuffer.length,
  );

  return {
    originalSize: inputBuffer.byteLength,
    compressedSize: compressedBuffer.length,
    reductionPercent,
    blob: new Blob([compressedBuffer], { type: 'image/jpeg' }),
  };
}
