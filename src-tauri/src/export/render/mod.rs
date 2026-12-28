use crate::actions::model::ActionEvent;
use crate::events::model::EventLog;
use crate::export::camera::{moves::CameraMoveTrack, CameraSim};
use crate::export::color::Matrix;
use crate::export::cursor::Cursor;
use crate::export::fx::fx_state;
use crate::export::gpu::frame::{select_engine, FrameEngine};
use crate::export::gpu::layer::Layer;
use crate::export::pipeline::probe::probe_video;
use crate::export::pipeline::timeline::build_timeline;
use crate::export::render::bg::build_bg;
use crate::export::render::render_edit::EditState;
use crate::export::{
    settings::Resolution,
    types::{Layout, ZoomConfig, ZoomRegion},
};
use crate::ports::system::SystemPort;
use crate::session::paths::ProjectPaths;
use crate::settings::model::Settings;
use anyhow::{Context, Result};
mod meta;
pub use composite::Shot;
pub(crate) use meta::{even_screen, webcam_size};
pub use meta::{FramePose, RenderMeta};

pub const OUT_FPS: u64 = 60;

pub const OUT_STEP_MS: f32 = 1000.0 / OUT_FPS as f32;

pub struct FrameRenderer {
    settings: Settings,
    cfg: ZoomConfig,
    layout: Layout,
    track: spans::SpanTrack,
    veils: [Vec<u8>; 3],
    cam_moves: CameraMoveTrack,
    regions: Vec<ZoomRegion>,
    frame_regions: Vec<ZoomRegion>,
    bg: Vec<u8>,
    bg_rev: u64,
    engine: Box<dyn FrameEngine>,
    words: words::Words,
    words_layer: Layer,
    pointer: crate::export::cursor::stamp::Canvas,
    pointer_layer: Layer,
    matrix: Matrix,
    webcam: (u32, u32, Matrix),
    sim: CameraSim,
    spot_sim: fx_state::SpotlightSim,
    cursor: Cursor,
    cprep: Option<crate::export::cursor::cursorset::CursorPrep>,
    trail: crate::export::cursor::draw::trail::Trail,
    captured: Option<crate::export::cursor::captured::CapturedCursors>,
    actions: Vec<ActionEvent>,
    effects: Vec<crate::edit::model::EffectRegion>,
    captions: Vec<crate::edit::captions::Caption>,
    texts: Vec<crate::edit::text::TextItem>,
    has_webcam: bool,
    os_cursor_in_video: bool,
    sw: u32,
    sh: u32,
    events_ms: u64,
    video_start: u64,
    map: crate::export::remap::TimeMap,
    clip_mix: clipmix::ClipMixTrack,
    full_dur_ms: u32,
    grade: Option<crate::export::grade::GradeParams>,
    looks: looks::LookState,
}

impl FrameRenderer {
    pub fn new(
        paths: &ProjectPaths,
        layout: Layout,
        fps: u32,
        resolution: Resolution,
        preview_cap: Option<u32>,
        system: &dyn SystemPort,
    ) -> Result<(Self, RenderMeta)> {
        let doc = crate::edit::seed::load_or_seed(paths);
        Self::for_doc(paths, &doc, layout, fps, resolution, preview_cap, system)
    }

    pub fn for_doc(
        paths: &ProjectPaths,
        doc: &crate::edit::model::EditDoc,
        layout: Layout,
        fps: u32,
        resolution: Resolution,
        preview_cap: Option<u32>,
        system: &dyn SystemPort,
    ) -> Result<(Self, RenderMeta)> {
        let log = EventLog::load(&paths.events()).context("load events.json")?;
        let video = probe_video(&paths.video())?;
        let (sw, sh, screen_crop) = meta::even_screen(video.w, video.h);
        let mut layout = layout;
        layout.resolve(doc.aspect, resolution, sw, sh, preview_cap);
        let actions = crate::actions::model::ActionLog::load(&paths.actions())
            .map(|a| a.actions)
            .unwrap_or_default();
        let tl = build_timeline(paths, &log, fps);
        let video_start = tl.frames[0];
        let video_end = (*tl.frames.last().unwrap_or(&video_start)).max(video_start + 1);
        let full_dur_ms = (video_end - video_start) as u32;
        let es = EditState::of(
            paths,
            doc,
            &actions,
            &layout,
            sw,
            sh,
            tl.events_ms as i64 - video_start as i64,
            video_start,
            full_dur_ms,
        );
        let screen_bytes = (sw as usize * sh as usize) * 3 / 2;
        let has_webcam = paths.webcam().exists();
        let probe_webcam = || {
            has_webcam
                .then(|| probe_video(&paths.webcam()).ok())
                .flatten()
                .map(|v| meta::webcam_size(&v))
                .unwrap_or((2, 2, Matrix::default()))
        };
        let events_ms = tl.events_ms;
        let audio_offset_ms = es.settings.audio_offset_ms;
        let (out_w, out_h) = (layout.out_w, layout.out_h);
        let dark =
            crate::settings::theme::resolve_dark(es.settings.ui.theme, system.os_prefers_dark());
        let os_cur = crate::settings::store::os_cursor_in_video(paths);
        let load_cursors = || {
            let track = crate::events::track::cursortype::CursorTrack::load(&paths.cursor());
            let style = &es.settings.cursor;
            (
                crate::export::cursor::cursorset::prep(style, &log.events, track, dark, os_cur),
                crate::export::cursor::captured::CapturedCursors::load(paths),
            )
        };
        let ((bg, webcam), (engine, (cprep, captured))) = rayon::join(
            || {
                rayon::join(
                    || build_bg(paths, &es.settings.background, out_w, out_h),
                    probe_webcam,
                )
            },
            || rayon::join(|| select_engine(out_w, out_h), load_cursors),
        );
        let (sim, spot_sim) = (CameraSim::new(out_w, out_h), fx_state::SpotlightSim::new());
        let mut cursor = Cursor::new(
            log.events,
            log.screen,
            es.settings.cursor.smoothness_at(os_cur),
        );
        cursor.set_idealize(es.settings.cursor.idealize_at(os_cur));
        cursor.set_tilt(es.settings.cursor.tilt_at(os_cur));
        let meta = RenderMeta {
            tl,
            video_start,
            video_end,
            out_w,
            out_h,
            sw,
            sh,
            screen_bytes,
            screen_crop,
            webcam_w: webcam.0,
            webcam_h: webcam.1,
            audio_offset_ms,
            trim: doc.trim,
            mic_volume: es.settings.audio_mic_volume,
            sys_volume: es.settings.audio_sys_volume,
        };
        Ok((
            Self {
                settings: es.settings,
                cfg: es.cfg,
                layout,
                track: es.track,
                veils: Default::default(),
                cam_moves: es.cam_moves,
                regions: es.regions,
                frame_regions: Vec::new(),
                bg,
                bg_rev: 0,
                engine,
                words: Default::default(),
                words_layer: Layer::new(out_w, out_h),
                pointer: Default::default(),
                pointer_layer: Layer::new(out_w, out_h),
                matrix: video.matrix,
                webcam,
                sim,
                spot_sim,
                cursor,
                cprep,
                trail: Default::default(),
                captured,
                actions,
                effects: es.effects,
                captions: es.captions,
                texts: es.texts,
                has_webcam,
                os_cursor_in_video: os_cur,
                sw,
                sh,
                events_ms,
                video_start,
                map: es.map,
                clip_mix: es.clip_mix,
                full_dur_ms,
                grade: es.grade,
                looks: {
                    let mut own = looks::LookState::new(es.looks);
                    own.stills.masks = es.still_masks;
                    own.shapes = looks::shapes::Shapes::new(paths, full_dur_ms, es.objects);
                    own.stills.film = looks::stills::Film {
                        path: paths.video(),
                        crop: screen_crop,
                        dims: (sw, sh),
                    };
                    own
                },
            },
            meta,
        ))
    }
}

mod accessors;
mod composite;
mod fx_step;
mod step;
mod words;

pub mod bg;
pub mod clipmix;
pub mod fromedit;
pub mod looks;
pub mod render_edit;

pub mod screen_mix;
pub mod spans;
