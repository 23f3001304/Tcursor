//# text
// The finished letters as one picture, and what happens to it. `cards` has how strong each of the things is:
// glow, liquid, glitch, split; ripple, rays, glass, dots; pixels, lines, long. Then the colour of the glow with the
// height of a letter, and where the text stands. Then the seconds until the end, all of them, and how much has come in.
// The next one is a flat ground and how much of the picture it covers, and the last says that only that is wanted.
// `own_warp` and `own_air` are the text's own formulas, or the plain ones of `air-plain.wgsl`.
// The pointer and the last click lie in `lifts`, in parts of the picture, and how old the click is with the seconds.
struct Air { x: f32, y: f32, u: f32, v: f32, t: f32, left: f32, len: f32, p: f32, mx: f32, my: f32, cx: f32, cy: f32, click: f32, on: f32, near: f32 };
fn air(px: vec2f, on: f32, near: f32) -> Air {
  let q = (px - u.cards[4].xy * u.size.xy) / em(); let uv = px / u.size.xy; let c = u.cards[5];
  let m = (u.lifts[4].xy - u.cards[4].xy) * u.size.xy / em(); let h = (u.lifts[5].xy - u.cards[4].xy) * u.size.xy / em();
  return Air(q.x, q.y, uv.x, uv.y, u.size.z, c.x, c.y, c.z, m.x, m.y, h.x, h.y, c.w, on, near);
}
fn aired(c: vec3f, px: vec2f, on: f32) -> vec3f {
  var near = 0.0; if (OWN_NEAR) { near = clamp(cloud(px, em() * 0.85).a * 2.2, 0.0, 1.0); }
  let a = own_air(air(px, on, near)); if (OWN_LIGHT) { return 1.0 - (1.0 - min(c, vec3f(1.0))) * (1.0 - a.rgb); }
  return c * (1.0 - a.a) + a.rgb;
}
fn W(px: vec2f) -> vec4f { return textureSampleLevel(s2, samp, turned_px(px) / u.size.xy, 0.0); }
fn L(px: vec2f, small: f32) -> vec4f { return textureSampleLevel(s2, samp, turned_px(px) / u.size.xy, small); }
fn em() -> f32 { return max(u.cards[3].w * min(u.size.x, u.size.y), 8.0); }
fn round_(i: f32, n: f32, spin: f32) -> vec2f { let a = i * 2.3999632 + spin; return vec2f(cos(a), sin(a)) * sqrt((i + 0.5) / n); }

// All of the letters within `r` around a point, softly. Read from the smaller copies: a few places are enough then,
// and nothing of the pattern they are read in can be seen.
fn cloud(px: vec2f, r: f32) -> vec4f {
  var sum = vec4f(0.0); var all = 0.0; let small = log2(max(r * 0.32, 1.0));
  for (var i = 0.0; i < 24.0; i += 1.0) { let d = round_(i, 24.0, 0.0); let w = exp(-2.2 * dot(d, d)); sum += L(px + d * r, small) * w; all += w; }
  return sum / all;
}
// Drops that flow into each other: where enough of the letters is near, there is a letter.
fn liquid(px: vec2f, much: f32, w: vec4f) -> vec4f {
  let r = em() * 0.13 * much; if (r < 0.6) { return w; }
  var sum = vec4f(0.0); var all = 0.0; var most = 0.004;
  for (var i = 0.0; i < 72.0; i += 1.0) { let d = round_(i, 72.0, 0.0); let k = 1.0 - dot(d, d) * 0.8; let v = W(px + d * r); sum += v * k; all += k; most = max(most, v.a); }
  // Letters that are only half there are held together as well, not cut off.
  sum /= all; let a = smoothstep(0.5 - 0.7 / r, 0.5 + 0.7 / r + 0.04, sum.a / most) * most;
  return mix(w, vec4f(sum.rgb / max(sum.a, 1e-3) * a, a), clamp(much * 6.0, 0.0, 1.0));
}
// Where the edge of a letter is and which way it falls.
fn slope(px: vec2f, r: f32) -> vec3f {
  var g = vec2f(0.0); var a = 0.0;
  for (var i = 0.0; i < 64.0; i += 1.0) { let d = round_(i, 64.0, 0.0); let v = W(px + d * r).a; g += d * v; a += v; }
  return vec3f(g / 64.0, a / 64.0);
}
fn glass(px: vec2f, c: vec3f, w: vec4f, much: f32) -> vec3f {
  let on = w.a; let under = c * (1.0 - w.a) + w.rgb; if (on <= 0.0) { return under; }
  let e = em(); let s = slope(px, e * 0.075); let n = s.xy * 2.6; let deep = clamp(length(n), 0.0, 1.0);
  let to_ = n * e * 0.55; let red = S(px + to_ * 1.12, 1.6).r; let mid = S(px + to_, 1.6).g; let blue = S(px + to_ * 0.88, 1.6).b;
  var g = vec3f(red, mid, blue) * 1.10 + 0.07; let light = normalize(vec2f(-0.55, -0.83));
  g += pow(clamp(dot(-n / max(deep, 1e-3), light), 0.0, 1.0), 3.0) * smoothstep(0.2, 0.9, deep) * 0.75;
  g += pow(clamp(dot(n / max(deep, 1e-3), light), 0.0, 1.0), 5.0) * smoothstep(0.3, 0.9, deep) * 0.30;
  g = mix(g, w.rgb / max(w.a, 1e-3), 0.16); g *= 1.0 - 0.22 * smoothstep(0.5, 1.0, deep);
  return mix(under, c * (1.0 - on) + g * on, much);
}
fn rays(px: vec2f, much: f32) -> vec3f {
  let from_ = u.cards[4].xy * u.size.xy - vec2f(sin(u.size.z * 0.55) * 0.18 * u.size.y, em() * 1.5); let way = from_ - px; var sum = 0.0;
  let small = log2(max(length(way) * 0.72 / 48.0 * 0.8, 1.0));
  for (var i = 0.5; i < 48.0; i += 1.0) { let k = i / 48.0; let w = L(px + way * k * 0.72, small); sum += lum(w.rgb) * exp(-2.6 * k); }
  return u.cards[3].rgb * sum / 48.0 * 9.0 * much * exp(-length(way) / u.size.y * 1.3);
}
// The shadow of a low sun: how much of a letter lies on the way to it.
fn long_(px: vec2f, much: f32) -> f32 {
  let far = em() * 2.4 * much; var a = 0.0;
  for (var i = 1.0; i < 96.0; i += 1.0) { let k = i / 96.0; a = max(a, smoothstep(0.6, 0.9, W(px - vec2f(0.7071) * far * k).a) * (1.0 - k)); }
  return smoothstep(0.0, 0.25, a) * (0.35 + 0.65 * a);
}

fn fx(px: vec2f, s: f32) -> vec3f {
  let a = u.cards[0]; let b = u.cards[1]; let d = u.cards[2]; let e = em(); let t = u.size.z; let k = min(u.size.x, u.size.y) / 1080.0;
  var c = lens(px, u.rect2.z) * mix(vec3f(1.0), vec3f(0.16, 0.20, 0.32), u.knob.w);
  c = mix(c, u.cards[6].rgb, u.cards[6].a);
  if (u.cards[7].w > 0.5) { return c; }
  let bare = c;
  if (!OWN_FRONT) { c = aired(c, px, W(px).a); }
  let push = own_warp(air(px, 0.0, 0.0)) * e; var p = px - push; var apart_ = a.w * e * 0.045;
  if (b.x > 0.0) {
    let q = p / e; p += vec2f(sin(q.y * 5.2 + t * 3.1) + 0.5 * sin(q.y * 11.0 - t * 4.3), 0.7 * sin(q.x * 3.4 + t * 2.6)) * e * 0.055 * b.x;
  }
  if (a.z > 0.0) {
    let beat = floor(t * 13.0); let high = e * mix(0.07, 0.24, hash(vec2f(beat, 3.0))); let row = floor(px.y / high);
    let on = step(1.0 - 0.62 * a.z, hash(vec2f(row, beat + 7.0)));
    p.x += (hash(vec2f(row + 31.0, beat)) - 0.5) * e * 0.75 * a.z * on; apart_ += e * 0.055 * a.z * (0.35 + on);
  }
  if (d.x > 0.0) { let g = max(e * 0.17 * d.x, 1.0); p = (floor(p / g) + 0.5) * g; }
  var w = W(p);
  if (a.y > 0.0) { w = liquid(p, a.y, w); }
  if (apart_ > 0.3) {
    let r = W(p + vec2f(apart_, apart_ * 0.25)); let g = W(p - vec2f(apart_, apart_ * 0.25));
    w = vec4f(r.r, w.g, g.b, max(max(r.a, g.a), w.a));
  }
  if (b.w > 0.0) {
    let g = max(e * 0.075, 3.0 * k); let turn_ = mat2x2f(0.866, 0.5, -0.5, 0.866); let q = turn_ * p / g; let at_ = transpose(turn_) * (floor(q) + 0.5) * g;
    let v = W(at_); let r = length(fract(q) - 0.5) * g; let dot_ = clamp((sqrt(v.a) * 0.62 * g - r) + 0.5, 0.0, 1.0);
    w = mix(w, vec4f(v.rgb / max(v.a, 1e-3), 1.0) * dot_ * step(0.02, v.a), clamp(b.w * 1.5, 0.0, 1.0));
  }
  if (d.y > 0.0) { let g = max(e * 0.052, 3.0 * k); let v = abs(fract((px.y + t * g * 1.5) / g) - 0.5) * 2.0; w *= mix(1.0, smoothstep(0.30, 0.55, v), d.y * 0.85); }
  w = vec4f(w.rgb * (1.0 + u.cur2.y), w.a);
  if (d.z > 0.0) { c *= 1.0 - 0.72 * long_(px, d.z); }
  if (a.x > 0.0) { let near = cloud(p, e * 0.42); let far = cloud(p, e * 1.7); let g = (near.rgb * 1.25 + far.rgb * 2.6) * a.x; c = 1.0 - (1.0 - min(c, vec3f(1.0))) * (1.0 - min(g, vec3f(1.0))); }
  if (b.y > 0.0) { let g = rays(px, b.y); c = 1.0 - (1.0 - min(c, vec3f(1.0))) * (1.0 - min(g, vec3f(1.0))); }
  if (d.w > 0.0) { let sharp = S(px, 0.0); w = vec4f(mix(w.rgb, sharp * w.a, d.w), w.a); }
  if (b.z > 0.0) { c = glass(p, c, w, b.z); } else { c = c * (1.0 - w.a) + w.rgb; }
  if (OWN_FRONT) { c = aired(c, px, w.a); }
  return mix(c, bare, u.cur.z);
}
