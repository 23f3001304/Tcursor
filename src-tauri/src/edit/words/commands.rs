use super::{patched, Words};
use crate::export::looks::ink::free::measure::area;
use crate::export::looks::ink::free::Ground;
use serde_json::Value;

const ONE_TEXT: f32 = 4.0;

#[tauri::command]
pub async fn free_text_area(words: Words, page: [f32; 2], window: [f32; 2]) -> [f32; 4] {
    area(&words, &Ground::flat(&words, page, window), ONE_TEXT)
}

#[tauri::command]
pub async fn free_text_try(words: Words, change: Value) -> Result<Words, String> {
    patched(&words, &change)
}
