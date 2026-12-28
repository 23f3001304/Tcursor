use crate::export::color::Matrix;
use crate::export::fx::fx_state::FxState;
use crate::export::gpu::engine::readback::Pending;
use crate::export::gpu::layer::Layer;
use crate::export::looks::plan::Plan;
use crate::export::scene::Scene;
use crate::export::types::{Camera, RectF};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Nv12<'a> {
    pub px: &'a [u8],
    pub w: u32,
    pub h: u32,
    pub matrix: Matrix,
}

#[derive(Clone, Copy)]
pub struct Outgoing<'a> {
    pub px: &'a [u8],
    pub shown: RectF,
    pub live: f32,
}

// The shape of an object at one moment.
#[derive(Clone, Debug)]
pub enum Form {
    // A box with round corners: x, y, width and height as shares of the picture, and the corner in pixels of a
    // picture 1080 high.
    Box {
        rect: [f32; 4],
        round: f32,
    },
    // How much of it there is at each point. `key` changes with the points.
    Sheet {
        key: (u64, u32),
        size: (u32, u32),
        px: Arc<Vec<u8>>,
    },
}

#[derive(Clone, Debug)]
pub struct ShapeIn {
    pub form: Form,
    // How far it has come: an object fades in and out at the ends of the time it is there.
    pub there: f32,
}

// A moment of the recording that a look shows beside the live window. `key` changes with the pixels.
#[derive(Clone)]
pub struct Still {
    pub key: (u32, u64),
    pub px: Arc<Vec<u8>>,
}

#[derive(Clone, Copy)]
pub struct LooksIn<'a> {
    pub plan: &'a Plan,
    // The clip's own effects a second time, placed on the window's picture.
    pub on_window: &'a [FxState],
    // What lies over everything: the grade.
    pub after: &'a [FxState],
    pub stills: &'a [Still],
    // The shapes of the plan's objects, in its order. None for one that is not there now.
    pub shapes: &'a [Option<ShapeIn>],
    // The same for the plan's cut-outs.
    pub cuts: &'a [Option<ShapeIn>],
}

#[derive(Clone, Copy)]
pub struct FrameIn<'a> {
    pub screen: Nv12<'a>,
    pub clip: Option<Outgoing<'a>>,
    pub span: Option<Outgoing<'a>>,
    pub webcam: Option<Nv12<'a>>,
    pub cam: Camera,
    pub bg: &'a [u8],
    pub bg_rev: u64,
    pub scene: &'a Scene,
    // How bright the window and the webcam are.
    pub light: [f32; 2],
    pub fx: &'a [FxState],
    pub layers: [&'a Layer; 2],
    pub looks: Option<LooksIn<'a>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixels {
    Bgra,
    Nv12,
}

impl Pixels {
    pub fn bytes(self, w: u32, h: u32) -> usize {
        let px = w as usize * h as usize;
        match self {
            Pixels::Bgra => px * 4,
            Pixels::Nv12 => px * 3 / 2,
        }
    }
}

pub enum Rendered {
    Ready(Vec<u8>),
    Gpu(Pending),
}

impl Rendered {
    pub fn read<T>(self, f: impl FnOnce(&[u8]) -> T) -> anyhow::Result<T> {
        match self {
            Rendered::Ready(px) => Ok(f(&px)),
            Rendered::Gpu(p) => p.read(f),
        }
    }

    pub fn into_vec(self) -> anyhow::Result<Vec<u8>> {
        match self {
            Rendered::Ready(px) => Ok(px),
            Rendered::Gpu(p) => p.read(<[u8]>::to_vec),
        }
    }
}

pub trait FrameEngine: Send {
    fn render(&mut self, f: &FrameIn, want: Pixels) -> anyhow::Result<Rendered>;

    // Keeps this picture as the one the next change-over leaves.
    fn hold(&mut self, _f: &FrameIn) -> anyhow::Result<()> {
        Ok(())
    }

    // Draws a picture that nobody sees, for effects that look back at it later.
    fn glance(&mut self, _f: &FrameIn) -> anyhow::Result<()> {
        Ok(())
    }

    fn forget_pasts(&mut self) {}
}

pub fn select_engine(ow: u32, oh: u32) -> Box<dyn FrameEngine> {
    match super::engine::GpuEngine::new(ow, oh) {
        Some(e) => Box::new(e),
        None => Box::new(super::cpu::CpuEngine::new(ow, oh)),
    }
}

pub fn cover_rect(src: (u32, u32), panel: (f32, f32)) -> RectF {
    let (sw, sh) = (src.0.max(1) as f32, src.1.max(1) as f32);
    let (have, want) = (sw / sh, panel.0.max(0.001) / panel.1.max(0.001));
    let (w, h) = match have > want {
        true => (sh * want, sh),
        false => (sw, sw / want),
    };
    RectF {
        x: (sw - w) / 2.0,
        y: (sh - h) / 2.0,
        w,
        h,
    }
}
