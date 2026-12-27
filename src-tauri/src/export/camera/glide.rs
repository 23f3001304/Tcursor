use crate::export::types::Camera;

// How far the camera steps back on a long way from one place to another. 0 never does, 2 a lot.
const RHO: f64 = 1.2;

// The way from one framing to another as somebody would film it: everything keeps growing at one pace, the
// goal comes straight towards its place, and on a long way the camera steps back a little to show where it
// goes. After van Wijk and Nuij, "Smooth and efficient zooming and panning", 2003.
//
// Blending the middle and the size each on its own, as an ordinary mix would, lets the goal drift away
// first whenever the zoom is larger than 2.
pub fn glide(from: Camera, to: Camera, e: f32, frame_w: f32) -> Camera {
    if e == 0.0 || e == 1.0 {
        return if e == 0.0 { from } else { to };
    }
    let e = e as f64;
    let wide = |c: Camera| frame_w as f64 / c.scale.max(0.01) as f64;
    let (w0, w1) = (wide(from), wide(to));
    let (dx, dy) = ((to.cx - from.cx) as f64, (to.cy - from.cy) as f64);
    let d = dx.hypot(dy);
    let (share, w) = if d < w0.min(w1) * 1e-3 {
        (e, w0 * (w1 / w0).powf(e))
    } else {
        let rho2 = RHO * RHO;
        let side = |w: f64, sign: f64| {
            let b = (w1 * w1 - w0 * w0 + sign * rho2 * rho2 * d * d) / (2.0 * w * rho2 * d);
            -b.asinh()
        };
        let (r0, r1) = (side(w0, 1.0), side(w1, -1.0));
        let r = r0 + e * (r1 - r0);
        let gone = w0 / (rho2 * d) * (r0.cosh() * r.tanh() - r0.sinh());
        (gone, w0 * r0.cosh() / r.cosh())
    };
    Camera {
        cx: from.cx + (dx * share) as f32,
        cy: from.cy + (dy * share) as f32,
        scale: (frame_w as f64 / w) as f32,
    }
}

#[cfg(test)]
#[path = "glide_tests.rs"]
mod tests;
