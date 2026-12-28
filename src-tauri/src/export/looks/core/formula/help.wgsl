// What every formula in a shader may call. The names begin with `f_`, those of the values with `v_`.
fn f_nz(a: f32) -> f32 { return select(a, 1e-6, abs(a) < 1e-6); }
fn f_rand(a: f32, b: f32) -> f32 {
  var v = bitcast<vec2u>(vec2i(floor(clamp(vec2f(a, b), vec2f(-8e6), vec2f(8e6)) * 256.0 + 0.5))) * 1664525u + vec2u(1013904223u);
  v.x += v.y * 1664525u; v.y += v.x * 1664525u; v = v ^ (v >> vec2u(16u));
  v.x += v.y * 1664525u; v.y += v.x * 1664525u; v = v ^ (v >> vec2u(16u));
  return f32(v.x >> 8u) / 16777216.0;
}
fn f_corner(i: vec2f, f: vec2f, d: vec2f) -> f32 { let w = f_rand(i.x + d.x, i.y + d.y) * 6.2831853; return dot(vec2f(cos(w), sin(w)), f - d); }
fn f_noise(a: f32, b: f32) -> f32 {
  let p = vec2f(a, b); let i = floor(p); let f = p - i; let s = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let top = mix(f_corner(i, f, vec2f(0.0, 0.0)), f_corner(i, f, vec2f(1.0, 0.0)), s.x); let low = mix(f_corner(i, f, vec2f(0.0, 1.0)), f_corner(i, f, vec2f(1.0, 1.0)), s.x);
  return clamp(0.5 + 0.72 * mix(top, low, s.y), 0.0, 1.0);
}
fn f_fbm(a: f32, b: f32) -> f32 {
  var p = vec2f(a, b); var v = 0.0; var k = 0.5333;
  for (var i = 0; i < 4; i++) { v += k * f_noise(p.x, p.y); p = vec2f(p.x * 1.624 - p.y * 1.218 + 7.1, p.x * 1.218 + p.y * 1.624 + 3.7); k *= 0.5; }
  return v;
}
fn f_soft(a: f32, b: f32, x: f32) -> f32 { let t = clamp((x - a) / f_nz(b - a), 0.0, 1.0); return t * t * (3.0 - 2.0 * t); }
fn f_mod(a: f32, b: f32) -> f32 { let k = f_nz(b); return a - k * floor(a / k); }
fn f_yes(a: bool) -> f32 { return select(0.0, 1.0, a); }
fn f_sin(a: f32) -> f32 { return sin(f_mod(a, 6.2831853)); }
fn f_cos(a: f32) -> f32 { return cos(f_mod(a, 6.2831853)); }
fn f_atan(a: f32, b: f32) -> f32 { return atan2(a, select(b, 1e-6, abs(a) + abs(b) < 1e-6)); }
fn f_ease(a: f32) -> f32 { let x = clamp(a, 0.0, 1.0); return x * x * x * (x * (x * 6.0 - 15.0) + 10.0); }
fn f_spring(a: f32) -> f32 { let p = clamp(a, 0.0, 1.0); return min(1.0 - exp(-6.5 * p) * (1.0 - p * p * p) * cos(p * 13.194689), 1.6); }
fn f_bounce(a: f32) -> f32 {
  let p = clamp(a, 0.0, 1.0); let n = 7.5625; let d = 2.75; if (p < 1.0 / d) { return n * p * p; }
  if (p < 2.0 / d) { let q = p - 1.5 / d; return n * q * q + 0.75; }
  if (p < 2.5 / d) { let q = p - 2.25 / d; return n * q * q + 0.9375; }
  let q = p - 2.625 / d; return n * q * q + 0.984375;
}
fn f_between(a: f32, lo: f32, hi: f32) -> f32 { return min(max(a, lo), hi); }
fn f_pulse(a: f32, at_: f32, wide: f32) -> f32 { return 1.0 - f_soft(0.0, 1.0, abs(a - at_) / max(abs(wide), 1e-6)); }
fn f_out(a: f32) -> f32 { return (1.0 - exp2(-10.0 * clamp(a, 0.0, 1.0))) / 0.9990234375; }
fn f_snap(a: f32) -> f32 { let x = clamp(a, 0.0, 1.0); if (x < 0.5) { return 16.0 * x * x * x * x * x; } let q = 2.0 - 2.0 * x; return 1.0 - q * q * q * q * q * 0.5; }
fn f_box(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 { let q = abs(vec2f(x, y)) - vec2f(w, h) + r; return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r; }
fn f_seg(x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 { let p = vec2f(x - ax, y - ay); let d = vec2f(bx - ax, by - ay); return length(p - d * clamp(dot(p, d) / max(dot(d, d), 1e-9), 0.0, 1.0)); }
// How wide the edge of a shape is: about a pixel, in the units the formula counts in.
var<private> f_fine: f32 = 0.001;
fn f_fill(d: f32, wide: f32) -> f32 { return clamp(0.5 - d / max(abs(wide), f_fine), 0.0, 1.0); }
fn f_two(x: f32, y: f32) -> f32 { let i = floor(x); let j = floor(y); return fract(i / 2.0 + j * j * 0.75); }
fn f_dither(x: f32, y: f32) -> f32 { let i = floor(x); let j = floor(y); return (f_two(i / 4.0, j / 4.0) / 4.0 + f_two(i / 2.0, j / 2.0)) / 4.0 + f_two(i, j) + 0.0078125; }
fn f_near(x: f32, y: f32) -> vec2f {
  let i = floor(vec2f(x, y)); var best = vec2f(9.0, 0.0);
  for (var n = 0; n < 9; n++) {
    let c = i + vec2f(f32(n % 3) - 1.0, f32(n / 3) - 1.0); let at_ = c + vec2f(f_rand(c.x, c.y), f_rand(c.x + 37.0, c.y + 11.0)); let far = length(at_ - vec2f(x, y));
    if (far < best.x) { best = vec2f(far, f_rand(c.x + 5.0, c.y + 71.0)); }
  }
  return best;
}
fn f_one_of(i: f32, n: f32, all: array<f32, 8>) -> f32 { var v = all; return v[i32(f_mod(floor(i + 0.5), n))]; }
fn f_shuffled(i: f32, n: f32) -> f32 {
  let m = clamp(floor(n + 0.5), 1.0, 65536.0); let many = u32(m); var x = u32(f_mod(floor(i + 0.5), m)) % many;
  let bits = max(32u - countLeadingZeros(many - 1u), 1u); let all = (1u << bits) - 1u; let half = (bits + 1u) / 2u;
  for (var k = 0; k < 64; k++) {
    x = (x * 2654435769u + 20737779u) & all; x ^= x >> half; x = (x * 1597334677u + 12479177u) & all; x ^= x >> half; x = (x * 3812015801u + 29781373u) & all; x ^= x >> half;
    if (x < many) { break; }
  }
  return f32(x) / f32(max(many - 1u, 1u));
}
fn f_glyph(n: f32, a: f32, b: f32) -> f32 {
  var f_signs = array<vec2u, 12>(vec2u(0u, 0u), vec2u(0u, 128u), vec2u(128u, 128u), vec2u(458752u, 0u), vec2u(139792u, 1058u), vec2u(1020032u, 132u),
    vec2u(141856u, 554u), vec2u(31744u, 31u), vec2u(574912u, 465u), vec2u(139891u, 26402u), vec2u(359754u, 10591u), vec2u(718382u, 30781u));
  return f_dots(f_signs[i32(clamp(n, 0.0, 1.0) * 11.99)], a, b);
}
fn f_dots(which: vec2u, a: f32, b: f32) -> f32 {
  let col = i32(floor(a * 6.0)); let row = i32(floor(b * 8.0));
  if (col < 0 || col > 4 || row < 0 || row > 6) { return 0.0; }
  let bits = select(which.y, which.x, row < 4); return f32((bits >> u32((row % 4) * 5 + col)) & 1u);
}
fn f_char(n: f32, a: f32, b: f32) -> f32 {
  var f_chars = array<vec2u, 36>(vec2u(714286u, 14899u), vec2u(135364u, 14468u), vec2u(410158u, 31778u), vec2u(475663u, 15888u), vec2u(305544u, 8479u), vec2u(539711u, 14896u),
    vec2u(492620u, 14897u), vec2u(139807u, 2114u), vec2u(476718u, 14897u), vec2u(1001006u, 6416u), vec2u(1033774u, 17969u), vec2u(509487u, 15921u),
    vec2u(34350u, 14881u), vec2u(575023u, 15921u), vec2u(492607u, 31777u), vec2u(492607u, 1057u), vec2u(951854u, 31281u), vec2u(1033777u, 17969u),
    vec2u(135310u, 14468u), vec2u(270620u, 6440u), vec2u(103729u, 17701u), vec2u(33825u, 31777u), vec2u(710513u, 17969u), vec2u(841329u, 17969u),
    vec2u(575022u, 14897u), vec2u(509487u, 1057u), vec2u(575022u, 22837u), vec2u(509487u, 17701u), vec2u(459838u, 15888u), vec2u(135327u, 4228u),
    vec2u(575025u, 14897u), vec2u(575025u, 4433u), vec2u(706097u, 18293u), vec2u(141873u, 17962u), vec2u(141873u, 4228u), vec2u(139807u, 31778u));
  return f_dots(f_chars[i32(f_mod(floor(n + 0.5), 36.0))], a, b);
}
