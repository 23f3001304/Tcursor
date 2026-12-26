use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

fn box_at(file: &mut File, at: u64) -> io::Result<Option<(u64, [u8; 4])>> {
    file.seek(SeekFrom::Start(at))?;
    let mut head = [0u8; 16];
    let mut got = 0;
    while got < head.len() {
        match file.read(&mut head[got..])? {
            0 => break,
            n => got += n,
        }
    }
    let kind = [head[4], head[5], head[6], head[7]];
    if got < 8 || !kind.iter().all(u8::is_ascii_alphanumeric) {
        return Ok(None);
    }
    let short = u32::from_be_bytes([head[0], head[1], head[2], head[3]]);
    let size = match short {
        1 if got == 16 => u64::from_be_bytes(head[8..].try_into().unwrap_or_default()),
        n => n.into(),
    };
    Ok((size >= 8).then_some((size, kind)))
}

// How much of a video written in pieces (an index and its pictures, again and again) is complete.
// `None` for a video that is not written that way.
fn complete(file: &mut File) -> io::Result<Option<u64>> {
    let len = file.metadata()?.len();
    let (mut at, mut good, mut index) = (0, 0, None);
    let mut pieces = false;
    while let Some((size, kind)) = box_at(file, at)? {
        let end = at.saturating_add(size);
        if end > len {
            break;
        }
        match &kind {
            b"moof" => (index, pieces) = (Some(at), true),
            _ => {
                good = end;
                index = None;
            }
        }
        at = end;
    }
    Ok(pieces.then_some(index.map_or(good, |i: u64| i.min(good))))
}

pub fn drop_broken_end(video: &Path) -> io::Result<()> {
    let mut file = OpenOptions::new().read(true).write(true).open(video)?;
    match complete(&mut file)? {
        Some(good) if good < file.metadata()?.len() => file.set_len(good),
        _ => Ok(()),
    }
}
