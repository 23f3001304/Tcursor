use crate::export::color::{bgra_to_nv12, Matrix};
use crate::export::coordmap::full_src;
use crate::export::gpu::cpu::CpuEngine;
use crate::export::gpu::engine::GpuEngine;
use crate::export::gpu::frame::{FrameEngine, FrameIn, Nv12, Pixels};
use crate::export::gpu::layer::Layer;
use crate::export::scene::{Panel, Scene};
use crate::export::types::{Camera, RectF};

pub fn solid(w: u32, h: u32, px: [u8; 4]) -> Vec<u8> {
    px.repeat((w * h) as usize)
}

pub fn bands(w: u32, h: u32, colours: &[[u8; 4]]) -> Vec<u8> {
    let each = w as usize / colours.len();
    let row: Vec<u8> = (0..w as usize)
        .flat_map(|x| colours[(x / each).min(colours.len() - 1)])
        .collect();
    row.repeat(h as usize)
}

pub fn panel(x: f32, y: f32, w: f32, h: f32, alpha: f32) -> Panel {
    Panel {
        rect: RectF { x, y, w, h },
        radius: 0.0,
        alpha,
        ring_px: 0.0,
        ring_color: [0, 0, 0],
    }
}

pub fn nowhere() -> Panel {
    panel(0.0, 0.0, 0.0, 0.0, 0.0)
}

pub fn at(out: &[u8], ow: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * ow + x) * 4) as usize;
    [out[i], out[i + 1], out[i + 2], out[i + 3]]
}

pub struct Stage {
    pub dims: (u32, u32),
    pub screen: (Vec<u8>, u32, u32),
    pub webcam: Option<(Vec<u8>, u32, u32)>,
    pub bg: Vec<u8>,
    pub bg_rev: u64,
    pub scene: Scene,
    pub cam: Camera,
    pub layers: [Layer; 2],
}

impl Stage {
    pub fn new(ow: u32, oh: u32, bg: [u8; 4], screen: (Vec<u8>, u32, u32)) -> Self {
        let (px, w, h) = screen;
        Self {
            dims: (ow, oh),
            screen: (bgra_to_nv12(&px, w, h), w, h),
            webcam: None,
            bg: solid(ow, oh, bg),
            bg_rev: 0,
            scene: Scene {
                screen: nowhere(),
                camera: nowhere(),
                src: full_src(w, h),
            },
            cam: Camera {
                cx: ow as f32 / 2.0,
                cy: oh as f32 / 2.0,
                scale: 1.0,
            },
            layers: [Layer::new(ow, oh), Layer::new(ow, oh)],
        }
    }

    pub fn webcam(&mut self, bgra: &[u8], w: u32, h: u32) {
        self.webcam = Some((bgra_to_nv12(bgra, w, h), w, h));
    }

    pub fn frame(&self) -> FrameIn<'_> {
        FrameIn {
            screen: Nv12 {
                px: &self.screen.0,
                w: self.screen.1,
                h: self.screen.2,
                matrix: Matrix::Bt709,
            },
            clip: None,
            span: None,
            webcam: self.webcam.as_ref().map(|(px, w, h)| Nv12 {
                px,
                w: *w,
                h: *h,
                matrix: Matrix::Bt709,
            }),
            cam: self.cam,
            bg: &self.bg,
            bg_rev: self.bg_rev,
            scene: &self.scene,
            light: [1.0; 2],
            fx: &[],
            layers: [&self.layers[0], &self.layers[1]],
            looks: None,
        }
    }

    pub fn engines(&self) -> Vec<(&'static str, Box<dyn FrameEngine>)> {
        let (ow, oh) = self.dims;
        let mut all: Vec<(&str, Box<dyn FrameEngine>)> =
            vec![("cpu", Box::new(CpuEngine::new(ow, oh)))];
        if let Some(g) = GpuEngine::new(ow, oh) {
            all.push(("gpu", Box::new(g)));
        }
        all
    }

    pub fn shots(&self) -> Vec<(&'static str, Vec<u8>)> {
        self.engines()
            .into_iter()
            .map(|(name, mut e)| (name, shot(e.as_mut(), &self.frame(), Pixels::Bgra)))
            .collect()
    }
}

pub fn shot(e: &mut dyn FrameEngine, f: &FrameIn, want: Pixels) -> Vec<u8> {
    e.render(f, want)
        .and_then(|r| r.into_vec())
        .expect("a frame")
}
