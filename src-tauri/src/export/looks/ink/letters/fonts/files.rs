use ab_glyph::{Font as _, FontRef};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::OnceLock;

pub enum From {
    Kit(&'static [u8]),
    Windows(&'static str, u32),
}

pub struct File {
    pub from: From,
    pub holds: RangeInclusive<u32>,
}

const fn kit(bytes: &'static [u8]) -> File {
    File {
        from: From::Kit(bytes),
        holds: 0..=0x10_FFFF,
    }
}

const fn windows(name: &'static str, index: u32, from: u32, to: u32) -> File {
    File {
        from: From::Windows(name, index),
        holds: from..=to,
    }
}

pub const BOLD: usize = 0;
pub const MEDIUM: usize = 1;
pub const OWN: usize = 7;
pub const EMOJI: usize = 17;
pub const FLEX: usize = 26;
pub const FLEX_MORE: usize = 27;
pub const ITALIC: usize = 28;
pub const HAND: usize = 30;

// INVARIANT: the first seven are the faces of `Font`, after them comes who helps out when a letter is
// missing, in this order. Then the variable font, and faces that never help out. A file is only opened when a
// letter in its range is asked for.
pub static FILES: [File; 32] = [
    kit(include_bytes!(
        "../../../../../../assets/fonts/GoogleSansFlex-Bold.ttf"
    )),
    kit(include_bytes!(
        "../../../../../../assets/fonts/GoogleSansFlex-Medium.ttf"
    )),
    windows("georgiab.ttf", 0, 0, 0xFFFF),
    windows("georgia.ttf", 0, 0, 0xFFFF),
    windows("consolab.ttf", 0, 0, 0xFFFF),
    windows("consola.ttf", 0, 0, 0xFFFF),
    windows("impact.ttf", 0, 0, 0xFFFF),
    kit(crate::export::fx::glyph::FONT),
    windows("seguisb.ttf", 0, 0, 0x2FFF),
    windows("Nirmala.ttc", 1, 0x0900, 0x0DFF),
    windows("LeelaUIb.ttf", 0, 0x0E00, 0x17FF),
    windows("ebrimabd.ttf", 0, 0x07C0, 0x2DFF),
    windows("gadugib.ttf", 0, 0x13A0, 0x18FF),
    windows("msyhbd.ttc", 0, 0x2000, 0x3_FFFF),
    windows("malgunbd.ttf", 0, 0x1100, 0xD7FF),
    windows("YuGothB.ttc", 0, 0x2E80, 0x2_FFFF),
    windows("seguisym.ttf", 0, 0x2000, 0x1_FFFF),
    windows("seguiemj.ttf", 0, 0x2000, 0x1_FFFF),
    windows("simsun.ttc", 0, 0x2E80, 0xFFFF),
    windows("arialbd.ttf", 0, 0, 0xFFFF),
    windows("tahomabd.ttf", 0, 0, 0xFFFF),
    windows("mmrtextb.ttf", 0, 0x1000, 0xAA7F),
    windows("himalaya.ttf", 0, 0x0F00, 0x0FFF),
    windows("monbaiti.ttf", 0, 0x1800, 0x18AF),
    windows("seguihis.ttf", 0, 0x0700, 0x074F),
    windows("NirmalaB.ttf", 0, 0x0900, 0x0DFF),
    kit(include_bytes!(
        "../../../../../../assets/fonts/GoogleSansFlex-Variable.ttf"
    )),
    kit(include_bytes!(
        "../../../../../../assets/fonts/GoogleSansFlex-VariableExt.ttf"
    )),
    windows("palai.ttf", 0, 0, 0xFFFF),
    windows("palabi.ttf", 0, 0, 0xFFFF),
    windows("segoepr.ttf", 0, 0, 0xFFFF),
    windows("segoeprb.ttf", 0, 0, 0xFFFF),
];

fn folder() -> PathBuf {
    let root = std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into());
    PathBuf::from(root).join("Fonts")
}

type Opened = (&'static [u8], FontRef<'static>);

fn open(file: &File) -> Option<Opened> {
    let (bytes, index): (&'static [u8], u32) = match file.from {
        From::Kit(bytes) => (bytes, 0),
        From::Windows(name, index) => (std::fs::read(folder().join(name)).ok()?.leak(), index),
    };
    Some((bytes, FontRef::try_from_slice_and_index(bytes, index).ok()?))
}

pub fn opened(i: usize) -> Option<&'static Opened> {
    static OPEN: [OnceLock<Option<Opened>>; FILES.len()] = [const { OnceLock::new() }; FILES.len()];
    OPEN.get(i)?.get_or_init(|| open(&FILES[i])).as_ref()
}

pub fn file(i: usize) -> Option<&'static FontRef<'static>> {
    opened(i).map(|o| &o.1)
}

// Where a font of Windows lies, and which one of its file it is.
pub fn place(i: usize) -> Option<(PathBuf, u32)> {
    match FILES.get(i)?.from {
        From::Windows(name, index) => Some((folder().join(name), index)),
        From::Kit(_) => None,
    }
}

pub fn has(i: usize, c: char) -> bool {
    file(i).is_some_and(|f| f.glyph_id(c).0 != 0)
}
