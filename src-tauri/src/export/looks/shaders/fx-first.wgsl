//# plain
fn fx(px: vec2f, s: f32) -> vec3f { return S(px, 0.0); }
//# close-up
fn fx(px: vec2f, s: f32) -> vec3f {
      let p = at(u.inv, px);
      var coc = u.rect2.z;
      if (p.z > 0.0) { coc = min(abs(1.0 - u.rect2.w * p.z) * u.rect2.z * 3.4, u.rect2.z * 1.25); }
      return lens(px, coc * (0.35 + s));
    }
//# lift
fn fx(px: vec2f, s: f32) -> vec3f {
  var soft = 0.0; var dim = 0.0;
  for (var i = 0; i < parts(); i++) { let m = part(i); soft = max(soft, m.show * m.lift * (0.35 + m.s)); dim = max(dim, m.show * m.lift * m.opt.y); }
  let c = lens(px, u.rect2.z * soft) * mix(vec3f(1.0), vec3f(0.32, 0.33, 0.35), dim * dusk(at(u.inv, px).xy));
  return mix(c, card(px, c), mine());
}
//# soft-focus
fn fx(px: vec2f, s: f32) -> vec3f {
  let p = at(u.inv, px).xy; var most = 0.0; var left = 1.0; var all = 0.0; var soft = 0.0; var dim = 0.0;
  for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.lift); }
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let on = m.show * m.lift;
    left = kept(left, smoothstep(4.0, 30.0 + 320.0 * m.opt.x, box(p - m.mid, m.half, m.corner)), on, most);
    all += on; soft += on * (0.35 + m.s); dim += on * m.opt.y;
  }
  let away = left * most; let n = max(all, 1e-5);
  return lens(px, away * u.rect2.z * soft / n) * mix(1.0, 1.0 - 0.56 * dim / n * dusk(p), away);
}
//# jelly
fn jelly(px: vec2f, s: f32) -> vec3f {
  var o = vec2f(0.0); var slope = vec2f(0.0);
  for (var i = 0; i < 4; i++) {
    let h = u.hits[i];
    if (h.z < 0.0) { continue; }
    let d = px - h.xy; let r = max(length(d), 0.001); let dir = d / r;
    let sg = mix(38.0, 110.0, opt(1)) * h.w;
    let g = exp(-r * r / (2.0 * sg * sg)) * spring(h.z, mix(12.0, 22.0, opt(0)), mix(7.4, 1.8, opt(0)));
    o += d * g * 0.62 * s;
    slope += dir * g * (r / sg) * 1.5 * s;
    let front = r - h.z * 620.0 * h.w;
    let w = 46.0 * h.w;
    let ring = exp(-front * front / (w * w)) * exp(-4.0 * h.z) * smoothstep(0.0, 40.0 * h.w, r);
    o += dir * sin(front / w * 2.4) * ring * 13.0 * h.w * s;
    slope += dir * cos(front / w * 2.4) * ring * 0.55 * s;
  }
  let l = dot(slope, normalize(vec2f(-0.55, -0.85)));
  var c = S(px + o, 0.0);
  c = mix(c, c * vec3f(0.30, 0.38, 0.58), clamp(-l * 0.62, 0.0, 0.75));
  return screen(c, vec3f(1.0, 0.97, 0.92) * clamp(l * 0.55, 0.0, 0.8));
}
fn fx(px: vec2f, s: f32) -> vec3f { return jelly(px, s * 1.5); }
//# water
fn water(px: vec2f, s: f32) -> vec3f {
  var n = vec2f(0.0); var curve = 0.0;
  for (var i = 0; i < 4; i++) {
    let h = u.hits[i];
    if (h.z < 0.0) { continue; }
    let d = px - h.xy; let r = max(length(d), 0.001);
    let wave = mix(56.0, 14.0, opt(0)) * h.w;
    let front = r - (30.0 + h.z * mix(140.0, 520.0, opt(1))) * h.w;
    let inside = exp(-pow(min(front, 0.0) / (wave * 3.4), 2.0)) * exp(-pow(max(front, 0.0) / (wave * 0.55), 2.0));
    let a = inside * exp(-1.9 * h.z) * smoothstep(0.0, 0.07, h.z) * smoothstep(0.0, wave * 1.2, r) * s;
    let ph = front / wave * TAU * 0.62;
    n += d / r * cos(ph) * a;
    curve += sin(ph) * a;
  }
  let k = u.size.y * 0.0105;
  var c = vec3f(S(px - n * k * 0.86, 0.0).r, S(px - n * k, 0.0).g, S(px - n * k * 1.16, 0.0).b);
  c *= 1.0 + curve * 0.20;
  let up = normalize(vec3f(-n * 1.25, 1.0));
  let hi = pow(max(dot(up, normalize(vec3f(-0.42, -0.58, 0.72))), 0.0), 46.0) * smoothstep(0.05, 0.4, length(n));
  let lo = pow(max(dot(up, normalize(vec3f(0.5, 0.62, 0.74))), 0.0), 20.0) * smoothstep(0.05, 0.5, length(n));
  c = mix(c, c * vec3f(0.42, 0.62, 0.82), clamp(lo * 0.55, 0.0, 0.8));
  return screen(c, vec3f(1.0, 0.95, 0.86) * hi * 1.0);
}
fn fx(px: vec2f, s: f32) -> vec3f { return water(px, 0.45 + s); }
//# splash
fn drops(px: vec2f, h: vec4f) -> f32 {
  let t = h.z;
  let k = h.w;
  var d = length((px - h.xy - vec2f(0.0, -10.0 * k * sin(min(t * 9.0, 3.1)))) * vec2f(1.0, 1.0 + t * 2.0)) - 21.0 * k * (1.0 - smoothstep(0.04, 0.26, t)) * smoothstep(0.0, 0.07, t);
  if (t > 0.3) { d = 1e4; }
  for (var i = 0; i < 15; i++) {
    let f = f32(i); if (f > 3.0 + 12.0 * opt(0)) { continue; }
    let a = -1.5708 + (f / 14.0 - 0.5) * 2.75 + (hash(vec2f(f, 3.0)) - 0.5) * 0.24;
    let v = (250.0 + 330.0 * hash(vec2f(f, 9.0))) * k;
    let born = t - 0.02;
    if (born < 0.0) { continue; }
    let life = 0.62 + 0.42 * hash(vec2f(f, 5.0));
    let g = 1180.0 * k;
    let p = h.xy + vec2f(cos(a), sin(a) * 1.18) * v * born + vec2f(0.0, 0.5 * g * born * born);
    let vel = vec2f(cos(a), sin(a) * 1.18) * v + vec2f(0.0, g * born);
    let r = (5.0 + 11.0 * hash(vec2f(f, 1.0))) * k * (1.0 - smoothstep(life * 0.62, life, born));
    if (r < 0.5) { continue; }
    let q = px - p;
    let dir = vel / max(length(vel), 1.0);
    let long = 1.0 + min(length(vel) / (2600.0 * k), 0.34);
    let e = vec2f(dot(q, dir) / long, dot(q, vec2f(-dir.y, dir.x)) * sqrt(long));
    let di = length(e) - r;
    let sm = 13.0 * k * (1.0 - smoothstep(0.05, 0.3, t)) + 0.01;
    let m = clamp(0.5 + 0.5 * (di - d) / sm, 0.0, 1.0);
    d = mix(di, d, m) - sm * m * (1.0 - m);
  }
  return d;
}
fn splash(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var i = 0; i < 4; i++) {
    var h = u.hits[i];
    if (h.z < 0.0 || h.z > 1.15) { continue; }
    h.w *= 0.72 + 0.5 * s;
    if (distance(px, h.xy) > 440.0 * h.w) { continue; }
    let rr = length((px - h.xy) * vec2f(1.0, 2.1));
    let ring = exp(-pow((rr - h.z * 250.0 * h.w) / (9.0 * h.w), 2.0)) * exp(-3.4 * h.z);
    c = screen(mix(c, c * 0.6, ring * 0.5), u.tint.rgb * ring * 0.45);
    let sh = drops(px - vec2f(5.0, 13.0) * h.w, h);
    c = mix(c, c * vec3f(0.25, 0.33, 0.5), 0.34 * (1.0 - smoothstep(-6.0 * h.w, 9.0 * h.w, sh)));
    let d = drops(px, h);
    let e = 1.3;
    let g = vec2f(drops(px + vec2f(e, 0.0), h) - d, drops(px + vec2f(0.0, e), h) - d) / e;
    let cover = clamp(0.5 - d, 0.0, 1.0);
    if (cover <= 0.0) { continue; }
    let depth = clamp(-d / (11.0 * h.w), 0.0, 1.0);
    let tilt = 1.0 - depth;
    let n = normalize(vec3f(g * tilt, sqrt(max(1.0 - tilt * tilt, 0.02))));
    var glass = S(px - n.xy * 26.0 * h.w, 1.0) * mix(vec3f(1.0), u.tint.rgb, 0.75) + u.tint.rgb * 0.16;
    glass = mix(glass, glass * (u.tint.rgb * 0.5 + 0.08), pow(tilt, 3.0) * 0.8 * clamp(0.6 + dot(n.xy, vec2f(0.4, 0.7)), 0.0, 1.0));
    glass += vec3f(1.0) * pow(max(dot(n, normalize(vec3f(-0.5, -0.62, 0.62))), 0.0), 34.0);
    glass += mix(u.tint.rgb, vec3f(1.0), 0.3) * pow(max(dot(n, normalize(vec3f(0.45, 0.75, 0.5))), 0.0), 7.0) * 0.55;
    c = mix(c, min(glass, vec3f(1.0)), cover);
  }
  return c;
}
fn fx(px: vec2f, s: f32) -> vec3f { return splash(px, s); }
//# light
fn light(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var i = 0; i < 4; i++) {
    let h = u.hits[i];
    if (h.z < 0.0) { continue; }
    let r = distance(px, h.xy) / h.w / mix(0.5, 1.5, opt(0));
    let up = smoothstep(0.0, 0.06, h.z) * exp(-3.1 * h.z);
    let wide = 60.0 + 210.0 * (1.0 - exp(-4.0 * h.z));
    let g = exp(-r * r / (wide * wide)) * up;
    let core = exp(-r * r / (26.0 * 26.0)) * smoothstep(0.0, 0.03, h.z) * exp(-9.0 * h.z);
    c = mix(c, c * mix(vec3f(1.0), u.tint.rgb, 0.85), clamp(g * 1.15 * s, 0.0, 1.0));
    c = screen(c, u.tint.rgb * g * 0.42 * s + vec3f(1.0, 0.95, 0.88) * core * s);
    let edge = 230.0 * (1.0 - exp(-4.4 * h.z));
    let rim = exp(-pow((r - edge) / 3.2, 2.0)) * exp(-2.8 * h.z) * smoothstep(0.0, 0.05, h.z);
    c = mix(c, screen(u.tint.rgb, vec3f(0.35)), clamp(rim * 0.8 * s, 0.0, 1.0));
  }
  return c;
}
fn fx(px: vec2f, s: f32) -> vec3f { return light(px, 0.35 + s); }
//# motion-blur
fn shutter(px: vec2f, s: f32) -> vec3f {
  let mid = u.size.xy * 0.5;
  let j = hash(px + u.size.z) - 0.5;
  var sum = vec3f(0.0);
  for (var i = 0; i < 18; i++) {
    let t = (f32(i) + 0.5 + j) / 18.0 - 0.5;
    let c = S(mid + (px - mid) * (1.0 + (u.move_.z - 1.0) * t) + u.move_.xy * t, 0.0);
    sum += c * c;
  }
  return sqrt(sum / 18.0);
}
fn fx(px: vec2f, s: f32) -> vec3f { return shutter(px, s); }
//# silk
const SILK = array<vec3f, 5>(vec3f(0.11, 0.23, 0.52), vec3f(0.16, 0.54, 0.80), vec3f(1.0, 0.36, 0.25), vec3f(1.0, 0.62, 0.32), vec3f(1.0, 0.87, 0.66));
const DEEP = array<vec3f, 5>(vec3f(0.025, 0.06, 0.18), vec3f(0.03, 0.17, 0.40), vec3f(0.56, 0.10, 0.17), vec3f(0.80, 0.25, 0.17), vec3f(0.96, 0.52, 0.31));
fn silk(px: vec2f, p: f32, s: f32) -> vec3f {
  let q = px / u.size.y; let w = u.size.x / u.size.y; let t = u.size.z;
  var c = S(px, 0.0);
  for (var i = 0; i < 6; i++) {
    let f = f32(i);
    let go = clamp(p * 1.55 - f * 0.105 , 0.0, 1.0);
    let ease = go * go * (3.0 - 2.0 * go);
    let bend = 0.17 * sin(q.y * 2.6 + t * 1.5 + f * 0.55) + 0.06 * sin(q.y * 6.1 - t * 2.1 + f * 1.7);
    let x = q.x + 0.32 * (q.y - 0.5) - mix(-0.62, w + 0.62, ease) + bend * (0.55 + 0.6 * s);
    if (x > 0.0) { c = mix(c, c * vec3f(0.10, 0.12, 0.24), 0.62 * exp(-x / 0.055) * smoothstep(0.0, 0.02, go)); continue; }
    if (i == 5) { c = T(px, 0.0); continue; }
    let tone = pal(opt(0), i);
    let fold = 0.5 + 0.5 * sin(x * mix(8.0, 26.0, opt(1)) + bend * 14.0 + q.y * 2.0 + f);
    var deep = DEEP; var sheet = mix(select(tone * tone * 0.62, deep[i], opt(0) < 0.5), screen(tone, vec3f(0.12)), fold * fold * (3.0 - 2.0 * fold));
    sheet *= 0.955 + 0.06 * sin((x + bend * 0.35) * 420.0);
    sheet = screen(sheet, vec3f(1.0, 0.93, 0.82) * exp(x / 0.010) * 0.75 + vec3f(1.0, 0.9, 0.8) * exp(x / 0.06) * 0.24);
    c = mix(c, sheet, smoothstep(0.0, -0.0022, x));
  }
  return c;
}
fn fx(px: vec2f, s: f32) -> vec3f { return silk(px, u.knob.y, s); }
//# whip
fn whip(px: vec2f, s: f32) -> vec3f {
  let side = opt(0) > 1.5; let w = select(u.size.x, u.size.y, side); let off = u.knob.z; let v = u.knob.w;
  let j = hash(px) - 0.5;
  var sum = vec3f(0.0);
  for (var i = 0; i < 26; i++) {
    let t = (f32(i) + 0.5 + j) / 26.0 - 0.5;
    let x = select(px.x, px.y, side) + (off + t * v * (0.35 + s)) * w;
    let y = select(px.y, px.x, side) + sin(x / w * 3.14) * v * 9.0;
    var c: vec3f;
    if (x < w) { let at_ = vec2f(max(x, 0.5), y); c = S(select(at_, at_.yx, side), 0.0); } else { let at_ = vec2f(min(x - w, w - 0.5), y); c = T(select(at_, at_.yx, side), 0.0); }
    sum += c * c;
  }
  return sqrt(sum / 26.0);
}
fn fx(px: vec2f, s: f32) -> vec3f { return whip(px, s); }
//# fly-through
fn through(px: vec2f, s: f32) -> vec3f {
  let mid = u.rect.xy; let d = px - mid; let p = u.knob.y;
  let e = p * p * (3.0 - 2.0 * p);
  let rush = sin(p * 3.14159);
  let way = 1.0 - 2.0 * opt(0); let j = hash(px + u.size.z) - 0.5;
  var a = vec3f(0.0); var b = vec3f(0.0);
  for (var i = 0; i < 22; i++) {
    let t = (f32(i) + 0.5 + j) / 22.0 - 0.5;
    let k = exp(-(e * 2.2 * way + t * rush * 0.50 * (0.4 + s)));
    let m = exp((1.0 - e) * 0.55 * way - t * rush * 0.34 * (0.4 + s));
    let fr = 1.0 + 0.012 * rush;
    let ca = vec3f(S(mirrored(mid + d * k * fr), 0.0).r, S(mirrored(mid + d * k), 0.0).g, S(mirrored(mid + d * k / fr), 0.0).b);
    let at_b = u.size.xy * 0.5 + (px - u.size.xy * 0.5) * m;
    let cb = T(mirrored(at_b), 0.0);
    a += ca * ca; b += cb * cb;
  }
  let r = length(d) / u.size.y;
  let open = smoothstep(r - 0.28, r + 0.28, (p - 0.24) * 3.1);
  return screen(mix(sqrt(a / 22.0), sqrt(b / 22.0), open), vec3f(1.0, 0.9, 0.76) * rush * rush * 0.16);
}
fn fx(px: vec2f, s: f32) -> vec3f { return through(px, s); }
//# sunlight
// The sun through a window. Settings: window, how high the sun is, leaves, time of day, softness.
fn sunlight(px: vec2f, s: f32) -> vec3f {
  let t = u.size.z; let c = S(px, 0.0); let kind = i32(opt(0) + 0.5); let hour = i32(opt(3) + 0.5);
  let q = px / u.size.y - vec2f(0.86, 0.46);
  let far = clamp(0.5 + q.y * 0.6 - q.x * 0.25, 0.0, 1.2);
  let r = spin(q, mix(0.06, 0.92, opt(1))); let w = vec2f(r.x + r.y * mix(0.72, 0.12, opt(1)), r.y);
  let soft = (0.018 + 0.05 * far) * mix(0.18, 1.9, opt(4));
  var lit = 1.0;
  if (kind < 5) {
    var cell = vec2f(0.40, 0.30); var d = box(w, vec2f(0.78, 0.60), 0.0); var bar = 0.014;
    if (kind == 1) { cell = vec2f(0.27, 1.24); d = box(w, vec2f(0.675, 0.62), 0.0); bar = 0.022; }
    if (kind == 2) { cell = vec2f(0.28, 0.28); let y = w.y - 0.02; let v = vec2f(w.x + 0.12, y); d = select(max(abs(v.x) - 0.42, y - 0.56), length(v) - 0.42, y < 0.0); }
    if (kind == 3) { cell = vec2f(0.60, 0.60); d = length(w) - 0.56; bar = 0.020; }
    let g = abs(fract((w + select(vec2f(0.0), vec2f(0.12, -0.02), kind == 2)) / cell + 0.5) - 0.5) * cell;
    lit = smoothstep(0.0, soft, g.x - bar) * smoothstep(0.0, soft, g.y - bar);
    if (kind == 4) { d = box(w, vec2f(0.88, 0.62), 0.0); let y = abs(fract(w.y / 0.092) - 0.5) * 0.092; lit = smoothstep(-soft * 0.42, soft * 0.42, 0.027 - y) * smoothstep(0.0, soft * 0.6, abs(abs(w.x) - 0.46) - 0.007); }
    lit *= smoothstep(soft * 0.8, -soft * 0.8, d);
  }
  let sway = vec2f(sin(t * 0.9 + r.y * 3.0) + 0.5 * sin(t * 1.7 + r.x * 5.0), cos(t * 0.7 + r.x * 2.0)) * 0.022;
  let at_ = mat2x2f(0.5, -0.86, 0.86, 0.5) * (r + sway);
  let leaves = smoothstep(0.47 - soft * 2.2, 0.53 + soft * 2.2, fbm(at_ * vec2f(3.0, 7.5) + 3.7) + 0.20 * (r.x + 0.32) + (0.5 - opt(2)) * 0.5);
  lit *= mix(1.0, leaves, 0.92 * smoothstep(0.0, 0.10, opt(2)));
  var cool = vec3f(0.56, 0.60, 0.74); var gain = vec3f(1.05, 1.0, 0.90); var add = vec3f(0.130, 0.094, 0.049);
  if (hour == 1) { cool = vec3f(0.62, 0.66, 0.74); gain = vec3f(1.07, 1.06, 1.03); add = vec3f(0.070, 0.066, 0.055); }
  if (hour == 2) { cool = vec3f(0.40, 0.45, 0.62); gain = vec3f(1.10, 0.90, 0.70); add = vec3f(0.270, 0.105, 0.035); }
  let shade = c * mix(vec3f(1.0), cool, clamp(0.62 + s * 0.38, 0.0, 1.0) * min(s * 1.6, 1.0));
  return mix(shade, screen(c * mix(vec3f(1.0), gain, min(s, 1.0)), add * s), lit);
}
fn fx(px: vec2f, s: f32) -> vec3f { return sunlight(px, s * 1.35); }
//# glow
fn glow(px: vec2f, s: f32) -> vec3f {
  let c = S(px, 0.0);
  var b = vec3f(0.0);
  for (var i = 2; i < 7; i++) {
    let m = S(px, f32(i));
    b += m * smoothstep(0.42, 0.95, lum(m)) * mix(vec3f(1.0), u.tint.rgb, 0.35 + 0.10 * f32(i)) * mix(1.5 - 0.22 * f32(i), 0.3 + 0.2 * f32(i), opt(0));
  }
  let base = c * c * (3.0 - 2.0 * c);
  // Words keep their contrast: the shine goes where the surroundings are dark, not onto small text.
  let open = 1.0 - smoothstep(0.55, 0.92, lum(S(px, 3.0)));
  return screen(mix(c, base, 0.35 * s), b / 5.0 * mix(0.10, 1.25, open) * s);
}
fn fx(px: vec2f, s: f32) -> vec3f { return glow(px, s * 1.4); }
//# film
fn film(px: vec2f, s: f32) -> vec3f {
  var c = mix(S(px, 0.0), S(px, 1.0), 0.28 * s);
  let near = lum(S(px, 3.0)); let wide = lum(S(px, 4.6));
  let open = 1.0 - smoothstep(0.34, 0.60, lum(S(px, 5.0 + log2(u.size.y / 720.0))));
  c = screen(c, vec3f(1.0, 0.34, 0.12) * 2.0 * opt(1) * clamp(max(near, wide) - lum(c), 0.0, 1.0) * open * 1.25 * s);
  var g = c * mix(vec3f(0.97, 1.0, 1.05), vec3f(1.12, 1.0, 0.80), opt(1)) + vec3f(0.020, 0.026, 0.045);
  g = mix(g, g * g * (3.0 - 2.0 * g), 0.55);
  g = mix(vec3f(lum(g)), g, 0.86);
  let f = floor(u.size.z * 24.0);
  let cell = px * 1080.0 / u.size.y / 1.6;
  let n = (noise(cell + f * 17.3) + noise(cell * 1.9 + f * 31.7 + 40.0) - 1.0);
  let l = lum(g);
  g += n * 0.40 * opt(0) * s * (0.35 + 0.65 * (1.0 - abs(l * 2.0 - 1.0)));
  let v = length((px / u.size.xy - 0.5) * vec2f(1.0, 0.85));
  g *= 1.0 - 1.5 * opt(2) * s * smoothstep(0.34, 0.78, v);
  return mix(c, g, clamp(0.3 + s * 0.7, 0.0, 1.0));
}
fn fx(px: vec2f, s: f32) -> vec3f { return film(px, s * 1.3); }
//# drawn
fn drawn(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  let boil = floor(u.size.z * 7.0);
  let q = px + (vec2f(noise(px / 34.0 + boil * 3.1), noise(px / 34.0 + boil * 5.7 + 90.0)) - 0.5) * 3.0 * (u.size.y / 1080.0);
  var d = 1e5; var along = 0.0; var shadow = 1e5;
  for (var i = 0; i < 39; i++) {
    let a = u.pts[i]; let b = u.pts[i + 1];
    if (b.z <= 0.0 || a.w >= u.knob.y) { continue; }
    let cut = clamp((u.knob.y - a.w) / max(b.w - a.w, 1e-4), 0.0, 1.0);
    let ba = (b.xy - a.xy) * cut; 
    let h = clamp(dot(q - a.xy, ba) / max(dot(ba, ba), 0.01), 0.0, 1.0);
    let w = mix(a.z, b.z, h * cut);
    let di = length(q - a.xy - ba * h) - w;
    if (di < d) { d = di; along = mix(a.w, b.w, h * cut); }
    let hs = clamp(dot(q - vec2f(2.0, 7.0) - a.xy, ba) / max(dot(ba, ba), 0.01), 0.0, 1.0);
    shadow = min(shadow, length(q - vec2f(2.0, 7.0) - a.xy - ba * hs) - w);
  }
  c = mix(c, c * vec3f(0.28, 0.24, 0.34), 0.38 * (1.0 - smoothstep(-4.0, 11.0, shadow)));
  let dry = smoothstep(0.30, 0.62, noise(vec2f(along * 260.0, d * 0.7)) + 0.35 - 0.2 * along);
  let ink = u.tint.rgb * (0.94 + 0.10 * noise(px / 5.0));
  let body = mix(ink, screen(ink, vec3f(0.18, 0.13, 0.10)), smoothstep(-9.0, -2.0, d) * 0.5);
  return mix(c, body, clamp(0.5 - d, 0.0, 1.0) * mix(0.90, 1.0, dry) * u.knob.z);
}
fn fx(px: vec2f, s: f32) -> vec3f { return drawn(px, s); }
//# magnifier
fn loupe(px: vec2f, s: f32) -> vec3f {
  let h = u.hits[0]; let R = h.w * (0.8 + 0.4 * s); let on = h.z;
  let d = px - h.xy; let n_ = select(2.0, 6.0, opt(1) > 0.5); let r = pow(pow(abs(d.x), n_) + pow(abs(d.y), n_), 1.0 / n_) / R;
  var c = S(px, 0.0);
  let sh = length(d - vec2f(0.0, R * 0.20)) / R;
  c = mix(c, c * vec3f(0.10, 0.14, 0.26), 0.60 * on * (1.0 - smoothstep(0.72, 1.38, sh)));
  if (r > 1.02) { return c; }
  let bend = pow(clamp((r - 0.80) / 0.20, 0.0, 1.0), 2.2);
  let mag = mix(1.0, mix(0.80, 0.32, opt(0)), on);
  let k = mag + (1.20 - mag) * bend;
  let p = h.xy + d * k;
  let f = 1.0 / mag;
  var g = vec3f(scene(h.xy + d * (k + 0.035 * bend), f).r, 0.0, 0.0);
  let mid = scene(p, f);
  g = vec3f(mix(mid.r, g.r, smoothstep(0.0, 0.1, bend)), mid.g, mix(mid.b, scene(h.xy + d * (k - 0.035 * bend), f).b, smoothstep(0.0, 0.1, bend)));
  let n = d / max(length(d), 0.001);
  let toward = dot(n, normalize(vec2f(-0.5, -0.86)));
  let rim = smoothstep(0.90, 0.985, r);
  g = mix(g, g * vec3f(0.55, 0.64, 0.82), rim * 0.55 * clamp(0.5 - toward * 0.8, 0.0, 1.0));
  g = screen(g, vec3f(1.0, 0.99, 0.96) * (rim * pow(max(toward, 0.0), 1.6) * 0.95 + rim * pow(max(-toward, 0.0), 5.0) * 0.6));
  g = screen(g, vec3f(1.0) * 0.16 * smoothstep(0.55, 0.0, length(d / R - vec2f(-0.26, -0.50)) ) );
  return mix(c, g, clamp((1.0 - r) * R + 0.5, 0.0, 1.0) * on);
}
fn fx(px: vec2f, s: f32) -> vec3f { return loupe(px, s); }
//# stage-light
// Several of them light one dark stage: where one pool lies, the others do not darken it.
fn fx(px: vec2f, s: f32) -> vec3f {
  let c = S(px, 0.0); var most = 0.0; var dark = 0.0;
  for (var i = 0; i < parts(); i++) { let m = part(i); most = max(most, m.show * m.p); }
  for (var i = 0; i < parts(); i++) { let m = part(i); dark = max(dark, m.show * m.p / max(most, 1e-5) * clamp(0.45 + m.s * 0.6, 0.0, 1.0)); }
  var o = mix(c, c * c * vec3f(0.12, 0.17, 0.34) + c * vec3f(0.05, 0.075, 0.16), dark * dusk(at(u.inv, px).xy));
  let dust = 0.72 + 0.56 * fbm(px / u.size.y * 5.0 + vec2f(u.size.z * 0.06, u.size.z * -0.10));
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let R = m.size * mix(0.55, 1.45, m.opt.y); let r = length((px - m.spot) / vec2f(R * 1.16, R));
    let pool = 1.0 - smoothstep(0.66, 1.22, r); let halo = exp(-max(r - 1.0, 0.0) * 1.7) * 0.22;
    o = mix(o, c * mix(vec3f(1.0), m.tint, 0.16) * 1.03, clamp(pool + halo * 0.6, 0.0, 1.0) * m.show * m.p / max(most, 1e-5));
  }
  for (var i = 0; i < parts(); i++) {
    let m = part(i); let R = m.size * mix(0.55, 1.45, m.opt.y); let on = m.show * m.p / max(most, 1e-5);
    let from_ = vec2f(select(select(m.spot.x + (u.size.x * 0.5 - m.spot.x) * 0.72, -0.12 * u.size.x, m.opt.x < 0.5), 1.12 * u.size.x, m.opt.x > 1.5), -u.size.y * 0.42);
    let ax = m.spot - from_; let len = length(ax); let dir = ax / len;
    let v = px - from_; let l = dot(v, dir); let side = abs(dot(v, vec2f(-dir.y, dir.x)));
    let wide = R * 1.10 * clamp(l / len, 0.02, 2.0);
    let cone = (1.0 - smoothstep(0.62, 1.06, side / wide)) * (0.55 + 0.45 * exp(-pow(side / wide, 2.0) * 3.0)) * smoothstep(1.02, 0.70, l / len) * smoothstep(1.25, 0.25, l / len);
    o = screen(o, m.tint * cone * dust * 0.72 * m.s * on);
  }
  return mix(c, o, most);
}
