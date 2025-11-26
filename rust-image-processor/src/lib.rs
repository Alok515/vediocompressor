use wasm_bindgen::prelude::*;
use image::{load_from_memory, ImageOutputFormat};

#[wasm_bindgen]
pub fn compress_image(input: &[u8], quality: u8) -> Vec<u8> {
  let img = load_from_memory(input).expect("Invalid image data");
  let mut buffer = Vec::new();
  img.write_to(&mut buffer, ImageOutputFormat::Jpeg(quality)).unwrap();
  buffer
}

#[wasm_bindgen]
pub fn compression_stats(original: usize, compressed: usize) -> f64 {
  if original == 0 {
    return 0.0;
  }
  let saved = original as f64 - compressed as f64;
  (saved / original as f64) * 100.0
}
