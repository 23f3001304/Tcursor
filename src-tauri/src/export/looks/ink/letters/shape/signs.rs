use super::emoji::emoji;

// Which signs need more than a place after the one before them.

// Letters that change their form, their order or their height next to others.
pub fn shaped(c: char) -> bool {
    matches!(c as u32,
        0x0590..=0x109F | 0x1780..=0x18AF | 0x1A20..=0x1AAF | 0x1CD0..=0x1CFF | 0xA840..=0xA87F
        | 0xA8E0..=0xA8FF | 0xA9E0..=0xA9FF | 0xAA60..=0xAA7F | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC)
}

// Scripts whose letters hang together: no space goes between them.
pub fn strung(c: char) -> bool {
    matches!(c as u32,
        0x0600..=0x0A7F | 0x1800..=0x18AF | 0xA840..=0xA87F | 0xA8E0..=0xA8FF | 0xFB50..=0xFDFF
        | 0xFE70..=0xFEFC)
}

pub fn from_right(c: char) -> bool {
    matches!(c as u32, 0x0590..=0x08FF | 0x200F | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFC)
}

// Whether a text is read from the right: its first letter says it.
pub fn reads_back(words: &str) -> bool {
    let first = words.chars().find(|c| c.is_alphabetic());
    first.is_some_and(from_right)
}

pub fn hidden(c: char) -> bool {
    matches!(c as u32,
        0..=0x1F | 0x7F..=0x9F | 0xAD | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F
        | 0xFE00..=0xFE0F | 0xFEFF | 0x1_F3FB..=0x1_F3FF | 0xE_0000..=0xE_0FFF)
}

// The signs that belong to the letter before them.
pub fn joins(c: char) -> bool {
    let u = c as u32;
    let indic = (0x0900..0x0E00).contains(&u)
        && matches!(u & 0x7F, 0x00..=0x03 | 0x3C | 0x3E..=0x4F | 0x51..=0x57 | 0x62 | 0x63);
    indic
        || matches!(u,
            0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05C7 | 0x0610..=0x061A | 0x064B..=0x065F
            | 0x0670 | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20F0 | 0x3099 | 0x309A | 0xFE20..=0xFE2F
            | 0x0EB1 | 0x0EB4..=0x0EBC | 0x0EC8..=0x0ECE | 0x0F71..=0x0F84 | 0x0F90..=0x0FBC
            | 0x102B..=0x103E | 0x17B4..=0x17D3)
}

// Vowel signs that are written after their letter but stand before it.
pub fn leads(c: char) -> bool {
    matches!(c as u32,
        0x093F | 0x09BF | 0x09C7 | 0x09C8 | 0x0A3F | 0x0ABF | 0x0B47 | 0x0BC6..=0x0BC8 | 0x0D46..=0x0D48)
}

pub fn binds(c: char) -> bool {
    (0x0900..0x0E00).contains(&(c as u32)) && c as u32 & 0x7F == 0x4D
}

pub fn alone(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x3000 | 0x3003..=0x9FFF | 0xF900..=0xFAFF | 0x2_0000..=0x3_FFFF)
}

pub fn closes(c: char) -> bool {
    matches!(
        c,
        'ー' | 'っ' | 'ッ' | 'ゃ' | 'ゅ' | 'ょ' | 'ャ' | 'ュ' | 'ョ' | '々'
    )
}

// Brackets look the other way in a text that runs to the left.
pub fn turned(c: char) -> char {
    const PAIRS: [[char; 2]; 6] = [
        ['(', ')'],
        ['[', ']'],
        ['{', '}'],
        ['<', '>'],
        ['«', '»'],
        ['‹', '›'],
    ];
    let other = |p: &[char; 2]| match p {
        [a, b] if *a == c => Some(*b),
        [a, b] if *b == c => Some(*a),
        _ => None,
    };
    PAIRS.iter().find_map(other).unwrap_or(c)
}

// A text in the pieces that a reader sees as one letter each.
pub fn clusters(s: &str) -> Vec<&str> {
    let (mut out, mut from) = (Vec::new(), 0);
    while from < s.len() {
        let mut to = from + emoji(&s[from..]).unwrap_or(0);
        let mut was = None;
        for c in s[to..].chars() {
            let bound = was.is_some_and(binds) && c.is_alphabetic();
            if to > from && !bound && !joins(c) && !hidden(c) {
                break;
            }
            to += c.len_utf8();
            was = (!hidden(c)).then_some(c).or(was);
        }
        out.push(&s[from..to]);
        from = to;
    }
    out
}
