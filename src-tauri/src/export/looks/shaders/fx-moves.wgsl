//# portal
fn fx(px: vec2f, s: f32) -> vec3f {
  let k = u.wall.w; let d = px - u.rect.xy; let r = max(length(d), 0.01); let n = d / r; let R = u.rect.z; let on = u.rect.w; let t = u.size.z;
  let wob = (fbm(spin(n, t * 0.8) * 2.4 + 5.0) - 0.47) * 30.0 * k * on;
  let e = r - R + wob;
  if (R < 1.0) { return S(px, 0.0); }
  var c = S(px + n * exp(-max(e, 0.0) / (46.0 * k)) * 34.0 * k * on, 0.0) * mix(1.0, 0.62, on);
  let mid = u.size.xy * 0.5;
  let inn = T(mid + (px - mid) * mix(1.0, 0.86, on) - n * exp(min(e, 0.0) / (60.0 * k)) * 40.0 * k * on, 0.0);
  c = mix(c, inn * (1.0 - 0.45 * on * exp(e / (34.0 * k))), smoothstep(1.0, -1.0, e));
  let streak = fbm(spin(n, r / (70.0 * k) - t * 4.6) * 7.0 + 3.0) * 1.7;
  let near = exp(-abs(e) / (7.0 * k)); let wide = exp(-abs(e) / (52.0 * k));
  c = screen(c, u.tint.rgb * (wide * 0.62 * streak + near * 0.7) * on);
  return screen(c, mix(u.tint.rgb, vec3f(1.0), 0.75) * exp(-pow(e / (3.6 * k), 2.0)) * (0.55 + 0.6 * streak) * on);
}
//# burn
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let p = u.knob.y; let q = px / H; let t = u.size.z;
  let n = 0.62 * fbm(q * 5.0 + 3.0) + 0.38 * fbm(q * 21.0);
  let way = i32(opt(0) + 0.5); let g_ = px / u.size.xy; var far = length((px - u.size.xy * vec2f(0.56, 0.58)) / H) * 0.64;
  if (way == 1) { far = g_.x * 0.80; } if (way == 2) { far = (1.0 - g_.x) * 0.80; } if (way == 3) { far = (1.0 - g_.y) * 0.80; }
  let e = n * 0.62 + far - mix(0.06, 1.24, p);
  let warp = vec2f(fbm(q * 9.0 + vec2f(0.0, t)) - 0.47, fbm(q * 9.0 + 40.0) - 0.47) * 40.0 * exp(-max(e, 0.0) * 16.0) * H / 1080.0;
  let paper = S(px + warp, 0.0); let ash = fbm(q * 60.0);
  var c = mix(paper, paper * vec3f(0.62, 0.40, 0.22), 1.0 - smoothstep(0.03, 0.16, e));
  c = mix(c, vec3f(0.055, 0.032, 0.026) * (0.6 + ash), 1.0 - smoothstep(0.012, 0.055 + 0.03 * ash, e));
  let shade = T(px, 0.0) * (1.0 - 0.6 * exp(min(e, 0.0) * 22.0));
  c = mix(c, shade, 1.0 - smoothstep(-0.002, 0.002, e));
  let live = smoothstep(0.0, 0.05, p) * (1.0 - smoothstep(0.95, 1.0, p));
  let flick = 0.55 + 0.75 * fbm(q * 14.0 + vec2f(0.0, -t * 3.0));
  let ember = exp(-pow((e - 0.006) / 0.011, 2.0)) * flick; let glow = exp(-abs(e) / 0.075) * 0.55 * flick;
  let tongue = smoothstep(0.30, 0.95, fbm(vec2f(q.x * 17.0, q.y * 9.0 + t * 3.4)) * 1.5 - abs(e - 0.02) * 12.0);
  c = screen(c, u.tint.rgb * (glow + tongue * 1.8 * opt(1)) * live);
  return screen(c, mix(u.tint.rgb, vec3f(1.0, 1.0, 0.90), 0.62) * (ember + tongue * tongue * 1.1 * opt(1)) * live);
}
//# melt
fn run(x: f32) -> f32 {
  let p = u.knob.y; let H = u.size.y; let q = x / H * mix(1.7, 0.45, opt(0));
  let n = smoothstep(0.1, 0.95, noise(vec2f(q * 4.3, 1.0))) * 0.55 + smoothstep(0.2, 0.9, noise(vec2f(q * 10.5, 7.0))) * 0.34;
  return (pow(p, 1.5) * (mix(0.75, 1.1, smoothstep(0.55, 1.0, p)) + 1.9 * n * (0.55 + u.knob.x) * (1.0 - 0.4 * p)) - 0.03 * (1.0 - p) ) * H * smoothstep(0.0, 0.06, p);
}
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let k = H / 1080.0; let off = run(px.x); let g = (run(px.x + 3.0 * k) - run(px.x - 3.0 * k)) / (6.0 * k);
  let e = (px.y - off) / sqrt(1.0 + g * g); let on = smoothstep(0.0, 0.05, u.knob.y) * (1.0 - smoothstep(0.96, 1.0, u.knob.y));
  let b = T(px + vec2f(0.0, 0.0), 0.0) * (1.0 - 0.5 * exp(-max(-e, 0.0) / (26.0 * k)) * on);
  if (e < -1.0) { return b; }
  let rim = 58.0 * k; let h = clamp(1.0 - e / rim, 0.0, 1.0);
  let pull = vec2f(g * 18.0 * k, 0.0) * exp(-e / (200.0 * k)) + vec2f(0.0, -h * h * 34.0 * k);
  let wave = sin(px.x / (54.0 * k) + sin(px.y / (90.0 * k) - u.size.z * 3.0)) * 6.0 * k * on * exp(-e / (380.0 * k));
  var c = S(vec2f(px.x + wave + pull.x, max(px.y - off * 0.72 + pull.y, 1.0)), h * 1.5);
  let nn = normalize(vec3f(-g * h, -h * 1.4, 1.0));
  let sp = pow(max(dot(nn, normalize(vec3f(-0.35, -0.75, 0.75))), 0.0), 30.0);
  c = mix(c, c * vec3f(0.55, 0.62, 0.80), h * (1.0 - h) * 1.6 * on);
  c = screen(c, vec3f(1.0, 0.97, 0.93) * sp * step(0.04, h) * 0.9 * on);
  return mix(b, c, clamp(0.5 + e, 0.0, 1.0));
}
//# vortex
fn fx(px: vec2f, s: f32) -> vec3f {
  let mid = u.size.xy * 0.5; let H = u.size.y; let p = u.knob.y; let d = (px - mid) / H; let r = length(d); let j = hash(px) - 0.5;
  let a = smoothstep(0.0, 0.62, p); let b = 1.0 - smoothstep(0.34, 1.0, p); let gone = 1.0 - smoothstep(0.54, 0.66, p); let calm = 1.0 - smoothstep(0.88, 1.0, p);
  var ca = vec3f(0.0); var cb = vec3f(0.0); var cover = 0.0;
  for (var i = 0; i < 12; i++) {
    let w = (f32(i) + 0.5 + j) / 12.0 - 0.5; let aa = clamp(a + w * 0.055, 0.0, 1.0); let bb = clamp(b + w * 0.055 * calm, 0.0, 1.0);
    let shrink = 1.0 / max(1.0 - aa * aa * (1.0 - 0.55 * exp(-r * 3.0)), 0.001);
    let q = mid + spin(d, (5.2 + 5.0 * s) * mix(0.4, 1.6, opt(0)) * aa * aa * exp(-r * 1.4)) * shrink * H;
    let f = box(q - mid, mid, 0.0) / shrink; let on = clamp(0.5 - f, 0.0, 1.0) * step(aa, 0.985) * gone;
    let v = S(clamp(q, vec2f(1.0), u.size.xy - 1.0), log2(max(shrink, 1.0)) * 0.6);
    ca += v * v * on; cover += on;
    let z = T(mirrored(mid + spin(d, -(3.4 + 4.0 * s) * bb * bb * exp(-r * 1.8)) * (1.0 - 0.72 * bb) * H), 0.0);
    cb += z * z;
  }
  let hole = 1.0 - 0.85 * exp(-r * r / 0.03) * sin(p * 3.14159);
  let deep = sqrt(cb / 12.0) * mix(0.55, 1.0, 1.0 - b) * hole; let k = cover / 12.0;
  let top = sqrt(ca / max(cover, 0.001)) * (1.0 - 0.45 * a * exp(-r * 4.0));
  let edge = k * (1.0 - k) * 4.0;
  return screen(mix(deep, top, k), vec3f(1.0, 0.72, 0.45) * edge * 0.25);
}
//# glitch
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let p = u.knob.y; let hot = sin(p * 3.14159); let f = floor(u.size.z * 22.0); let k = H / 1080.0;
  var q = px; var pick = 0.0; let amp = (0.35 + s) * hot;
  for (var i = 0; i < 4; i++) { // bands of different heights slide sideways
    let tall = (22.0 + 190.0 * opt(0) * f32(i) * hash(vec2f(f, f32(i))) + 6.0) * k; let row = floor(px.y / tall + hash(vec2f(f, 9.0 + f32(i))));
    let h = hash(vec2f(row, f + f32(i) * 7.0));
    if (h > 1.0 - 0.34 * amp) { q.x += (hash(vec2f(row, f + 3.0)) - 0.5) * 0.42 * u.size.x * amp; pick += (hash(vec2f(row, f + 5.0)) - 0.5) * 0.7; }
  }
  let cell = floor(px / (vec2f(120.0, 40.0) * k)); let hb = hash(cell + f * 0.71);
  if (hb > 1.0 - 0.13 * amp) { q += (vec2f(hash(cell + f), hash(cell - f)) - 0.5) * vec2f(500.0, 220.0) * k * amp; pick += 0.45; }
  if (hash(cell * 0.5 + f * 1.3) > 1.0 - 0.05 * amp) { q = (floor(q / (24.0 * k)) + 0.5) * 24.0 * k; }
  let side = step(0.5, p + pick * hot); let split = vec2f(52.0 * opt(1) * amp * k * (0.4 + hash(vec2f(f, 1.0))), 0.0); q = clamp(q, vec2f(1.0) + split, u.size.xy - 1.0 - split);
  let a = vec3f(S(q - split, 0.0).r, S(q, 0.0).g, S(q + split, 0.0).b); let b = vec3f(T(q - split, 0.0).r, T(q, 0.0).g, T(q + split, 0.0).b);
  var c = mix(a, b, side);
  c *= 1.0 - 0.20 * hot * (0.5 + 0.5 * sin(px.y * 2.1 / k)); c += (hash(px + f) - 0.5) * 0.16 * hot;
  let bar = exp(-pow((fract(px.y / H - u.size.z * 1.3) - 0.5) / 0.03, 2.0)) * hot;
  return screen(c, vec3f(0.6, 0.8, 1.0) * bar * 0.22);
}
