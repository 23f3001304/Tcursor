# src-tauri/src/edit/made/commands.rs

## made_try

```rust
#[tauri::command]
pub async fn made_try(made: Made, change: Value) -> Result<Made, String>
```

Applies a change to an effect without touching the video, so the editor can show what is wrong with a formula while it is being written. Same result and errors as `patched`.
