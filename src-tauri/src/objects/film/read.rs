use super::{Entry, Head, Seen, ENTRY, HEAD, MAGIC};
use flate2::read::DeflateDecoder;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub struct ShapeFilm {
    pub head: Head,
    file: File,
    boxes: bool,
    entries: Vec<Entry>,
}

fn four(b: &[u8], at: usize) -> [u8; 4] {
    [b[at], b[at + 1], b[at + 2], b[at + 3]]
}

fn eight(b: &[u8], at: usize) -> u64 {
    let (a, b) = (
        u32::from_le_bytes(four(b, at)),
        u32::from_le_bytes(four(b, at + 4)),
    );
    a as u64 | (b as u64) << 32
}

impl ShapeFilm {
    // Nothing when there is no such file or something else is in it.
    pub fn open(path: &Path) -> Option<ShapeFilm> {
        let mut file = File::open(path).ok()?;
        let mut head = [0; HEAD];
        file.read_exact(&mut head).ok()?;
        if &head[..8] != MAGIC {
            return None;
        }
        let whole = |i: usize| u32::from_le_bytes(four(&head, i));
        let part = |i: usize| f32::from_le_bytes(four(&head, i));
        let (many, boxes) = (whole(40) as usize, whole(44) == 1);
        let mut list = Vec::new();
        file.seek(SeekFrom::Start(eight(&head, 48))).ok()?;
        file.read_to_end(&mut list).ok()?;
        if list.len() != many * ENTRY {
            return None;
        }
        let entries = list.chunks_exact(ENTRY).map(|e| Entry {
            ms: u32::from_le_bytes(four(e, 0)),
            len: u32::from_le_bytes(four(e, 4)),
            at: eight(e, 8),
            part: [16, 18, 20, 22].map(|i| u16::from_le_bytes([e[i], e[i + 1]])),
        });
        Some(ShapeFilm {
            head: Head {
                size: (whole(8), whole(12)),
                from_ms: whole(16),
                to_ms: whole(20),
                around: [part(24), part(28), part(32), part(36)],
            },
            entries: entries.collect(),
            boxes,
            file,
        })
    }

    // Which of its pictures is shown at a moment: the last one that began before it.
    pub fn nth(&self, ms: u32) -> Option<usize> {
        self.entries.partition_point(|e| e.ms <= ms).checked_sub(1)
    }

    pub fn many(&self) -> usize {
        self.entries.len()
    }

    pub fn picture(&mut self, nth: usize) -> Option<Seen> {
        let e = *self.entries.get(nth)?;
        if e.len == 0 {
            return Some(Seen::Nothing);
        }
        let mut data = vec![0; e.len as usize];
        self.file.seek(SeekFrom::Start(e.at)).ok()?;
        self.file.read_exact(&mut data).ok()?;
        if self.boxes {
            let at = |i: usize| f32::from_le_bytes(four(&data, i * 4));
            return (data.len() == 16).then(|| Seen::Box([at(0), at(1), at(2), at(3)]));
        }
        let (w, h) = (self.head.size.0 as usize, self.head.size.1 as usize);
        let [x0, y0, x1, y1] = e.part.map(|v| v as usize);
        if x1 <= x0 || x1 > w || y1 > h {
            return None;
        }
        let mut px = vec![0; w * h];
        let mut rows = DeflateDecoder::new(&data[..]);
        for y in y0..y1 {
            rows.read_exact(&mut px[y * w + x0..y * w + x1]).ok()?;
        }
        Some(Seen::Sheet(px))
    }
}
