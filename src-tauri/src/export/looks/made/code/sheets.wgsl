fn size_() -> vec2f { return u.pts[14].xy; }
fn here_on(uv: vec2f, i: f32) -> Here {
  var h = begin(); h.n_u = uv.x; h.n_v = uv.y; h.n_i = i; h.n_n = u.pts[14].w; h.n_r = f_rand(i, 17.0);
  h.n_fx = (uv.x - 0.5) * size_().x; h.n_fy = (uv.y - 0.5) * size_().y; return early(h);
}
fn ramp(v: f32) -> vec3f {
  let n = i32(u.pts[0].w); if (n < 1) { return vec3f(1.0); }
  let x = clamp(v, 0.0, 1.0) * f32(n - 1); let i = i32(x); return mix(u.pts[i].rgb, u.pts[min(i + 1, n - 1)].rgb, fract(x));
}
fn p_lod(r: f32) -> f32 { return log2(max(r * u.size.y, 1.0)); }
fn to_px(q: vec2f) -> vec2f { return q * u.size.y + u.size.xy * 0.5; }
fn p_uv(x: f32, y: f32) -> vec2f { return to_px(vec2f(x, y)) / u.size.xy; }
fn p_words(uv: vec2f, lod: f32) -> f32 { return textureSampleLevel(s1, samp, uv, lod).a; }
fn p_see(x: f32, y: f32, r: f32) -> vec3f { return textureSampleLevel(s0, samp, p_uv(x, y), p_lod(r)).rgb; }
fn p_red(x: f32, y: f32, r: f32) -> f32 { return p_see(x, y, r).r; }
fn p_green(x: f32, y: f32, r: f32) -> f32 { return p_see(x, y, r).g; }
fn p_blue(x: f32, y: f32, r: f32) -> f32 { return p_see(x, y, r).b; }
fn p_lum(x: f32, y: f32, r: f32) -> f32 { return lum(p_see(x, y, r)); }
fn p_was(x: f32, y: f32, r: f32) -> vec3f { return p_see(x, y, r); }
fn p_next(x: f32, y: f32, r: f32) -> f32 { return lum(textureSampleLevel(s1, samp, p_uv(x, y), p_lod(r)).rgb); }
fn p_word(x: f32, y: f32, r: f32) -> f32 { return p_words(p_uv(x, y), p_lod(r)); }

fn spot(uv: vec2f, i: f32) -> vec3f { let h = here_on(uv, i); return vec3f(m_x(h), m_y(h), m_z(h)); }
fn moved(p: vec3f) -> vec3f { return vec3f(dot(u.pts[16].xyz, p), dot(u.pts[17].xyz, p), dot(u.pts[18].xyz, p)); }
fn vert(v: u32, i: u32) -> V {
  let uv = grid(v, CELLS.x, CELLS.y); let k = f32(i); let e = 0.35 / vec2f(CELLS); let h = here_on(uv, k);
  let du = spot(uv + vec2f(e.x, 0.0), k) - spot(uv - vec2f(e.x, 0.0), k); let dv = spot(uv + vec2f(0.0, e.y), k) - spot(uv - vec2f(0.0, e.y), k);
  let up = cross(dv, du); let n = select(vec3f(0.0, 0.0, -1.0), normalize(up), length(up) > 1e-12);
  let p = moved(vec3f(m_x(h), m_y(h), m_z(h))) + vec3f(u.pts[16].w, u.pts[17].w, u.pts[18].w);
  return made(p * u.size.y, normalize(moved(n)), uv, vec4f(m_pu(h), m_pv(h), k, 0.0));
}

// The picture on a sheet: its colour, and how much of it there is.
fn one(at_: vec2f, dx: vec2f, dy: vec2f, i: f32) -> vec4f {
  var q = at_; if (WRAP) { q = fract(at_); } else { let far = max(max(-q.x, q.x - 1.0), max(-q.y, q.y - 1.0)); if (far > 2.0 * max(length(dx), length(dy)) + 1e-4) { return vec4f(0.0); } }
  let n = i32(u.pics.x);
  if (OF == 0 || (OF == 3 && n < 1)) { let w = u.win.xy; sat(q * w, dx * w, dy * w); let c = pane(q * w, dx * w, dy * w); there = c.a; return vec4f(mark(q * w, c.rgb, dx * w, dy * w), 1.0); }
  if (OF == 3) { return vec4f(textureSampleGrad(apps, samp, q, 1 + i32(u.win.w) + i32(i) % max(n, 1), dx, dy).rgb, 1.0); }
  if (OF == 1) { return vec4f(A(q, dx, dy), 1.0); }
  if (OF == 2) { return vec4f(B(q, dx, dy), 1.0); }
  if (OF == 4) { let t = textureSampleGrad(s1, samp, q, dx * 0.8, dy * 0.8); return vec4f(t.rgb / max(t.a, 1e-3), t.a); }
  return vec4f(ramp(0.0), 1.0);
}
fn take(q: vec2f, dx: vec2f, dy: vec2f, i: f32, r: f32) -> vec4f {
  let s = r / max(size_(), vec2f(1e-3)); if (!SOFT || r * u.size.y < 0.6) { return one(q, dx, dy, i); }
  var c = vec4f(0.0); let ax = vec2f(max(length(dx), s.x * 0.4), 0.0); let ay = vec2f(0.0, max(length(dy), s.y * 0.4)); let j = hash(q * 911.0) * TAU;
  for (var k = 0; k < 20; k++) { let a = f32(k) * 2.3999632 + j; let g = one(q + vec2f(cos(a), sin(a)) * sqrt((f32(k) + 0.5) / 20.0) * s, ax, ay, i); c += vec4f(g.rgb * g.a, g.a); }
  return vec4f(c.rgb / max(c.a, 1e-3), c.a / 20.0);
}
fn paint(v: V, px: vec2f) -> vec4f {
  f_fine = 1.0 / u.size.y; let i = floor(v.more.z + 0.5); let half = size_() * 0.5; let flat_ = (v.uv - 0.5) * size_(); let r = min(u.pts[14].z, min(half.x, half.y));
  var a = 1.0; let fw = max(length(vec2f(dpdx(flat_.x), dpdy(flat_.x))), length(vec2f(dpdx(flat_.y), dpdy(flat_.y))));
  if (r > 0.0) { a = clamp(0.5 - box(flat_, half, r) / max(fw * 0.75, 1e-6), 0.0, 1.0); }
  let dx = dpdx(v.more.xy); let dy = dpdy(v.more.xy);
  var h = here_on(v.uv, i); let n0 = normalize(v.n); let s = see(v.p); let face = select(-1.0, 1.0, dot(n0, s) >= 0.0);
  h.n_x = v.p.x / u.size.y; h.n_y = v.p.y / u.size.y; h.n_z = v.p.z / u.size.y; h.n_face = face;
  if (ON_WINDOW) { let w = at(u.inv, px); h.n_win_edge = select(1.0, box(w.xy - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x) * u.wall.w / u.size.y, w.z > 0.0); }
  let t = take(v.more.xy, dx, dy, i, abs(m_blur(h)));
  h.n_red = t.r; h.n_green = t.g; h.n_blue = t.b; h.n_bright = lum(t.rgb); h.n_ink = t.a; h = later(h);
  let tone = ramp(m_tone(h)); var o = vec3f(m_red(h), m_green(h), m_blue(h)) * m_gain(h) + m_lift(h);
  o = clamp(mix(o, tone, clamp(m_paint(h), 0.0, 1.0)), vec3f(0.0), vec3f(1.0));
  o = mix(o, lit(o, n0 * face, v.p, u.pts[15].y), clamp(u.pts[15].x, 0.0, 1.0));
  o = screen(o, tone * max(m_glow(h), 0.0)) * (1.0 + u.cur2.y);
  return vec4f(clamp(o, vec3f(0.0), vec3f(1.0)), a * t.a * clamp(m_show(h), 0.0, 1.0) * (1.0 - u.cur.z));
}
fn under(px: vec2f) -> vec3f {
  var c = S(px, 0.0);
  if (UNDER == 1) { c = T(px, 0.0); } else if (UNDER == 2) { c = mix(c, ramp(0.0), smoothstep(0.0, 0.25, every(3)) * u.pts[1].w); }
  let k = u.pts[15].z * select(1.0, u.win.z, SPACE); if (k <= 0.0) { return c; }
  return mix(c, c * vec3f(0.05, 0.08, 0.16), clamp(shadow(px, 26.0) * k, 0.0, 0.95));
}
@fragment fn fs_glass(v: V) -> @location(0) vec4f { let c = paint(v, turned_px(v.pos.xy)); return vec4f(c.rgb * c.a, c.a); }
