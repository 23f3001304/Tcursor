use super::uniforms::Uniforms;
use crate::export::gpu::frame::FrameIn;
use crate::export::scene::{Panel, Scene};
use crate::export::types::{Camera, RectF};

const MOST: u32 = 4096;

// The window as a picture of its own: twice the recording's size where that is not too big, so a
// window that comes close stays as sharp as the flat one.
pub fn window_dims((w, h): (u32, u32), stills: usize) -> (u32, u32) {
    let (w, h) = (w.max(1), h.max(1));
    if stills == 0 && w.max(h) * 2 <= MOST {
        return (w * 2, h * 2);
    }
    let k = (MOST as f32 / w.max(h) as f32).min(1.0);
    let of = |v: u32| ((v as f32 * k).round() as u32).max(1);
    (of(w), of(h))
}

// The same scene with nothing but the window, which fills all of `dims`.
pub fn only_window(scene: &Scene, (w, h): (u32, u32)) -> (Scene, Camera) {
    let (w, h) = (w as f32, h as f32);
    let panel = |alpha| Panel {
        rect: RectF {
            x: 0.0,
            y: 0.0,
            w,
            h,
        },
        radius: 0.0,
        alpha,
        ring_px: 0.0,
        ring_color: [0; 3],
    };
    let scene = Scene {
        screen: panel(1.0),
        camera: panel(0.0),
        src: scene.src,
    };
    let cam = Camera {
        cx: w / 2.0,
        cy: h / 2.0,
        scale: 1.0,
    };
    (scene, cam)
}

pub fn window_numbers(f: &FrameIn, dims: (u32, u32)) -> Uniforms {
    let (scene, cam) = only_window(f.scene, dims);
    let alone = FrameIn {
        scene: &scene,
        cam,
        webcam: None,
        looks: None,
        ..*f
    };
    Uniforms::of(&alone, dims.0, dims.1)
}

// The webcam's whole picture on a layer of the window's size, for drawings that show the speaker.
pub fn face_numbers(f: &FrameIn, dims: (u32, u32)) -> Option<Uniforms> {
    let cam = f.webcam?;
    let scene = Scene {
        src: RectF {
            x: 0.0,
            y: 0.0,
            w: cam.w as f32,
            h: cam.h as f32,
        },
        ..f.scene.clone()
    };
    let one = FrameIn {
        screen: cam,
        clip: None,
        span: None,
        scene: &scene,
        light: [f.light[1]; 2],
        ..*f
    };
    Some(window_numbers(&one, dims))
}
