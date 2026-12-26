use super::*;
use crate::actions::model::LayoutId;
use crate::edit::model::CameraMove;
use crate::export::camera::CameraSim;
use crate::export::types::{Easing, FramePoint, ZoomConfig};
use crate::settings::appearance::{layout_for, overlay_for, AppearanceSettings};

const OW: u32 = 1920;
const OH: u32 = 1080;

fn preset(id: LayoutId) -> Scene {
    let app = AppearanceSettings::default();
    let ma = app.for_id(id);
    crate::export::scene::resolve(
        id,
        &layout_for(ma, OW, OH),
        &overlay_for(ma, OW, OH, true),
        OW,
        OH,
    )
}

fn zoomed(start: u32, end: u32, scale: f32, layer: u32, act: Option<CamZoomAction>) -> ZoomRegion {
    ZoomRegion {
        start_ms: start,
        end_ms: end,
        zoom_in_ms: 350,
        zoom_out_ms: 450,
        target_scale: scale,
        anchor: FramePoint { x: 960.0, y: 540.0 },
        easing: Easing::Smooth,
        easing_out: Easing::Smooth,
        layer,
        cam_action: act,
        follow_cursor: false,
    }
}

fn half() -> ZoomSettings {
    ZoomSettings {
        camera_shrink: true,
        camera_shrink_min: 0.5,
        ..Default::default()
    }
}

fn track(regions: &[ZoomRegion], moves: &[CameraMove]) -> Vec<Panel> {
    let scene = preset(LayoutId::Screen);
    let moves = CameraMoveTrack::from_doc(moves);
    let (zoom, cfg) = (half(), ZoomConfig::default());
    let mut sim = CameraSim::new(OW, OH);
    (0..600)
        .map(|j| {
            let t = j * 1000 / 60;
            let at = FramePoint { x: 960.0, y: 540.0 };
            let cam = sim.step(t, 1000.0 / 60.0, at, regions, &cfg);
            let (ow, oh) = (OW as f32, OH as f32);
            posed_camera(&scene, &moves, regions, &zoom, t, cam.scale, ow, oh)
        })
        .collect()
}

fn smooth(name: &str, panels: &[Panel]) {
    for (j, w) in panels.windows(2).enumerate() {
        let (a, b) = (&w[0], &w[1]);
        let size = (a.rect.w - b.rect.w).abs();
        let fade = (a.alpha - b.alpha).abs();
        let t = (j + 1) * 1000 / 60;
        assert!(
            size < 16.0,
            "{name}: the webcam jumps {size:.0} px at {t} ms"
        );
        assert!(
            fade < 0.12,
            "{name}: the webcam pops by {fade:.2} at {t} ms"
        );
    }
}

#[test]
fn a_zoom_on_top_of_another_never_pops_the_webcam() {
    let under = zoomed(1000, 8000, 1.5, 0, None);
    let deeper = zoomed(3000, 5000, 3.0, 1, None);
    smooth("deeper", &track(&[under, deeper], &[]));
    let hidden = zoomed(1000, 8000, 2.0, 0, Some(CamZoomAction::Hide));
    let shown = zoomed(3000, 5000, 2.0, 1, Some(CamZoomAction::Stay));
    let both = track(&[hidden, shown], &[]);
    smooth("hidden, then shown", &both);
    assert!(both[150].alpha < 0.01 && both[250].alpha > 0.99 && both[400].alpha < 0.01);
}

#[test]
fn a_moved_webcam_is_picked_up_and_put_down_where_the_zoom_has_it() {
    let at = CameraMove {
        id: "m0".into(),
        t_ms: 4000,
        x: 0.8,
        y: 0.2,
        size: 0.2,
        ..serde_json::from_str(r#"{"id":"","t_ms":0,"x":0.0,"y":0.0,"size":0.0}"#).unwrap()
    };
    for act in [None, Some(CamZoomAction::Hide)] {
        let panels = track(&[zoomed(1000, 8000, 2.0, 0, act)], &[at.clone()]);
        smooth("moved", &panels);
        let on = &panels[240];
        assert!((on.alpha - 1.0).abs() < 1e-3, "a moved webcam is shown");
        assert!((on.rect.h - 216.0).abs() < 1.0, "at the size it was given");
    }
}

#[test]
fn a_webcam_growing_past_the_screen_lets_go_of_the_zoom_gradually() {
    let (from, to) = (preset(LayoutId::Screen), preset(LayoutId::Camera));
    let regions = [zoomed(0, 9000, 2.0, 0, None)];
    let widths: Vec<f32> = (0..=60)
        .map(|i| {
            let scene = Scene::lerp(&from, &to, i as f32 / 60.0);
            acted_camera(&scene, &regions, &half(), 4000, 2.0).rect.w
        })
        .collect();
    for (i, w) in widths.windows(2).enumerate() {
        let d = (w[1] - w[0]).abs();
        assert!(d < 120.0, "step {i}: {} -> {}", w[0], w[1]);
    }
    assert_eq!(widths[0], from.camera.rect.w * 0.5);
    assert_eq!(widths[60], to.camera.rect.w);
}

#[test]
fn the_zoom_eases_off_as_the_screen_fades_away() {
    let cam = Camera {
        cx: 700.0,
        cy: 400.0,
        scale: 2.0,
    };
    let at = |a: f32| shown_zoom(cam, a, OW as f32, OH as f32);
    assert_eq!((at(1.0).cx, at(1.0).cy, at(1.0).scale), (700.0, 400.0, 2.0));
    assert_eq!((at(0.0).cx, at(0.0).cy, at(0.0).scale), (960.0, 540.0, 1.0));
    for i in 0..100 {
        let (a, b) = (at(i as f32 / 100.0), at((i + 1) as f32 / 100.0));
        assert!((a.scale - b.scale).abs() < 0.02, "jumps at {i}%");
        let half_w = OW as f32 / (2.0 * b.scale);
        assert!(b.cx >= half_w - 0.01 && b.cx <= OW as f32 - half_w + 0.01);
    }
}
