use super::ready::icons;
use super::{patched, Art};
use crate::edit::words::place::Hold;
use crate::export::looks::ink::art::area;
use serde::Serialize;
use serde_json::Value;

const MOST_ICONS: usize = 240;

#[tauri::command]
pub async fn graphic_try(art: Art, change: Value) -> Result<Art, String> {
    patched(&art, &change)
}

// The room a graphic takes at rest, in parts of the picture, or of the window if it lies on that.
#[tauri::command]
pub async fn graphic_area(art: Art, page: [f32; 2], window: [f32; 2]) -> [f32; 4] {
    let on = if art.hold == Hold::Window {
        window
    } else {
        page
    };
    area(&art, on)
}

// A sign with its outlines, drawn in a square of 24 units.
#[derive(Serialize)]
pub struct Sign {
    name: &'static str,
    lines: Vec<&'static str>,
}

#[tauri::command]
pub async fn graphic_icons(words: String) -> Vec<Sign> {
    let found = icons::find(&words, MOST_ICONS).into_iter();
    let one = |name: &'static str| Sign {
        name,
        lines: icons::icon(name).map_or(Vec::new(), |d| d.collect()),
    };
    found.map(one).collect()
}
