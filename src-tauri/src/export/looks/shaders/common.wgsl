struct U {
  size: vec4f,            // width, height (px), time (s), how many looks share this pass
  knob: vec4f,            // strength, progress, a, b
  inv: array<vec4f, 3>,   // output px -> window units, a homography
  back: array<vec4f, 3>,  // the same for the back of the slab, or for the lifted card
  fall: array<vec4f, 3>,  // the same for the window's shadow
  wall: vec4f,            // centre x, y (uv), 1 / zoom, px per window unit
  look: vec4f,            // corner, sheen, where the sheen is, shadow
  shade: vec4f,           // shadow softness (units), slab, the window holds a shape (1), how far behind the shadow falls (px)
  cur: vec4f,             // the pointer: x, y (units), how much of the words is gone (0 to 1), shown (0 or 1)
  cur2: vec4f,            // how much darkness others have made already (0 to 1), how much brighter the words are (-1 to 1), where it was a moment ago (units)
  hits: array<vec4f, 4>,  // x, y (px), age (s) or -1, px per unit
  rect: vec4f,            // the part that matters, min and max (units)
  rect2: vec4f,           // corner, lift, blur (px), depth in focus
  tint: vec4f,
  move_: vec4f,           // what the camera did in one shutter: shift (px), scale, samples
  pts: array<vec4f, 40>,  // a drawn line: x, y (px), width, how far along. Or the looks that share this pass
  pose: array<vec4f, 3>,  // turn and place in space (px from the middle, z away from us)
  cards: array<vec4f, 8>, // parts of the window (units), or the parts that other looks keep bright
  lifts: array<vec4f, 8>, // for each part: how far up (units) or how bright (0 to 1), corner, where its edge starts and ends
  pics: vec4f,            // how many stills it has, the layer of this clip's window, no window (1), how far the eye is (px)
  opt: array<vec4f, 2>,   // the effect's own settings, in the order of the catalogue
  flip: vec4f,            // mirrored left-right, top-bottom (0 or 1), how dark the wallpaper is, how much of the effect shows
  tint2: vec4f,
  cam: vec4f,             // the zoom for shapes in space: how much, and the shift (px)
  win: vec4f,             // the window's size (units), how far the effect is in (0 to 1), its first still
  layer: vec4f,           // from window units to the picture the pointer is drawn on: scale, shift
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var wall_t: texture_2d<f32>;
@group(0) @binding(3) var apps: texture_2d_array<f32>;
@group(0) @binding(4) var hand_t: texture_2d<f32>;
@group(0) @binding(5) var blue_t: texture_2d<f32>;
@group(0) @binding(6) var past_t: texture_2d_array<f32>;

const TAU = 6.2831853;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, 1.0 - f32(i & 2u) * 2.0, 0.0, 1.0);
}
fn opt(i: i32) -> f32 { return u.opt[i / 4][i % 4]; }
// Finished words with their own opacity and brightness.
fn seen(w: vec4f) -> vec4f { return vec4f(w.rgb * (1.0 + u.cur2.y), w.a) * (1.0 - u.cur.z); }
fn turned_px(px: vec2f) -> vec2f { return mix(px, u.size.xy - px, u.flip.xy); }
// Five colours, dark to light: sunrise, ocean, forest, graphite, or made from the chosen colour.
fn pal(which: f32, i: i32) -> vec3f {
  var all = array<vec3f, 20>(vec3f(0.11, 0.23, 0.52), vec3f(0.16, 0.54, 0.80), vec3f(1.0, 0.36, 0.25), vec3f(1.0, 0.62, 0.32), vec3f(1.0, 0.87, 0.66),
    vec3f(0.03, 0.16, 0.34), vec3f(0.05, 0.36, 0.58), vec3f(0.10, 0.62, 0.74), vec3f(0.50, 0.85, 0.86), vec3f(0.90, 0.97, 0.95),
    vec3f(0.05, 0.20, 0.16), vec3f(0.10, 0.38, 0.27), vec3f(0.36, 0.58, 0.30), vec3f(0.78, 0.78, 0.40), vec3f(0.96, 0.93, 0.76),
    vec3f(0.10, 0.11, 0.13), vec3f(0.23, 0.25, 0.29), vec3f(0.43, 0.46, 0.51), vec3f(0.71, 0.74, 0.78), vec3f(0.95, 0.96, 0.97));
  if (which > 3.5) { var w = array<f32, 5>(0.30, 0.65, 1.0, 0.45, 0.14); let c = u.tint.rgb; if (i < 3) { return c * w[i]; } return mix(vec3f(1.0), c, w[i]); }
  return all[i32(which + 0.5) * 5 + i];
}
// On whole numbers, bit by bit: a sine of a large number is rounded differently from one cell to the
// next by some drivers, and noise made of it falls apart into squares. Steps of 1/256 swallow the
// rounding of the place itself, so a cell gets one value for all of its pixels and at every size.
fn hash(p: vec2f) -> f32 {
  var v = bitcast<vec2u>(vec2i(floor(p * 256.0 + 0.5))) * 1664525u + vec2u(1013904223u);
  v.x += v.y * 1664525u; v.y += v.x * 1664525u; v = v ^ (v >> vec2u(16u));
  v.x += v.y * 1664525u; v.y += v.x * 1664525u; v = v ^ (v >> vec2u(16u));
  return f32(v.x >> 8u) / 16777216.0;
}
fn noise(p: vec2f) -> f32 {
  let i = floor(p); let f = fract(p); let s = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2f(1, 0)), s.x), mix(hash(i + vec2f(0, 1)), hash(i + vec2f(1, 1)), s.x), s.y);
}
fn fbm(q: vec2f) -> f32 {
  var p = q; var v = 0.0; var a = 0.5;
  for (var i = 0; i < 4; i++) { v += a * noise(p); p = p * 2.03 + 7.1; a *= 0.5; }
  return v;
}
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn box(p: vec2f, half: vec2f, r: f32) -> f32 {
  let q = abs(p) - half + r;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
fn at(m: array<vec4f, 3>, px: vec2f) -> vec3f {
  let v = vec3f(px, 1.0);
  let q = vec3f(dot(m[0].xyz, v), dot(m[1].xyz, v), dot(m[2].xyz, v));
  return vec3f(q.xy / max(q.z, 1e-4), q.z);
}
fn erf2(x: vec2f) -> vec2f {
  let s = sign(x); let a = abs(x);
  var y = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
  y *= y;
  return s - s / (y * y);
}
// The shadow of a rounded box, softened by a Gaussian of `s`.
fn soft_box(p: vec2f, half: vec2f, r: f32, s: f32) -> f32 {
  let lo = p.y - half.y; let hi = p.y + half.y;
  let a = clamp(-3.0 * s, lo, hi); let b = clamp(3.0 * s, lo, hi);
  let st = (b - a) / 6.0;
  var y = a + st * 0.5; var v = 0.0;
  for (var i = 0; i < 6; i++) {
    let d = min(half.y - r - abs(p.y - y), 0.0);
    let c = half.x - r + sqrt(max(0.0, r * r - d * d));
    let e = 0.5 + 0.5 * erf2((p.x + vec2f(-c, c)) * (0.70710678 / s));
    v += (e.y - e.x) * exp(-y * y / (2.0 * s * s)) / (2.5066 * s) * st;
    y += st;
  }
  return v;
}
fn wall_at(uv: vec2f, k: f32) -> vec3f {
  let wd = vec2f(textureDimensions(wall_t));
  let c = textureSampleLevel(wall_t, samp, u.wall.xy + (uv - 0.5) * u.wall.z, max(log2(wd.x * u.wall.z / (u.size.x * k)), 0.0)).rgb;
  return c * mix(vec3f(1.0), vec3f(0.26, 0.30, 0.42), u.flip.z);
}
// A window that holds a shape is only there where the shape is: its picture has an alpha, and its
// colours are already multiplied by it.
fn whole(c: vec4f) -> vec4f { if (u.shade.z < 0.5) { return vec4f(c.rgb, 1.0); } return vec4f(c.rgb / max(c.a, 1e-3), c.a); }
fn pane(p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  return whole(textureSampleGrad(apps, samp, p / u.win.xy, i32(u.pics.y), dx / u.win.xy * 0.8, dy / u.win.xy * 0.8));
}
fn app(p: vec2f, dx: vec2f, dy: vec2f) -> vec3f {
  let c = pane(p, dx, dy); if (c.a > 0.999) { return c.rgb; }
  return mix(wall_at(p * u.layer.xy + u.layer.zw, 1.0), c.rgb, c.a);
}
fn screen(a: vec3f, b: vec3f) -> vec3f { return 1.0 - (1.0 - a) * (1.0 - clamp(b, vec3f(0.0), vec3f(1.0))); }
fn spin(v: vec2f, a: f32) -> vec2f { return vec2f(cos(a) * v.x - sin(a) * v.y, sin(a) * v.x + cos(a) * v.y); }
// How much of the window is at this place (0 to 1). None when the window is a shape of its own.
fn cover(px: vec2f) -> f32 {
  if (u.pics.z > 0.5) { return 0.0; }
  let p = at(u.inv, px); let q = at(u.inv, px + vec2f(1.0, 0.0)); if (p.z <= 0.0) { return 0.0; }
  return clamp(0.5 - box(p.xy - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x) / max(length(q.xy - p.xy), 1e-3), 0.0, 1.0);
}
// The whole picture without its effect: wallpaper, shadow, window. `k` is how much is magnified.
fn scene(px: vec2f, k: f32) -> vec3f {
  var col = wall_at(px / u.size.xy, k);
  if (u.pics.z > 0.5) { return col; }
  let c = u.win.xy * 0.5;
  let r = u.look.x;
  if (u.look.w > 0.0) {
    let s = at(u.fall, px);
    if (s.z > 0.0) {
      let wide = soft_box(s.xy - c, c, r, u.shade.x);
      let near = soft_box(s.xy - c - vec2f(0.0, -u.shade.x * 0.45), c, r, u.shade.x * 0.3);
      col = mix(col, col * vec3f(0.05, 0.08, 0.16), clamp(wide * u.look.w + near * u.look.w * 0.35, 0.0, 0.92));
    }
  }
  let e = 1.0 / k;
  let p = at(u.inv, px); let px1 = at(u.inv, px + vec2f(e, 0.0)); let py1 = at(u.inv, px + vec2f(0.0, e));
  if (p.z <= 0.0) { return col; }
  let dx = px1.xy - p.xy; let dy = py1.xy - p.xy;
  let fw = max(sqrt(dot(dx, dx) + dot(dy, dy)) * 0.75, 1e-3);
  let d = box(p.xy - c, c, r);
  if (u.shade.y > 0.0) {
    let b = at(u.back, px);
    for (var i = 5; i >= 1; i--) {
      let q = mix(p.xy, b.xy, f32(i) / 5.0);
      let dd = box(q - c, c, r);
      let lit = 0.30 + 0.45 * clamp(1.0 - q.y / u.win.xy.y, 0.0, 1.0);
      col = mix(col, vec3f(0.62, 0.70, 0.86) * lit, clamp(0.5 - dd / fw, 0.0, 1.0));
    }
  }
  let cover = clamp(0.5 - d / fw, 0.0, 1.0);
  if (cover > 0.0) {
    var w = app(p.xy, dx, dy);
    if (u.look.y > 0.0) {
      let l = dot(p.xy / u.win.xy - 0.5, normalize(vec2f(1.0, 0.62)));
      let band = exp(-pow((l - u.look.z) / 0.15, 2.0)) + 0.35 * exp(-pow((l - u.look.z - 0.33) / 0.05, 2.0));
      w *= 1.0 - u.look.y * vec3f(0.115, 0.095, 0.060) * (1.0 - min(band, 1.0)) * (0.55 + 0.45 * smoothstep(0.0, 0.8, abs(l - u.look.z)));
      w = 1.0 - (1.0 - w) * (1.0 - vec3f(1.0, 0.95, 0.86) * band * u.look.y * 0.34);
      w += vec3f(1.0, 0.97, 0.92) * exp(-pow((d + fw) / (fw * 1.3), 2.0)) * u.look.y * 0.8;
    }
    col = mix(col, w, cover);
  }
  return col;
}
