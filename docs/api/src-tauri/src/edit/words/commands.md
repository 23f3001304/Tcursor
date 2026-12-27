# src-tauri/src/edit/words/commands.rs

## free_text_area

```rust
#[tauri::command]
pub async fn free_text_area(words: Words, page: [f32; 2], window: [f32; 2]) -> [f32; 4]
```

The box the text takes at rest as `[left, top, right, bottom]` in parts of what it lies on. `page` is the picture size and `window` the recorded window size. It measures with a block length of 4 s.

## free_text_try

```rust
#[tauri::command]
pub async fn free_text_try(words: Words, change: Value) -> Result<Words, String>
```

`patched` for the editor: the changed text, or what is wrong with the change. Nothing is saved.
