//# layers
// Every part of the window floats at its own height.
fn vert(v: u32, i: u32) -> V {
  let c = u.cards[i]; let up = u.lifts[i].x; let k = u.wall.w; let b = cube(v);
  let half = (c.zw - c.xy) * 0.5; let thick = select(4.0, 9.0, i == 0u);
  let at_ = (c.xy + c.zw) * 0.5 + b.p.xy * half;
  let p = vec3f(at_ - u.win.xy * 0.5, -up - thick + b.p.z * thick) * k;
  return made(posed(p), normalize(turned(b.n)), at_, vec4f(f32(i), abs(b.n.z), b.p.z, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let i = i32(v.more.x + 0.5); let c = u.cards[i]; let half = (c.zw - c.xy) * 0.5; let mid = (c.xy + c.zw) * 0.5;
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let n = normalize(v.n);
  var col = window(v.uv, dx, dy).rgb;
  if (v.more.y < 0.5) { there *= sits(); return vec4f(lit(mix(vec3f(0.95, 0.93, 0.90), col, 0.35), n, v.p, 0.2), 1.0); }
  let fw = max(length(dx) + length(dy), 1e-3) * 0.6;
  if (i == 0) {
    for (var j = 1; j < 8; j++) {
      let q = u.cards[j]; let l = u.lifts[j]; if (l.x < 0.5) { continue; }
      let h = (q.zw - q.xy) * 0.5; let m = (q.xy + q.zw) * 0.5; let go = clamp(l.x / 30.0, 0.0, 1.0);
      let hole = clamp(0.5 - box(v.uv - m, h, l.y) / fw, 0.0, 1.0); seat.w *= 1.0 - hole * go;
      col = mix(col, mix(vec3f(0.80, 0.84, 0.90), whole(textureSampleLevel(apps, samp, m / u.win.xy, i32(u.pics.y), 7.0)).rgb, 0.25), hole * go * 0.9 * sits());
      col = mix(col, col * vec3f(0.20, 0.26, 0.42), 0.72 * go * soft_box(v.uv - m - vec2f(0.42, 0.62) / 0.66 * l.x * 0.55, h, l.y, 5.0 + l.x * 0.16));
    }
  }
  let r = select(u.lifts[i].y, u.look.x, i == 0);
  return vec4f(lit(col, n, v.p, 0.5), clamp(0.5 - box(v.uv - mid, half, r) / fw, 0.0, 1.0));
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 70.0, 0.75 * u.knob.y); }
//# pop-up
// The window lies down like a book and its parts stand up from it.
fn vert(v: u32, i: u32) -> V {
  let c = u.cards[i]; let a = u.lifts[i].x; let k = u.wall.w; let b = cube(v);
  let half = (c.zw - c.xy) * 0.5; let thick = select(3.0, 9.0, i == 0u);
  let at_ = (c.xy + c.zw) * 0.5 + b.p.xy * half;
  var q = vec3f(at_.x - u.win.xy.x * 0.5, at_.y - c.w, -thick + b.p.z * thick);
  q = about_x(q, a); let n = about_x(b.n, a);
  q.y += c.w - u.win.xy.y * 0.5;
  return made(posed(q * k), normalize(turned(n)), at_, vec4f(f32(i), abs(b.n.z), b.p.z, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let i = i32(v.more.x + 0.5); let c = u.cards[i]; let half = (c.zw - c.xy) * 0.5; let mid = (c.xy + c.zw) * 0.5;
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let n = normalize(v.n);
  var col = window(v.uv, dx, dy).rgb;
  if (v.more.y < 0.5) { there *= sits(); return vec4f(lit(vec3f(0.96, 0.93, 0.88), n, v.p, 0.2), 1.0); }
  let fw = max(length(dx) + length(dy), 1e-3) * 0.6;
  if (v.more.z > 0.5) { there *= sits(); col = vec3f(0.95, 0.91, 0.85); }
  if (i == 0) {
    for (var j = 1; j < 8; j++) {
      let q = u.cards[j]; let a = u.lifts[j].x; if (abs(a) < 0.01) { continue; }
      let h = (q.zw - q.xy) * 0.5; let m = (q.xy + q.zw) * 0.5; let go = clamp(abs(a) * 3.0, 0.0, 1.0);
      let hole = clamp(0.5 - box(v.uv - m, h, 6.0) / fw, 0.0, 1.0); seat.w *= 1.0 - hole * go;
      col = mix(col, vec3f(0.86, 0.85, 0.84), hole * go * sits());
      let tall = h.y * 2.0 * sin(abs(a)); let s = vec2f(m.x + tall * 0.30, q.w + tall * 0.02 - tall * 0.30);
      col = mix(col, col * vec3f(0.24, 0.28, 0.42), 0.62 * go * soft_box(v.uv - s, vec2f(h.x, tall * 0.30 + 3.0), 4.0, 6.0 + tall * 0.09));
    }
  }
  return vec4f(lit(col, n, v.p, 0.35), clamp(0.5 - box(v.uv - mid, half, select(8.0, u.look.x, i == 0)) / fw, 0.0, 1.0));
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 70.0, 0.75 * u.knob.y); }
//# skyline
// The picture as a city: the darker a spot, the taller its tower.
const N = vec2f(64.0, 36.0);
fn vert(v: u32, i: u32) -> V {
  let id = vec2f(f32(i % 64u), f32(i / 64u)); let k = u.wall.w; let b = cube(v);
  let c = (id + 0.5) / N; let e = u.knob.y;
  let near = whole(textureSampleLevel(apps, samp, c, i32(u.pics.y), 4.6)); let l = lum(near.rgb);
  let wave = 0.5 + 0.5 * sin(u.size.z * 2.2 - length(c - 0.5) * 11.0);
  let go = smoothstep(0.0, 1.0, clamp(e * 2.2 - length(c - vec2f(0.0, 1.0)) * 0.9, 0.0, 1.0));
  let tall = go * near.a * (pow(max(select(0.94 - l, l - 0.30, opt(2) > 0.5), 0.0), 0.7) * 400.0 * opt(1) * (0.5 + u.knob.x) * (0.86 + 0.24 * wave)) + 1.0;
  let at_ = (id + 0.5 + b.p.xy * 0.5) / N * u.win.xy;
  let p = vec3f(at_ - u.win.xy * 0.5, -tall * (0.5 - 0.5 * b.p.z)) * k;
  return made(posed(p), normalize(turned(b.n)), at_ - b.n.xy * 0.8, vec4f(b.p.xy, abs(b.n.z), 0.5 - 0.5 * b.p.z + (tall - 1.0) * 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let n = normalize(v.n);
  var c = window(v.uv, dx, dy).rgb;
  if (v.more.z > 0.5) {
    let e = max(abs(v.more.x), abs(v.more.y)); let w = max(fwidth(v.more.x), fwidth(v.more.y));
    let on = smoothstep(0.0, 0.3, u.knob.y);
    c = mix(c, screen(c, vec3f(0.30, 0.28, 0.25)), smoothstep(1.0 - 2.5 * w - 0.05, 1.0, e) * on * 0.8);
    return vec4f(lit(c, n, v.p, 0.4), 1.0);
  }
  there *= sits(); let base = app(v.uv, vec2f(14.0, 0.0), vec2f(0.0, 14.0));
  return vec4f(lit(screen(base, vec3f(0.10, 0.12, 0.17)), n, v.p, 0.2) * mix(0.50, 1.08, v.more.w), 1.0);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 60.0, 0.8); }
//# cloth
// The window is a sheet in the wind.
fn place(q: vec2f) -> vec3f {
  let t = u.size.z * mix(0.5, 1.5, opt(1)); let a = u.knob.y * (0.35 + u.knob.x); let k = u.wall.w;
  let k3 = min(length(q * vec2f(1.6, 1.0)), length((q - vec2f(1.0, 0.0)) * vec2f(1.6, 1.0)));
  let free = select(select(0.25 + 0.75 * smoothstep(0.0, 0.8, q.x), 0.15 + 0.95 * smoothstep(0.0, 0.9, q.y), opt(0) > 0.5), 1.25 * smoothstep(0.0, 1.0, k3), opt(0) > 1.5);
  let z = sin(q.x * 6.6 - t * 3.0 + q.y * 1.9) * 54.0 + sin(q.x * 12.1 - t * 4.7 - q.y * 3.4) * 17.0 + sin(q.y * 6.0 + t * 1.9 + q.x * 3.0) * 20.0;
  let w = (q - 0.5) * u.win.xy;
  return posed(vec3f(w.x * (1.0 - 0.03 * a) + sin(q.y * 5.0 + t * 2.1) * 9.0 * a * free, w.y + sin(q.x * 5.2 - t * 2.6) * 22.0 * a * free, z * a * free) * k);
}
fn vert(v: u32, i: u32) -> V {
  let q = grid(v, 90u, 50u); let e = 0.004; let p = place(q);
  return made(p, -normalize(cross(place(q + vec2f(e, 0.0)) - p, place(q + vec2f(0.0, e)) - p)), q, vec4f(0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let p = v.uv * u.win.xy; let w = window(p, dpdx(p), dpdy(p)); var n = normalize(v.n);
  let weave = 0.985 + 0.03 * sin(p.x * 2.4) * sin(p.y * 2.4) * smoothstep(1.6, 0.6, length(dpdx(p)));
  if (dot(n, see(v.p)) < 0.0) { return vec4f(lit(mix(vec3f(0.90, 0.88, 0.86), w.rgb, 0.2), -n, v.p, 0.2), w.a); }
  return vec4f(lit(w.rgb * mix(1.0, weave, u.knob.y), n, v.p, 0.55), w.a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 64.0, 0.72); }
//# globe
// The window rolls itself into a ball, turns once and unrolls.
fn place(q: vec2f) -> vec3f {
  let c = max(u.knob.y, 0.002); let k = u.wall.w; let R = u.win.xy.y * k / 2.95;
  let X = (q.x - 0.5) * mix(u.win.xy.x / u.win.xy.y * 2.95, 6.2832, c); let Y = (q.y - 0.5) * mix(2.95, 3.1, c);
  let p = vec3f(R * cos(Y * c) * sin(X * c) / c, R * sin(Y * c) / c, R * (1.0 - cos(Y * c) * cos(X * c)) / c);
  return posed(about_y(p - vec3f(0.0, 0.0, R), u.knob.z) + vec3f(0.0, 0.0, R * (1.0 - u.knob.w)));
}
fn vert(v: u32, i: u32) -> V {
  let q = grid(v, 100u, 56u); let e = 0.004; let g = clamp(q, vec2f(e), vec2f(1.0 - e));
  return made(place(q), -normalize(cross(place(g + vec2f(e, 0.0)) - place(g - vec2f(e, 0.0)), place(g + vec2f(0.0, e)) - place(g - vec2f(0.0, e)))), q, vec4f(0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let p = v.uv * u.win.xy; let w = window(p, dpdx(p), dpdy(p)); let n = normalize(v.n); let a = mix(w.a, 1.0, smoothstep(0.9, 0.98, u.knob.y));
  let look = dot(n, see(v.p));
  if (look < 0.0) { return vec4f(lit(mix(vec3f(0.16, 0.26, 0.50), w.rgb, 0.15), -n, v.p, 0.3), a); }
  let rim = pow(1.0 - look, 3.0) * u.knob.y;
  return vec4f(screen(lit(w.rgb, n, v.p, 0.8), vec3f(0.55, 0.75, 1.0) * rim * 0.8), a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 90.0, 0.75); }
//# box
// Four pages on the sides of a turning box.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let half = u.win.xy * 0.5;
  var p = vec3f((c - 0.5) * u.win.xy, -half.x); var n = vec3f(0, 0, -1); var uv = c * u.win.xy;
  if (i < 4u) { let a = f32(i) * 1.5707963; p = about_y(p, a); n = about_y(n, a); }
  else { let s = select(-1.0, 1.0, i == 5u); p = vec3f((c.x - 0.5) * u.win.xy.x, s * half.y, (c.y - 0.5) * u.win.xy.x); n = vec3f(0.0, s, 0.0); uv = c; }
  return made(posed(p * k), normalize(turned(n)), uv, vec4f(f32(i), 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let i = i32(v.more.x + 0.5); let n = normalize(v.n); let dx = dpdx(v.uv); let dy = dpdy(v.uv);
  if (dot(n, see(v.p)) < 0.0) { return vec4f(0.05, 0.08, 0.16, 1.0); }
  if (i > 3) { return vec4f(lit(mix(mix(u.tint.rgb, vec3f(1.0, 0.95, 0.80), 0.45), u.tint.rgb, v.uv.y), n, v.p, 0.4), 1.0); }
  let e = (u.win.xy * 0.5 - abs(v.uv - u.win.xy * 0.5)); let edge = min(e.x, e.y);
  var which = array<i32, 4>(2, 0, 1, 3);
  let c = page(which[i], v.uv, dx, dy).rgb;
  return vec4f(screen(lit(c, n, v.p, 0.7), vec3f(1.0) * exp(-edge / 2.6) * 0.6 * u.knob.y), 1.0);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 90.0, 0.8); }
//# carousel
// All your pages in a ring over a polished floor.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let j = f32(i % 5u); let mirror = i >= 5u; let e = u.knob.y;
  let a = j * TAU / 5.0 + u.knob.z; let R = 1330.0 * e; let own = sin(a) * 0.80 * e;
  var p = about_y(vec3f((c - 0.5) * u.win.xy, 0.0), own) + vec3f(-sin(a) * R, 0.0, -cos(a) * R); var n = about_y(vec3f(0, 0, -1), own);
  if (mirror) { p.y = 2.0 * (u.win.xy.y * 0.5 + 26.0) - p.y; n.y = -n.y; }
  p.z += R;
  return made(posed(p * k), normalize(turned(n)), c * u.win.xy, vec4f(j, select(0.0, 1.0, mirror), a, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let j = i32(v.more.x + 0.5); var layers = array<i32, 5>(2, 3, 0, 4, 1);
  let w = page(layers[j], v.uv, dpdx(v.uv), dpdy(v.uv)); var n = normalize(v.n);
  if (dot(n, see(v.p)) < 0.0) { n = -n; }
  let far = clamp(v.p.z / (2300.0 * u.wall.w), 0.0, 1.0);
  var c = mix(lit(w.rgb, n, v.p, 0.5), S(px, 5.0), far * 0.62);
  if (u.knob.y < 0.5 && j != 0) { return vec4f(c, w.a * smoothstep(0.02, 0.10, u.knob.y)); }
  if (v.more.y > 0.5) { there *= brink; solid = 0.88 * opt(0) * smoothstep(250.0, 740.0, v.uv.y) * u.knob.y; return vec4f(mix(S(px, 1.0) * mix(1.0, 0.62, u.knob.y), c, solid), w.a); }
  return vec4f(c, w.a);
}
fn under(px: vec2f) -> vec3f {
  let y = (px.y / u.size.y - 0.5) * u.size.y; let floor_ = smoothstep(0.10, 0.34, y / u.size.y) * u.knob.y;
  return S(px, 0.0) * mix(1.0, 0.62, floor_);
}
//# wet-floor
// The window stands on a wet floor. The floor is traced, so the reflection is a true one.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v);
  if (i == 0u) { return made(posed(vec3f((c - 0.5) * u.win.xy, 0.0) * k), normalize(turned(vec3f(0, 0, -1))), c * u.win.xy, vec4f(0.0)); }
  let y = u.knob.z * u.size.y;
  let p = vec3f((c.x - 0.5) * u.size.y * 12.0, y, mix(-1.3, 5.0, c.y) * u.size.y);
  return made(p, vec3f(0, -1, 0), c, vec4f(1.0, 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv);
  if (v.more.x < 0.5) { let w = window(v.uv, dx, dy); return vec4f(lit(w.rgb, normalize(v.n), v.p, 0.6), w.a); }
  let H = u.size.y; let on = u.knob.y; let t = u.size.z;
  let q = v.p.xz / H * 9.0;
  var slope = vec2f(noise(q * vec2f(1.0, 2.2) + vec2f(t * 0.5, 0.0)) - 0.5, noise(q * vec2f(1.3, 2.6) + vec2f(4.0, t * 0.6)) - 0.5) * 0.060 * opt(1);
  for (var i = 0; i < 3; i++) { // drops fall on it now and then
    if (opt(0) < 0.05) { break; } let clock = t * mix(0.3, 0.95, opt(0)) + f32(i) * 0.37; let id = floor(clock) + f32(i) * 19.0; let age = fract(clock) * 1.6;
    let at_ = vec2f((rnd(id, 1.0) - 0.5) * 1.5, rnd(id, 2.0) * 0.9 - 0.45) * H; let d = v.p.xz - at_; let r = length(d) / H;
    let ring = r - age * 0.42; slope += d / max(length(d), 1.0) * sin(ring * 95.0) * exp(-ring * ring * 420.0) * exp(-2.2 * age) * 0.20 * opt(0);
  }
  let eye = normalize(v.p - vec3f(0.0, 0.0, -u.pics.w));
  let r = normalize(reflect(eye, normalize(vec3f(slope.x, -1.0, slope.y)))); let o = posed(vec3f(0.0)); let n = normalize(turned(vec3f(0, 0, 1)));
  let s = dot(o - v.p, n) / dot(r, n); let hit = v.p + r * s - o; let g = length(u.pose[0].xyz);
  let X = vec3f(u.pose[0].x, u.pose[1].x, u.pose[2].x) / (g * g); let Y = vec3f(u.pose[0].y, u.pose[1].y, u.pose[2].y) / (g * g);
  let at_ = vec2f(dot(hit, X), dot(hit, Y)) / u.wall.w + u.win.xy * 0.5;
  let up = project(v.p + r * 3.0 * H); let back = vec2f(up.x / up.w * 0.5 + 0.5, 0.5 - up.y / up.w * 0.5) * u.size.xy;
  var c = S(clamp(back, vec2f(2.0), u.size.xy - 2.0), 2.5) * 0.72;
  if (s > 0.0) {
    let soft = 1.5 + s / H * 26.0; let cover = clamp(0.5 - box(at_ - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x) / soft, 0.0, 1.0);
    let w = whole(textureSampleLevel(apps, samp, at_ / u.win.xy, i32(u.pics.y), log2(soft))); c = mix(c, w.rgb * vec3f(0.80, 0.84, 0.92) * exp(-s / H * 0.7), cover * w.a);
    sat(at_, vec2f(soft, 0.0), vec2f(0.0)); seat.w = cover * w.a;
  }
  let fresnel = 0.42 + 0.58 * pow(1.0 - abs(eye.y), 3.0);
  c = mix(vec3f(0.03, 0.05, 0.10), c, mix(fresnel, 1.0, 0.35));
  there = brink; solid = on * (1.0 - smoothstep(0.8, 4.2, v.p.z / H)); return vec4f(mix(S(px, 0.0), c, solid), 1.0);
}
fn under(px: vec2f) -> vec3f { return S(px, 0.0); }
//# unfold
// The window opens like a folded map.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let n = opt(0); let w = u.win.xy.x / n;
  var x = 0.0; var z = 0.0; var all = 0.0; var a = 0.0; var za = 0.0;
  for (var j = 0; j < i32(n); j++) {
    let e = smoothstep(0.0, 1.0, clamp(u.knob.y * 1.9 - f32(j) * 0.90 / (n - 1.0), 0.0, 1.0));
    let f = (1.0 - e) * 1.50 * select(1.0, -1.0, j % 2 == 0);
    if (u32(j) == i) { a = f; x = all; z = za; }
    all += cos(f) * w; za += sin(f) * w;
  }
  let p = vec3f(x + cos(a) * w * c.x - all * 0.5, (c.y - 0.5) * u.win.xy.y, z + sin(a) * w * c.x - za * 0.5);
  return made(posed(p * k), normalize(turned(vec3f(sin(a), 0.0, -cos(a)))), vec2f((f32(i) + c.x) / n, c.y) * u.win.xy, vec4f(c.x, a, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let w = window(v.uv, dpdx(v.uv), dpdy(v.uv)); var n = normalize(v.n); let fold = min(abs(v.more.y), 1.0);
  if (dot(n, see(v.p)) < 0.0) { n = -n; }
  let crease = exp(-min(v.more.x, 1.0 - v.more.x) * 34.0) * (0.10 + 0.45 * fold) * step(0.003, fold);
  return vec4f(lit(w.rgb, n, v.p, 0.25) * (1.0 - crease), w.a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 60.0, 0.72); }
//# echo
// Copies of the window trail behind it, each a moment late.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let j = f32(i); let e = u.knob.y; let t = u.size.z - j * 0.13 * mix(0.5, 1.5, opt(2));
  var p = vec3f((c - 0.5) * u.win.xy * mix(1.0, 0.70, e), 0.0);
  let a = sin(t * 1.5) * 0.62 * e; let b = cos(t * 1.1) * 0.24 * e; let r = (sin(t * 0.9) * 0.16 + j * 0.035) * e;
  p = vec3f(spin(p.xy, r), 0.0); p = about_x(about_y(p, a), b);
  p += vec3f(sin(t * 1.3) * 90.0 + j * 148.0 * opt(2) * sin(u.size.z * 0.8 + 0.4), cos(t * 1.0) * 30.0 - j * 68.0 * opt(2), j * 105.0) * e + vec3f(0.0, 0.0, j * 0.5);
  let n = about_x(about_y(vec3f(0, 0, -1), a), b);
  return made(p * k, n, c * u.win.xy, vec4f(j, 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  if (v.more.x > 2.0 + 13.0 * opt(1)) { return vec4f(0.0); }
  let j = v.more.x; let w = window(v.uv, dpdx(v.uv), dpdy(v.uv));
  let d = -box(v.uv - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x); let far = j / 15.0;
  if (j < 0.5) { return vec4f(lit(w.rgb, v.n, v.p, 0.6), w.a); }
  let hue = mix(mix(pal(opt(0), 4), pal(opt(0), 2), smoothstep(0.0, 0.45, far)), screen(pal(opt(0), 0), vec3f(0.05, 0.10, 0.25)), smoothstep(0.4, 1.0, far));
  var c = mix(lit(w.rgb * hue, v.n, v.p, 0.3), hue * 0.9, 0.55);
  c = screen(c * (0.62 + 0.38 * exp(-d / 60.0)), hue * exp(-d / 3.0) * 0.8);
  return vec4f(mix(c, S(px, 3.0), far * far * 0.8), w.a * smoothstep(0.0, 0.12, u.knob.y - far * 0.1));
}
fn under(px: vec2f) -> vec3f { return S(px, 0.0) * mix(1.0, 0.66, u.knob.y); }
//# blocks
// A click runs through the window as a wave of blocks.
const N = vec2f(48.0, 27.0);
fn vert(v: u32, i: u32) -> V {
  let id = vec2f(f32(i % 48u), f32(i / 48u)); let k = u.wall.w; let b = cube(v); let mid = (id + 0.5) / N * u.win.xy;
  var tall = 0.0; var slope = vec2f(0.0); let up = opt(0) < 0.5;
  for (var n = 0; n < 2; n++) {
    let h = u.hits[n]; if (h.z < 0.0) { continue; }
    let r = distance(mid, h.xy); let f = (r - h.z * 760.0) / 105.0;
    tall += exp(-f * f) * exp(-1.5 * h.z) * 380.0 * opt(1) * (0.4 + u.knob.x) * smoothstep(0.0, 0.10, h.z) + exp(-r * r / 3000.0) * 130.0 * exp(-7.0 * h.z) * smoothstep(0.0, 0.05, h.z);
    slope += (mid - h.xy) / max(r, 1.0) * f * exp(-f * f) * exp(-1.1 * h.z) * smoothstep(0.0, 0.10, h.z);
  }
  if (up) { tall *= 1.5; }
  let at_ = (id + 0.5 + b.p.xy * 0.5) / N * u.win.xy; let on = smoothstep(3.0, 48.0, tall);
  var p = vec3f(at_ - u.win.xy * 0.5 - b.p.xy * on * select(0.7, 2.4, up), 0.98 - (tall + 1.0) * (0.5 - 0.5 * b.p.z)); var n = b.n;
  let lean = length(slope); if (up && lean > 0.01) { // upright, each block leans with the wave and shows its sides
    let ax = normalize(vec3f(-slope.y, slope.x, 0.0)); let a = min(lean * 1.9 * (0.4 + u.knob.x), 0.85); let c0 = vec3f(mid - u.win.xy * 0.5, -tall * 0.5); p = c0 + about(p - c0, ax, a); n = about(n, ax, a); }
  return made(posed(p * k), normalize(turned(n)), at_ - b.n.xy * 0.8, vec4f(b.p.xy, on + select(0.0, 2.0, b.n.z < -0.5), 0.5 - 0.5 * b.p.z));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let n = normalize(v.n); let top = v.more.z > 1.5; let on = clamp(select(v.more.z, v.more.z - 2.0, top), 0.0, 1.0);
  let w = window(v.uv, dx, dy);
  if (top) {
    let e = max(abs(v.more.x), abs(v.more.y)); let k = max(fwidth(v.more.x), fwidth(v.more.y));
    let c = mix(w.rgb, screen(w.rgb * 0.94, vec3f(1.0, 0.80, 0.60) * 0.35), smoothstep(1.0 - 2.5 * k - 0.06, 1.0, e) * on);
    return vec4f(lit(c, n, v.p, 0.25), w.a);
  }
  // A block that has hardly left its place has sides like the window, or every seam would be a dark line.
  return vec4f(mix(w.rgb, lit(mix(w.rgb, u.tint.rgb, 0.62), n, v.p, 0.2) * mix(0.45, 1.08, v.more.w), on), w.a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 60.0, 0.75); }
