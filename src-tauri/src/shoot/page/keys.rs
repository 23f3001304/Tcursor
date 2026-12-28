use serde_json::{json, Value};

fn code(name: &str) -> i32 {
    match name {
        "Backspace" => 8,
        "Tab" => 9,
        "Enter" => 13,
        "Escape" => 27,
        "PageUp" => 33,
        "PageDown" => 34,
        "ArrowLeft" => 37,
        "ArrowUp" => 38,
        "ArrowRight" => 39,
        _ => 40,
    }
}

// The pressing and the letting go of a key, as the browser wants to be told.
pub fn named(name: &str) -> [Value; 2] {
    let code = code(name);
    let mut down =
        json!({"type": "rawKeyDown", "key": name, "code": name, "windowsVirtualKeyCode": code});
    if name == "Enter" {
        down["type"] = "keyDown".into();
        down["text"] = "\r".into();
    }
    [
        down,
        json!({"type": "keyUp", "key": name, "code": name, "windowsVirtualKeyCode": code}),
    ]
}

pub fn letter(c: char) -> [Value; 2] {
    let up = c.to_ascii_uppercase();
    let code = match up {
        'A'..='Z' | '0'..='9' | ' ' => up as i32,
        _ => 0,
    };
    let text = c.to_string();
    [
        json!({"type": "keyDown", "key": text, "text": text, "windowsVirtualKeyCode": code}),
        json!({"type": "keyUp", "key": text, "windowsVirtualKeyCode": code}),
    ]
}
