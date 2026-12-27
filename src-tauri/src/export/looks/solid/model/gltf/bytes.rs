use super::super::{beside, More};
use serde_json::Value;
use std::cell::Cell;

// How many numbers may be read from one file, counting those that are read again and again.
const NUMBERS: usize = 60_000_000;
// And how many values its text may have.
const VALUES: usize = 8_000_000;

pub fn whole(v: &Value) -> Option<usize> {
    v.as_u64().and_then(|n| usize::try_from(n).ok())
}

pub fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], |a| a.as_slice())
}

// The text of a glTF file and the bytes that belong to it.
pub struct File {
    pub json: Value,
    buffers: Vec<Vec<u8>>,
    left: Cell<usize>,
}

fn broken() -> String {
    "This file is broken or was cut off. Export it again.".into()
}

fn word(b: &[u8], at: usize) -> Option<usize> {
    let w = b.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([w[0], w[1], w[2], w[3]]) as usize)
}

// The two parts of a .glb file: its text and its bytes.
fn split(b: &[u8]) -> Option<(&[u8], Option<&[u8]>)> {
    let (mut at, mut text, mut data) = (12, None, None);
    while at + 8 <= b.len() {
        let (long, kind) = (word(b, at)?, word(b, at + 4)?);
        let part = b.get(at + 8..(at + 8).checked_add(long)?)?;
        match kind {
            0x4E4F_534A if text.is_none() => text = Some(part),
            0x004E_4942 if data.is_none() => data = Some(part),
            _ => {}
        }
        at += 8 + long.div_ceil(4) * 4;
    }
    Some((text?, data))
}

pub fn unpacked(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut bits, mut n) = (0u32, 0);
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return None,
        };
        bits = bits << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    Some(out)
}

// What an address in the file stands for: bytes in the address itself, or a file next to it.
pub fn fetched(uri: &str, more: More) -> Option<Vec<u8>> {
    match uri.strip_prefix("data:") {
        Some(d) => unpacked(d.split_once(";base64,")?.1),
        None => beside(uri, more),
    }
}

impl File {
    pub fn open(bytes: &[u8], more: More) -> Result<File, String> {
        let (text, mut data) = match bytes.starts_with(b"glTF") {
            true if word(bytes, 4) != Some(2) => {
                return Err("This is an old kind of .glb file. Export it as glTF 2.0.".into())
            }
            true => split(bytes).ok_or_else(broken)?,
            false => (bytes, None),
        };
        if text
            .iter()
            .filter(|b| matches!(b, b',' | b'[' | b'{'))
            .count()
            > VALUES
        {
            return Err(super::super::large());
        }
        let json: Value = serde_json::from_slice(text).map_err(|_| broken())?;
        let mut buffers = vec![];
        for b in list(&json["buffers"]).iter().take(256) {
            buffers.push(match b["uri"].as_str() {
                Some(uri) => fetched(uri, more).ok_or_else(|| missing(uri))?,
                None => data.take().map(<[u8]>::to_vec).unwrap_or_default(),
            });
        }
        Ok(File {
            json,
            buffers,
            left: Cell::new(NUMBERS),
        })
    }

    pub fn view(&self, i: usize) -> Option<&[u8]> {
        let v = &self.json["bufferViews"][i];
        let from = whole(&v["byteOffset"]).unwrap_or(0);
        let long = whole(&v["byteLength"])?;
        self.buffers
            .get(whole(&v["buffer"])?)?
            .get(from..from.checked_add(long)?)
    }

    // A list of numbers from the file, `N` of them together. Whole numbers that stand for parts of
    // one are turned into them.
    pub fn numbers<const N: usize>(&self, i: usize) -> Result<Vec<[f32; N]>, String> {
        let a = &self.json["accessors"][i];
        if a.get("sparse").is_some() {
            return Err(
                "This file keeps its shapes in a sparse way that cannot be read yet.".into(),
            );
        }
        let wide = match a["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("MAT4") => 16,
            _ => return Err(broken()),
        };
        let n = whole(&a["count"]).ok_or_else(broken)?;
        let left = n
            .checked_mul(N)
            .and_then(|n| self.left.get().checked_sub(n));
        self.left.set(left.ok_or_else(super::super::large)?);
        if n == 0 || wide < N {
            return Err(broken());
        }
        let part = |from: f32, v: f32| (v / from).max(-1.0);
        let scaled = a["normalized"].as_bool() == Some(true);
        let (size, get): (usize, fn(&[u8]) -> f32) = match whole(&a["componentType"]) {
            Some(5120) => (1, |b| b[0] as i8 as f32),
            Some(5121) => (1, |b| b[0] as f32),
            Some(5122) => (2, |b| i16::from_le_bytes([b[0], b[1]]) as f32),
            Some(5123) => (2, |b| u16::from_le_bytes([b[0], b[1]]) as f32),
            Some(5125) => (4, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32),
            Some(5126) => (4, |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])),
            _ => return Err(broken()),
        };
        let most = match whole(&a["componentType"]) {
            _ if !scaled => 1.0,
            Some(5120) => 127.0,
            Some(5121) => 255.0,
            Some(5122) => 32767.0,
            Some(5123) => 65535.0,
            _ => 1.0,
        };
        let Some(view) = whole(&a["bufferView"]) else {
            return Ok(vec![[0.0; N]; n]);
        };
        let bytes = self.view(view).ok_or_else(broken)?;
        let one = size * wide;
        let step = whole(&self.json["bufferViews"][view]["byteStride"])
            .unwrap_or(one)
            .max(one);
        let from = whole(&a["byteOffset"]).unwrap_or(0);
        let end = (n - 1)
            .checked_mul(step)
            .and_then(|v| v.checked_add(from)?.checked_add(one));
        if end.is_none_or(|e| e > bytes.len()) {
            return Err(broken());
        }
        let at = |i: usize, k: usize| {
            let v = get(&bytes[from + i * step + k * size..]);
            let v = if scaled { part(most, v) } else { v };
            if v.is_finite() {
                v
            } else {
                0.0
            }
        };
        Ok((0..n).map(|i| std::array::from_fn(|k| at(i, k))).collect())
    }

    // Like `numbers`, but for counting: a number with decimals cannot hold a large one.
    pub fn counts(&self, i: usize) -> Result<Vec<u32>, String> {
        let a = &self.json["accessors"][i];
        if whole(&a["componentType"]) != Some(5125) {
            return Ok(self
                .numbers::<1>(i)?
                .iter()
                .map(|v| v[0].max(0.0) as u32)
                .collect());
        }
        let n = self.numbers::<1>(i)?.len();
        let Some(view) = whole(&a["bufferView"]) else {
            return Ok(vec![0; n]);
        };
        let step = whole(&self.json["bufferViews"][view]["byteStride"])
            .unwrap_or(4)
            .max(4);
        let from = whole(&a["byteOffset"]).unwrap_or(0);
        let bytes = self.view(view).ok_or_else(broken)?;
        let one = |i: usize| word(bytes, from + i * step).map(|v| v as u32);
        (0..n).map(one).collect::<Option<_>>().ok_or_else(broken)
    }
}

fn missing(uri: &str) -> String {
    let name = super::super::named(&super::super::unescaped(uri));
    match uri.starts_with("data:") {
        true => broken(),
        false => {
            format!("“{name}” is missing. Keep it next to this file, or export one .glb file.")
        }
    }
}
