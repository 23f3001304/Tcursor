use anyhow::{anyhow, Context, Result};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use crate::encode::export_sink::ExportSink;
use crate::export::gpu::frame::Pixels;
use crate::export::pipeline::audio_mux::{join, Sound};
use crate::export::pipeline::audio_segments::{audio_origin_q, audio_segs};
use crate::export::pipeline::audio_shift_ms;
use crate::export::pipeline::encoder::{Draft, Encoder};
use crate::export::pipeline::film_pipes::{ClipDecode, Clock, Pipes};
pub use crate::export::pipeline::frame_loop::Cancelled;
use crate::export::pipeline::frame_loop::{self, Job};
use crate::export::remap::TimeMap;
use crate::export::render::{FrameRenderer, RenderMeta};
use crate::export::settings::{ExportSettings, Format};
use crate::export::types::Layout;
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use crate::sound::film::{film_sound, FilmClock, FilmSound};

// A GIF counts its delays in hundredths of a second, and players slow anything under two of them down.
const GIF_MAX_FPS: u64 = 50;

pub fn export(
    paths: &ProjectPaths,
    settings: ExportSettings,
    system: &dyn SystemPort,
    stop: &AtomicBool,
    on_progress: impl Fn(u8),
) -> Result<Vec<String>> {
    let (from, missed) = crate::objects::ahead::for_export(paths, stop, &on_progress);
    let on_progress = |p: u8| on_progress(from + (p as u32 * (100 - from as u32) / 100) as u8);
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
    let (film, silent) = added_sound(paths, &meta, &map, settings.format, out_fps);
    let (sound, mut warnings) = Sound {
        paths,
        format: settings.format,
        mic_shift_ms: shift(meta.tl.mic_ms) + meta.audio_offset_ms as i64,
        sys_shift_ms: shift(meta.tl.system_ms),
        mic_vol: meta.mic_volume,
        sys_vol: meta.sys_volume,
        out_dur_ms: plan.len() as u64 * 1000 / out_fps,
        segs: &audio_segs(&map, out_fps, trim_in_q),
        film: film.as_deref(),
    }
    .start()?;
    warnings.extend(silent);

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
    let job = Job {
        plan: &plan,
        spans: &spans,
        dec: ClipDecode::of(paths, &meta),
        clock: Clock {
            video_start: meta.video_start,
            out_fps,
        },
        want,
        from: 0,
        stop,
    };
    let mut pipes = Pipes::open(paths, &r, &meta, &job)?;

    let (export_start, total) = (std::time::Instant::now(), plan.len() as u64);
    let mut last_pct = u8::MAX;
    let (sent, timing) = frame_loop::run(
        &mut r,
        &mut pipes,
        &job,
        |_, _| (None, None),
        &encoder,
        |j| {
            let at = (j as u64 + 1, total);
            last_pct =
                exporter_report::tick_progress(at.0, at.1, last_pct, export_start, &on_progress);
        },
    )?;
    encoder.finish()?;
    let warning = pipes.close()?;
    if let Some(w) = &warning {
        eprintln!("[EXPORT] WARNING: {w} (webcam: {:?})", paths.webcam());
    }
    warnings.extend(warning);
    warnings.extend(missed);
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

// The sounds that were added to the film. A film without them is still a film, so a failure is only told.
fn added_sound(
    paths: &ProjectPaths,
    meta: &RenderMeta,
    map: &TimeMap,
    format: Format,
    fps: u64,
) -> (Option<PathBuf>, Option<String>) {
    let sounds = crate::edit::seed::load_or_seed(paths).sounds;
    if !format.supports_audio() || sounds.is_empty() {
        return (None, None);
    }
    let of = FilmSound {
        sounds: &sounds,
        clock: &FilmClock::of(map, fps),
        mic_shift_ms: audio_shift_ms(meta.tl.mic_ms, meta.video_start, 0)
            + meta.audio_offset_ms as i64,
        mic_volume: meta.mic_volume,
    };
    match film_sound(paths, &of) {
        Ok(file) => (file, None),
        Err(e) => (
            None,
            Some(format!("The added sounds are missing in the video. {e}")),
        ),
    }
}

#[path = "exporter_report.rs"]
mod exporter_report;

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
