use crate::encode::ffmpeg_args::export_args;
use crate::encode::ffmpeg_encoder::h264_encoder_for;
use crate::export::gpu::frame::Pixels;
use crate::export::settings::{ExportSettings, Format};
use crate::process::proc::ffcmd;
use crate::process::worker::Worker;
use anyhow::{anyhow, Result};
use std::io::Write;
use std::process::Stdio;

pub struct ExportSink(Worker);

impl ExportSink {
    pub fn new(
        out_path: &str,
        size: (u32, u32),
        fps: u64,
        settings: &ExportSettings,
        pixels: Pixels,
    ) -> Result<Self> {
        let encoder = match settings.format {
            Format::Mp4 => h264_encoder_for(size),
            Format::WebM | Format::Gif => "",
        };
        let crf = settings.quality_crf;
        let args = export_args(settings.format, encoder, size, fps, crf, pixels, out_path);
        let mut cmd = ffcmd("ffmpeg");
        cmd.args(&args).stdin(Stdio::piped());
        Ok(Self(Worker::start("the encoder", &mut cmd)?))
    }

    pub fn push(&mut self, frame: &[u8]) -> Result<()> {
        let written = match self.0.stdin() {
            Some(pipe) => pipe.write_all(frame),
            None => return Err(anyhow!("the encoder is already closed")),
        };
        written.map_err(|e| self.0.finish().err().unwrap_or_else(|| e.into()))
    }

    pub fn finish(mut self) -> Result<()> {
        self.0.finish()
    }
}

#[cfg(test)]
#[path = "export_sink_tests.rs"]
mod tests;
