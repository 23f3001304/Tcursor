// The shape of an object, and what an effect does inside or around it.
@group(1) @binding(0) var s0: texture_2d<f32>;
@group(1) @binding(1) var s1: texture_2d<f32>;
@group(1) @binding(2) var s2: texture_2d<f32>;

// A spiral of places on a disc.
fn spot(i: i32, n: f32) -> vec2f { let a = f32(i) * 2.3999632; return vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / n); }

// The shape as it was found, softened by a Gaussian of `s` (px of the recording as if it were 1080 high).
fn blurred(p: vec2f, s: f32, one: f32) -> f32 {
  let size = u.rect2.zw; let lod = log2(max(max(one, s * 0.42) * f32(textureDimensions(s0).y) / size.y, 1.0));
  if (s * 0.5 < one) { return textureSampleLevel(s0, samp, p / size, lod).r; }
  var v = 0.0; var all = 0.0;
  for (var i = 0; i < 40; i++) { let o = spot(i, 40.0) * 2.4; let w = exp(-dot(o, o) * 0.5); v += w * textureSampleLevel(s0, samp, (p + o * s) / size, lod).r; all += w; }
  return v / all;
}
// A point at the edge of the panel or the window is mixed with what is behind that already. So nearly all of it goes to
// the side that has more of it, or dots would shine through there.
fn side(covered: f32) -> f32 { return smoothstep(0.25, 0.75, covered); }
fn ease(x: f32) -> f32 { let c = clamp(x, 0.0, 1.0); return c * c * (3.0 - 2.0 * c); }
// How far a place is from the edge of the object, for one that is a sheet of points: a blurred edge says that.
fn away(p: vec2f, s: f32, one: f32) -> f32 { let b = clamp(blurred(p, s, one), 0.0005, 0.9995); return -log(b / (1.0 - b)) / 1.7 * s; }
// Laid over the window's picture, or over the webcam's panel. rect: the box. rect2: how round it is, a box (1), the
// size of the recording. knob: soft, grow, how much of it there is, a panel (1). look: the panel's middle, half
// its size. tint: its corner, how much of it shows, how far around the object it reaches.
@fragment fn fs_lay(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let p = at(u.inv, pos.xy).xy; let one = length(at(u.inv, pos.xy + vec2f(1.0, 0.0)).xy - p); let soft = u.knob.x; let grow = u.knob.y; let reach = u.tint.z;
  var v = 0.0; var far = 0.0;
  if (u.rect2.y > 0.5) {
    let half = max((u.rect.zw - u.rect.xy) * 0.5 + grow, vec2f(0.0)); let round = max(u.rect2.x + max(grow, 0.0) * 0.8, 0.0);
    far = box(p - (u.rect.xy + u.rect.zw) * 0.5, half, min(round, min(half.x, half.y)));
    if (soft > one) { v = ease(0.5 - far / soft); } else { v = clamp(0.5 - far / one, 0.0, 1.0); }
    if (min(half.x, half.y) <= 0.0) { v = 0.0; far = 1e6; }
  } else {
    if (grow == 0.0) { v = blurred(p, soft * 0.4, one); } else { v = ease(0.5 + (grow - away(p, max(abs(grow) * 0.75, soft * 0.4), one)) / max(soft, one * 2.0)); }
    if (reach > 0.0) { far = away(p, reach * 0.42, one) - grow; }
  }
  if (reach > 0.0) { let k = clamp(1.0 - far / reach, 0.0, 1.0); v = k * k * (1.0 - v); }
  if (u.knob.w > 0.5) { v *= side(0.5 - box(pos.xy - u.look.xy, u.look.zw, u.tint.x)) * u.tint.y; }
  return vec4f(v * u.knob.z);
}
// The shape on the window, where the window lies flat.
@fragment fn fs_flat(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let c = cover(pos.xy); let p = at(u.inv, pos.xy); if (c <= 0.0) { return vec4f(0.0); }
  let one = length(at(u.inv, pos.xy + vec2f(1.0, 0.0)).xy - p.xy) * f32(textureDimensions(s0).x) / u.win.x;
  return vec4f(textureSampleLevel(s0, samp, p.xy / u.win.xy, max(log2(one), 0.0)).r * side(c));
}
// The same on a part that a look has lifted off the window and that lies over it now (s1 is the shape without it).
@fragment fn fs_card(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let mid = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5; let p = at(u.back, pos.xy).xy;
  let one = length(at(u.back, pos.xy + vec2f(1.0, 0.0)).xy - p); let over = clamp(0.5 - box(p - mid, half, u.rect2.x) / max(one, 1e-3), 0.0, 1.0);
  let on = textureSampleLevel(s0, samp, p / u.win.xy, max(log2(one * f32(textureDimensions(s0).x) / u.win.x), 0.0)).r;
  let shown = select(1.0, u.pts[1].z, u.size.w > 0.5) * u.flip.w;
  return vec4f(mix(textureLoad(s1, vec2i(pos.xy), 0).r, on, over * smoothstep(0.0, 0.04, u.rect2.y) * shown));
}
// Between the place it had (s1) and the one it comes to.
@fragment fn fs_between(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  return mix(textureLoad(s1, vec2i(pos.xy), 0), textureLoad(s0, vec2i(pos.xy), 0), u.flip.w);
}

fn shape(q: vec2i) -> f32 { let size = vec2f(textureDimensions(s1)); return textureSampleLevel(s2, samp, (vec2f(q) + 0.5) / size, 0.0).r; }
fn was(q: vec2i) -> vec3f { return textureLoad(s1, clamp(q, vec2i(0), vec2i(textureDimensions(s1)) - 1), 0).rgb; }
// The object's own colour. At its edge there is something of what was behind it, so that is taken from further in.
fn own(px: vec2i, m: f32) -> vec3f {
  let c = was(px); if (m > 0.98 || m < 0.004) { return c; }
  var sum = vec3f(0.0); var all = 0.0; let r = max(f32(textureDimensions(s1).y) / 1080.0 * 6.0, 2.0);
  for (var i = 0; i < 24; i++) { let q = px + vec2i(round(spot(i, 24.0) * r)); let k = shape(q); let w = k * k * k * k; sum += was(q) * w; all += w; }
  if (all < 0.02) { return c; }
  return mix(sum / all, c, smoothstep(0.55, 1.0, m));
}
// The object alone, for a drawing. s1 is the picture it is in.
@fragment fn fs_alone(@builtin(position) pos: vec4f) -> @location(0) vec4f { let px = vec2i(pos.xy); let m = shape(px); return vec4f(own(px, m) * m, m); }

fn panel(px: vec2f) -> f32 { let half = (u.rect.zw - u.rect.xy) * 0.5; return clamp(0.5 - box(px - (u.rect.xy + u.rect.zw) * 0.5, half, u.rect2.x), 0.0, 1.0); }
// The webcam's panel lies over the window and hides a part of the object.
fn uncovered(px: vec2f) -> f32 { if (u.rect2.y <= 0.0) { return 1.0; } return 1.0 - panel(px) * u.rect2.y; }
// A hole ends where the window does (1), or the webcam's panel (2).
fn inside(px: vec2f) -> f32 { if (u.rect2.z > 1.5) { return panel(px); } if (u.rect2.z > 0.5 && u.pics.z < 0.5) { return cover(px); } return 1.0; }
// Everything but the object (s1: where it is) in a picture (s0), and a little less than that, so that nothing of
// its edge is left.
fn gone(uv: vec2f) -> f32 { let one = f32(textureDimensions(s1).x) / 1920.0; return clamp(textureSampleLevel(s1, samp, uv, log2(max(one * 5.0, 1.0))).r * 5.0, 0.0, 1.0) * uncovered(uv * u.size.xy) * inside(uv * u.size.xy); }
@fragment fn fs_hole(@builtin(position) pos: vec4f) -> @location(0) vec4f { let uv = pos.xy / u.size.xy; let left = 1.0 - gone(uv); return vec4f(textureSampleLevel(s0, samp, uv, 0.0).rgb * left, left); }
// What an object lies on, looked for right around it (s1) in the picture (s0): the colour that most places there
// have, and how many of them have it.
@fragment fn fs_ground() -> @location(0) vec4f {
  var all: array<vec3f, 160>; var n = 0; let far = log2(max(f32(textureDimensions(s1).x) / 60.0, 1.0));
  for (var y = 0; y < 36; y++) { for (var x = 0; x < 64; x++) {
    let uv = (vec2f(f32(x), f32(y)) + 0.5) / vec2f(64.0, 36.0); if (n >= 160 || gone(uv) > 0.0 || textureSampleLevel(s1, samp, uv, far).r < 0.02) { continue; }
    all[n] = textureSampleLevel(s0, samp, uv, 0.0).rgb; n++;
  } }
  if (n < 4) { return vec4f(0.0); }
  var best = vec4f(0.0);
  for (var i = 0; i < n; i++) {
    var same = vec4f(0.0); for (var j = 0; j < n; j++) { if (distance(all[i], all[j]) < 0.05) { same += vec4f(all[j], 1.0); } }
    if (same.a > best.a) { best = same; }
  }
  return vec4f(best.rgb / best.a, best.a / f32(n));
}
// Closes the hole. One plain colour around it (hand_t) goes on inside, and otherwise everything around it runs
// together: the nearer something is that is left (s2), the more it counts.
@fragment fn fs_close(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let uv = pos.xy / vec2f(textureDimensions(s0)); let c = textureSampleLevel(s0, samp, uv, 0.0); let g = gone(uv); if (g <= 0.0) { return c; }
  var sum = vec4f(0.0); let size = vec2f(textureDimensions(s2));
  for (var l = 0; l < i32(textureNumLevels(s2)); l++) {
    let step_ = exp2(f32(l)) / size; var v = vec4f(0.0);
    for (var i = 0; i < 8; i++) { v += textureSampleLevel(s2, samp, uv + spot(i, 8.0) * step_ * 1.5, f32(l)) / 8.0; }
    sum += v * (1.0 - sum.a); if (sum.a > 0.996) { break; }
  }
  let plain = textureLoad(hand_t, vec2i(0), 0); let fill = mix(sum.rgb / max(sum.a, 1e-3), plain.rgb, smoothstep(0.3, 0.55, plain.a));
  return vec4f(mix(c.rgb, fill, g), c.a);
}
// The shadow that an object throws when it has left its place, or the window has.
fn thrown(px: vec2f) -> f32 {
  let k = u.knob.z; if (k <= 0.0) { return 1.0; } let one = u.size.y / 1080.0; var v = 0.0;
  for (var i = 0; i < 16; i++) { v += textureSampleLevel(s2, samp, (px - vec2f(0.0, 20.0 * one * k) + spot(i, 16.0) * 46.0 * one) / u.size.xy, log2(max(12.0 * one, 1.0))).r / 16.0; }
  return 1.0 - 0.42 * k * v;
}
// s0 is the picture with the effect, s1 the one before it, s2 the shape: where it is after the effect when the
// effect is for the object, where it was before it when the object is left out. knob: how far the object of a
// change-over is on its way, left out (1), how far it has left its place.
@fragment fn fs_only(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = vec2i(pos.xy); let m = shape(px) * uncovered(pos.xy); let now = textureLoad(s0, px, 0).rgb; let dark = thrown(pos.xy);
  if (u.knob.y > 0.5) { return vec4f(mix(now * dark, own(px, m), m), 1.0); }
  return vec4f(mix(was(px) * dark, now, m), 1.0);
}
// An object that stays as it was (s1, s2) while the picture around it changes. hand_t: where it is afterwards.
@fragment fn fs_stays(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = vec2i(pos.xy); let next = textureLoad(hand_t, min(px, vec2i(textureDimensions(hand_t)) - 1), 0).r;
  let m = shape(px) * (1.0 - u.knob.x * (1.0 - next)) * uncovered(pos.xy);
  return vec4f(mix(textureLoad(s0, px, 0).rgb, own(px, m), m), 1.0);
}
// And turns into what it is after the change.
@fragment fn fs_turns(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = vec2i(pos.xy); let m = shape(px) * uncovered(pos.xy) * u.knob.x;
  return vec4f(mix(textureLoad(s0, px, 0).rgb, was(px), m), 1.0);
}
