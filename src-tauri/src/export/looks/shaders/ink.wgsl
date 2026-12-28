// Words and shapes. One instance is one letter, box, ring or line; `ink/pen` in Rust writes them. Places are
// in page units: the short side of the video is 1080 of them.
struct Q {
  @location(0) turn: vec4f,   // from the shape's own units to the page: a, b, c, d
  @location(1) to: vec4f,     // shift, kind, how many units one step of the atlas is
  @location(2) shape: vec4f,  // the box, or the places that make the shape
  @location(3) more: vec4f,   // where the letter lies in the atlas (texels), or more about the shape
  @location(4) edge: vec4f,   // corner, filled from here to there around the edge, softness
  @location(5) tones: vec4f,  // four colours, three bytes in each
  @location(6) alphas: vec4f, // their opacities, two in one; where the two in the middle stand
  @location(7) along: vec4f,  // the line of the colours; the corner of the clip
  @location(8) clip: vec4f,   // from the page into the clip: a, b, c, d
  @location(9) clip2: vec4f,  // shift, half its size
  @location(10) far: vec4f,   // how much farther away the shape gets along x and y; the same for the clip
  @location(11) own: vec4f,   // for a texture: where the letter lies in it, the height of a letter, which one it is
  @location(12) own2: vec4f,  // half the size of what the texture is laid over, number and chance, how much has come in
};
struct I {
  @builtin(position) pos: vec4f,
  @location(0) p: vec2f,
  @location(1) q: vec3f,
  @location(2) @interpolate(flat) kind: vec4f,
  @location(3) @interpolate(flat) shape: vec4f,
  @location(4) @interpolate(flat) more: vec4f,
  @location(5) @interpolate(flat) edge: vec4f,
  @location(6) @interpolate(flat) tones: vec4f,
  @location(7) @interpolate(flat) alphas: vec4f,
  @location(8) @interpolate(flat) along: vec4f,
  @location(9) @interpolate(flat) half: vec2f,
  @location(10) @interpolate(flat) own: vec4f,
  @location(11) @interpolate(flat) own2: vec4f,
};
const BOX = 0; const LETTER = 1; const ARC = 2; const LINE = 3; const UNDER = 4; const CORNER = 5; const PICTURE = 6; const FILM = 7; const PRINT = 8; const PAPER = 9; const STRIP = 10;

@vertex fn vs_ink(@builtin(vertex_index) v: u32, i: Q) -> I {
  let k = min(u.size.x, u.size.y) / 1080.0; let kind = i32(i.to.z + 0.5); let s = i.shape;
  var lo = min(s.xy, s.zw); var hi = max(s.xy, s.zw);
  if (kind == ARC) { lo = s.xy - s.z; hi = s.xy + s.z; }
  if (kind == UNDER) { hi.y = i.more.x; }
  if (kind == CORNER) { lo = min(lo, i.more.xy); hi = max(hi, i.more.xy); }
  if (kind == STRIP) { lo = min(lo, min(i.more.xy, i.more.zw)); hi = max(hi, max(i.more.xy, i.more.zw)); }
  let m = (lo + hi) * 0.5; let mw = max(1.0 + dot(i.far.xy, m), 1e-3); let mid = (i.turn.xy * m.x + i.turn.zw * m.y + i.to.xy) / mw;
  let px = 1.5 * max(mw, 1.0) / max(k * vec2f(length(i.turn.xy - mid * i.far.x), length(i.turn.zw - mid * i.far.y)), vec2f(1e-4));
  let room = max(i.edge.y, 0.0) * f32(kind != LETTER) + i.edge.w * 3.0 + px;
  var c = array<vec2f, 6>(vec2f(0, 0), vec2f(1, 0), vec2f(0, 1), vec2f(0, 1), vec2f(1, 0), vec2f(1, 1));
  let p = mix(lo - room, hi + room, c[v % 6u]);
  let at_ = i.turn.xy * p.x + i.turn.zw * p.y + i.to.xy;
  let uv = at_ * k / u.size.xy; let w = 1.0 + dot(i.far.xy, p);
  return I(vec4f(uv.x * 2.0 - w, w - uv.y * 2.0, 0.0, w), p, vec3f(i.clip.xy * at_.x + i.clip.zw * at_.y + i.clip2.xy * w, dot(i.far.zw, at_) + w),
    vec4f(i.to.zw, 0.0, 0.0), s, i.more, i.edge, i.tones, i.alphas, i.along, i.clip2.zw, i.own, i.own2);
}

fn tone(v: f32) -> vec3f { return vec3f(floor(v / 65536.0), floor(v / 256.0) % 256.0, v % 256.0) / 255.0; }
fn alphas(v: f32) -> vec2f { return vec2f(floor(v / 4096.0), v % 4096.0) / 4095.0; }
fn paint(i: I) -> vec4f { return ramp(i, dot(i.p, i.along.xy) + i.along.z); }
// The colour at `t`, with its opacity already in it.
fn ramp(i: I, at_: f32) -> vec4f {
  let t = clamp(at_, 0.0, 1.0); let a = vec4f(alphas(i.alphas.x), alphas(i.alphas.y));
  var c0 = i.tones.x; var c1 = i.tones.y; var a0 = a.x; var a1 = a.y; var from_ = 0.0; var to_ = i.alphas.z;
  if (t >= i.alphas.z) { c0 = i.tones.y; c1 = i.tones.z; a0 = a.y; a1 = a.z; from_ = i.alphas.z; to_ = i.alphas.w; }
  if (t >= i.alphas.w) { c0 = i.tones.z; c1 = i.tones.w; a0 = a.z; a1 = a.w; from_ = i.alphas.w; to_ = 1.0; }
  let q = clamp((t - from_) / max(to_ - from_, 1e-5), 0.0, 1.0);
  return mix(vec4f(tone(c0) * a0, a0), vec4f(tone(c1) * a1, a1), q);
}

// How far a point is from the edge of the letter, in the letter's own units. Below zero it is inside.
fn letter(p: vec2f, i: I) -> f32 {
  let size = i.shape.zw - i.shape.xy; let on = i.more.zw - i.more.xy;
  let want = i.more.xy + (p - i.shape.xy) / size * on; let have = clamp(want, i.more.xy + 0.5, i.more.zw - 0.5);
  let v = textureSampleLevel(wall_t, samp, have / vec2f(textureDimensions(wall_t)), 0.0).r;
  return (128.0 / 255.0 - v) * i.kind.y + length((want - have) * size / on);
}
// An emoji from the atlas of pictures, its opacity already in it. A pixel takes as many points as it covers texels.
fn picture(i: I, dx: vec2f, dy: vec2f) -> vec4f {
  let k = (i.more.zw - i.more.xy) / (i.shape.zw - i.shape.xy); let size = vec2f(textureDimensions(hand_t));
  let n = clamp(ceil(max(length(dx * k), length(dy * k)) * 0.8), 2.0, 8.0); var sum = vec4f(0.0);
  for (var j = 0.0; j < n * n; j += 1.0) {
    let to_ = (vec2f(j % n, floor(j / n)) + 0.5) / n - 0.5;
    let at_ = i.more.xy + (i.p + dx * to_.x + dy * to_.y - i.shape.xy) * k;
    sum += textureSampleLevel(hand_t, samp, clamp(at_, i.more.xy + 0.5, i.more.zw - 0.5) / size, 0.0);
  }
  return sum / (n * n);
}
// What lies `at_` in a picture's own units: a picture from the atlas, or one of the recording, whose whole box is in `more`.
fn from_atlas(i: I, at_: vec2f) -> vec4f {
  let k = (i.more.zw - i.more.xy) / (i.shape.zw - i.shape.xy);
  return textureSampleLevel(hand_t, samp, clamp(i.more.xy + (at_ - i.shape.xy) * k, i.more.xy + 0.5, i.more.zw - 0.5) / vec2f(textureDimensions(hand_t)), 0.0);
}
fn from_film(i: I, at_: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  let size = i.more.zw - i.more.xy; let nth = i32(i.kind.y + 0.5);
  let c = textureSampleGrad(apps, samp, clamp((at_ - i.more.xy) / size, vec2f(0.0), vec2f(1.0)), nth, dx / size, dy / size);
  if (i.own.z > 0.5) { let q = abs((at_ - i.more.xy) / size - 0.5); return c * step(max(q.x, q.y), 0.5); }
  if (nth == 0 && u.shade.z > 0.5) { return c; } return vec4f(c.rgb, 1.0);
}
// The shape of an object that is cut out, larger by `edge.y` and as soft as `edge.w`, in one colour. Fine hair gets
// one smooth line around all of it: its shape is blurred, and how blurred it is says how far away it is. Single hairs
// get none, or the line would be full of dots.
fn behind_it(i: I, dx: vec2f, dy: vec2f) -> vec4f {
  let r = i.edge.y; let soft = i.edge.w; var a = 0.0;
  if (soft > 0.0) {
    let wide = soft * 0.4; let gx = dx + normalize(dx + 1e-9) * wide; let gy = dy + normalize(dy + 1e-9) * wide;
    for (var n = 0; n < 40; n++) { let f = (f32(n) + 0.5) / 40.0; let t = f32(n) * 2.3999632; a += from_film(i, i.p + vec2f(cos(t), sin(t)) * (r + soft * sqrt(-2.0 * log(1.0 - f * 0.98))), gx, gy).a / 40.0; }
  } else {
    let fine = r * 0.35; let gx = dx * 0.8 + normalize(dx + 1e-9) * fine; let gy = dy * 0.8 + normalize(dy + 1e-9) * fine; let out = r + fine * 0.3;
    a = smoothstep(0.6, 0.95, from_film(i, i.p, gx, gy).a);
    for (var n = 0; n < 48; n++) { let t = f32(n) * 0.2617994; let far = select(out, out * 0.55, n >= 24); a = max(a, smoothstep(0.6, 0.95, from_film(i, i.p + vec2f(cos(t), sin(t)) * far, gx, gy).a)); }
    let s = r * 0.9; let wx = dx + normalize(dx + 1e-9) * s * 0.6; let wy = dy + normalize(dy + 1e-9) * s * 0.6; var b = 0.0; var all = 0.0;
    for (var n = 0; n < 48; n++) { let t = f32(n) * 2.3999632; let f = 2.3 * sqrt((f32(n) + 0.5) / 48.0); let w = exp(-f * f * 0.5); all += w; b += w * from_film(i, i.p + vec2f(cos(t), sin(t)) * f * s, wx, wy).a; }
    b = clamp(b / all, 1e-4, 0.9999); a = max(a, clamp(0.5 - (-log(b / (1.0 - b)) / 1.7 * s - r) / length(dx), 0.0, 1.0));
  }
  return vec4f(tone(i.tones.z) * a, a);
}
// The same out of focus: many points in a disc around it.
fn hazy(i: I, at_: vec2f, dx: vec2f, dy: vec2f, r: f32) -> vec4f {
  var sum = vec4f(0.0); let wide = r * 0.34; let gx = dx + normalize(dx + 1e-9) * wide; let gy = dy + normalize(dy + 1e-9) * wide;
  for (var n = 0; n < 40; n++) {
    let a = f32(n) * 2.3999632; let to_ = at_ + vec2f(cos(a), sin(a)) * r * sqrt((f32(n) + 0.5) / 40.0);
    if (i32(i.kind.x + 0.5) == FILM) { sum += from_film(i, to_, gx, gy); } else { sum += from_atlas(i, to_); }
  }
  return sum / 40.0;
}
// A picture in its box, in other colours if it is wanted, and as an old television shows it.
fn print(i: I, dx: vec2f, dy: vec2f) -> vec4f {
  let b = i.own2; let mid = (b.xy + b.zw) * 0.5; let half = (b.zw - b.xy) * 0.5; let film = i32(i.kind.x + 0.5) == FILM; let tube = i.own.x;
  if (film && i.own.y > 0.5) { return behind_it(i, dx, dy); }
  var j = i; var cover = 1.0; var glow = vec3f(1.0);
  if (half.x > 0.0) {
    if (tube > 0.0) {
      let v = (i.p - mid) / half; let bent = v * (1.0 + tube * vec2f(0.045, 0.07) * v.yx * v.yx); let least = min(half.x, half.y);
      cover = in_box(bent * half, half, max(i.edge.z, least * 0.17 * tube), dx, dy, 0.0);
      j.p = mid + half * v * (1.0 + tube * 0.10 * dot(v, v)) / (1.0 + tube * 0.13);
      let row_ = least / 90.0; let fine = clamp(1.6 - length(dy) / row_ * 1.4, 0.0, 1.0);
      let lines = 1.0 - tube * 0.30 * fine * (0.5 + 0.5 * cos(i.p.y / row_ * 3.14159));
      let cells = 1.0 + tube * 0.16 * fine * cos(vec3f(0.0, 2.094, 4.188) + i.p.x / row_ * 4.2);
      let dark = 1.0 - tube * 0.62 * smoothstep(0.55, 1.45, length(bent)); let shine = tube * 0.10 * smoothstep(0.9, 0.0, length(v - vec2f(-0.45, -0.62)));
      glow = cells * (lines * dark * (1.0 + 0.16 * tube)) + shine * 0.4;
    } else { cover = in_box(i.p - mid, half, i.edge.z, dx, dy, 0.0); }
  }
  if (cover <= 0.0) { return vec4f(0.0); }
  var c = vec4f(0.0);
  if (i.edge.w > 0.0) { c = hazy(j, j.p, dx, dy, i.edge.w * 1.7); } else if (film) { c = from_film(j, j.p, dx * 0.8, dy * 0.8); } else { c = picture(j, dx, dy); }
  if (film) { cover *= in_box(j.p - (i.more.xy + i.more.zw) * 0.5, (i.more.zw - i.more.xy) * 0.5, 0.0, dx, dy, 0.0); }
  let two = mix(tone(i.tones.x), tone(i.tones.y), smoothstep(0.02, 0.96, lum(c.rgb / max(c.a, 1e-4)))) * c.a;
  return vec4f(mix(c.rgb, two, i.edge.y) * tone(i.tones.z) * glow, c.a) * cover;
}
// The shadow of a letter: the letter seen through many small blurs around the point.
fn letter_shade(p: vec2f, i: I) -> f32 {
  let s = i.edge.w; let far = letter(p, i); if (far > s * 3.2) { return 0.0; }
  let h = min(s * 0.95, i.kind.y * 0.45); var sum = 0.0; let many = select(16, 40, s > h * 1.6);
  for (var n = 0; n < many; n++) {
    let f = (f32(n) + 0.5) / f32(many); let r = s * 0.92 * sqrt(-2.0 * log(1.0 - f)); let a = f32(n) * 2.3999632;
    sum += 1.0 - smoothstep(-h, h, letter(p + vec2f(cos(a), sin(a)) * r, i) - i.edge.y);
  }
  return sum / f32(many);
}
// What is left of a letter that is eaten away in grains.
fn grains(i: I) -> f32 {
  let d = i.edge.x * 1.15; if (d <= 0.0) { return 1.0; }
  return smoothstep(d - 0.15, d, clamp((fbm(i.p * 0.16 + i.more.xy * 0.37) - 0.2) / 0.55, 0.0, 1.0));
}
fn arc(p: vec2f, i: I) -> f32 {
  let v = p - i.shape.xy; let r = i.shape.z; let a = i.shape.w; let m = i.more.xy;
  let q = vec2f(abs(v.x * m.y - v.y * m.x), dot(v, m)); let e = vec2f(sin(a), cos(a));
  return select(abs(length(q) - r), length(q - e * r), e.y * q.x > e.x * q.y);
}
fn line(p: vec2f, i: I) -> f32 {
  let a = i.shape.xy; let b = i.shape.zw;
  if (dot(p - a, i.more.xy) < 0.0 || (dot(p - b, i.more.zw) >= 0.0 && dot(i.more.zw, i.more.zw) > 0.0)) { return 1e6; }
  let d = b - a; return length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}
fn under(p: vec2f, i: I) -> f32 {
  let a = i.shape.xy; let b = i.shape.zw; if (p.x < a.x || p.x >= b.x) { return 1e6; }
  return max(mix(a.y, b.y, (p.x - a.x) / (b.x - a.x)) - p.y, p.y - i.more.x);
}
fn side(p: vec2f, a: vec2f, b: vec2f) -> f32 { let d = normalize(b - a); return (p.x - a.x) * d.y - (p.y - a.y) * d.x; }
fn corner_(p: vec2f, i: I) -> f32 {
  let a = i.shape.xy; let b = i.shape.zw; let c = i.more.xy; let way = sign(side(c, a, b));
  return max(max(side(p, a, b), side(p, b, c)), side(p, c, a)) * step(way, 0.0) + max(max(-side(p, a, b), -side(p, b, c)), -side(p, c, a)) * step(0.0, way);
}

// How much of the pixel lies between two edges, from a to b and from c to d. Each piece ends at the ways across, which it
// shares with its neighbours; at the first and the last one the end is soft.
fn strip(p: vec2f, i: I, w: f32) -> f32 {
  let a = i.shape.xy; let b = i.shape.zw; let c = i.more.xy; let d = i.more.zw; let ends = i32(i.edge.x + 0.5);
  let on = sign(side((b + d) * 0.5, a, c)); let from_ = side(p, a, c) * on; let to_ = side(p, b, d) * on;
  let first = (ends & 1) == 1; let last = (ends & 2) == 2;
  // INVARIANT: a pixel on the way across belongs to the one side here and to the other side in the next piece.
  if ((!first && (from_ < 0.0 || (from_ == 0.0 && on < 0.0))) || (!last && (to_ > 0.0 || (to_ == 0.0 && on > 0.0)))) { return 0.0; }
  var far = clamp(0.5 + from_ / w, 0.0, 1.0) * f32(first) + f32(!first); far *= clamp(0.5 - to_ / w, 0.0, 1.0) * f32(last) + f32(!last);
  let ab = distance(a, b) > 1e-4; let cd = distance(c, d) > 1e-4; var up = 1e6; var low = 1e6;
  if (ab) { up = side(p, a, b) * sign(side((c + d) * 0.5, a, b)); } if (cd) { low = side(p, c, d) * sign(side((a + b) * 0.5, c, d)); }
  return far * clamp(clamp(0.5 + up / w, 0.0, 1.0) + clamp(0.5 + low / w, 0.0, 1.0) - 1.0, 0.0, 1.0);
}

// How much of the pixel lies in a box: `dx` and `dy` say how far one pixel goes.
fn in_box(p: vec2f, half: vec2f, r: f32, dx: vec2f, dy: vec2f, grow: f32) -> f32 {
  let h = half + grow; let round = max(r + grow, 0.0) * step(0.001, r);
  if (round < 0.01) {
    let w = max(vec2f(length(vec2f(dx.x, dy.x)), length(vec2f(dx.y, dy.y))), vec2f(1e-5)); let c = clamp((h - abs(p)) / w + 0.5, vec2f(0.0), vec2f(1.0));
    return c.x * c.y;
  }
  let q = abs(p) - h + round; var n = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), q.x > q.y); if (q.x > 0.0 && q.y > 0.0) { n = normalize(q); }
  n *= sign(p + 1e-7); let w = max(length(vec2f(dot(n, dx), dot(n, dy))), 1e-5);
  return clamp(0.5 - box(p, h, round) / w, 0.0, 1.0);
}

// How much of the pixel lies on the pattern: `more` says which one, how far it is from one to the next and how wide its
// lines are. Where one gap is hardly a pixel, only its mean is left.
fn stripes(v: f32, gap: f32, wide: f32, w: f32) -> f32 {
  let far = abs(v - gap * round(v / gap)); let fine = clamp((wide * 0.5 - far) / w + 0.5, 0.0, 1.0) * min(wide / w, 1.0);
  return mix(fine, wide / gap, smoothstep(0.28, 0.6, w / gap));
}
fn paper(i: I, dx: vec2f, dy: vec2f) -> f32 {
  let gap = max(i.more.y, 0.5); let wide = i.more.z; let v = i.p - i.shape.xy - gap * 0.5; let near = v - gap * round(v / gap);
  let w = max(vec2f(length(vec2f(dx.x, dy.x)), length(vec2f(dx.y, dy.y))), vec2f(1e-5)); let form = i32(i.more.x + 0.5);
  if (form == 0) {
    let r = wide * 0.5; let n = near / max(length(near), 1e-5); let one = max(length(n * w), 1e-5); let least = max(r, one * 0.5);
    let c = clamp((least - length(near)) / one + 0.5, 0.0, 1.0) * min(r * r / (least * least), 1.0);
    return mix(c, 0.7854 * wide * wide / (gap * gap), smoothstep(0.28, 0.6, one / gap));
  }
  let across = vec2f(stripes(v.x, gap, wide, w.x), stripes(v.y, gap, wide, w.y));
  if (form == 2) { return across.y; }
  let both = across.x + across.y - across.x * across.y; if (form == 1) { return both; }
  let arm = gap * 0.16; let cut = clamp((arm - abs(near)) / w + 0.5, vec2f(0.0), vec2f(1.0));
  return mix(both * cut.x * cut.y, 0.64 * wide / gap, smoothstep(0.1, 0.3, max(w.x, w.y) / gap));
}

@fragment fn fs_ink(i: I) -> @location(0) vec4f {
  let dx = dpdx(i.p); let dy = dpdy(i.p); let q = i.q.xy / i.q.z; let qx = dpdx(q); let qy = dpdy(q); let kind = i32(i.kind.x + 0.5); let e = i.edge;
  let px = max(sqrt(abs(dx.x * dy.y - dx.y * dy.x)), 1e-5); var d = 1e6; var c = 0.0; var w = px; var left = 1.0;
  if (kind == LETTER) { d = letter(i.p, i); }
  // A letter that is squeezed has wider pixels in one direction than in the other.
  let slope = vec2f(dpdx(d), dpdy(d)); let sx = length(vec2f(dx.x, dy.x)); let sy = length(vec2f(dx.y, dy.y));
  if (kind == FILM || kind == PRINT) { return print(i, dx, dy) * paint(i).a * in_box(q, i.half, i.along.w, qx, qy, 0.0); }
  if (kind == PAPER) { return paint(i) * paper(i, dx, dy) * in_box(i.p - (i.shape.xy + i.shape.zw) * 0.5, (i.shape.zw - i.shape.xy) * 0.5, 0.0, dx, dy, 0.0) * in_box(q, i.half, i.along.w, qx, qy, 0.0); }
  if (kind == PICTURE) { return picture(i, dx, dy) * grains(i) * paint(i).a * in_box(q, i.half, i.along.w, qx, qy, 0.0); }
  if (kind == LETTER) {
    if (max(sx, sy) > 1.04 * min(sx, sy)) { w = clamp(length(slope), min(sx, sy), max(sx, sy)); }
    left = grains(i); if (e.w > 0.0) { c = letter_shade(i.p, i); }
  }
  if (kind == STRIP) { c = strip(i.p, i, w); } else if (kind == BOX) {
    let mid = (i.shape.xy + i.shape.zw) * 0.5; let half = (i.shape.zw - i.shape.xy) * 0.5;
    if (e.w > 0.0) { c = soft_box(i.p - mid, half, max(e.x, 0.01), e.w); }
    else { c = in_box(i.p - mid, half, e.x, dx, dy, e.y); if (e.z > -1e5) { c -= in_box(i.p - mid, half, e.x, dx, dy, e.z); } }
  } else if (kind != LETTER || e.w <= 0.0) {
    if (kind == ARC) { d = arc(i.p, i); } if (kind == LINE) { d = line(i.p, i); } if (kind == UNDER) { d = under(i.p, i); } if (kind == CORNER) { d = corner_(i.p, i); }
    if (e.w > 0.0) { let s = e.w; let v = erf2(vec2f(d + e.y, d - e.y) * (0.70710678 / s)); c = 0.5 * (v.x - v.y); }
    else { c = clamp(0.5 - (d - e.y) / w, 0.0, 1.0); if (e.z > -1e5 && kind == LETTER) { c -= clamp(0.5 - (d - e.z) / w, 0.0, 1.0); } }
  }
  var fill = vec4f(0.0); if (i.own.w > 0.5 && kind == LETTER) { fill = stuffed(i, d, dx, dy); } else { fill = paint(i); }
  // Half a step of chance, or a wide run of colours shows its steps as bands.
  if (e.w > 0.0 || i.tones.x != i.tones.w) { fill = vec4f(max(fill.rgb + (hash(i.pos.xy) - 0.5) / 255.0 * fill.a, vec3f(0.0)), fill.a); }
  return fill * clamp(c, 0.0, 1.0) * left * in_box(q, i.half, i.along.w, qx, qy, 0.0);
}
