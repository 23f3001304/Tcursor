use super::files::{opened, EMOJI};

// One coloured layer of an emoji: the outline it fills, and its red, green, blue and opacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layer {
    pub id: u16,
    pub tone: [u8; 4],
}

// What a layer without a colour of its own gets.
const DARK: [u8; 4] = [38, 38, 38, 255];

fn short(b: &[u8], at: usize) -> Option<usize> {
    let two = b.get(at..at + 2)?;
    Some(u16::from_be_bytes([two[0], two[1]]) as usize)
}

fn long(b: &[u8], at: usize) -> Option<usize> {
    Some(short(b, at)? << 16 | short(b, at + 2)?)
}

fn table(b: &'static [u8], name: &[u8; 4]) -> Option<&'static [u8]> {
    let one = (0..short(b, 4)?)
        .map(|i| 12 + 16 * i)
        .find(|&at| b.get(at..at + 4) == Some(name))?;
    let from = long(b, one + 8)?;
    b.get(from..from + long(b, one + 12)?)
}

// The layers of version 0, which the font of Windows 11 still has beside the newer ones: flat colours, the
// lowest layer first.
fn read(id: u16) -> Option<Vec<Layer>> {
    let bytes = opened(EMOJI)?.0;
    let (colr, cpal) = (table(bytes, b"COLR")?, table(bytes, b"CPAL")?);
    let (all, bases, layers) = (short(colr, 2)?, long(colr, 4)?, long(colr, 8)?);
    let (mut lo, mut hi) = (0, all);
    while lo < hi {
        let mid = (lo + hi) / 2;
        match short(colr, bases + 6 * mid)? < id as usize {
            true => lo = mid + 1,
            false => hi = mid,
        }
    }
    let base = bases + 6 * lo;
    if lo == all || short(colr, base)? != id as usize {
        return None;
    }
    let (first, count) = (short(colr, base + 2)?, short(colr, base + 4)?);
    let (tones, start) = (long(cpal, 8)?, short(cpal, 12)?);
    let one = |i: usize| {
        let at = layers + 4 * i;
        let tone = match short(colr, at + 2)? {
            0xFFFF => DARK,
            i => {
                let c = cpal.get(tones + 4 * (start + i)..)?.get(..4)?;
                [c[2], c[1], c[0], c[3]]
            }
        };
        let id = short(colr, at)? as u16;
        Some(Layer { id, tone })
    };
    (first..first + count).map(one).collect()
}

pub fn layers(id: u16) -> Vec<Layer> {
    read(id).unwrap_or_default()
}
