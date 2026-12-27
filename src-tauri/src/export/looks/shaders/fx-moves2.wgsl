//# curtain
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let q = px / H; let w = u.size.x / H; let p = u.knob.y; let shut = smoothstep(0.0, 0.44, p) * (1.0 - smoothstep(0.56, 1.0, p)); var c = S(px, 0.0); if (p > 0.5) { c = T(px, 0.0); }
  let side = select(-1.0, 1.0, q.x > w * 0.5); let from_edge = min(q.x, w - q.x); let speed = shut * (1.0 - shut) * 4.0; let hem = 1.0 - 0.10 * speed * sin(q.y * 2.6 + 0.4) - 0.05 * speed * q.y;
  let wide = (w * 0.5 + 0.012) * shut * hem; let d = from_edge - wide; c *= 1.0 - 0.55 * exp(-max(d, 0.0) / 0.055) * step(0.001, shut); if (d > 0.0 || shut < 0.001) { return c; }
  let along = from_edge / max(wide, 0.001); let n = mix(5.0, 12.0, opt(0)); let a = along * n * TAU + 0.7 * sin(q.y * 3.0 + side) + 0.5 * sin(along * 9.0); let fold = 0.5 + 0.5 * cos(a); let slope = -sin(a);
  let light = 0.24 + 0.62 * pow(fold, 1.4) + 0.24 * slope * side; let velvet = pow(1.0 - fold, 3.0) * 0.20; let hemline = smoothstep(0.965, 0.970, q.y) * (1.0 - smoothstep(0.988, 0.992, q.y));
  var k = u.tint.rgb * light * mix(1.12, 0.62, q.y) * (0.95 + 0.10 * noise(px * vec2f(0.8, 0.12))); k += u.tint.rgb * velvet; k = mix(k, vec3f(0.95, 0.72, 0.36) * light * 1.25, hemline * 0.9); return k * (1.0 - 0.4 * exp(d / 0.012));
}
//# honeycomb
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let side = mix(0.055, 0.20, opt(0)); let q = px / H; let g = hex(q / side); let mid = g.yz * side; let w = u.size.x / H; let far = select(mid.x / w, length((mid - vec2f(w * 0.5, 0.5)) / vec2f(w * 0.5, 0.9)), opt(1) > 0.5);
  let t = clamp(u.knob.y * 1.65 - far * 0.60 - hash(mid) * 0.05, 0.0, 1.0); let e = t * t * (3.0 - 2.0 * t); let k = abs(cos(e * 3.14159)); let m = mid * H; let v = (px - m) / max(k, 0.02);
  let inside = hex((q - mid) / side / max(k, 0.02) + 0.0); let open = max(abs(v.x) / H / side * 1.0, dot(abs(v) / H / side, vec2f(0.5, 0.8660254))); var c = S(m + v, 0.0); if (e > 0.5) { c = T(m + v, 0.0); }
  let on = 1.0 - k; let aa = 1.5 / (H * side * max(k, 0.02)); let a = 1.0 - smoothstep(0.5 - aa, 0.5, open); c = c * (1.0 - 0.45 * on); c = mix(c, u.tint.rgb, clamp(on * 1.6, 0.0, 1.0) * smoothstep(0.38, 0.43, open)); let under_ = mix(S(px, 3.0), T(px, 3.0), smoothstep(0.35, 0.65, t)) * 0.30 + u.tint.rgb * 0.05;
  return mix(select(under_, c, on < 0.004), c, a);
}
//# clouds
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = u.knob.y; let mid = u.size.xy * 0.5; let d = px - mid; let a = sin(p * 3.14159); let zoomA = mix(1.0, 0.72, p); let zoomB = mix(1.28, 1.0, p); var c = mix(S(mid + d * zoomA, a * 3.0), T(mirrored(mid + d * zoomB), a * 3.0), smoothstep(0.42, 0.58, p));
  let q = d / u.size.y; let thick = pow(a, 1.7) * mix(0.95, 1.5, opt(0));
  for (var i = 0; i < 4; i++) { // each bank comes nearer and passes us
    let f = f32(i); let z = fract(p * 1.15 + f * 0.25); let k = mix(3.4, 0.55, z); let v = q * k + f * 7.3 + vec2f(u.size.z * 0.04, 0.0); let n = fbm(v * 1.5); let m = fbm(v * 1.5 + vec2f(-0.10, -0.16)); let on = smoothstep(0.0, 0.22, z) * (1.0 - smoothstep(0.72, 1.0, z));
    let cover_ = smoothstep(0.92 - 0.62 * thick, 1.22 - 0.62 * thick, n + 0.12) * on; let light = clamp(0.66 + (n - m) * 4.0, 0.0, 1.0); c = mix(c, min(u.tint.rgb * mix(vec3f(0.58, 0.68, 0.90), vec3f(1.05, 1.02, 0.98), light), vec3f(1.0)), cover_);
  }
  return mix(c, u.tint.rgb * 0.97, smoothstep(0.90, 1.0, a) * 0.80);
}
//# sun-flare
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let q = px / H; let w = u.size.x / H; let p = u.knob.y; let a = pow(sin(p * 3.14159), 1.6); let at_ = vec2f(mix(-0.25, w * 0.82, p), 0.20 + 0.10 * sin(p * 3.0)); let d = q - at_; let r = length(d);
  var c = mix(S(px, a * 2.0), T(px, a * 2.0), smoothstep(0.44, 0.56, p)); let leak = fbm(q * 1.4 + vec2f(-p * 2.4, 2.0)); let glow = exp(-r / (0.22 + 0.55 * a)) * 1.6 + smoothstep(0.42, 0.95, leak + a * 0.32) * a; let ray = 0.6 + 0.4 * noise(vec2f(atan2(d.y, d.x) * 9.0, p * 5.0));
  c = min(c * (1.0 + 0.9 * a * a), vec3f(1.0)); c = mix(c, c * mix(vec3f(1.0), u.tint.rgb, 0.65), a); c = screen(c, min(u.tint.rgb * glow * (0.45 + 0.7 * a) * ray * smoothstep(0.0, 0.12, a), vec3f(1.0))); c = screen(c, min(mix(u.tint.rgb, vec3f(1.0), 0.75) * (exp(-r * r / 0.02) + exp(-abs(d.y) / 0.010) * exp(-abs(d.x) / 0.7) * 0.6) * smoothstep(0.02, 0.4, a), vec3f(1.0)));
  return mix(c, mix(u.tint.rgb, vec3f(1.0), 0.55), smoothstep(0.86, 1.0, a) * (0.45 + 0.45 * s));
}
//# strips
fn fx(px: vec2f, s: f32) -> vec3f {
  let lie = opt(1) > 0.5; let W = select(u.size.x, u.size.y, lie); let L = select(u.size.y, u.size.x, lie); let x = select(px.x, px.y, lie); let y = select(px.y, px.x, lie); let n = floor(mix(4.0, 24.0, opt(0))); let i = floor(x / W * n); let f = fract(x / W * n);
  let dir = select(-1.0, 1.0, (i32(i) & 1) == 0); let t = clamp(u.knob.y * 1.45 - 0.45 * i / n, 0.0, 1.0); let e = select(4.0 * t * t * t, 1.0 - pow(-2.0 * t + 2.0, 3.0) * 0.5, t > 0.5); let go = y - dir * e * L; let blur = t * (1.0 - t) * 4.0 * 0.05 * L; var c = vec3f(0.0);
  for (var j = 0; j < 9; j++) { let v = go + (f32(j) - 4.0) / 4.0 * blur; var a = S(select(vec2f(x, v), vec2f(v, x), lie), 1.0); if (e <= 0.0) { a = S(px, 0.0); } if (v < 0.0) { let q = v + L; a = T(select(vec2f(x, q), vec2f(q, x), lie), select(1.0, 0.0, e >= 1.0)); } if (v > L) { let q = v - L; a = T(select(vec2f(x, q), vec2f(q, x), lie), select(1.0, 0.0, e >= 1.0)); } c += a / 9.0; }
  let on = sin(e * 3.14159); let edge = min(f, 1.0 - f) * W / n; return c * (1.0 - 0.42 * on * exp(-edge / (0.012 * u.size.y)) ) * (1.0 + 0.06 * dir * on);
}
//# spin
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = u.knob.y; let mid = u.size.xy * 0.5; let d = px - mid; let there = p > 0.5; let turns = opt(0) * 6.2831853 * 0.5; let g = select(4.0 * p * p * p, 1.0 - pow(2.0 - 2.0 * p, 3.0) * 0.5, there); let fast = select(p, 1.0 - p, there) * 2.0;
  let a = (select(g, g - 1.0, there)) * turns * 2.0; let zoom = mix(1.0, 0.55, pow(fast, 2.0)); var c = vec3f(0.0); let wide = fast * fast * (0.12 + 0.22 * s); let j = hash(px);
  for (var i = 0; i < 26; i++) { let f = (f32(i) + j) / 26.0 - 0.5; let q = mirrored(mid + spin(d, -a + f * wide) * zoom * (1.0 + f * wide * 0.35)); let lod = fast * 1.6; if (there) { c += T(q, lod); } else { c += S(q, lod); } }
  return c / 26.0;
}
//# mosaic
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = u.knob.y; let a = sin(p * 3.14159); let kind = i32(opt(1) + 0.5); let H = u.size.y; let steps = floor(a * 6.0); if (steps < 1.0) { return mix(S(px, 0.0), T(px, 0.0), step(0.5, p)); }
  let g = H / (mix(200.0, 60.0, opt(0)) / pow(1.72, steps - 1.0)); let id = floor(px / g); let m = (id + 0.5) * g; let q = (px - m) / g; let mixer = smoothstep(0.0, 0.12, p - 0.44 - 0.08 * hash(id)); let tone = square(m, g, mixer);
  if (kind == 0) { return tone * (1.0 + 0.10 * (0.5 - max(abs(q.x), abs(q.y)))); }
  let r = length(q); let size = select(0.46, 0.20 + 0.34 * sqrt(lum(tone)), kind == 2); let aa = 1.0 / g; let dot_ = 1.0 - smoothstep(size - aa, size + aa, r); if (kind == 2) { return mix(vec3f(0.96, 0.95, 0.92), tone * 0.85, dot_); }
  return mix(tone * 0.10, screen(tone * 1.15, vec3f(1.0) * exp(-dot(q + 0.15, q + 0.15) * 30.0) * 0.18), dot_);
}
//# film-roll
fn film(px: vec2f, off: f32, k: f32) -> vec3f {
  let H = u.size.y; let mid = u.size.xy * 0.5; let v = (px - mid) / k; let tall = H * 1.16; let y = v.y + off * tall; let n = floor(y / tall + 0.5); let q = vec2f(v.x, y - n * tall); let half = u.size.xy * 0.5; let rim = H * 0.17;
  let inn = box(q, half, H * 0.022); let hole = vec2f(abs(q.x) - half.x - rim * 0.5, (fract(y / (tall / 8.0)) - 0.5) * tall / 8.0); let punched = box(hole, vec2f(rim * 0.17, tall / 8.0 * 0.27), H * 0.010); let strip = abs(q.x) - half.x - rim;
  if (strip > 0.0 || punched < 0.0) { let back_ = mix(S(px, 6.0), T(px, 6.0), clamp(off, 0.0, 1.0)); return back_ * select(0.42, 0.75, punched < 0.0); }
  if (inn < 0.0) { let at_ = mid + q; let c = select(T(at_, 0.0), S(at_, 0.0), n < 0.5); return c; }
  return u.tint.rgb * (0.8 + 0.3 * noise(vec2f(q.x * 0.02, y * 0.3))) * (1.0 + 0.6 * exp(-abs(inn) / 2.0));
}
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = u.knob.y; let inn = smoothstep(0.0, 0.26, p) * (1.0 - smoothstep(0.76, 1.0, p)); let k = mix(1.0, mix(0.80, 0.52, s), inn); let t = clamp((p - 0.18) / 0.64, 0.0, 1.0); let g = select(8.0 * t * t * t * t, 1.0 - pow(-2.0 * t + 2.0, 4.0) * 0.5, t > 0.5); let fast = t * (1.0 - t) * 4.0; var c = vec3f(0.0);
  for (var i = 0; i < 12; i++) { c += film(px, g + ((f32(i) + hash(px)) / 12.0 - 0.5) * 0.085 * fast * fast, k); } return c / 12.0;
}
//# tides
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let q = px / H; let p = u.knob.y; let t = u.size.z; var c = S(px, 0.0); var order = array<i32, 4>(4, 3, 2, 1); let high = mix(0.02, 0.11, opt(1));
  for (var i = 0; i < 5; i++) {
    let f = f32(i); var g = clamp((p - f * 0.085) / 0.62, 0.0, 1.0); g = g * g * (3.0 - 2.0 * g); let y = mix(1.0 + high * 1.6, -high * 1.6, g); let wave = high * (sin(q.x * (3.2 + f * 0.5) + t * 2.6 + f * 1.9) * 0.62 + sin(q.x * (6.4 - f * 0.6) - t * 1.9 + f * 2.3) * 0.30); let d = q.y - y - wave;
    c *= 1.0 - 0.42 * exp(min(d, 0.0) / 0.030) * step(d, 0.0) * step(0.0001, g) * step(g, 0.9999); var tone = T(px, 0.0); if (i < 4) { tone = pal(opt(0), order[i]) * (1.0 + 0.10 * sin(d * 70.0) * exp(-d / 0.09)); tone = screen(tone, vec3f(1.0) * exp(-pow(d / 0.0035, 2.0)) * 0.45); }
    c = mix(c, tone, clamp(0.5 + d * H, 0.0, 1.0));
  }
  return c;
}
//# kaleidoscope
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = u.knob.y; let a = smoothstep(0.0, 0.40, p) * (1.0 - smoothstep(0.60, 1.0, p)); let mid = u.size.xy * 0.5; let d = px - mid; let r = length(d); let n = floor(mix(3.0, 9.0, opt(0))) * 2.0; let turn = (p - 0.5) * mix(1.0, 5.0, s); var w = atan2(d.y, d.x) + turn; let seg = 6.2831853 / n;
  w = abs(w - seg * floor(w / seg) - seg * 0.5); let fold = vec2f(cos(w), sin(w)) * r * mix(1.0, 1.75, a) + spin(vec2f(0.42, 0.22) * u.size.y, turn * 0.7) * a; let q = mirrored(mid + mix(d, fold, smoothstep(0.0, 0.5, a)));
  let c = mix(S(q, 0.0), T(q, 0.0), smoothstep(0.42, 0.58, p)); let edge = min(w, seg * 0.5 - w) * r / u.size.y; return screen(c, vec3f(1.0) * exp(-edge * 380.0) * 0.30 * a);
}
//# brush
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let q = px / H; let w = u.size.x / H; let n = floor(mix(8.0, 3.0, opt(0))); let p = u.knob.y; let tilt = 0.16; let v = vec2f(q.x, q.y + (q.x - w * 0.5) * tilt); var c = S(px, 0.0);
  for (var i = 0; i < 9; i++) {
    let f = f32(i); if (f >= n + 1.0) { break; } let mid = (f + 0.5) / n * 1.0 - 0.02; let half = 0.72 / n; let dir = select(-1.0, 1.0, (i & 1) == 0); let g = clamp(p * (n * 0.42 + 1.0) - f * 0.42, 0.0, 1.0); let e = g * (2.0 - g); let x = select(w - v.x, v.x, dir > 0.0);
    let y = (v.y - mid) / half; let hair = noise(vec2f(y * 26.0 + f * 9.0, x * 1.3)) * 0.65 + noise(vec2f(y * 70.0, x * 2.5 + f)) * 0.35; let front = e * (w + 0.55) - 0.12 - 0.34 * pow(abs(y), 2.0) - hair * 0.22; let side = 1.0 - abs(y) - 0.20 * (noise(vec2f(x * 7.0, f * 3.0 + sign(y))) - 0.2);
    let d = min((front - x) * 5.0, side * 2.2); let on = smoothstep(0.0, 0.05, d) * step(0.001, g); let wet = (1.0 - smoothstep(0.0, 0.9, front - x)) * (1.0 - g * g); let paint_ = T(px + vec2f(0.0, (hair - 0.5) * 16.0 * wet), 0.0) * (1.0 + (hair - 0.5) * 0.50 * wet);
    c *= 1.0 - 0.35 * smoothstep(-0.20, 0.0, d) * (1.0 - on) * step(0.001, g) * step(g, 0.999); c = mix(c, mix(paint_, u.tint.rgb * (0.75 + 0.5 * hair), wet * wet * 0.85), on);
  }
  return mix(c, T(px, 0.0), smoothstep(0.90, 1.0, p));
}
//# squeeze
fn fx(px: vec2f, s: f32) -> vec3f {
  let up = opt(0) > 1.5; let W = select(u.size.x, u.size.y, up); let x = select(px.x, px.y, up); let y = select(px.y, px.x, up); let L = select(u.size.y, u.size.x, up); let p = u.knob.y; let g = clamp(1.0 + 2.35 * pow(p - 1.0, 3.0) + 1.35 * pow(p - 1.0, 2.0), 0.0, 1.06); let go = p * (1.0 - p) * 4.0;
  let bend = go * (0.05 + 0.10 * s) * W * sin(y / L * 3.14159); let at_ = W * (1.0 - g) - bend; var q = 0.0; var c = vec3f(0.0); let k = 1.0 / u.size.y * 1080.0;
  if (x < at_) { q = x / max(at_, 1.0) * W; c = S(select(vec2f(q, y), vec2f(y, q), up), log2(max(W / max(at_, 1.0), 1.0)) * 0.5); } else { q = (x - at_) / max(W - at_, 1.0) * W; c = T(select(vec2f(q, y), vec2f(y, q), up), log2(max(W / max(W - at_, 1.0), 1.0)) * 0.5); }
  let d = (x - at_) * k; return c * (1.0 - 0.45 * go * exp(-max(-d, 0.0) / 50.0) * step(d, 0.0));
}
