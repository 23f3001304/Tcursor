#[cfg(test)]
pub mod mock;
#[cfg(windows)]
pub mod windows;

#[cfg(windows)]
pub use windows::tie::Tie;

use crate::ports::audio::SystemAudioPort;
use crate::ports::capture::{CapturePort, TargetId};
use crate::ports::input::InputPort;
use crate::ports::system::SystemPort;
use crate::ports::window::{HandPort, WindowPort};
use std::sync::Arc;

pub struct Platform {
    pub capture: Box<dyn CapturePort>,
    pub input: Box<dyn InputPort>,
    pub system: Box<dyn SystemPort>,
    pub audio: Box<dyn SystemAudioPort>,
}

pub fn current() -> Platform {
    #[cfg(windows)]
    {
        Platform {
            capture: Box::new(windows::Win32Capture),
            input: Box::new(windows::Win32Input),
            system: Box::new(windows::Win32System),
            audio: Box::new(windows::Win32SystemAudio),
        }
    }
    #[cfg(not(windows))]
    {
        unimplemented!("no platform adapter for this target yet")
    }
}

pub fn secrets() -> Box<dyn crate::ports::secrets::SecretPort> {
    #[cfg(windows)]
    {
        Box::new(windows::secrets::Win32Secrets)
    }
    #[cfg(not(windows))]
    {
        unimplemented!("no platform adapter for this target yet")
    }
}

// The pipes this program was started with, taken away from everything else that runs in it.
pub fn own_stdio() -> std::io::Result<(std::fs::File, std::fs::File)> {
    #[cfg(windows)]
    {
        windows::stdio::own()
    }
    #[cfg(not(windows))]
    {
        unimplemented!("no platform adapter for this target yet")
    }
}

// How many bytes still fit where this folder is.
pub fn free_bytes(folder: &std::path::Path) -> Option<u64> {
    #[cfg(windows)]
    {
        windows::system::free_bytes(folder)
    }
    #[cfg(not(windows))]
    {
        let _ = folder;
        None
    }
}

// The memory of the graphics card, or nothing where nobody can tell.
pub fn card() -> Option<crate::card::Card> {
    #[cfg(windows)]
    {
        windows::graphics::card()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

// The maker and the number of that card.
pub fn card_id() -> Option<[u32; 2]> {
    #[cfg(windows)]
    {
        windows::graphics::card_id()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

// The voices this computer has by itself.
pub fn voice() -> Box<dyn crate::ports::voice::VoicePort> {
    #[cfg(windows)]
    {
        Box::new(windows::voice::Win32Voice)
    }
    #[cfg(not(windows))]
    {
        unimplemented!("no platform adapter for this target yet")
    }
}

// What is written in a picture. Where nothing can read it there are no words, which is never an error.
pub fn read_words(px: &[u8], w: u32, h: u32) -> Vec<Vec<crate::ports::words::Word>> {
    #[cfg(windows)]
    {
        use crate::ports::words::WordsPort;
        windows::words::Win32Words.read(px, w, h)
    }
    #[cfg(not(windows))]
    {
        let _ = (px, w, h);
        Vec::new()
    }
}

// Eyes and a hand for one open window.
pub fn open_window(
    target: TargetId,
    platform: &Arc<Platform>,
) -> Result<(Box<dyn WindowPort>, Box<dyn HandPort>), String> {
    #[cfg(windows)]
    {
        windows::desk::open(target, platform)
    }
    #[cfg(not(windows))]
    {
        let _ = (target, platform);
        Err("TCursor cannot work in windows on this system yet.".into())
    }
}
