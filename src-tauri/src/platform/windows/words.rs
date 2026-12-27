use crate::ports::words::{Word, WordsPort};
use wgc_windows::core::Result;
use wgc_windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use wgc_windows::Media::Ocr::OcrEngine;
use wgc_windows::Storage::Streams::DataWriter;

// The reader that comes with Windows, for the languages this user has installed.
pub struct Win32Words;

fn read(px: &[u8], w: u32, h: u32) -> Result<Vec<Vec<Word>>> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let writer = DataWriter::new()?;
    writer.WriteBytes(px)?;
    let bytes = writer.DetachBuffer()?;
    let bgra = BitmapPixelFormat::Bgra8;
    let picture = SoftwareBitmap::CreateCopyFromBuffer(&bytes, bgra, w as i32, h as i32)?;
    let mut out = Vec::new();
    for line in engine.RecognizeAsync(&picture)?.get()?.Lines()? {
        let mut words = Vec::new();
        for word in line.Words()? {
            let r = word.BoundingRect()?;
            words.push(Word {
                text: word.Text()?.to_string(),
                x: r.X,
                y: r.Y,
                w: r.Width,
                h: r.Height,
            });
        }
        out.push(words);
    }
    Ok(out)
}

impl WordsPort for Win32Words {
    fn read(&self, px: &[u8], w: u32, h: u32) -> Vec<Vec<Word>> {
        if px.len() != (w * h * 4) as usize {
            return Vec::new();
        }
        read(px, w, h).unwrap_or_default()
    }
}
