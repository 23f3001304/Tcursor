use crate::encode::ffmpeg_args::h264_args;
use crate::encode::ffmpeg_encoder::h264_encoder_for;
use crate::process::proc::ffcmd;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Stdio};

pub const FPS: u64 = 60;
// Small writing on plain ground shows every mistake, so this is finer than an ordinary recording.
const QUALITY: u8 = 17;
// Pictures of the browser come with the colours of a photo and the whole range of light.
const COLOURS: &str = "scale=in_color_matrix=bt601:in_range=pc:out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,format=yuv420p,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv";

// Pictures, one every sixtieth of a second, on their way into a film.
pub struct Roll {
    child: Child,
    last: Vec<u8>,
    pub frames: u64,
}

impl Roll {
    pub fn start(out: &Path, size: (u32, u32)) -> Result<Self, String> {
        let encoder = h264_encoder_for(size);
        let child = ffcmd("ffmpeg")
            .args(["-y", "-v", "error", "-f", "image2pipe", "-c:v", "mjpeg"])
            .args([
                "-framerate",
                &FPS.to_string(),
                "-i",
                "pipe:0",
                "-vf",
                COLOURS,
            ])
            .args(["-c:v", encoder, "-g", &(FPS * 2).to_string()])
            .args(h264_args(encoder, size, FPS, QUALITY))
            .args(["-movflags", "+faststart"])
            .arg(out)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("The film cannot be written: {e}"))?;
        Ok(Self {
            child,
            last: Vec::new(),
            frames: 0,
        })
    }

    // Without a picture the last one stays.
    pub fn push(&mut self, picture: Option<Vec<u8>>) -> Result<(), String> {
        if let Some(p) = picture {
            self.last = p;
        }
        if self.last.is_empty() {
            return Ok(());
        }
        let to = self.child.stdin.as_mut().ok_or("The film is closed.")?;
        to.write_all(&self.last)
            .map_err(|e| format!("The film cannot be written: {e}"))?;
        self.frames += 1;
        Ok(())
    }

    pub fn end(mut self) -> Result<u64, String> {
        drop(self.child.stdin.take());
        let mut said = String::new();
        if let Some(mut e) = self.child.stderr.take() {
            let _ = e.read_to_string(&mut said);
        }
        let status = self.child.wait().map_err(|e| e.to_string())?;
        match status.success() && self.frames > 0 {
            true => Ok(self.frames),
            false => Err(format!("The film cannot be written: {}", said.trim())),
        }
    }
}

impl Drop for Roll {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
