//# page-turn
fn place(q: vec2f) -> vec3f {
  let W = u.size.xy; let P = (q - 0.5) * W; let D = normalize(vec2f(1.0, 0.34)); let R = W.y * (0.13 + 0.10 * (1.0 - u.knob.y)) * mix(0.5, 1.5, opt(0));
  let far = dot(W * 0.5, D); let L = mix(far + 2.0, -far - 3.1416 * R - 8.0, u.knob.y); let s = dot(P, D);
  if (s <= L) { return vec3f(P, 0.0); }
  let a = (s - L) / R; var to = L + R * sin(a); var z = -R * (1.0 - cos(a));
  if (a > 3.14159) { to = L - (s - L - 3.14159 * R); z = -2.0 * R; }
  return vec3f(P + D * (to - s), z);
}
fn vert(v: u32, i: u32) -> V {
  let q = grid(v, 128u, 40u); let e = 0.002; let p = place(q);
  return made(p, -normalize(cross(place(q + vec2f(e, 0.0)) - p, place(q + vec2f(0.0, e)) - p)), q, vec4f(0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let n = normalize(v.n); let c = A(v.uv, dpdx(v.uv), dpdy(v.uv));
  if (dot(n, see(v.p)) < 0.0) { return vec4f(lit(mix(u.tint.rgb, c, 0.16), -n, v.p, 0.35), 1.0); }
  return vec4f(lit(c, n, v.p, 0.35), 1.0);
}
fn under(px: vec2f) -> vec3f { return shaded(T(px, 0.0), px, 70.0, 0.75); }
//# roll-up
fn place(q: vec2f) -> vec3f {
  let W = u.size.xy; let P = (q - 0.5) * W; let R = W.y * 0.075;
  let s = P.y; let L = mix(W.y * 0.5 + 2.0, -W.y * 0.5 - R * 3.0, u.knob.y);
  if (s <= L) { return vec3f(P, 0.0); }
  let a = (s - L) / (R * 0.86); let r = R * (0.72 + 0.28 * exp(-a * 0.09));
  return vec3f(P.x + sin(q.y * 9.0) * a * 0.0, L + r * sin(a), -R + r * cos(a));
}
fn vert(v: u32, i: u32) -> V {
  let q = grid(v, 2u, 400u); let e = 0.0006; let p = place(q);
  return made(p, -normalize(cross(place(q + vec2f(0.1, 0.0)) - p, place(q + vec2f(0.0, e)) - p)), q, vec4f(0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let n = normalize(v.n);
  if (dot(n, see(v.p)) < 0.0) {
    let w = v.uv.x + 0.035 * sin(v.uv.y * 15.0) + 0.02 * sin(v.uv.y * 31.0 + 2.0);
    let k = fract(w * 1.6) * 5.0; let i = i32(k); let f = fract(k);
    let c = mix(pal(opt(0), i), pal(opt(0), (i + 4) % 5) * 0.55, exp(-f * 7.0) * 0.8);
    return vec4f(lit(c, -n, v.p, 0.7), 1.0);
  }
  return vec4f(lit(A(v.uv, dpdx(v.uv), dpdy(v.uv)), n, v.p, 0.3), 1.0);
}
fn under(px: vec2f) -> vec3f { return shaded(T(px, 0.0), px, 60.0, 0.75); }
//# cube-turn
fn vert(v: u32, i: u32) -> V {
  let W = u.size.xy; let c = corner(v); let e = u.knob.y; let h = W.x * 0.5;
  let a = f32(i) * 1.5707963 - e * 1.5707963;
  let p = about_y(vec3f((c - 0.5) * W, -h), a) + vec3f(0.0, 0.0, h + sin(e * 3.14159) * W.x * (0.18 + 0.5 * u.knob.x));
  return made(about_x(p - vec3f(0, 0, h), -0.16 * sin(e * 3.14159)) + vec3f(0, 0, h), about_y(vec3f(0, 0, -1), a), c, vec4f(f32(i), 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); var c = A(v.uv, dx, dy);
  if (v.more.x > 0.5) { c = B(v.uv, dx, dy); }
  if (dot(v.n, see(v.p)) < 0.0) { return vec4f(0.02, 0.03, 0.07, 1.0); }
  let e = min(v.uv, 1.0 - v.uv) * u.size.xy; let go = sin(u.knob.y * 3.14159);
  return vec4f(screen(mix(c, lit(c, v.n, v.p, 0.6), 0.55 * go), vec3f(0.7) * exp(-min(e.x, e.y) / 2.0) * go), 1.0);
}
fn under(px: vec2f) -> vec3f { return mix(S(px, 6.5), T(px, 6.5), smoothstep(-0.35, 0.35, px.x / u.size.x - (1.0 - u.knob.y) * 1.7 + 0.35)) * 0.45 * (1.0 - 0.75 * shadow(px, 90.0)); }
//# shatter
fn knot(g: vec2f, n: vec2f) -> vec2f { let on = step(vec2f(0.5), g) * step(g, n - 0.5); return (g + (vec2f(hash(g), hash(g + 31.7)) - 0.5) * 0.82 * on) / n; }
fn vert(v: u32, i: u32) -> V {
  let n = vec2f(22.0, 12.0); let W = u.size.xy; let cell = i / 2u; let g = vec2f(f32(cell % 22u), f32(cell / 22u));
  var a = knot(g, n); var b = knot(g + vec2f(1, 0), n); var c = knot(g + vec2f(0, 1), n); let d = knot(g + 1.0, n);
  if (hash(g + 5.0) > 0.5) { if (i % 2u == 1u) { a = b; b = d; } } else { if (i % 2u == 1u) { b = d; } else { c = d; } }
  let mid = (a + b + c) / 3.0; let id = f32(i); var ends = array<vec2f, 3>(a, b, c); let q = ends[v];
  let from_ = (mid - vec2f(mix(mix(0.44, 0.05, step(0.5, opt(0))), 0.95, step(1.5, opt(0))), 0.46)) * vec2f(W.x / W.y, 1.0); let r = length(from_);
  let t = max(u.knob.y * 1.55 - 0.10 - r * 0.42 - rnd(id, 3.0) * 0.10, 0.0); let k = W.y * (0.55 + 0.75 * u.knob.x);
  let ax = normalize(vec3f(rnd(id, 1.0), rnd(id, 2.0), rnd(id, 4.0)) - 0.5); let turn = t * (4.0 + 9.0 * rnd(id, 5.0));
  let out = from_ / max(r, 0.05) * (0.5 + 0.9 * rnd(id, 6.0)) * t * k;
  let shift = vec3f(out + vec2f(0.0, 4.2 * opt(1) * t * t * k), -(1.3 + 1.9 * rnd(id, 7.0)) * t * k);
  let p = about(vec3f((q - mid) * W, 0.0), ax, turn) + vec3f((mid - 0.5) * W, 0.0) + shift;
  var sides = array<vec3f, 3>(vec3f(1, 0, 0), vec3f(0, 1, 0), vec3f(0, 0, 1)); let bary = sides[v];
  return made(p, about(vec3f(0, 0, -1), ax, turn), q, vec4f(bary, smoothstep(0.0, 0.02, u.knob.y * 1.55 - r * 0.18)));
}
fn paint(v: V, px: vec2f) -> vec4f {
  var n = normalize(v.n); if (dot(n, see(v.p)) < 0.0) { n = -n; }
  let c = A(v.uv, dpdx(v.uv), dpdy(v.uv));
  let w = fwidth(v.more.xyz); let e = min(v.more.x / w.x, min(v.more.y / w.y, v.more.z / w.z));
  let glint = pow(max(dot(n, normalize(normalize(SUN) + see(v.p))), 0.0), 26.0) * step(0.02, abs(n.x) + abs(n.y));
  var o = lit(c, n, v.p, 0.6); o = screen(o, vec3f(0.85, 0.94, 1.0) * glint * 0.75);
  return vec4f(screen(o, vec3f(0.80, 0.92, 1.0) * (1.0 - smoothstep(0.4, 2.2, e)) * v.more.w * 0.75), 1.0);
}
fn under(px: vec2f) -> vec3f { return shaded(T(px, 0.0), px, 44.0, 0.62); }
//# dust
fn vert(v: u32, i: u32) -> V {
  let n = vec2f(160.0, 90.0); let W = u.size.xy; let id = f32(i); let g = vec2f(f32(i % 160u), f32(i / 160u)); let c = corner(v); let m = (g + 0.5) / n;
  let late = m.x * 0.62 + (fbm(m * vec2f(7.0, 4.5)) - 0.47) * 0.75 + rnd(id, 1.0) * 0.06 + 0.12;
  let t = max(u.knob.y * 2.0 - late, 0.0);
  let home = (vec2f(g + c) / n - 0.5) * W;
  if (t <= 0.0) { return made(vec3f(home, 0.0), vec3f(0, 0, -1), vec2f(g + c) / n, vec4f(0.0)); }
  let go = t * t * (0.5 + 1.5 * rnd(id, 2.0)); let flow = m * 5.0 + vec2f(-t * 1.2, t * 0.5);
  let curl = vec2f(fbm(flow + vec2f(0.0, 9.0)) - 0.47, fbm(flow + vec2f(13.0, 2.0)) - 0.47) * 3.0 * opt(0) * smoothstep(0.0, 0.8, t);
  let at_ = (m - 0.5) * W + vec2f(0.85 * go + curl.x * t, -0.42 * go + curl.y * t + (rnd(id, 3.0) - 0.5) * 0.30 * go) * W.y * (0.6 + 0.8 * u.knob.x);
  let small = (1.0 - smoothstep(0.35, 1.05, t + 0.25 * rnd(id, 5.0))) * mix(1.0, 0.72, smoothstep(0.0, 0.12, t));
  let a = t * (rnd(id, 6.0) - 0.5) * 14.0; let q = vec3f((c - 0.5) * W / n * small, 0.0); let ax = normalize(vec3f(rnd(id, 7.0) - 0.5, rnd(id, 8.0) - 0.5, 0.6));
  return made(about(q, ax, a) + vec3f(at_, -W.y * 0.9 * go * (rnd(id, 9.0) - 0.15)), about(vec3f(0, 0, -1), ax, a), (g + c) / n, vec4f(t, c, 1.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let c = A(v.uv, dpdx(v.uv), dpdy(v.uv)); let t = v.more.x;
  if (v.more.w < 0.5) { return vec4f(c, 1.0); }
  var n = normalize(v.n); if (n.z > 0.0) { n = -n; }
  let hot = smoothstep(0.0, 0.03, t) * exp(-t * 7.0);
  return vec4f(screen(lit(c, n, v.p, 0.4), mix(u.tint.rgb, mix(u.tint.rgb, vec3f(1.0), 0.6), hot) * hot * 0.8), 1.0);
}
fn under(px: vec2f) -> vec3f { return shaded(T(px, 0.0), px, 26.0, 0.6); }
//# flip-wall
fn vert(v: u32, i: u32) -> V {
  let n = vec2f(16.0, 9.0); let W = u.size.xy; let g = vec2f(f32(i % 16u), f32(i / 16u)); let m = (g + 0.5) / n; let b = cube(v); let id = f32(i);
  let late = (m.x * 0.7 + (1.0 - m.y) * 0.4) * 0.62 + rnd(id, 1.0) * 0.07; let e = smoothstep(0.0, 1.0, clamp((u.knob.y * 1.12 - late * 0.95) / 0.42, 0.0, 1.0));
  let half = vec3f(W / n * 0.5, W.y * 0.022); let a = e * 3.14159265; let ax = normalize(vec3f(0.35, 1.0, 0.0));
  // Turning about a leaning axis by half a circle leaves the tile leaning, so the lean goes away at both ends.
  let lean = sin(a); let axis = normalize(mix(vec3f(0, 1, 0), ax, lean * 0.0 + 0.0));
  var q = about(b.p * half * (1.0 - 0.10 * lean), axis, a); q = vec3f(spin(q.xy, lean * 0.22), q.z);
  let p = q + vec3f((m - 0.5) * W, half.z - lean * W.y * (0.10 + 0.26 * u.knob.x));
  let nn = about(b.n, axis, a); var uv = (g + 0.5 + b.p.xy * 0.5) / n; var kind = 2.0;
  if (b.n.z < -0.5) { kind = 0.0; } else if (b.n.z > 0.5) { kind = 1.0; uv.x = (g.x + 0.5 - b.p.x * 0.5) / n.x; }
  return made(p, vec3f(spin(nn.xy, lean * 0.22), nn.z), uv, vec4f(kind, b.p.xy, lean));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let n = normalize(v.n);
  var c = A(v.uv, dx, dy); let b = B(v.uv, dx, dy);
  if (v.more.x > 1.5) { return vec4f(lit(mix(mix(u.tint.rgb, vec3f(1.0, 0.9, 0.7), 0.3), u.tint.rgb, v.uv.x), n, v.p, 0.5), 1.0); }
  if (v.more.x > 0.5) { c = b; }
  let e = max(abs(v.more.y), abs(v.more.z)); let w = max(fwidth(v.more.y), fwidth(v.more.z));
  return vec4f(screen(lit(c, n, v.p, 0.6 * v.more.w), vec3f(0.8) * smoothstep(1.0 - 2.2 * w, 1.0, e) * v.more.w), 1.0);
}
fn under(px: vec2f) -> vec3f { return mix(S(px, 6.0), T(px, 6.0), u.knob.y) * 0.26 * (1.0 - 0.6 * shadow(px, 60.0)); }
//# doors
// The picture splits in the middle and swings open. The next clip is behind it.
fn vert(v: u32, i: u32) -> V {
  let W = u.size.xy; let c = corner(v); let e = u.knob.y; let s = f32(i) * 2.0 - 1.0; let way = select(-1.0, 1.0, opt(0) > 0.5); let a = s * way * e * 2.0;
  let q = vec3f((1.0 - c.x) * W.x * 0.5 * -s, (c.y - 0.5) * W.y, 0.0); let p = about_y(q, a) + vec3f(s * W.x * 0.5, 0.0, 0.0); let z = sin(e * 3.14159) * W.y * 0.10;
  return made(p + vec3f(0, 0, z), about_y(vec3f(0, 0, -1), a), vec2f(select(1.0 - c.x, c.x, i == 1u) * 0.5 + 0.5 * f32(i) , c.y), vec4f(c.x, 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let dx = dpdx(v.uv); let dy = dpdy(v.uv); let go = sin(u.knob.y * 3.14159); if (u.knob.y > 0.995) { return vec4f(0.0); }
  if (dot(v.n, see(v.p)) < 0.0) { return vec4f(lit(u.tint.rgb * mix(1.0, 0.75, v.uv.y), -normalize(v.n), v.p, 0.3), 1.0); }
  return vec4f(mix(A(v.uv, dx, dy), lit(A(v.uv, dx, dy), normalize(v.n), v.p, 0.5), go), 1.0);
}
fn under(px: vec2f) -> vec3f { let m = u.size.xy * 0.5; return shaded(T(m + (px - m) / mix(0.80, 1.0, smoothstep(0.0, 1.0, u.knob.y)), 0.0) * mix(0.25, 1.0, smoothstep(0.0, 0.8, u.knob.y)), px, 70.0, 0.7); }
//# letters
// The sheet of words, stacked thirty times. That makes solid letters. Here s1 is the sheet.
fn vert(v: u32, i: u32) -> V {
  let c = corner(v); let k = u.wall.w; let f = f32(i) / 29.0;
  return made(posed(vec3f((c - 0.5) * u.size.xy, (0.5 - f) * mix(40.0, 230.0, opt(0)) * k)), normalize(turned(vec3f(0, 0, -1))), c, vec4f(f, 0.0, 0.0, 0.0));
}
fn paint(v: V, px: vec2f) -> vec4f {
  let w = textureSampleGrad(s1, samp, v.uv, dpdx(v.uv), dpdy(v.uv)); let f = v.more.x; var n = normalize(v.n); let face_ = dot(n, see(v.p)) > 0.0; if (!face_) { n = -n; } let col = w.rgb / max(w.a, 0.01);
  let on = w.a * (1.0 - u.cur.z); let more = 1.0 + u.cur2.y;
  if ((face_ && f > 0.99) || (!face_ && f < 0.01)) { return vec4f(lit(col, n, v.p, 0.7) * more, on); }
  let e = 1.0 / u.size.y * 2.0; let gx = textureSampleLevel(s1, samp, v.uv + vec2f(e, 0.0), 0.0).a - textureSampleLevel(s1, samp, v.uv - vec2f(e, 0.0), 0.0).a; let gy = textureSampleLevel(s1, samp, v.uv + vec2f(0.0, e), 0.0).a - textureSampleLevel(s1, samp, v.uv - vec2f(0.0, e), 0.0).a;
  let m = normalize(turned(vec3f(-gx, -gy, 0.001))); return vec4f(lit(u.tint2.rgb, m, v.p, 0.35) * more, on);
}
fn under(px: vec2f) -> vec3f { return shaded(S(px, log2(1.0 + u.rect2.z)) * mix(vec3f(1.0), vec3f(0.16, 0.20, 0.32), u.knob.w), px, 60.0, 0.8); }
