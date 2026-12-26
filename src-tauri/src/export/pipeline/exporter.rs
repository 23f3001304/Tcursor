use anyhow::{anyhow, Context, Result};
use std::sync::atomic::AtomicBool;

use crate::encode::export_sink::ExportSink;
use crate::export::gpu::frame::Pixels;
use crate::export::pipeline::audio_mux::{join, Sound};
use crate::export::pipeline::audio_segments::{audio_origin_q, audio_segs};
use crate::export::pipeline::bg_pipe::BgPipe;
use crate::export::pipeline::encoder::{Draft, Encoder};
use crate::export::pipeline::{audio_shift_ms, ScreenPipe, WebcamPipe};
use crate::export::render::{FrameRenderer, RenderMeta};
use crate::export::scene::background::video_source;
use crate::export::settings::{ExportSettings, Format};
use crate::export::types::Layout;
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;

const DEPTH: usize = 6;

// A GIF counts its delays in hundredths of a second, and players slow anything under two of them down.
const GIF_MAX_FPS: u64 = 50;

#[derive(Debug)]
pub struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the export was cancelled")
    }
}

impl std::error::Error for Cancelled {}

fn open_pipes(
    paths: &ProjectPaths,
    r: &FrameRenderer,
    meta: &RenderMeta,
    out_fps: u64,
) -> Result<frame_loop::Pipes> {
    let spipe = ScreenPipe::spawn(
        &paths.video(),
        meta.screen_bytes,
        meta.screen_crop,
        None,
        DEPTH,
        out_fps,
        None,
    )?;
    let wpipe = match paths.webcam().exists() {
        true => Some(WebcamPipe::spawn(
            &paths.webcam(),
            meta.video_start,
            (meta.webcam_w, meta.webcam_h),
            DEPTH,
            out_fps,
        )?),
        false => None,
    };
    let bgpipe = video_source(r.background(), &paths.folder).and_then(|src| {
        let dim = r.background().dim_clamped();
        BgPipe::open(&src, (meta.out_w, meta.out_h), dim, DEPTH, out_fps)
            .map_err(|e| eprintln!("[EXPORT] background video: {e} - using its still first frame"))
            .ok()
    });
    Ok(frame_loop::Pipes {
        spipe,
        wpipe,
        bgpipe,
        last_webcam: None,
        wc_fail: None,
        wc_frames: 0,
        held: None,
        clip_held: None,
    })
}

pub fn export(
    paths: &ProjectPaths,
    settings: ExportSettings,
    system: &dyn SystemPort,
    stop: &AtomicBool,
    on_progress: impl Fn(u8),
) -> Result<Vec<String>> {
    let capture_fps = system.primary_refresh_hz().min(60);
    let out_fps = match (settings.format, settings.fps.resolve_hz(capture_fps)) {
        (Format::Gif, fps) => fps.min(GIF_MAX_FPS),
        (_, fps) => fps,
    };
    let (mut r, meta) = FrameRenderer::new(
        paths,
        Layout::default(),
        capture_fps,
        settings.resolution,
        None,
        system,
    )?;
    let map = r.time_map().clone();
    let plan = map.frame_plan(out_fps);
    if plan.is_empty() {
        return Err(anyhow!("everything is cut - there is nothing to export"));
    }
    let spans = map.clip_spans(out_fps);
    let (out_w, out_h) = (meta.out_w, meta.out_h);
    eprintln!("[EXPORT] Starting export for {:?} (target {}x{} @ {}FPS, total_frames={}, {} kept segment(s) in {} clip(s) of {}ms)",
        paths.folder, out_w, out_h, out_fps, plan.len(), map.segments().len(), spans.len(), meta.video_end - meta.video_start);

    let trim_in_q = audio_origin_q(&plan, out_fps);
    let shift = |a: Option<u64>| audio_shift_ms(a, meta.video_start, trim_in_q);
    let (sound, mut warnings) = Sound {
        paths,
        format: settings.format,
        mic_shift_ms: shift(meta.tl.mic_ms) + meta.audio_offset_ms as i64,
        sys_shift_ms: shift(meta.tl.system_ms),
        mic_vol: meta.mic_volume,
        sys_vol: meta.sys_volume,
        out_dur_ms: plan.len() as u64 * 1000 / out_fps,
        segs: &audio_segs(&map, out_fps, trim_in_q),
    }
    .start()?;

    let ext = settings.format.extension();
    let draft = Draft(paths.folder.join(format!("tmp_export.{ext}")));
    let draft_str = draft
        .path()
        .to_str()
        .ok_or_else(|| anyhow!("non-utf8 tmp path"))?;
    let want = match settings.format {
        Format::Gif => Pixels::Bgra,
        Format::Mp4 | Format::WebM => Pixels::Nv12,
    };
    let sink = ExportSink::new(draft_str, (out_w, out_h), out_fps, &settings, want)
        .context("create encode sink")?;
    let encoder = Encoder::start(sink);
    let mut pipes = open_pipes(paths, &r, &meta, out_fps)?;

    let export_start = std::time::Instant::now();
    let clock = frame_loop::Clock {
        video_start: meta.video_start,
        out_fps,
    };
    let dec = frame_loop::ClipDecode {
        video: paths.video(),
        webcam: paths.webcam().exists().then(|| paths.webcam()),
        screen_bytes: meta.screen_bytes,
        screen_crop: meta.screen_crop,
        wc_dims: (meta.webcam_w, meta.webcam_h),
        depth: DEPTH,
    };
    let (sent, timing) = frame_loop::run(
        &mut r,
        &mut pipes,
        &plan,
        &spans,
        &dec,
        &paths.video(),
        &clock,
        want,
        &encoder,
        stop,
        &on_progress,
    )?;
    encoder.finish()?;
    let warning = pipes.close()?;
    if let Some(w) = &warning {
        eprintln!("[EXPORT] WARNING: {w} (webcam: {:?})", paths.webcam());
    }
    warnings.extend(warning);
    exporter_report::log_timing(
        sent,
        export_start.elapsed().as_secs_f64().max(0.001),
        timing.dec,
        timing.comp,
        timing.send,
    );
    join(draft.path(), sound, paths, settings.format)?;
    Ok(warnings)
}

#[path = "exporter_report.rs"]
mod exporter_report;
#[path = "frame_loop.rs"]
mod frame_loop;

#[cfg(test)]
mod bench {
    #[test]
    #[ignore]
    fn preview_frame_bench() {
        let folder = std::env::var("TCURSOR_REC").expect("set TCURSOR_REC to a recording folder");
        let ms: u32 = std::env::var("TCURSOR_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1500);
        let paths = crate::session::paths::ProjectPaths {
            folder: std::path::PathBuf::from(&folder),
        };
        let platform = crate::platform::current();
        let at = crate::export::preview::PreviewAt::Clip(ms);
        let png = crate::export::preview::render_preview(&paths, at, platform.system.as_ref())
            .expect("render failed");
        let out = std::env::temp_dir().join("tcursor-preview-frame.png");
        std::fs::write(&out, png).expect("write png");
        eprintln!(
            "preview_frame_bench: frame at {ms}ms of {folder} -> {}",
            out.display()
        );
    }

    #[test]
    #[ignore]
    fn export_bench() {
        let folder = std::env::var("TCURSOR_REC").expect("set TCURSOR_REC to a recording folder");
        let paths = crate::session::paths::ProjectPaths {
            folder: std::path::PathBuf::from(&folder),
        };
        let t = std::time::Instant::now();
        let platform = crate::platform::current();
        super::export(
            &paths,
            crate::export::settings::ExportSettings::default(),
            platform.system.as_ref(),
            &Default::default(),
            |_| {},
        )
        .expect("export failed");
        eprintln!("export_bench: exported {folder} in {:?}", t.elapsed());
    }
}
