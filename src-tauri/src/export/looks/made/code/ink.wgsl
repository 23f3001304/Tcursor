// How the words lie around a place. `p_ink` reads them from one of their smaller copies.
fn p_ink(px: vec2f, wide: f32) -> f32 { return p_words(px / u.size.xy, log2(max(wide, 1.0))); }
// How far from the edge of the words, in parts of `far`. What is near counts more and more, so the logarithm of the
// sum is a distance; the places lie closer together near the middle and read a finer copy there.
fn p_ink_step(at_: vec2f, far: f32) -> f32 {
  var on = 0.0; var all = 0.0; let n = 38.0;
  for (var i = 0.5; i < n; i += 1.0) {
    let k = i / n; let a = i * 2.3999632; let w = k * exp(-7.0 * k);
    on += p_ink(at_ + vec2f(cos(a), sin(a)) * k * far, far * 0.26 * sqrt(k)) * w; all += w;
  }
  let v = clamp(on / all, 1e-4, 0.9999); return clamp(log((1.0 - v) / v) / 7.6, -1.0, 1.0);
}
// Rough from far away, and exact near the edge, where a closer look takes over.
fn p_ink_edge(x: f32, y: f32, r: f32) -> f32 {
  let at_ = to_px(vec2f(x, y)); var far = max(r * u.size.y, 1.0); var d = p_ink_step(at_, far) * far;
  for (var i = 0; i < 2 && far > 4.0; i += 1) {
    far *= 0.3; let q = p_ink_step(at_, far); d = mix(d, q * far, smoothstep(0.8, 0.35, abs(q)));
  }
  return d / u.size.y;
}
fn p_ink_soft(x: f32, y: f32, r: f32) -> f32 {
  let at_ = to_px(vec2f(x, y)); let far = r * u.size.y; if (far < 0.7) { return p_ink(at_, 1.0); }
  var on = 0.0; var all = 0.0; let n = 32.0;
  for (var i = 0.5; i < n; i += 1.0) {
    let k = sqrt(i / n); let a = i * 2.3999632; let w = exp(-3.2 * k * k);
    on += p_ink(at_ + vec2f(cos(a), sin(a)) * k * far, far * 0.30) * w; all += w;
  }
  return on / all;
}
// Along a line: the most of the words that lies on it, and how much there is on average.
fn p_ink_way(x: f32, y: f32, bx: f32, by: f32) -> vec2f {
  let a = to_px(vec2f(x, y)); let way = to_px(vec2f(bx, by)) - a; let n = 48.0; let step_ = length(way) / n; var most = 0.0; var sum = 0.0;
  for (var i = 0.5; i < n; i += 1.0) { let v = p_ink(a + way * i / n, step_ * 0.8); most = max(most, v); sum += v; }
  return vec2f(most, sum / n);
}
