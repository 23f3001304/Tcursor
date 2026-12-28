use super::{edit, newest, span, Args, Facts, Ops, NEW};
use crate::edit::ops::api::EditOp;
use serde_json::{json, Value};

fn ms(secs: Option<f32>) -> Option<u32> {
    secs.map(|s| (s * 1000.0).round() as u32)
}

pub const FEELS: [&str; 3] = ["calm", "quick", "slow"];

const DRIFT: &str = "cubic(0.2,0.6,0.6,1)";
const RESTS: f32 = 0.6;

// How a feeling moves: seconds in, seconds out, and the curve of both.
fn feel(a: &Args, span_ms: u32) -> (f32, f32, &'static str) {
    let (into, out, curve) = match a.text("feel").as_deref() {
        Some("quick") => (0.5, 0.5, "cubic(0.4,0,0.1,1)"),
        Some("slow") => {
            let out = 0.7f32;
            let most = (span_ms as f32 / 1000.0 - out).clamp(0.1, 4.0);
            (most, out, DRIFT)
        }
        _ => (0.9, 0.8, "cubic(0.55,0,0.1,1)"),
    };
    // In a short stay both ways are quicker, so that it still rests in between.
    let rest = if curve == DRIFT { 0.0 } else { RESTS };
    let fits = ((span_ms as f32 / 1000.0 - rest) / (into + out)).clamp(0.3, 1.0);
    (into * fits, out * fits, curve)
}

fn aim(a: &Args, f: &Facts) -> Result<(Option<f32>, Value), String> {
    let (scale, at) = (a.num("scale"), a.get::<[f32; 2]>("at"));
    if a.has("on") {
        if scale.is_some() || at.is_some() {
            return Err(
                "\"on\" works out how close and where. Leave \"scale\" and \"at\" out".into(),
            );
        }
        let shot = f.shot.as_ref().ok_or(
            "this part fills nearly the whole picture, so a zoom shows nothing better. Stay wide there, or take one thing inside it",
        )?;
        let [x, y] = shot.at;
        return Ok((Some(shot.scale), json!({"fixed": {"x": x, "y": y}})));
    }
    let target = match at {
        Some([x, y]) => json!({"fixed": {"x": x, "y": y}}),
        None if a.get("follow") == Some(true) => json!("cursor"),
        None => Value::Null,
    };
    Ok((scale, target))
}

pub fn zoom(a: &Args, f: &Facts) -> Ops {
    let (start, end) = span(a)?;
    f.recorded(
        (start, end),
        "there is nothing to zoom into. Let the camera of a graphic move: `view`",
    )?;
    let (scale, target) = aim(a, f)?;
    let scale = scale.ok_or("a zoom needs \"on\", the box of the thing to show")?;
    if target.is_null() {
        return Err(
            "say where: \"on\" with a box, \"at\" with a place, or \"follow\": true".into(),
        );
    }
    let (into, out, curve) = feel(a, end - start);
    let (into, out) = (
        a.num("move_in").unwrap_or(into),
        a.num("move_out").unwrap_or(out),
    );
    if (into + out) * 1000.0 > (end - start) as f32 {
        return Err(format!(
            "this zoom is too short to move in and out again. Make it at least {:.1} s long",
            into + out + 1.0
        ));
    }
    let first = EditOp::AddZoomFull {
        at_ms: start,
        dur_ms: end - start,
        scale,
    };
    let rest = edit(json!({
        "op": "update_zoom", "id": NEW, "target": target, "zoom_in_ms": ms(Some(into)),
        "zoom_out_ms": ms(Some(out)), "layer": a.get::<u32>("layer"), "easing": curve,
    }));
    newest(rest, first)
}

pub fn zoom_change(a: &Args, id: &str, f: &Facts) -> Result<EditOp, String> {
    let (scale, target) = aim(a, f)?;
    let (into, out, curve) = match a.has("feel") {
        true => {
            let was = f.doc.zooms.iter().find(|z| z.id == id);
            let was = was.map_or((0, 0), |z| (z.start_ms, z.end_ms));
            let (from, to) = (a.ms("from").unwrap_or(was.0), a.ms("to").unwrap_or(was.1));
            let (i, o, c) = feel(a, to.saturating_sub(from));
            (Some(i), Some(o), Some(c))
        }
        false => (None, None, None),
    };
    edit(json!({
        "op": "update_zoom", "id": id, "start_ms": a.ms("from"), "end_ms": a.ms("to"),
        "scale": scale, "target": target, "zoom_in_ms": ms(a.num("move_in").or(into)),
        "zoom_out_ms": ms(a.num("move_out").or(out)), "layer": a.get::<u32>("layer"),
        "easing": curve,
    }))
}

pub fn layout(a: &Args, f: &Facts) -> Ops {
    let (at_ms, end) = span(a)?;
    f.recorded(
        (at_ms, end),
        "it has no layout. A graphic can show the webcam: the picture \"@cam\"",
    )?;
    Ok(vec![EditOp::AddLayoutSeg {
        at_ms,
        dur_ms: end - at_ms,
        layout: a.text("layout").unwrap_or_default(),
        transition_out_ms: None,
        easing_out: None,
    }])
}

pub fn layout_change(a: &Args, id: &str) -> Result<EditOp, String> {
    edit(json!({
        "op": "update_layout_seg", "id": id, "start_ms": a.ms("from"), "end_ms": a.ms("to"),
        "layout": a.text("layout"),
    }))
}

pub fn camera(a: &Args) -> Ops {
    let [x, y] = a.get("spot").unwrap_or([0.5, 0.5]);
    Ok(vec![EditOp::AddCameraMove {
        t_ms: a.ms("at").unwrap_or(0),
        x,
        y,
        size: a.num("size").unwrap_or(0.25),
        shape: a.text("shape"),
        roundness: None,
    }])
}

pub fn camera_change(a: &Args, id: &str) -> Result<EditOp, String> {
    let spot: Option<[f32; 2]> = a.get("spot");
    edit(json!({
        "op": "update_camera_move", "id": id, "t_ms": a.ms("at"), "x": spot.map(|s| s[0]),
        "y": spot.map(|s| s[1]), "size": a.num("size"), "shape": a.text("shape"),
    }))
}
