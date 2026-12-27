//# endless
// The picture holds itself, again and again, and we fall into it.
fn fx(px: vec2f, s: f32) -> vec3f {
  let W = u.size.xy; let e = u.knob.y; if (e <= 0.0) { return S(px, 0.0); }
  let big = mix(3.2, 6.0, opt(1)); let spot = W * vec2f(0.56, 0.44); let turn = opt(2) * 0.9; let run = u.knob.z; let z = pow(big, -fract(run)); let a = -turn * fract(run);
  var q = spin((px - spot), a) * z; var c = vec3f(0.0); var lod = 0.0; let half = W * 0.5 / big; let back_ = (W * 0.5 - spot);
  for (var i = 0; i < 7; i++) { // the frame that holds the next copy sits around the spot
    let n = spin(q, turn) * big; if (any(abs(n - back_) > W * 0.5) ) { break; } q = n; lod += log2(big);
  }
  let v = spin(q, 0.0); c = S(clamp(spot + v, vec2f(0.5), W - 0.5), max(lod - fract(run) * log2(big) - 0.5, 0.0));
  let inner = spin(v, turn) * big - back_; let d = box(inner, W * 0.5, 0.0) / big; c *= 1.0 - 0.45 * exp(-max(d, 0.0) / (18.0 * u.size.y / 1080.0));
  return mix(S(px, 0.0), c, smoothstep(0.0, 0.7, e));
}
//# shockwave
fn fx(px: vec2f, s: f32) -> vec3f {
  var go = vec2f(0.0); var edge = 0.0; var flash = 0.0;
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 1.6) { continue; }
    let d = px - h.xy; let r = length(d) / h.w + 0.01; let R = (1.0 - exp(-2.7 * h.z)) * mix(260.0, 1150.0, opt(0)); let f = (r - R) / (30.0 + 80.0 * h.z); let on = exp(-1.9 * h.z) * smoothstep(0.0, 0.04, h.z);
    go += d / (r * h.w) * f * exp(-f * f) * 2.3 * 74.0 * h.w * on * (0.4 + s); edge += exp(-f * f * 3.0) * on; flash += exp(-r * r / 3600.0) * exp(-13.0 * h.z);
  }
  let q = opt(1) * 0.8; let c = vec3f(S(px - go * (1.0 + q), 0.0).r, S(px - go, 0.0).g, S(px - go * (1.0 - q), 0.0).b);
  return screen(screen(c, u.tint.rgb * edge * 0.42), vec3f(1.0) * flash);
}
//# frost
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 2.2) { continue; }
    let d = (px - h.xy) / h.w; let r = length(d) + 0.01; let a = atan2(d.y, d.x); let R = mix(130.0, 460.0, opt(0)) * (0.7 + 0.5 * s) * (1.0 - exp(-2.6 * h.z));
    let arm = pow(abs(cos(a * 3.0 + 0.5)), 7.0); let small = ridge(d * 0.030 + 4.0); let reach = R * (0.52 + 0.50 * arm + 0.62 * (small - 0.62));
    let melt = smoothstep(1.35, 2.1, h.z); let on = smoothstep(14.0, -34.0, r - reach) * (1.0 - melt); if (on <= 0.0) { continue; }
    // Feathers grow along each arm.
    let sector = (floor(a / TAU * 6.0 + 0.5) ) / 6.0 * TAU; let q = spin(d, -sector + 0.1667); let feather = pow(0.5 + 0.5 * cos((q.x * 0.55 - abs(q.y)) * 0.42), 9.0) * exp(-abs(q.y) * 0.006);
    let line = max(pow(ridge(d * 0.075), 5.0) * 1.7, feather * 0.75 * ridge(d * 0.05 + 7.0)); let bump = vec2f(ridge(d * 0.075 + vec2f(0.06, 0.0)), ridge(d * 0.075 + vec2f(0.0, 0.06))) - ridge(d * 0.075);
    let ice = screen(mix(S(px + bump * 210.0 * h.w, 3.4), u.tint.rgb, 0.52), vec3f(0.95, 0.99, 1.0) * line * 0.8);
    c = mix(c, screen(ice, vec3f(1.0) * exp(-pow((r - reach + 8.0) / 7.0, 2.0)) * 0.5), on * min(0.5 + s, 1.0));
  }
  return c;
}
//# shield
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0); let side = mix(26.0, 84.0, opt(0));
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 2.2) { continue; }
    let d = (px - h.xy) / h.w; let g = hex(d / side); let mid = g.yz * side; let r = length(mid); let R = h.z * 820.0; let f = (r - R) / 130.0;
    let wave = exp(-f * f) * exp(-1.25 * h.z); let after = step(r, R) * exp(-2.4 * (h.z - r / 820.0)) * (0.35 + 0.65 * hash(mid + 1.7)) * exp(-1.0 * h.z); let on = (wave + after * 0.55) * (0.5 + s);
    let edge = g.x * side; let line = exp(-edge / 1.6) + 0.35 * exp(-edge / 9.0);
    c = mix(c, S(px + (d - mid) * 0.22 * h.w * wave, 0.0), min(wave * 2.0, 1.0)); c = c * (1.0 - 0.32 * min(on, 1.0)); c = screen(c, u.tint.rgb * on * (0.26 + 1.0 * line)); c = screen(c, vec3f(1.0) * on * exp(-edge / 1.0) * 0.6);
  }
  return c;
}
//# burst
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0); let N = floor(mix(7.0, 21.0, opt(0))); let kind = i32(opt(1) + 0.5);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 0.95) { continue; }
    let d = (px - h.xy) / h.w; let id = round(atan2(d.y, d.x) / TAU * N); let q = spin(d, -id / N * TAU); let long = select(0.72, 1.0, (i32(id) & 1) == 0); let t = h.z / 0.8; let reach = mix(90.0, 210.0, s) * long;
    let e = 1.0 - pow(1.0 - clamp(t, 0.0, 1.0), 3.5); let tail = 34.0 + reach * smoothstep(0.12, 1.0, t); let head = 34.0 + reach * e; let wide = 5.5 * (1.0 - smoothstep(0.45, 1.0, t)) + 0.01;
    var sd = length(vec2f(max(max(tail - q.x, q.x - head), 0.0), q.y)) - wide; let p = q - vec2f(head, 0.0);
    if (kind == 1) { sd = length(p) - wide * 2.0; } if (kind == 2) { sd = star(spin(p, h.z * 5.0), wide * 4.2); }
    let col = select(u.tint2.rgb, u.tint.rgb, (i32(id) & 1) == 0); let live = step(0.012, h.z) * step(t, 0.99);
    c = mix(c, c * 0.35, (1.0 - smoothstep(-2.0, 9.0, sd)) * 0.30 * live); c = mix(c, col, clamp(0.5 - sd * h.w, 0.0, 1.0) * live);
  }
  return c;
}
//# flower
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0); let N = floor(mix(5.0, 12.0, opt(0)));
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 2.2) { continue; }
    let d = (px - h.xy) / h.w; let r = length(d) + 0.01; let a = atan2(d.y, d.x) + 0.35 * h.z; let gone = smoothstep(1.5, 2.15, h.z);
    for (var i = 0; i < 4; i++) {
      let f = f32(i); let t = clamp((h.z - f * 0.09) / 0.62, 0.0, 1.0); let grow = (1.0 + 2.2 * pow(t - 1.0, 3.0) + 1.2 * pow(t - 1.0, 2.0)) * (1.0 - gone); let R = mix(70.0, 150.0, s) * (1.0 - 0.21 * f) * grow; if (R < 2.0) { continue; }
      let w = a + f * 3.14159 / N; let leaf = abs(cos(w * N * 0.5)); let edge = R * (0.30 + 0.70 * pow(leaf, 0.62)); let sd = r - edge;
      c = mix(c, c * vec3f(0.30, 0.26, 0.34), (1.0 - smoothstep(-6.0, 15.0, r - edge - 3.0)) * 0.42);
      let vein = 0.93 + 0.07 * cos(w * N * 6.0); let shade = mix(0.58, 1.10, smoothstep(0.0, 1.0, r / edge)) * mix(0.72, 1.0, pow(leaf, 0.8)) * vein; let col = mix(u.tint.rgb, u.tint2.rgb, f / 3.0) * shade;
      c = mix(c, col, clamp(0.5 - sd * h.w, 0.0, 1.0));
    }
    let core = 19.0 * smoothstep(0.1, 0.5, h.z) * (1.0 - gone); c = mix(c, vec3f(1.0, 0.78, 0.30) * (0.72 + 0.5 * hash(floor(d / 3.0))), clamp(0.5 - (r - core) * h.w, 0.0, 1.0));
  }
  return c;
}
//# dots
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0); let g = mix(13.0, 40.0, opt(0));
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 1.9) { continue; }
    let d = (px - h.xy) / h.w; let R = (1.0 - exp(-2.1 * h.z)) * mix(260.0, 640.0, s); let fade = 1.0 - smoothstep(1.1, 1.85, h.z); c *= 1.0 - 0.14 * fade * smoothstep(0.0, 0.1, h.z) * exp(-pow(length(d) / 520.0, 4.0));
    let cell = floor(d / g + 0.5); var best = 1e3; var hue = 0.0;
    for (var y = -1; y < 2; y++) { for (var x = -1; x < 2; x++) {
      let m = (cell + vec2f(f32(x), f32(y))) * g; let r = length(m) + 0.01; let f = (r - R) / 95.0; let up = exp(-f * f) * fade; let size = g * (0.07 + 0.36 * up) * step(r, R + 150.0) * fade;
      let v = length(d - m - m / r * up * g * 0.9) - size; if (v < best) { best = v; hue = clamp(up, 0.0, 1.0); }
    } }
    c = mix(c, mix(u.tint2.rgb, u.tint.rgb, hue), clamp(0.5 - best * h.w, 0.0, 1.0) * step(0.02, h.z));
  }
  return c;
}
//# pixels
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 1.7) { continue; }
    let g = mix(12.0, 46.0, opt(0)) * h.w; let m = (floor((px - h.xy) / g) + 0.5) * g; let r = length(m) / h.w; let R = (1.0 - exp(-2.2 * h.z)) * mix(260.0, 760.0, s); let f = (r - R) / 120.0; let on = exp(-f * f) * exp(-1.1 * h.z) * 1.4 + hash(m + 3.0) * 0.3 * exp(-f * f);
    if (on < 0.24) { continue; } let q = (px - h.xy - m) / g; let tone = square(h.xy + m, g, 0.0); let lift = 1.0 + 0.32 * (on - 0.3) * (1.0 - 2.0 * q.y);
    let gap = max(abs(q.x), abs(q.y)); c = mix(c, screen(tone * lift, u.tint.rgb * 0.42 * smoothstep(0.35, 1.2, on)), smoothstep(0.5, 0.47, gap));
  }
  return c;
}
//# smoke
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n]; if (h.z < 0.0 || h.z > 2.3) { continue; }
    var d = (px - h.xy) / h.w; d.y += h.z * h.z * 26.0; let r = length(d) + 0.01; let size = mix(0.6, 1.6, opt(0)); let R = (24.0 + 150.0 * (1.0 - exp(-2.3 * h.z))) * size; let w = (22.0 + 62.0 * h.z) * size;
    let q = d / (54.0 * size); let roll = d / r * h.z * 0.7; let a = fbm(q * 1.6 - roll + 3.0); let b = fbm(q * 1.6 - roll + 3.0 + vec2f(-0.22, -0.30)); let f = (r - R + (a - 0.5) * 100.0 * size) / w;
    let dense = exp(-f * f) * exp(-1.15 * h.z) * smoothstep(0.0, 0.06, h.z) * (0.7 + s) * 1.5; let light = clamp(0.90 + (a - b) * 0.9, 0.62, 1.10);
    c = mix(c, c * 0.80, clamp(dense * 0.4, 0.0, 0.4)); c = mix(c, u.tint.rgb * light, clamp(dense * smoothstep(0.10, 0.70, a + 0.10), 0.0, 0.92));
  }
  return c;
}
//# night
fn fx(px: vec2f, s: f32) -> vec3f {
  var on = 0.0; var lamp = vec3f(0.0);
  for (var n = 0; n < 4; n++) { let h = u.hits[n]; if (h.z < 0.0 || h.z > 2.4) { continue; } on = max(on, smoothstep(0.0, 0.25, h.z) * (1.0 - smoothstep(1.5, 2.2, h.z))); let r = distance(px, h.xy - vec2f(0.0, 170.0 * h.w)) / h.w; lamp += vec3f(1.0, 0.75, 0.5) * exp(-r * r / 90000.0) * exp(-3.0 * max(h.z - 0.42, 0.0)) * smoothstep(0.38, 0.46, h.z) * 0.5; }
  let c = S(px, 0.0); return screen(mix(c, c * vec3f(0.13, 0.16, 0.30), on * min(opt(2) * 1.25 + 0.15, 1.0)), lamp);
}
//# copy
fn fx(px: vec2f, s: f32) -> vec3f { return S(px, 0.0); }
//# over
fn fx(px: vec2f, s: f32) -> vec3f { return words(px, S(px, 0.0)); }
