use super::{patched, Made};
use serde_json::Value;

// Lays a change over an effect without touching the video, so that the editor can say what is wrong with a
// formula while it is being written.
#[tauri::command]
pub async fn made_try(made: Made, change: Value) -> Result<Made, String> {
    patched(&made, &change)
}
