// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        return cursor_zoom_lib::ai::director::drive::mcp::serve_stdio();
    }
    if std::env::args().nth(1).as_deref() == Some(cursor_zoom_lib::objects::eyes::WORD) {
        return cursor_zoom_lib::objects::serve_stdio();
    }
    cursor_zoom_lib::run()
}
