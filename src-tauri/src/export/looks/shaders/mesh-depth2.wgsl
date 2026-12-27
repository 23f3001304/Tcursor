//# curve
// The window as one big bent screen.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = grid(v, 64u, 1u); let way = select(1.0, -1.0, opt(1) > 0.5);
  let half = max(mix(0.30, 1.35, opt(0)) * u.knob.y, 1e-3); let a = (c.x - 0.5) * 2.0 * half; let R = u.win.xy.x * 0.5 / half;
  let p = vec3f(sin(a) * R, (c.y - 0.5) * u.win.xy.y, way * (cos(a) - 1.0) * R);
  return made(posed(p * k), normalize(turned(vec3f(-way * sin(a), 0.0, -cos(a)))), c * u.win.xy, vec4f(0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let w = window(v.uv, dpdx(v.uv), dpdy(v.uv)); var n = normalize(v.n); if (dot(n, see(v.p)) < 0.0) { return vec4f(vec3f(0.10, 0.12, 0.18), w.a); }
  return vec4f(lit(w.rgb, n, v.p, 0.45), w.a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 90.0, 0.75); }
//# tunnel
// Your screens line the walls. The window waits at the far end and we fly to it.
const STEP = 980.0;
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let far = u.knob.z;
  if (i == 0u) { return made(posed(vec3f((c - 0.5) * u.win.xy, far) * k), vec3f(0, 0, -1), c * u.win.xy, vec4f(-1.0, 0.0, 0.0, 0.0)); }
  let j = i - 1u; let side = j % 4u; let z = far - (f32(j / 4u) + 0.62) * STEP; let q = c - 0.5; var p: vec3f; var n: vec3f;
  if (side == 0u) { p = vec3f(-850.0, q.y * 506.0, q.x * 900.0); n = vec3f(1, 0, 0); }
  if (side == 1u) { p = vec3f(850.0, q.y * 506.0, -q.x * 900.0); n = vec3f(-1, 0, 0); }
  if (side == 2u) { p = vec3f(q.x * 1160.0, -520.0, q.y * 652.0); n = vec3f(0, 1, 0); }
  if (side == 3u) { p = vec3f(q.x * 1160.0, 520.0, -q.y * 652.0); n = vec3f(0, -1, 0); }
  p.z += z; let a = opt(1) * z * 0.00045 * u.knob.y; let r = spin(p.xy, a);
  return made(posed(vec3f(r, p.z) * k), n, c * u.win.xy, vec4f(f32(side), f32(j), c));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let fog = clamp(v.p.z / u.wall.w / 8200.0, 0.0, 1.0); let deep = mix(u.tint.rgb * 0.13, u.tint.rgb * 0.9, fog * fog);
  if (v.more.x < -0.5) { let w = window(v.uv, dx, dy); return vec4f(mix(w.rgb, deep, fog * 0.72), w.a); }
  if (v.p.z < -u.pics.w * 0.86) { return vec4f(0.0); }
  if (opt(0) > 0.5) { // a frame of light instead of a screen
    let q = abs(v.uv / u.win.xy - 0.5) * u.win.xy; let e = min(u.win.xy.x * 0.5 - q.x, u.win.xy.y * 0.5 - q.y); let w = max(length(dx) + length(dy), 1e-3);
    let a = 1.0 - smoothstep(7.0, 7.0 + w, e); return vec4f(mix(mix(u.tint.rgb, vec3f(1.0), 0.55), deep, fog), a);
  }
  let w = page(i32(v.more.y * 1.7) % 5, v.uv, dx, dy); return vec4f(mix(lit(w.rgb * 0.82, normalize(v.n), v.p, 0.3), deep, fog), w.a);
}
fn under(px: vec2f) -> vec3f { solid = u.knob.y; let q = (px / u.size.xy - 0.5) * vec2f(1.6, 1.0); return mix(S(px, 0.0), u.tint.rgb * mix(0.55, 0.10, smoothstep(0.0, 0.5, length(q))), u.knob.y); }
//# gallery
// The window hangs in a frame on the wall of a quiet room.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v);
  if (i == 0u) { let q = vec2f(mix(-2600.0, 2600.0, c.x), mix(-1500.0, 640.0, c.y)); return made(posed(vec3f(q, 46.0) * k), normalize(turned(vec3f(0, 0, -1))), q, vec4f(0.0)); }
  if (i == 1u) { let q = vec2f(mix(-2600.0, 2600.0, c.x), mix(46.0, -1500.0, c.y)); return made(posed(vec3f(q.x, 640.0, q.y) * k), normalize(turned(vec3f(0, -1, 0))), q, vec4f(1.0, 0.0, 0.0, 0.0)); }
  if (i == 2u) { return made(posed(vec3f((c - 0.5) * u.win.xy, 0.0) * k), normalize(turned(vec3f(0, 0, -1))), c * u.win.xy, vec4f(2.0, 0.0, 0.0, 0.0)); }
  let b = cube(v); let H = u.win.xy * 0.5; let wide = 34.0; let s = f32(i % 2u) * 2.0 - 1.0; var mid = vec3f(s * (H.x + wide), 0.0, 14.0); var half = vec3f(wide, H.y + 2.0 * wide, 32.0);
  if (i > 4u) { mid = vec3f(0.0, s * (H.y + wide), 14.0); half = vec3f(H.x + 0.5, wide, 32.0); }
  return made(posed((mid + b.p * half) * k), normalize(turned(b.n)), (mid + b.p * half).xy, vec4f(3.0, b.p.xy, f32(i)));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let n = normalize(v.n); let e = u.knob.y; if (v.more.x < 1.5) { solid = smoothstep(0.0, 0.6, e); } let warm = vec3f(1.0, 0.93, 0.80); let H = u.win.xy * 0.5 + 68.0;
  if (v.more.x < 0.5) {
    let q = v.uv; let pool = exp(-pow(length((q - vec2f(0.0, -90.0)) / vec2f(1000.0, 760.0)), 2.4)); let cone = exp(-pow((q.x) / (300.0 + (q.y + 1500.0) * 0.42), 2.0)) * 0.35;
    var c = u.tint.rgb * mix(0.34, 1.16, clamp((pool + cone) * (0.35 + 1.3 * opt(1)), 0.0, 1.0)) * mix(vec3f(0.86, 0.92, 1.08), warm, pool); c *= 0.985 + 0.03 * noise(q * 0.7);
    let sh = 0.62 * soft_box(q - vec2f(0.0, 74.0), H, 4.0, 46.0) + 0.45 * soft_box(q - vec2f(0.0, 18.0), H, 4.0, 11.0); return vec4f(mix(S(px, 0.0), c * (1.0 - clamp(sh, 0.0, 0.8)), smoothstep(0.0, 0.6, e)), 1.0);
  }
  if (v.more.x < 1.5) {
    let q = v.uv; let board = fract(q.x / 230.0); let id = floor(q.x / 230.0); let grain = noise(vec2f(q.x * 0.10 + id * 9.0, q.y * 0.006)) * 0.22 + hash(vec2f(id, 3.0)) * 0.14;
    var c = vec3f(0.34, 0.22, 0.14) * (0.72 + grain) * (1.0 - 0.6 * smoothstep(0.012, 0.0, min(board, 1.0 - board)));
    c *= mix(0.42, 1.25, exp(-pow(length(vec2f(q.x / 1100.0, (q.y + 300.0) / 900.0)), 2.0))); c += warm * 0.16 * exp(-pow(q.x / 640.0, 2.0)) * exp(q.y / 420.0) * (0.35 + opt(1)); return vec4f(mix(S(px, 0.0), c * mix(0.5, 1.0, smoothstep(46.0, -90.0, q.y)), smoothstep(0.0, 0.6, e)), 1.0);
  }
  if (v.more.x < 2.5) { let w = window(v.uv, dpdx(v.uv), dpdy(v.uv)); let d = min(min(v.uv.x, u.win.xy.x - v.uv.x), v.uv.y); return vec4f(w.rgb * mix(0.62, 1.0, smoothstep(-6.0, 40.0, d)) * warm * 1.04, 1.0); }
  let kind = i32(opt(0) + 0.5); var c = vec3f(0.055, 0.06, 0.07); if (kind == 1) { c = vec3f(0.94, 0.93, 0.90); }
  if (kind == 2) { let along = select(v.uv.yx, v.uv, v.more.w > 4.5); c = vec3f(0.52, 0.32, 0.17) * (0.72 + 0.5 * noise(vec2f(along.x * 0.012, along.y * 0.35))); }
  return vec4f(lit(c, n, v.p, 0.35), step(0.02, e));
}
fn under(px: vec2f) -> vec3f { return S(px, 0.0); }
//# glass
// A thick block of glass with the window inside.
const RIM = 30.0;
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let size = u.win.xy + 2.0 * RIM * u.knob.y; let z = (1.0 - f32(i) / 23.0) * mix(40.0, 170.0, opt(0)) * u.knob.y;
  return made(posed(vec3f((c - 0.5) * size, z) * k), normalize(turned(vec3f(0, 0, -1))), c * size - RIM * u.knob.y, vec4f(f32(i) / 23.0, 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let fw = max((length(dx) + length(dy)) * 0.5, 1e-3); let rim = RIM * u.knob.y; let n = normalize(v.n);
  let d = box(v.uv - u.win.xy * 0.5, u.win.xy * 0.5 + rim, 20.0 + rim); let a = clamp(0.5 - d / fw, 0.0, 1.0); let f = v.more.x;
  let q = clamp(v.uv, vec2f(8.0), u.win.xy - 8.0); let seen = whole(textureSampleLevel(apps, samp, q / u.win.xy, i32(u.pics.y), 5.0)); let near = mix(S(px, 5.0), seen.rgb, seen.a);
  if (f < 0.999) {
    let bend = near * mix(vec3f(1.0), u.tint.rgb, 0.65) * mix(0.42, 1.05, 0.5 + 0.5 * sin(f * 9.0 + v.uv.x * 0.004 + v.uv.y * 0.006));
    return vec4f(screen(bend, vec3f(1.0) * (exp(-pow(f / 0.06, 2.0)) * 0.55 + exp(-pow((f - 0.62) / 0.05, 2.0)) * 0.22)), a);
  }
  let w = window(v.uv, dx, dy); let l = dot(v.uv / u.win.xy - 0.5, normalize(vec2f(1.0, 0.55))) - u.look.z; let sheen = 0.20 * exp(-pow(l / 0.16, 2.0)) + 0.10 * exp(-pow((l - 0.27) / 0.05, 2.0));
  let edge = mix(S(px + (v.uv - u.win.xy * 0.5) * 0.05, 2.0), u.tint.rgb, 0.20) * 0.94 + 0.10; var c = mix(edge, w.rgb, w.a * there); there = 1.0; // the glass is there without a window in it too
  c = screen(c, vec3f(1.0) * (exp(-pow((d + 2.2) / 1.8, 2.0)) * 0.85 + exp(-pow((d + rim) / 1.6, 2.0)) * 0.35 * u.knob.y + sheen * u.knob.y)); return vec4f(c, a);
}
fn under(px: vec2f) -> vec3f { let d = shadow(px, 80.0); return mix(S(px, 0.0), S(px, 0.0) * mix(vec3f(0.05, 0.08, 0.16), u.tint.rgb * 0.7, 0.30), clamp(d * 0.75, 0.0, 0.95)); }
//# swarm
// Blocks fly in from all sides and build the window.
fn count() -> vec2f { let n = floor(mix(40.0, 12.0, opt(1))); return vec2f(n, ceil(n * 0.5622)); }
fn vert(v: u32, i: u32) -> V {
  let N = count(); let id = vec2f(f32(i % u32(N.x)), f32(i / u32(N.x))); let k = u.wall.w; let b = cube(v); let j = f32(i); let cell = u.win.xy / N;
  let g = clamp((u.knob.y * 1.75 - 0.75 * (0.55 * rnd(j, 1.0) + 0.45 * id.x / N.x)), 0.0, 1.0); let e = 1.0 - pow(1.0 - g, 3.0); let away = 1.0 - e;
  let kind = i32(opt(0) + 0.5); var far = normalize(vec3f(rnd(j, 2.0) - 0.5, rnd(j, 3.0) - 0.5, rnd(j, 4.0) * 0.8 - 0.55)) * (900.0 + 1300.0 * rnd(j, 5.0));
  if (kind == 1) { far = vec3f(-1900.0 - 900.0 * rnd(j, 2.0), (rnd(j, 3.0) - 0.5) * 1500.0, (rnd(j, 4.0) - 0.7) * 1100.0); } if (kind == 2) { far = vec3f((rnd(j, 2.0) - 0.5) * 900.0, 1200.0 + 1100.0 * rnd(j, 3.0), (rnd(j, 4.0) - 0.7) * 900.0); }
  let ax = normalize(vec3f(rnd(j, 6.0), rnd(j, 7.0), rnd(j, 8.0)) - 0.5); let turn = away * (5.0 + 7.0 * rnd(j, 9.0)); let half = vec3f(cell * 0.5, cell.x * 0.5) * mix(1.0, 0.86, smoothstep(0.0, 0.25, away));
  let swirl = away * 1.3; var home = vec3f((id + 0.5) * cell - u.win.xy * 0.5, 0.0) + far * away * away; home = vec3f(spin(home.xy, swirl * away), home.z);
  let p = home + about(b.p * half + vec3f(0, 0, half.z), ax, turn); let uv = (id + 0.5 + b.p.xy * 0.5) * cell;
  return made(posed(p * k), normalize(turned(about(b.n, ax, turn))), uv - b.n.xy * 0.8, vec4f(b.n.z, away, rnd(j, 10.0), 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let w = window(v.uv, dpdx(v.uv), dpdy(v.uv)); let n = normalize(v.n); let flying = smoothstep(0.0, 0.02, v.more.y); let a = mix(w.a, 1.0, flying);
  if (v.more.x < -0.5) { return vec4f(mix(w.rgb, lit(w.rgb, n, v.p, 0.5), flying), a); }
  return vec4f(lit(mix(u.tint.rgb, w.rgb, 0.25 + 0.4 * v.more.z), n, v.p, 0.4), a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 60.0, 0.7); }
//# spiral
// All your screens wind upwards around us.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let e = u.knob.y; let j = f32(i) - 7.0 - u.knob.z; let way = select(1.0, -1.0, opt(0) > 0.5);
  let a = j * 0.92 * way; let R = 1080.0 * e; let y = j * mix(120.0, 420.0, opt(1)) * e; let own = sin(a) * 0.95;
  let p = about_y(vec3f((c - 0.5) * u.win.xy * mix(1.0, 0.86, e), 0.0), own) + vec3f(sin(a) * R * 1.12, y, R - cos(a) * R);
  return made(posed(p * k), normalize(turned(about_y(vec3f(0, 0, -1), own))), c * u.win.xy, vec4f(f32(i), j, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let id = i32(v.more.x + 0.5); var pages = array<i32, 5>(2, 3, 0, 4, 1); let w = page(pages[(id + 3) % 5], v.uv, dpdx(v.uv), dpdy(v.uv)); var n = normalize(v.n);
  let shy = smoothstep(0.02, 0.12, u.knob.y); if (abs(v.more.y) > 0.5 && u.knob.y < 0.02) { return vec4f(0.0); }
  if (dot(n, see(v.p)) < 0.0) { return vec4f(mix(vec3f(0.16, 0.19, 0.28), S(px, 5.0), 0.35), w.a * shy); }
  let far = clamp(v.p.z / (2500.0 * u.wall.w), 0.0, 1.0); let side = select(1.0, shy, abs(v.more.y) > 0.5); return vec4f(mix(lit(w.rgb, n, v.p, 0.4), S(px, 5.0) * 0.8, far * 0.7), w.a * side);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 2.0 * u.knob.y), px, 90.0, 0.55) * mix(1.0, 0.72, u.knob.y); }
//# deck
// A stack of screens. The top one flies off and shows the next.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let e = u.knob.y; let step_ = u.knob.z; let j = f32(i); let d = j - step_; var p = vec3f((c - 0.5) * u.win.xy, 0.0); var n = vec3f(0, 0, -1); let kind = i32(opt(0) + 0.5);
  if (d < 0.0) { // on its way out
    let g = -d; let h = g * g * (3.0 - 2.0 * g) * e; var to = vec3f(-2100.0, -240.0, -420.0); var ax = normalize(vec3f(0.2, 1.0, 0.45)); if (kind == 1) { to.x = 2100.0; ax = normalize(vec3f(0.2, -1.0, -0.45)); } if (kind == 2) { to = vec3f(200.0, -1700.0, -500.0); ax = normalize(vec3f(-1.0, 0.1, 0.25)); }
    p = about(p, ax, h * 1.25) + to * h; n = about(n, ax, h * 1.25);
  } else { let deep = min(d, 5.0); let lag = deep * mix(24.0, 96.0, opt(1)) * e; p *= 1.0 - 0.012 * deep * e; p += vec3f(lag * 0.55, -lag * 1.75, lag * 1.9 + (d - deep) * 6.0); let r = spin(p.xy, (rnd(j, 3.0) - 0.5) * 0.10 * e * min(d, 1.0)); p = vec3f(r, p.z); }
  return made(posed(p * k), normalize(turned(n)), c * u.win.xy, vec4f(j, d, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  var pages = array<i32, 5>(2, 4, 0, 3, 1); let w = page(pages[i32(v.more.x + 0.5) % 5], v.uv, dpdx(v.uv), dpdy(v.uv)); var n = normalize(v.n); if (dot(n, see(v.p)) < 0.0) { n = -n; }
  let behind = clamp(v.more.y, 0.0, 5.0); if (v.more.y <= -0.999 || (v.more.y > 0.5 && u.knob.y < 0.01)) { return vec4f(0.0); }
  let d = box(v.uv - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x); let up = clamp(1.0 - v.uv.y / 150.0, 0.0, 1.0);
  return vec4f(screen(lit(w.rgb, n, v.p, 0.4) * mix(1.0, 0.60 + 0.25 * up, clamp(behind, 0.0, 1.0)), vec3f(1.0) * exp(-pow((d + 1.5) / 1.5, 2.0)) * 0.4 * u.knob.y), w.a);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 80.0, 0.75); }
//# slices
// From the front it is whole. Seen from the side, every piece floats at its own depth.
fn vert(v: u32, i: u32) -> V {
  let k = u.wall.w; let c = corner(v); let j = f32(i); let n = floor(mix(5.0, 21.0, opt(0))); var lo = vec2f(j / n, 0.0); var hi = vec2f((j + 1.0) / n, 1.0); let kind = i32(opt(2) + 0.5);
  if (kind == 1) { lo = lo.yx; hi = hi.yx; } if (kind == 2) { let m = ceil(n * 0.5); let r = floor(j / n); lo = vec2f((j - r * n) / n, r / m); hi = lo + vec2f(1.0 / n, 1.0 / m); }
  let q = mix(lo, hi, c); let z = (rnd(j, 3.0) - 0.42) * mix(300.0, 1500.0, opt(1)) * u.knob.y; let grow = 1.0 + z * k / u.pics.w;
  return made(posed(vec3f((q - 0.5) * u.win.xy * grow, z) * k), normalize(turned(vec3f(0, 0, -1))), q * u.win.xy, vec4f(0.0));
}
fn paint(v: V, px: vec2f) -> vec4f { let w = window(v.uv, dpdx(v.uv), dpdy(v.uv)); let n = normalize(v.n); return vec4f(lit(w.rgb, n, v.p, 0.45), w.a); }
fn under(px: vec2f) -> vec3f { return shaded(S(px, 0.0), px, 60.0, 0.65); }
