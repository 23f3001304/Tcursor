//# business
fn fx(px: vec2f, s: f32) -> vec3f {
  let c = lens(px, u.rect2.z);
  return words(px, c * mix(vec3f(1.0), vec3f(0.16, 0.20, 0.32), u.knob.w));
}
//# split
fn fx(px: vec2f, s: f32) -> vec3f {
  let up = opt(0) > 0.5; let W = select(u.size.x, u.size.y, up); let x = select(px.x, px.y, up); let y = select(px.y, px.x, up); let H = select(u.size.y, u.size.x, up); let k = u.size.y / 1080.0;
  let at_ = u.knob.y * W; let d = x - at_; var c = select(T(px, 0.0), S(px, 0.0), d < 0.0);
  c *= 1.0 - 0.30 * exp(-abs(d) / (22.0 * k));
  let v = vec2f(d, y - H * 0.5) / k; let r = length(v);
  c = mix(c, vec3f(0.985, 0.98, 0.97), clamp(0.5 - (abs(d) - 2.5 * k), 0.0, 1.0));
  c *= 1.0 - 0.35 * (1.0 - smoothstep(26.0, 54.0, length(v - vec2f(0.0, 6.0)))) * step(34.0, r);
  c = mix(c, vec3f(0.985, 0.98, 0.97), clamp(0.5 - (r - 34.0) * k, 0.0, 1.0));
  let a = vec2f(abs(v.x) - 9.0, abs(v.y)); let arrow = max(a.x + a.y * 0.9 - 9.0, -a.x) ;
  return words(px, mix(c, vec3f(0.06, 0.10, 0.18), clamp(0.5 - arrow * k, 0.0, 1.0)));
}
//# wipe
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let w = u.size.x / H; let lean = mix(-0.02, 0.85, opt(1)); let q = px / H; let x = q.x + lean * (q.y - 0.5); let p = u.knob.y;
  var c = S(px, 0.0); var order = array<i32, 3>(3, 1, 2); let off = lean * 0.5 + 0.06;
  for (var i = 0; i < 4; i++) {
    var g = clamp((p - f32(i) * 0.075 - select(0.0, 0.17, i == 3)) / 0.52, 0.0, 1.0); g = g * g * g * (g * (g * 6.0 - 15.0) + 10.0);
    let d = x - mix(-off, w + off, g);
    c *= 1.0 - 0.28 * exp(-max(d, 0.0) / 0.035) * step(0.0, d) * smoothstep(0.0, 0.05, g) * (1.0 - smoothstep(0.95, 1.0, g));
    var tone = T(px, 0.0); if (i < 3) { tone = pal(opt(0), order[i]); }
    c = mix(c, tone, clamp(0.5 - d * H, 0.0, 1.0));
  }
  return words(px, c);
}
//# slide
fn fx(px: vec2f, s: f32) -> vec3f {
  let up = opt(0) > 1.5; let W = u.size.xy; let mid = W * 0.5; let e = u.knob.y; let go = sin(e * 3.14159); let k = 1.0 - (0.10 + 0.16 * s) * smoothstep(0.0, 1.0, min(go * 1.4, 1.0)); let H = u.size.y / 1080.0;
  let run = select(vec2f(W.x * k + 70.0 * H * go, 0.0), vec2f(0.0, W.y * k + 70.0 * H * go), up); let r = 34.0 * H * min(go * 2.0, 1.0);
  let along = select(px.x / W.x, px.y / W.y, up); var c = mix(S(px, 6.0), T(px, 6.0), smoothstep(-0.35, 0.35, along - (1.0 - e) * 1.7 + 0.35)) * mix(1.0, 0.45, min(go * 2.0, 1.0));
  for (var i = 0; i < 2; i++) {
    let o_ = mid + run * (f32(i) - e); let v = px - o_; let half = mid * k;
    c = mix(c, c * vec3f(0.08, 0.11, 0.20), 0.62 * go * soft_box(v - vec2f(0.0, 18.0 * H), half, max(r, 1.0), 34.0 * H));
    let q = mid + v / k; var t = S(q, 0.0); if (i == 1) { t = T(q, 0.0); }
    c = mix(c, t, clamp(0.5 - box(v, half, r), 0.0, 1.0));
  }
  return words(px, c);
}
