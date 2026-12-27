use std::ffi::c_void;
use windows::core::{IUnknown, IUnknown_Vtbl, Interface, GUID, HRESULT};
use windows::Win32::Foundation::{E_NOINTERFACE, S_OK};
use windows::Win32::Graphics::DirectWrite::*;

// What DirectWrite finds out about one UTF-16 unit of a text.
#[derive(Clone, Copy, Default)]
pub struct Unit {
    pub script: DWRITE_SCRIPT_ANALYSIS,
    // How deep it lies in texts of the other direction: odd ones run to the left.
    pub level: u8,
    // Whether a line may break in front of it.
    pub breaks: bool,
}

impl Unit {
    pub fn goes_with(&self, other: &Unit) -> bool {
        self.level == other.level && self.script == other.script
    }
}

// INVARIANT: the first field of an object is its table of functions, and the object outlives the call it is
// lent to. So nobody has to count who still holds it.
#[repr(C)]
struct Asked<'a> {
    table: &'static IDWriteTextAnalysisSource_Vtbl,
    text: &'a [u16],
    back: bool,
}

#[repr(C)]
struct Told {
    table: &'static IDWriteTextAnalysisSink_Vtbl,
    units: Vec<Unit>,
}

unsafe extern "system" fn query<T: Interface>(
    this: *mut c_void,
    id: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    let known = *id == T::IID || *id == IUnknown::IID;
    *out = if known { this } else { std::ptr::null_mut() };
    if known {
        S_OK
    } else {
        E_NOINTERFACE
    }
}

unsafe extern "system" fn held(_: *mut c_void) -> u32 {
    1
}

const fn base<T: Interface>() -> IUnknown_Vtbl {
    IUnknown_Vtbl {
        QueryInterface: query::<T>,
        AddRef: held,
        Release: held,
    }
}

static ASKED: IDWriteTextAnalysisSource_Vtbl = IDWriteTextAnalysisSource_Vtbl {
    base__: base::<IDWriteTextAnalysisSource>(),
    GetTextAtPosition: text_at,
    GetTextBeforePosition: text_before,
    GetParagraphReadingDirection: direction,
    GetLocaleName: locale,
    GetNumberSubstitution: numbers,
};

static TOLD: IDWriteTextAnalysisSink_Vtbl = IDWriteTextAnalysisSink_Vtbl {
    base__: base::<IDWriteTextAnalysisSink>(),
    SetScriptAnalysis: script,
    SetLineBreakpoints: breaks,
    SetBidiLevel: level,
    SetNumberSubstitution: digits,
};

unsafe fn give(part: &[u16], text: *mut *mut u16, long: *mut u32) -> HRESULT {
    *text = match part {
        [] => std::ptr::null_mut(),
        _ => part.as_ptr().cast_mut(),
    };
    *long = part.len() as u32;
    S_OK
}

unsafe fn rest(this: *mut c_void, at: u32) -> u32 {
    let all = (*this.cast::<Asked>()).text;
    (all.len() as u32).saturating_sub(at)
}

unsafe extern "system" fn text_at(
    this: *mut c_void,
    at: u32,
    text: *mut *mut u16,
    long: *mut u32,
) -> HRESULT {
    let all = (*this.cast::<Asked>()).text;
    give(all.get(at as usize..).unwrap_or(&[]), text, long)
}

unsafe extern "system" fn text_before(
    this: *mut c_void,
    at: u32,
    text: *mut *mut u16,
    long: *mut u32,
) -> HRESULT {
    let all = (*this.cast::<Asked>()).text;
    give(all.get(..at as usize).unwrap_or(&[]), text, long)
}

unsafe extern "system" fn direction(this: *mut c_void) -> DWRITE_READING_DIRECTION {
    match (*this.cast::<Asked>()).back {
        true => DWRITE_READING_DIRECTION_RIGHT_TO_LEFT,
        false => DWRITE_READING_DIRECTION_LEFT_TO_RIGHT,
    }
}

unsafe extern "system" fn locale(
    this: *mut c_void,
    at: u32,
    long: *mut u32,
    name: *mut *mut u16,
) -> HRESULT {
    static NONE: [u16; 1] = [0];
    *long = rest(this, at);
    *name = NONE.as_ptr().cast_mut();
    S_OK
}

unsafe extern "system" fn numbers(
    this: *mut c_void,
    at: u32,
    long: *mut u32,
    own: *mut *mut c_void,
) -> HRESULT {
    *long = rest(this, at);
    *own = std::ptr::null_mut();
    S_OK
}

unsafe fn on<'a>(this: *mut c_void, at: u32, long: u32) -> &'a mut [Unit] {
    let units = &mut (*this.cast::<Told>()).units;
    let to = (at as usize + long as usize).min(units.len());
    &mut units[(at as usize).min(to)..to]
}

unsafe extern "system" fn script(
    this: *mut c_void,
    at: u32,
    long: u32,
    found: *const DWRITE_SCRIPT_ANALYSIS,
) -> HRESULT {
    on(this, at, long)
        .iter_mut()
        .for_each(|u| u.script = *found);
    S_OK
}

unsafe extern "system" fn breaks(
    this: *mut c_void,
    at: u32,
    long: u32,
    found: *const DWRITE_LINE_BREAKPOINT,
) -> HRESULT {
    for (i, u) in on(this, at, long).iter_mut().enumerate() {
        let before = (*found.add(i))._bitfield & 3;
        u.breaks = before as i32 == DWRITE_BREAK_CONDITION_CAN_BREAK.0;
    }
    S_OK
}

unsafe extern "system" fn level(
    this: *mut c_void,
    at: u32,
    long: u32,
    _: u8,
    found: u8,
) -> HRESULT {
    on(this, at, long).iter_mut().for_each(|u| u.level = found);
    S_OK
}

unsafe extern "system" fn digits(_: *mut c_void, _: u32, _: u32, _: *mut c_void) -> HRESULT {
    S_OK
}

pub fn analyse(by: &IDWriteTextAnalyzer, text: &[u16], back: bool) -> Option<Vec<Unit>> {
    let long = text.len() as u32;
    let mut asked = Asked {
        table: &ASKED,
        text,
        back,
    };
    let mut told = Told {
        table: &TOLD,
        units: vec![Unit::default(); text.len()],
    };
    let from: *mut c_void = (&raw mut asked).cast();
    let to: *mut c_void = (&raw mut told).cast();
    unsafe {
        let from = IDWriteTextAnalysisSource::from_raw_borrowed(&from)?;
        let to = IDWriteTextAnalysisSink::from_raw_borrowed(&to)?;
        by.AnalyzeScript(from, 0, long, to).ok()?;
        by.AnalyzeBidi(from, 0, long, to).ok()?;
        by.AnalyzeLineBreakpoints(from, 0, long, to).ok()?;
    }
    Some(told.units)
}
