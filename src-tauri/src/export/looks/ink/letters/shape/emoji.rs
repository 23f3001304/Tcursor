use super::signs::hidden;

// Unicode's `Emoji_Presentation`: what comes in colour without being asked to.
static COLOURED: [(u32, u32); 80] = [
    (0x231A, 0x231B),
    (0x23E9, 0x23EC),
    (0x23F0, 0x23F0),
    (0x23F3, 0x23F3),
    (0x25FD, 0x25FE),
    (0x2614, 0x2615),
    (0x2648, 0x2653),
    (0x267F, 0x267F),
    (0x2693, 0x2693),
    (0x26A1, 0x26A1),
    (0x26AA, 0x26AB),
    (0x26BD, 0x26BE),
    (0x26C4, 0x26C5),
    (0x26CE, 0x26CE),
    (0x26D4, 0x26D4),
    (0x26EA, 0x26EA),
    (0x26F2, 0x26F3),
    (0x26F5, 0x26F5),
    (0x26FA, 0x26FA),
    (0x26FD, 0x26FD),
    (0x2705, 0x2705),
    (0x270A, 0x270B),
    (0x2728, 0x2728),
    (0x274C, 0x274C),
    (0x274E, 0x274E),
    (0x2753, 0x2755),
    (0x2757, 0x2757),
    (0x2795, 0x2797),
    (0x27B0, 0x27B0),
    (0x27BF, 0x27BF),
    (0x2B1B, 0x2B1C),
    (0x2B50, 0x2B50),
    (0x2B55, 0x2B55),
    (0x1_F004, 0x1_F004),
    (0x1_F0CF, 0x1_F0CF),
    (0x1_F18E, 0x1_F18E),
    (0x1_F191, 0x1_F19A),
    (0x1_F1E6, 0x1_F1FF),
    (0x1_F201, 0x1_F201),
    (0x1_F21A, 0x1_F21A),
    (0x1_F22F, 0x1_F22F),
    (0x1_F232, 0x1_F236),
    (0x1_F238, 0x1_F23A),
    (0x1_F250, 0x1_F251),
    (0x1_F300, 0x1_F320),
    (0x1_F32D, 0x1_F335),
    (0x1_F337, 0x1_F37C),
    (0x1_F37E, 0x1_F393),
    (0x1_F3A0, 0x1_F3CA),
    (0x1_F3CF, 0x1_F3D3),
    (0x1_F3E0, 0x1_F3F0),
    (0x1_F3F4, 0x1_F3F4),
    (0x1_F3F8, 0x1_F43E),
    (0x1_F440, 0x1_F440),
    (0x1_F442, 0x1_F4FC),
    (0x1_F4FF, 0x1_F53D),
    (0x1_F54B, 0x1_F54E),
    (0x1_F550, 0x1_F567),
    (0x1_F57A, 0x1_F57A),
    (0x1_F595, 0x1_F596),
    (0x1_F5A4, 0x1_F5A4),
    (0x1_F5FB, 0x1_F64F),
    (0x1_F680, 0x1_F6C5),
    (0x1_F6CC, 0x1_F6CC),
    (0x1_F6D0, 0x1_F6D2),
    (0x1_F6D5, 0x1_F6D9),
    (0x1_F6DC, 0x1_F6DF),
    (0x1_F6EB, 0x1_F6EC),
    (0x1_F6F4, 0x1_F6FC),
    (0x1_F7E0, 0x1_F7EB),
    (0x1_F7F0, 0x1_F7F0),
    (0x1_F90C, 0x1_F93A),
    (0x1_F93C, 0x1_F945),
    (0x1_F947, 0x1_F9FF),
    (0x1_FA70, 0x1_FA7C),
    (0x1_FA80, 0x1_FAC6),
    (0x1_FAC8, 0x1_FAC8),
    (0x1_FACC, 0x1_FADD),
    (0x1_FADF, 0x1_FAEB),
    (0x1_FAEF, 0x1_FAFA),
];

pub fn coloured(c: char) -> bool {
    let u = c as u32;
    let i = COLOURED.partition_point(|r| r.1 < u);
    COLOURED.get(i).is_some_and(|r| r.0 <= u)
}

// How many bytes at the start of a text are one emoji in colour, with all that belongs to it: skin tones,
// the box around a digit, and further emoji that a joiner ties to it.
pub fn emoji(s: &str) -> Option<usize> {
    let mut all = s.char_indices().peekable();
    let (_, c) = all.next()?;
    let next = all.peek().map(|n| n.1);
    let flag = |c: char| matches!(c, '\u{1f1e6}'..='\u{1f1ff}');
    let tone = |c: char| matches!(c, '\u{1f3fb}'..='\u{1f3ff}');
    if matches!(c, '0'..='9' | '#' | '*') {
        let rest = s[1..].strip_prefix('\u{fe0f}').unwrap_or(&s[1..]);
        let rest = rest.strip_prefix('\u{20e3}')?;
        return Some(s.len() - rest.len());
    }
    let asked = c as u32 >= 0xA9 && !c.is_alphabetic();
    let asked = asked && next.is_some_and(|n| n == '\u{fe0f}' || tone(n));
    if next == Some('\u{fe0e}') || !(asked || coloured(c)) {
        return None;
    }
    if flag(c) {
        let two = all.next().filter(|n| flag(n.1));
        return Some(c.len_utf8() * if two.is_some() { 2 } else { 1 });
    }
    while let Some((at, c)) = all.next() {
        let more = tone(c) || matches!(c, '\u{fe0f}' | '\u{20e3}' | '\u{e0020}'..='\u{e007f}');
        let tied = |n: char| n as u32 >= 0x203C && !n.is_alphabetic() && !hidden(n);
        if c == '\u{200d}' && all.peek().is_some_and(|n| tied(n.1)) {
            all.next();
        } else if !more {
            return Some(at);
        }
    }
    Some(s.len())
}
