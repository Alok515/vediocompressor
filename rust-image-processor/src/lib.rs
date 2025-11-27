use wasm_bindgen::prelude::*;
use image::{load_from_memory, ImageOutputFormat};
use std::io::Cursor;

#[wasm_bindgen]
pub fn compress_image(input: &[u8], quality: u8, format: &str) -> Vec<u8> {
    let img = load_from_memory(input).expect("Invalid image data");

    // Buffer wrapped in Cursor to support both Write and Seek
    let mut buffer = Cursor::new(Vec::new());

    match format {
        "jpeg" | "jpg" => {
            img.write_to(
                &mut buffer,
                ImageOutputFormat::Jpeg(u8::min(quality, 100)),
            ).expect("JPEG encoding failed");
        }
        "png" => {
            // PNG is lossless; `quality` ignored
            img.write_to(&mut buffer, ImageOutputFormat::Png)
               .expect("PNG encoding failed");
        }
        _ => {
            img.write_to(
                &mut buffer,
                ImageOutputFormat::Jpeg(u8::min(quality, 100)),
            ).expect("Default JPEG encoding failed");
        }
    }

    buffer.into_inner() // Extract Vec<u8>
}

#[wasm_bindgen]
pub fn compression_stats(original: usize, compressed: usize) -> f64 {
    if original == 0 {
        return 0.0;
    }
    let saved = original as f64 - compressed as f64;
    (saved / original as f64) * 100.0
}
