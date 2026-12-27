mod talk;

use crate::export::looks::ink::letters::fonts::place;
use std::collections::HashMap;
use std::ops::Range;
use std::os::windows::ffi::OsStrExt;
use std::sync::{Mutex, OnceLock};
pub use talk::Unit;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{BOOL, ERROR_INSUFFICIENT_BUFFER};
use windows::Win32::Graphics::DirectWrite::*;

const EM: f32 = 1000.0;

// Letters that DirectWrite keeps together: which part of the text they are, and their glyphs with the
// place of each, in ems from the left end of the baseline, y down.
#[derive(Clone, Debug)]
pub struct Cluster {
    pub on: Range<usize>,
    pub glyphs: Vec<(u16, [f32; 2])>,
    pub wide: f32,
}

struct Desk {
    factory: IDWriteFactory,
    by: IDWriteTextAnalyzer,
    faces: HashMap<usize, Option<IDWriteFontFace>>,
}

fn with<T>(run: impl FnOnce(&mut Desk) -> Option<T>) -> Option<T> {
    static DESK: OnceLock<Option<Mutex<Desk>>> = OnceLock::new();
    let desk = DESK.get_or_init(|| {
        let factory: IDWriteFactory =
            unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }.ok()?;
        let by = unsafe { factory.CreateTextAnalyzer() }.ok()?;
        let faces = HashMap::new();
        Some(Mutex::new(Desk { factory, by, faces }))
    });
    let mut desk = desk.as_ref()?.lock().unwrap_or_else(|e| e.into_inner());
    run(&mut desk)
}

pub fn analyse(text: &[u16], back: bool) -> Option<Vec<Unit>> {
    with(|desk| talk::analyse(&desk.by, text, back))
}

// INVARIANT: the face is made from the same file that the outlines are read from, so its glyph numbers are ours.
fn open(factory: &IDWriteFactory, file: usize) -> Option<IDWriteFontFace> {
    let (path, index) = place(file)?;
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let (mut known, mut kind, mut face, mut count) = Default::default();
    unsafe {
        let file = factory
            .CreateFontFileReference(PCWSTR(path.as_ptr()), None)
            .ok()?;
        file.Analyze(&mut known, &mut kind, Some(&mut face), &mut count)
            .ok()?;
        let plain = DWRITE_FONT_SIMULATIONS_NONE;
        factory
            .CreateFontFace(face, &[Some(file)], index, plain)
            .ok()
    }
}

// The glyphs of a run in one script, one font and one direction.
pub fn shape(file: usize, text: &[u16], unit: &Unit, back: bool) -> Option<Vec<Cluster>> {
    with(|desk| {
        let Desk { factory, by, faces } = desk;
        let face = faces.entry(file).or_insert_with(|| open(factory, file));
        run(by, face.as_ref()?, text, &unit.script, BOOL::from(back))
    })
}

fn run(
    by: &IDWriteTextAnalyzer,
    face: &IDWriteFontFace,
    text: &[u16],
    script: &DWRITE_SCRIPT_ANALYSIS,
    back: BOOL,
) -> Option<Vec<Cluster>> {
    let (words, long) = (PCWSTR(text.as_ptr()), text.len());
    let mut map = vec![0u16; long];
    let mut about = vec![DWRITE_SHAPING_TEXT_PROPERTIES::default(); long];
    let mut room = long * 3 / 2 + 16;
    let (ids, props) = loop {
        let mut ids = vec![0u16; room];
        let mut props = vec![DWRITE_SHAPING_GLYPH_PROPERTIES::default(); room];
        let mut count = 0;
        let done = unsafe {
            by.GetGlyphs(
                words,
                long as u32,
                face,
                BOOL(0),
                back,
                script,
                PCWSTR::null(),
                None,
                None,
                None,
                0,
                room as u32,
                map.as_mut_ptr(),
                about.as_mut_ptr(),
                ids.as_mut_ptr(),
                props.as_mut_ptr(),
                &mut count,
            )
        };
        match done {
            Ok(()) => {
                ids.truncate(count as usize);
                break (ids, props);
            }
            Err(e) if e.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() && room < long * 32 => {
                room *= 2;
            }
            Err(_) => return None,
        }
    };
    let mut steps = vec![0f32; ids.len()];
    let mut moves = vec![DWRITE_GLYPH_OFFSET::default(); ids.len()];
    unsafe {
        by.GetGlyphPlacements(
            words,
            map.as_ptr(),
            about.as_mut_ptr(),
            long as u32,
            ids.as_ptr(),
            props.as_ptr(),
            ids.len() as u32,
            face,
            EM,
            BOOL(0),
            back,
            script,
            PCWSTR::null(),
            None,
            None,
            0,
            steps.as_mut_ptr(),
            moves.as_mut_ptr(),
        )
        .ok()?;
    }
    let ends = (1..=long).filter(|&i| i == long || map[i] != map[i - 1]);
    let mut from = 0;
    let one = |to: usize| {
        let on = std::mem::replace(&mut from, to)..to;
        let last = map.get(to).map_or(ids.len(), |g| *g as usize);
        let own = map[on.start] as usize..last;
        let wide: f32 = steps.get(own.clone())?.iter().sum();
        let mut x = if back.as_bool() { wide } else { 0.0 };
        let glyphs = own.map(|i| {
            let by = moves[i];
            let at = match back.as_bool() {
                true => {
                    x -= steps[i];
                    x - by.advanceOffset
                }
                false => {
                    x += steps[i];
                    x - steps[i] + by.advanceOffset
                }
            };
            (ids[i], [at / EM, -by.ascenderOffset / EM])
        });
        Some(Cluster {
            on,
            glyphs: glyphs.collect(),
            wide: wide / EM,
        })
    };
    ends.map(one).collect()
}
