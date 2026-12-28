pub mod audio;
pub mod capture;
pub mod desk;
pub mod graphics;
pub mod input;
pub mod secrets;
pub mod stdio;
pub mod system;
pub mod tie;
pub mod voice;
pub mod words;

pub use audio::Win32SystemAudio;
pub use capture::{Win32Capture, Win32Sink};
pub use input::{Win32CursorShapes, Win32Hotkeys, Win32Input, Win32Pointer};
pub use system::Win32System;
