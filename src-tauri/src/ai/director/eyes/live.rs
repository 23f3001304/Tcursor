use super::shapes::Shapes;
use super::{Eyes, Frame};
use crate::ai::screen::Area;
use crate::edit::model::EditDoc;
use crate::edit::object::Object;
use crate::export::pipeline::probe::probe_video;
use crate::export::preview::draft::DraftView;
use crate::objects::find::Glimpse;
use crate::objects::job::{self, Bench};
use crate::objects::watch::Watch;
use crate::ports::words::Word;
use crate::process::proc::ffcmd_bg;
use crate::session::paths::ProjectPaths;
use std::io::Read;
use std::process::Stdio;

// Wide enough to read the text of a normal screen, also when a part of it is cropped out.
const LONG_EDGE: u32 = 1920;
// The pictures of a whole film only have to show that something changed.
const SMALL: u32 = 640;
const SMALLEST: u32 = 480;

pub struct LiveEyes {
    paths: ProjectPaths,
    size: Option<(u32, u32)>,
    view: Option<DraftView>,
    shapes: Shapes,
}

impl LiveEyes {
    pub fn new(paths: &ProjectPaths) -> Self {
        Self {
            paths: ProjectPaths {
                folder: paths.folder.clone(),
            },
            size: None,
            view: None,
            shapes: Shapes::default(),
        }
    }

    fn size(&mut self) -> Result<(u32, u32), String> {
        if self.size.is_none() {
            let v = probe_video(&self.paths.video()).map_err(|e| e.to_string())?;
            let k = (LONG_EDGE as f32 / v.w.max(v.h).max(1) as f32).min(1.0);
            let even = |n: u32| (((n as f32 * k) as u32) & !1).max(2);
            self.size = Some((even(v.w), even(v.h)));
        }
        Ok(self.size.unwrap_or((2, 2)))
    }

    fn open(&self, doc: &EditDoc, long_edge: u32) -> Result<DraftView, String> {
        let platform = crate::platform::current();
        let system = platform.system.as_ref();
        DraftView::open(&self.paths, doc, long_edge, system).map_err(|e| e.to_string())
    }

    fn view(&mut self, doc: &EditDoc) -> Result<&mut DraftView, String> {
        if !self.view.as_ref().is_some_and(|v| v.fits(doc)) {
            self.view = Some(self.open(doc, LONG_EDGE)?);
        }
        let view = self.view.as_mut().ok_or("no picture there")?;
        view.show(doc);
        Ok(view)
    }
}

fn frame(paths: &ProjectPaths, at_ms: u32, (w, h): (u32, u32)) -> Result<Vec<u8>, String> {
    let out = ffcmd_bg("ffmpeg")
        .args(["-v", "error", "-ss"])
        .arg(format!("{:.3}", at_ms as f64 / 1000.0))
        .arg("-i")
        .arg(paths.video())
        .args(["-frames:v", "1", "-vf"])
        .arg(format!("scale={w}:{h}"))
        .args(["-f", "rawvideo", "-pix_fmt", "bgra", "-"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    Ok(out.stdout)
}

fn at(paths: &ProjectPaths, at_ms: u32, (w, h): (u32, u32)) -> Result<Frame, String> {
    // A film often ends a little before its recording does.
    for back in [0, 200, 1_000] {
        let px = frame(paths, at_ms.saturating_sub(back), (w, h))?;
        if px.len() == (w * h * 4) as usize {
            return Ok(Frame { w, h, px });
        }
    }
    Err("there is no picture at that moment".into())
}

impl Eyes for LiveEyes {
    fn recording(&mut self, at_ms: u32) -> Result<Frame, String> {
        let size = self.size()?;
        at(&self.paths, at_ms, size)
    }

    fn recordings(&mut self, at_ms: &[u32]) -> Vec<Result<Frame, String>> {
        use rayon::prelude::*;
        let Ok(size) = self.size() else {
            return Vec::new();
        };
        let paths = &self.paths;
        at_ms.par_iter().map(|&t| at(paths, t, size)).collect()
    }

    fn film(&mut self, step_ms: u32, each: &mut dyn FnMut(u32, Frame)) {
        let Ok((w, h)) = self.size() else { return };
        let k = SMALL as f32 / w.max(h) as f32;
        let even = |n: u32| (((n as f32 * k) as u32) & !1).max(2);
        let (w, h) = (even(w), even(h));
        let video = self.paths.video();
        let Ok(mut run) = ffcmd_bg("ffmpeg")
            .args(["-v", "error", "-i"])
            .arg(video)
            .arg("-vf")
            .arg(format!(
                "fps=1000/{step_ms}:round=up,scale={w}:{h}:flags=area"
            ))
            .args(["-f", "rawvideo", "-pix_fmt", "bgra", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        else {
            return;
        };
        if let Some(mut out) = run.stdout.take() {
            let mut px = vec![0u8; (w * h * 4) as usize];
            let mut at = 0;
            while out.read_exact(&mut px).is_ok() {
                each(
                    at,
                    Frame {
                        w,
                        h,
                        px: px.clone(),
                    },
                );
                at += step_ms;
            }
        }
        let _ = run.wait();
    }

    fn finished(&mut self, doc: &EditDoc, at_ms: &[u32], each: &mut dyn FnMut(u32, Frame)) {
        let Ok(mut view) = self.open(doc, SMALLEST) else {
            return;
        };
        let (w, h) = view.size();
        for &at in at_ms {
            if let Ok(px) = view.frame(at) {
                each(at, Frame { w, h, px });
            }
        }
    }

    fn read(&self, f: &Frame) -> Vec<Vec<Word>> {
        crate::platform::read_words(&f.px, f.w, f.h)
    }

    fn window(&mut self, doc: &EditDoc, out_ms: u32) -> Option<Area> {
        Some(Area::of(self.view(doc).ok()?.window(out_ms)))
    }

    fn object(&mut self, o: &Object, corners: bool) -> Result<Glimpse, String> {
        job::glimpse(
            &Bench::of_user(),
            &self.paths,
            o,
            corners,
            &Watch::default(),
        )
    }

    fn follow(&mut self, all: &[Object]) {
        self.shapes.want(Bench::of_user(), &self.paths, all);
    }

    fn missed(&mut self) -> Vec<String> {
        self.shapes.missed()
    }

    fn draft(&mut self, doc: &EditDoc, out_ms: u32) -> Result<Frame, String> {
        self.follow(&doc.objects);
        self.shapes.wait();
        let view = self.view(doc)?;
        let (w, h) = view.size();
        let px = view.frame(out_ms).map_err(|e| e.to_string())?;
        Ok(Frame { w, h, px })
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
