use super::{Ask, Desk};

#[tauri::command(async)]
pub fn asks_waiting() -> Vec<Ask> {
    Desk::of_user().waiting()
}

#[tauri::command(async)]
pub fn asks_answer(id: String, yes: bool) -> Result<(), String> {
    Desk::of_user().answer(&id, yes)
}
