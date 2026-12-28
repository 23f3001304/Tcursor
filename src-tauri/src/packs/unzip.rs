use flate2::{read::DeflateDecoder, Crc};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path};

const DIRECTORY: &[u8] = b"PK\x05\x06";
const ENTRY: &[u8] = b"PK\x01\x02";
const LOCAL: &[u8] = b"PK\x03\x04";
// The end of a zip is its directory's address and a comment of 65535 letters at most.
const TAIL: u64 = 22 + 65_535;
const MOST_FILES: usize = 2_000;
const MOST_BYTES: u64 = 4 << 30;

const BROKEN: &str = "The archive cannot be read.";

fn number(b: &[u8], at: usize, len: usize) -> Option<u64> {
    let b = b.get(at..at + len)?;
    Some(b.iter().rev().fold(0, |n, v| n << 8 | *v as u64))
}

struct Entry {
    name: String,
    packed: bool,
    crc: u32,
    small: u64,
    whole: u64,
    at: u64,
}

fn entries(file: &mut (impl Read + Seek)) -> Option<Vec<Entry>> {
    let len = file.seek(SeekFrom::End(0)).ok()?;
    file.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).ok()?;
    let end = tail.windows(4).rposition(|w| w == DIRECTORY)?;
    let count = number(&tail, end + 10, 2)? as usize;
    let (size, start) = (number(&tail, end + 12, 4)?, number(&tail, end + 16, 4)?);
    if count > MOST_FILES || start + size > len {
        return None;
    }
    let mut all = vec![0; size as usize];
    file.seek(SeekFrom::Start(start)).ok()?;
    file.read_exact(&mut all).ok()?;
    let (mut out, mut at) = (Vec::new(), 0);
    for _ in 0..count {
        let e = all.get(at..)?;
        let long = |i: usize| number(e, i, 2).map(|n| n as usize);
        let (name, more) = (long(28)?, long(30)? + long(32)?);
        let method = long(10)?;
        if !e.starts_with(ENTRY) || ![0, 8].contains(&method) {
            return None;
        }
        out.push(Entry {
            name: String::from_utf8_lossy(e.get(46..46 + name)?).replace('\\', "/"),
            packed: method == 8,
            crc: number(e, 16, 4)? as u32,
            small: number(e, 20, 4)?,
            whole: number(e, 24, 4)?,
            at: number(e, 42, 4)?,
        });
        at += 46 + name + more;
    }
    let sum: u64 = out.iter().map(|e| e.whole).sum();
    (sum <= MOST_BYTES).then_some(out)
}

fn one(file: &mut (impl Read + Seek), e: &Entry, to: &Path) -> Option<()> {
    let mut head = [0; 30];
    file.seek(SeekFrom::Start(e.at)).ok()?;
    file.read_exact(&mut head).ok()?;
    let skip = number(&head, 26, 2)? + number(&head, 28, 2)?;
    if !head.starts_with(LOCAL) {
        return None;
    }
    file.seek(SeekFrom::Current(skip as i64)).ok()?;
    let raw = file.take(e.small);
    let mut from: Box<dyn Read> = match e.packed {
        true => Box::new(DeflateDecoder::new(raw)),
        false => Box::new(raw),
    };
    let mut out = BufWriter::new(File::create(to).ok()?);
    let (mut buf, mut sum, mut left) = (vec![0; 64 << 10], Crc::new(), e.whole);
    loop {
        let n = from.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        // INVARIANT: it never grows larger than it said it would be.
        left = left.checked_sub(n as u64)?;
        sum.update(&buf[..n]);
        out.write_all(&buf[..n]).ok()?;
    }
    out.flush().ok()?;
    (left == 0 && sum.sum() == e.crc).then_some(())
}

// Unpacks a zip into a folder. INVARIANT: no name in it leads out of the folder.
pub fn unzip(zip: &Path, to: &Path) -> Result<(), String> {
    let mut file = BufReader::new(File::open(zip).map_err(|e| e.to_string())?);
    for e in entries(&mut file).ok_or(BROKEN)? {
        let name = Path::new(&e.name);
        let inside = name.components().all(|c| matches!(c, Component::Normal(_)));
        if !inside || e.name.contains(':') {
            return Err(BROKEN.into());
        }
        let own = to.join(name);
        let folder = e.name.ends_with('/');
        let needs = if folder {
            Some(own.as_path())
        } else {
            own.parent()
        };
        std::fs::create_dir_all(needs.unwrap_or(to)).map_err(|e| e.to_string())?;
        if !folder {
            one(&mut file, &e, &own).ok_or(BROKEN)?;
        }
    }
    Ok(())
}
