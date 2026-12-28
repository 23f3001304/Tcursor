use super::{Entry, Head, Seen, HEAD, MAGIC};
use crate::process::proc::tmp_sibling;
use flate2::{write::DeflateEncoder, Compression};
use std::fs::File;
use std::io::{BufWriter, Result, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

// Writes a shape film picture by picture. The file is there once it is finished, never half of it.
pub struct Writer {
    file: BufWriter<File>,
    tmp: PathBuf,
    out: PathBuf,
    size: (u32, u32),
    from_ms: u32,
    entries: Vec<Entry>,
    last: Option<Seen>,
    boxes: bool,
    at: u64,
    around: Option<[f32; 4]>,
}

// The smallest part that holds everything there is: left, top, right, bottom in points.
fn part(px: &[u8], (w, h): (u32, u32)) -> Option<[u16; 4]> {
    let (w, h) = (w as usize, h as usize);
    let rows = || px.chunks_exact(w);
    let full = |r: &[u8]| r.iter().any(|v| *v > 0);
    let top = rows().position(full)?;
    let bottom = h - rows().rev().position(full)?;
    let some = &px[top * w..bottom * w];
    let left = some
        .chunks_exact(w)
        .filter_map(|r| r.iter().position(|v| *v > 0));
    let right = some
        .chunks_exact(w)
        .filter_map(|r| r.iter().rposition(|v| *v > 0));
    let (left, right) = (left.min()?, right.max()? + 1);
    Some([left, top, right, bottom].map(|v| v as u16))
}

fn joined(a: Option<[f32; 4]>, b: [f32; 4]) -> [f32; 4] {
    let Some(a) = a else { return b };
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    let far = |i: usize| (a[i] + a[i + 2]).max(b[i] + b[i + 2]);
    [x, y, far(0) - x, far(1) - y]
}

impl Writer {
    pub fn new(out: &Path, size: (u32, u32), from_ms: u32) -> Result<Writer> {
        if let Some(folder) = out.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let tmp = tmp_sibling(out);
        let mut file = BufWriter::new(File::create(&tmp)?);
        file.write_all(&[0; HEAD])?;
        Ok(Writer {
            file,
            tmp,
            out: out.to_path_buf(),
            size,
            from_ms,
            entries: Vec::new(),
            last: None,
            boxes: false,
            at: HEAD as u64,
            around: None,
        })
    }

    // What there is from `ms` on. The time may also go backwards.
    pub fn add(&mut self, ms: u32, seen: Seen) -> Result<()> {
        if self.last.as_ref() == Some(&seen) {
            self.still(ms);
            return Ok(());
        }
        let (w, h) = self.size;
        let mut own = [0; 4];
        let data = match &seen {
            Seen::Nothing => Vec::new(),
            Seen::Box(r) => {
                self.boxes = true;
                self.around = Some(joined(self.around, *r));
                own = [0, 0, 1, 1];
                r.iter().flat_map(|v| v.to_le_bytes()).collect()
            }
            Seen::Sheet(px) => match part(px, self.size) {
                None => Vec::new(),
                Some(p) => {
                    own = p;
                    let [x0, y0, x1, y1] = p.map(|v| v as f32);
                    let (fw, fh) = (w as f32, h as f32);
                    let r = [x0 / fw, y0 / fh, (x1 - x0) / fw, (y1 - y0) / fh];
                    self.around = Some(joined(self.around, r));
                    let mut pack = DeflateEncoder::new(Vec::new(), Compression::fast());
                    let [x0, y0, x1, y1] = p.map(|v| v as usize);
                    for y in y0..y1 {
                        let row = y * w as usize;
                        pack.write_all(&px[row + x0..row + x1])?;
                    }
                    pack.finish()?
                }
            },
        };
        self.file.write_all(&data)?;
        self.entries.push(Entry {
            ms,
            len: data.len() as u32,
            at: self.at,
            part: own,
        });
        self.at += data.len() as u64;
        self.last = Some(seen);
        Ok(())
    }

    // It goes on from another moment, so the last picture is not the one before.
    pub fn turn(&mut self) {
        self.last = None;
    }

    // The last picture is also what there is at this moment.
    pub fn still(&mut self, ms: u32) {
        if let Some(e) = self.entries.last_mut() {
            e.ms = e.ms.min(ms);
        }
    }

    // `to_ms`: how far the recording was looked at.
    pub fn done(mut self, to_ms: u32) -> Result<Head> {
        self.entries.sort_by_key(|e| e.ms);
        self.entries.dedup_by_key(|e| e.ms);
        for e in &self.entries {
            self.file.write_all(&e.ms.to_le_bytes())?;
            self.file.write_all(&e.len.to_le_bytes())?;
            self.file.write_all(&e.at.to_le_bytes())?;
            for v in e.part {
                self.file.write_all(&v.to_le_bytes())?;
            }
        }
        let head = Head {
            size: self.size,
            from_ms: self.from_ms,
            to_ms,
            around: self.around.unwrap_or_default(),
        };
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(MAGIC)?;
        for v in [head.size.0, head.size.1, head.from_ms, head.to_ms] {
            self.file.write_all(&v.to_le_bytes())?;
        }
        for v in head.around {
            self.file.write_all(&v.to_le_bytes())?;
        }
        for v in [self.entries.len() as u32, self.boxes as u32] {
            self.file.write_all(&v.to_le_bytes())?;
        }
        self.file.write_all(&self.at.to_le_bytes())?;
        self.file.flush()?;
        drop(self.file);
        std::fs::rename(&self.tmp, &self.out)?;
        Ok(head)
    }

    // Somebody has stopped it.
    pub fn drop_it(self) {
        drop(self.file);
        let _ = std::fs::remove_file(&self.tmp);
    }
}
