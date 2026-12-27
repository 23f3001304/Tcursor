//# neon
fn buzzes(t: f32, wild: f32, a: f32) -> f32 { return 1.0 - 0.45 * step(1.0 - 0.56 * wild, hash(vec2f(floor(t * 21.0), 3.0))) * max(1.0 - a, step(0.94, hash(vec2f(floor(t * 9.0), 8.0))) * wild); }
// The night, and what every tube lights up in it.
fn room(px: vec2f) -> vec3f {
  let p = at(u.inv, px).xy; let t = u.size.z; let c = S(px, 0.0); var most = 0.0; var lit = vec3f(0.0);
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let q = p - m.mid; let night = m.show * m.b * (0.45 + 0.6 * m.s); most = max(most, night);
    let hue = mix(m.tint, m.tint2, 0.5 + 0.5 * sin(around(q, m.half) * TAU - t * 1.8));
    lit += c * hue * exp(-abs(box(q, m.half, m.corner)) / 74.0) * m.p * 0.85 * buzzes(t, m.opt.x, m.a) * night;
  }
  return mix(c, c * vec3f(0.13, 0.16, 0.30), clamp(most, 0.0, 0.95) * dusk(p)) + lit;
}
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = at(u.inv, px).xy; let mid = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5; let q = p - mid; let t = u.size.z;
  let d = box(q, half, u.rect2.x); let w = around(q, half); let head = u.knob.y * 1.06 - 0.03;
  let on = smoothstep(head + 0.012, head - 0.012, w) * u.knob.w; let buzz = buzzes(t, opt(0), u.knob.z);
  let hue = mix(u.tint.rgb, u.tint2.rgb, 0.5 + 0.5 * sin(w * TAU - t * 1.8));
  let all = room(px); var c = all + hue * exp(-abs(d) / 30.0) * 0.16 * on * buzz;
  c = screen(c, hue * (exp(-abs(d) / 7.0) * 0.85 + exp(-abs(d) / 26.0) * 0.40) * on * buzz);
  c = mix(c, vec3f(1.0, 0.95, 0.88), (1.0 - smoothstep(1.2, 3.0, abs(d))) * on * mix(0.6, 1.0, buzz));
  let tip = (w - head) * 4.0 * (half.x + half.y);
  c = screen(c, vec3f(1.0, 0.92, 0.78) * exp(-(tip * tip + d * d) / 260.0) * u.knob.w * (1.0 - u.knob.z) * step(0.01, u.knob.y));
  return mix(all, c, mine());
}
//# target
fn room(px: vec2f) -> vec3f {
  let p = at(u.inv, px).xy; let c = S(px, 0.0); var most = 0.0; var left = 1.0;
  for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.b * (0.35 + 0.5 * m.s) * smoothstep(0.2, 1.0, m.p)); }
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let inside = clamp(0.5 - box(p - m.mid, m.half + 12.0, 6.0) / 6.0, 0.0, 1.0);
    left = kept(left, 1.0 - inside * m.p, m.show * m.b * (0.35 + 0.5 * m.s) * smoothstep(0.2, 1.0, m.p), most);
  }
  return mix(c, vec3f(lum(c)) * vec3f(0.45, 0.455, 0.47), left * most * dusk(p));
}
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = at(u.inv, px).xy; let mid = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5; let e = u.knob.y; let t = u.size.z; let show = u.knob.w;
  let fw = max(length(at(u.inv, px + vec2f(1, 0)).xy - p), 0.3); let ink = u.tint.rgb;
  let q = spin(p - mid, (1.0 - e) * 1.1); let h = half * mix(4.2, 1.0, e) + 12.0 + 3.0 * sin(t * 5.0) * step(0.99, e);
  let all = room(px); let inside = clamp(0.5 - box(p - mid, half + 12.0, 6.0) / 6.0, 0.0, 1.0);
  let d = box(q, h, 4.0); let len = 34.0;
  let arm = step(h.x - len, abs(q.x)) * step(h.y - min(len, h.y * 0.6), abs(q.y));
  var a = (1.0 - smoothstep(2.4, 2.4 + fw * 1.5, abs(d))) * arm;
  let v = p - mid; let gap = max(abs(v.x) - half.x - 48.0, 0.0) + max(abs(v.y) - half.y - 48.0, 0.0);
  a = max(a, (1.0 - smoothstep(0.7, 0.7 + fw * 1.4, min(abs(v.x), abs(v.y)))) * smoothstep(0.0, 8.0, gap) * 0.38 * e * (1.0 - opt(0)));
  for (var i = 0; i < 2; i++) { // two broken lines run around it, one each way
    let hh = half * mix(1.7, 1.0, e) + 26.0 + 13.0 * f32(i); let run = around(v, hh) * (2.0 + 46.0 * f32(i)) + t * (0.34 - 2.6 * f32(i));
    a = max(a, (1.0 - smoothstep(1.1 + 0.9 * f32(i), 1.1 + 0.9 * f32(i) + fw * 1.5, abs(box(v, hh, 16.0 + 13.0 * f32(i))))) * step(0.55, fract(run)) * 0.85 * e);
  }
  let c = mix(all, ink, clamp(a, 0.0, 1.0) * show);
  return mix(all, screen(c, ink * exp(-abs(d) / 16.0) * 0.8 * u.knob.z * show + vec3f(1.0) * inside * u.knob.z * 0.45), mine());
}
//# hologram
fn fx(px: vec2f, s: f32) -> vec3f {
  let up = u.rect2.y; let mid = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5; let t = u.size.z; let H = u.size.y;
  var most = 0.0; for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.lift * (0.6 + 0.4 * m.s)); }
  let own = at(u.inv, px).xy; let all = S(px, 0.0) * mix(vec3f(1.0), vec3f(0.22, 0.225, 0.24), most * dusk(own)); var c = all;
  let hole = box(own - mid, half, u.rect2.x);
  c = screen(c, u.tint.rgb * (exp(-abs(hole) / 9.0) * 0.9 + clamp(-hole * 0.05, 0.0, 1.0) * 0.35) * up);
  let E = u.hits[0].xy; let C = u.hits[1].xy; let along = (E.y - px.y) / max(E.y - C.y, 1.0);
  let off = abs(px.x - mix(E.x, C.x, along)) / (half.x * u.wall.w * mix(0.98, 1.10, along));
  let ray = 0.55 + 0.45 * noise(vec2f((px.x - mix(E.x, C.x, along)) / (mix(0.7, 1.25, along) * 16.0) + 40.0, t * 1.4));
  c = screen(c, u.tint.rgb * 0.95 * smoothstep(1.02, 0.86, off) * smoothstep(0.0, 0.05, along) * (1.0 - smoothstep(0.8, 1.0, along)) * (0.42 - 0.22 * along) * ray * up);
  let jump = step(0.965, hash(vec2f(floor(t * 14.0), floor(px.y / H * 26.0)))) * 16.0;
  let p = at(u.back, px + vec2f(jump, 0.0)); let dx = at(u.back, px + vec2f(1.0 + jump, 0.0)).xy - p.xy; let dy = at(u.back, px + vec2f(jump, 1.0)).xy - p.xy; let fw = max(length(dx) + length(dy), 1e-3) * 0.6;
  let d = box(p.xy - mid, half, u.rect2.x); let cover = clamp(0.5 - d / fw, 0.0, 1.0) * up;
  let split = vec2f(1.0 + jump * 0.4, 0.0); let w = vec3f(app(p.xy - split, dx, dy).r, app(p.xy, dx, dy).g, app(p.xy + split, dx, dy).b);
  let line = 0.80 + 0.20 * sin(p.y * 1.9 - t * 7.0); let sweep = exp(-pow((fract(p.y / 300.0 - t * 0.45) - 0.5) / 0.06, 2.0));
  let l = lum(w); let look = mix(u.tint.rgb * 0.22, mix(u.tint.rgb, vec3f(1.0), 0.45), l) * line + u.tint.rgb * sweep * 0.30 + (w - l) * 0.55;
  c = mix(c, look, cover * (0.90 - 0.08 * hash(vec2f(floor(t * 24.0), 1.0))));
  return mix(all, screen(c, mix(u.tint.rgb, vec3f(1.0), 0.2) * (exp(-abs(d) / 3.0) * 0.9 + exp(-max(d, 0.0) / 34.0) * 0.30) * up), mine());
}
//# highlighter
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = at(u.inv, px).xy; var c = S(px, 0.0);
  for (var i = 0; i < 4; i++) {
    let r = u.cards[i]; let go = u.lifts[i].x; if (go <= 0.0) { continue; }
    let line = opt(0) > 0.5; let half = select((r.w - r.y) * 0.5, 4.5, line); let y = p.y - select((r.y + r.w) * 0.5, r.w + 2.0, line) - sin((p.x - r.x) / 130.0 + f32(i)) * 2.6 + (p.x - r.x) * 0.006;
    let end = mix(r.x, r.z, go) - y * 0.30; let start = r.x - y * 0.30;
    let rough = (noise(vec2f(p.x / 9.0, p.y / 3.0)) - 0.5) * 4.0;
    let d = max(max(abs(y) - half + (noise(vec2f(p.x / 34.0, f32(i))) - 0.5) * 3.0, start - p.x + rough), p.x - end + rough);
    let ink = clamp(0.5 - d, 0.0, 1.0); let streak = 0.94 + 0.10 * noise(vec2f(p.x / 170.0, p.y / 2.6 + f32(i) * 9.0));
    let wet = smoothstep(-5.0, -0.5, d) * 0.20 + exp(-(p.x - start) / 12.0) * 0.14;
    c = mix(c, c * mix(u.tint.rgb, u.tint.rgb * vec3f(1.0, 0.86, 0.72), wet) * streak, ink * min(0.45 + 0.75 * s + 0.4 * opt(0), 1.0) * u.knob.z);
  }
  return c;
}
//# colour-pop
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = at(u.inv, px).xy; var c = S(px, 0.0); let g = lum(c); let grey = mix(g, g * g * (3.0 - 2.0 * g), 0.5);
  var kinds = array<vec3f, 4>(vec3f(0.80, 0.83, 0.90), vec3f(0.36, 0.56, 0.95), vec3f(1.02, 0.84, 0.62), vec3f(0.24, 0.27, 0.36));
  var most = 0.0; var left = 1.0; var wave = 0.0; var rest = vec3f(0.0); var all = 0.0; var rich = 0.0; var edge = vec3f(0.0);
  for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.p); }
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let d = box(p - m.mid, m.half, m.corner); let front = m.p * 1500.0; let on = m.show * m.p;
    wave = max(wave, m.show * smoothstep(0.0, 90.0, front - d) * step(0.001, m.p) * (0.55 + 0.5 * m.s));
    left = kept(left, smoothstep(0.0, 7.0, d), on, most);
    rest += on * kinds[clamp(i32(m.opt.x + 0.5), 0, 3)]; all += on; rich = max(rich, 0.55 * m.s * on);
    edge = screen(edge, vec3f(1.0, 0.70, 0.45) * 0.85 * m.show * exp(-pow((d - front) / 34.0, 2.0)) * step(0.0, d) * (1.0 - m.p));
  }
  c = mix(mix(vec3f(g), c, 1.0 + rich), grey * rest / max(all, 1e-5), wave * left);
  return screen(c, edge);
}
//# x-ray
fn fx(px: vec2f, s: f32) -> vec3f {
  let p0 = at(u.inv, px).xy; let p = vec2f(select(p0.x, u.win.xy.x - p0.x, opt(1) > 0.5), p0.y); let bar = mix(-90.0, u.win.xy.x + 90.0, u.knob.y); let k = u.size.y / 1080.0; var c = S(px, 0.0);
  let inside = clamp(0.5 - box(p - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x), 0.0, 1.0);
  let w = 1.3 * k; let a = lum(S(px + vec2f(-w, -w), 0.0)); let b = lum(S(px + vec2f(w, -w), 0.0)); let e = lum(S(px + vec2f(-w, w), 0.0)); let f = lum(S(px + vec2f(w, w), 0.0));
  let edge = clamp(length(vec2f(b + f - a - e, e + f - a - b)) * 1.25, 0.0, 1.0);
  let g = abs(fract(p / 46.0) - 0.5) * 46.0; let g2 = abs(fract(p / 230.0) - 0.5) * 230.0;
  let lines = max((1.0 - smoothstep(0.0, 1.2, 23.0 - max(g.x, g.y))) * 0.16, (1.0 - smoothstep(0.0, 1.6, 115.0 - max(g2.x, g2.y))) * 0.34);
  var x = u.tint.rgb * (0.55 + 0.62 * (1.0 - lum(c)));
  x += vec3f(0.30, 0.62, 1.0) * lines * 2.0 * opt(0); x = screen(x, vec3f(0.62, 0.92, 1.0) * edge * 1.15);
  let near = exp(-max(bar - p.x, 0.0) / 150.0);
  x = screen(x, vec3f(0.15, 0.50, 0.95) * near * 0.40);
  c = mix(c, x, inside * step(p.x, bar) * clamp(0.55 + s * 0.8, 0.0, 1.0));
  let d = abs(p.x - bar); let tall = smoothstep(430.0, 385.0, abs(p.y - u.win.xy.y * 0.5)); let live = step(0.0, bar + 80.0) * step(bar, u.win.xy.x + 80.0);
  c = screen(c, vec3f(0.30, 0.78, 1.0) * (exp(-d / 26.0) * 0.55 + exp(-d / 5.0) * 0.7) * tall * live);
  return mix(c, vec3f(0.93, 0.99, 1.0), (1.0 - smoothstep(1.2, 2.8, d)) * tall * live);
}
//# fire
fn warmth(kind: f32) -> vec3f { let w = vec3f(1.6, 0.62, 0.22); if (kind > 1.5) { return w.yxz; } if (kind > 0.5) { return w.zyx; } return w; }
// Everything that does not burn turns dark, and every fire lights it up.
fn room(px: vec2f) -> vec3f {
  let p = at(u.inv, px).xy; var c = S(px, 0.0); var most = 0.0; var left = 1.0; var lit = vec3f(0.0);
  for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.p); }
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let d = box(p - m.mid, m.half, m.corner);
    left = kept(left, smoothstep(-6.0, 6.0, d), m.show * m.p, most); lit += warmth(m.opt.x) * exp(-max(d, 0.0) / 120.0) * m.show * m.p;
  }
  c = mix(c, c * vec3f(0.24, 0.20, 0.26), most * 0.86 * left * dusk(p));
  return c + c * lit * (0.6 + 0.5 * noise(vec2f(u.size.z * 7.0, 1.0)));
}
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = at(u.inv, px).xy; let mid = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5; let q = p - mid; let t = u.size.z; let on = u.knob.y;
  let d = box(q, half, u.rect2.x); let all = room(px); let warm = warmth(opt(0));
  let sway = (fbm(vec2f(p.x / 90.0, p.y / 120.0 + t * 1.1)) - 0.47) * 70.0 * smoothstep(half.y, -half.y - 90.0, q.y);
  let z = vec2f(p.x + sway, p.y); let e = box(z - mid, half, u.rect2.x);
  let n = 0.62 * fbm(vec2f(z.x / 30.0, z.y / 52.0 + t * 2.9)) + 0.38 * fbm(vec2f(z.x / 11.0, z.y / 20.0 + t * 5.2));
  let top = smoothstep(half.y + 10.0, -half.y, q.y); let reach = mix(20.0, 350.0 * opt(1) * (0.5 + 0.8 * s), top * top);
  var heat = n * 1.95 - 0.34 - max(e, 0.0) / reach; heat = select(heat, n * 1.5 - 0.10 + e / 7.0, e < 0.0);
  heat = clamp(heat * on - (1.0 - on) * 0.4, 0.0, 1.0);
  let col = mix(mix(vec3f(0.75, 0.08, 0.02), vec3f(1.0, 0.42, 0.06), smoothstep(0.08, 0.40, heat)), vec3f(1.0, 0.93, 0.62), smoothstep(0.36, 0.80, heat));
  let kind = i32(opt(0) + 0.5); var fl = col;
  if (kind == 1) { fl = mix(col.zyx, vec3f(0.55, 0.85, 1.0), 0.18); } if (kind == 2) { fl = mix(col.yxz, vec3f(0.6, 1.0, 0.6), 0.12); }
  let c = mix(all, fl, smoothstep(0.02, 0.26, heat));
  let g = vec2f(p.x / 15.0 + sin(p.y / 40.0 + t * 2.0) * 0.8, p.y / 15.0 + t * 9.0); let id = floor(g); let em = length(fract(g) - 0.5);
  let rise = smoothstep(260.0, 30.0, max(d, 0.0)) * step(q.y, 0.0) * on;
  return mix(all, screen(c, warm * 0.8 * step(0.955, hash(id)) * (1.0 - smoothstep(0.06, 0.17, em)) * rise), mine());
}
//# sticker
fn fx(px: vec2f, s: f32) -> vec3f {
  let up = u.rect2.y; let mid = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5; let rim = 30.0 * opt(0); let R = u.rect2.x + rim;
  var most = 0.0; for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.lift); }
  let all = S(px, 0.0) * mix(vec3f(1.0), vec3f(0.60, 0.605, 0.62), most * dusk(at(u.inv, px).xy)); var c = all;
  let p = at(u.back, px); let dx = at(u.back, px + vec2f(1, 0)).xy - p.xy; let dy = at(u.back, px + vec2f(0, 1)).xy - p.xy; let fw = max(length(dx) + length(dy), 1e-3) * 0.6;
  let q = p.xy - mid; let D = normalize(vec2f(1.0, -0.82)); let L = dot(half + rim, abs(D)) - u.knob.w; let x = dot(q, D);
  let lift = smoothstep(L - 120.0, L, x) * u.knob.w * 0.32;
  c = mix(c, c * vec3f(0.06, 0.09, 0.18), 0.85 * up * soft_box(q - vec2f(4.0 + lift * 0.4, 12.0 + 26.0 * up + lift * 0.5) , half + rim, R, 6.0 + 20.0 * up) * smoothstep(L + 34.0, L - 34.0, x));
  let d = box(q, half + rim, R); let cut = clamp(0.5 - max(d, x - L) / fw, 0.0, 1.0) * smoothstep(0.0, 0.03, up);
  if (cut > 0.0) {
    var w = mix(vec3f(0.995, 0.99, 0.98), app(p.xy, dx, dy), clamp(0.5 - box(q, half, u.rect2.x) / fw, 0.0, 1.0));
    let band = dot(q / half.x, vec2f(0.8, 0.5)) * 2.2 + u.rect2.w * 1.4; let foil = 0.5 + 0.5 * cos(vec3f(0.0, 1.4, 3.2) + band * 5.0);
    w = mix(w, screen(w, foil * vec3f(1.0, 0.7, 0.6) * 0.55), exp(-pow(fract(band * 0.5) - 0.5, 2.0) * 26.0) * min(1.5 * opt(1), 1.0) * up);
    w *= 1.0 - 0.30 * smoothstep(L - 46.0, L, x) * step(1.0, u.knob.w);
    c = mix(c, w, cut);
  }
  if (u.knob.w > 1.0) { // the corner that peels off: the same shape mirrored at the fold
    let m = q + D * 2.0 * (L - x); let over = clamp(0.5 - max(box(m, half + rim, R), x - L) / fw, 0.0, 1.0); let g = clamp((L - x) / u.knob.w, 0.0, 1.0);
    c = mix(c, c * 0.62, soft_box(m + D * 9.0 - vec2f(0.0, 7.0), half + rim, R, 8.0) * step(x, L) * 0.6 * up);
    c = mix(c, mix(vec3f(0.70, 0.73, 0.80), vec3f(0.98, 0.97, 0.95), smoothstep(0.0, 0.34, g)) * (1.0 - 0.16 * smoothstep(0.55, 1.0, g)), over * up);
  }
  return mix(all, c, mine());
}
