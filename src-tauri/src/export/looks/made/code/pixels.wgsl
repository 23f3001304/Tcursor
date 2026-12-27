fn here_at(px: vec2f) -> Here {
  var h = begin(); let q = (px - u.size.xy * 0.5) / u.size.y;
  h.n_x = q.x; h.n_y = q.y; h.n_u = px.x / u.size.x; h.n_v = px.y / u.size.y;
  if (ON_WINDOW) {
    let w = at(u.inv, px); h.n_wx = w.x / u.win.x; h.n_wy = w.y / u.win.y;
    h.n_edge = select(1.0, box(w.xy - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x) * u.wall.w / u.size.y, w.z > 0.0);
  }
  if (NEAR) { h.n_near = box(q - vec2f(every(18), every(19)), vec2f(every(20), every(21)) * 0.5, 0.0); }
  return early(h);
}
fn to_px(q: vec2f) -> vec2f { return q * u.size.y + u.size.xy * 0.5; }
fn ramp(v: f32) -> vec3f {
  let n = i32(u.pts[0].w); if (n < 1) { return vec3f(1.0); }
  let x = clamp(v, 0.0, 1.0) * f32(n - 1); let i = i32(x); return mix(u.pts[i].rgb, u.pts[min(i + 1, n - 1)].rgb, fract(x));
}
// What the pictures show at a place that a formula asks for.
fn p_lod(r: f32) -> f32 { return log2(max(r * u.size.y, 1.0)); }
fn p_see(x: f32, y: f32, r: f32) -> vec3f { return S(to_px(vec2f(x, y)), p_lod(r)); }
fn p_red(x: f32, y: f32, r: f32) -> f32 { return p_see(x, y, r).r; }
fn p_green(x: f32, y: f32, r: f32) -> f32 { return p_see(x, y, r).g; }
fn p_blue(x: f32, y: f32, r: f32) -> f32 { return p_see(x, y, r).b; }
fn p_lum(x: f32, y: f32, r: f32) -> f32 { return lum(p_see(x, y, r)); }
fn p_next(x: f32, y: f32, r: f32) -> f32 { return lum(T(to_px(vec2f(x, y)), p_lod(r))); }
fn p_words(uv: vec2f, lod: f32) -> f32 { return textureSampleLevel(s2, samp, uv, lod).a; }
fn p_word(x: f32, y: f32, r: f32) -> f32 { return p_words(to_px(vec2f(x, y)) / u.size.xy, p_lod(r)); }

// A colour, already multiplied by how much of it there is.
struct Got { c: vec3f, a: vec3f };
fn inside(px: vec2f) -> vec2f {
  if (BEYOND == 1) { return mirrored(px); }
  if (BEYOND == 2) { return px - floor(px / u.size.xy) * u.size.xy; }
  return px;
}
fn there_is(px: vec2f) -> f32 { if (BEYOND != 3) { return 1.0; } return clamp(0.5 - box(px - u.size.xy * 0.5, u.size.xy * 0.5, 0.0), 0.0, 1.0); }
fn around_it() -> vec3f { if (u.pts[0].w < 0.5) { return vec3f(0.0); } return u.pts[0].rgb; }
fn one(a: vec2f, b: vec2f, nx: f32, dx: vec2f, dy: vec2f) -> Got {
  if (WORDS) { let t = textureSampleGrad(s2, samp, inside(a) / u.size.xy, dx, dy) * there_is(a); return Got(t.rgb, vec3f(t.a)); }
  var c = vec3f(0.0);
  if (nx < 1.0) { c = mix(around_it(), textureSampleGrad(s0, samp, inside(a) / u.size.xy, dx, dy).rgb, there_is(a)); }
  if (TWO && nx > 0.0) { c = mix(c, mix(around_it(), textureSampleGrad(s1, samp, inside(b) / u.size.xy, dx, dy).rgb, there_is(b)), nx); }
  return Got(c, vec3f(1.0));
}
// Blurred along a line, softened in a disc, and split into its colours, all with the same samples. They lie
// along the line as far apart as one of them is long, so that streaks stay sharp across and have no steps.
fn take(a: vec2f, b: vec2f, nx: f32, near_: f32, h: Here, px: vec2f) -> Got {
  let flat_ = vec2f(near_ / u.size.x, 0.0); let down = vec2f(0.0, near_ / u.size.y);
  if (!SOFT) { return one(a, b, nx, flat_, down); }
  let line = vec2f(m_smear_x(h), m_smear_y(h)) * u.size.y; let apart = vec2f(m_split_x(h), m_split_y(h)) * u.size.y; let r = abs(m_blur(h)) * u.size.y;
  let long = length(line); let wide = max(long, length(apart));
  if (max(wide, r) < 0.6) { return one(a, b, nx, flat_, down); }
  let n = 30; let way = select(normalize(select(apart, line, long > 0.6)), vec2f(1.0, 0.0), wide < 0.6);
  let across = max(near_, r * 0.32); let step_ = max(across, wide / f32(n)); let j = hash(px); let j2 = hash(px + 0.61);
  let dx = way * step_ / u.size.xy; let dy = vec2f(-way.y, way.x) * across / u.size.xy;
  var c = vec3f(0.0); var o = vec3f(0.0); var all = vec3f(0.0);
  for (var i = 0; i < n; i++) {
    let f = f32(i); let t = (f + j) / f32(n) - 0.5; let e = f * 2.3999632 + j2 * TAU;
    var off = line * t + vec2f(cos(e), sin(e)) * sqrt((f + 0.5) / f32(n)) * r; var w = vec3f(1.0);
    if (SPLIT) { let s = fract(f * 0.61803399 + j2); off += apart * (s - 0.5); w = clamp(vec3f(1.0 - 2.0 * s, 1.0 - abs(2.0 * s - 1.0), 2.0 * s - 1.0), vec3f(0.0), vec3f(1.0)); }
    let g = one(a + off, b + off, nx, dx, dy); c += g.c * w; o += g.a * w; all += w;
  }
  return Got(c / max(all, vec3f(1e-3)), o / max(all, vec3f(1e-3)));
}
fn fx(px: vec2f, s: f32) -> vec3f {
  f_fine = 1.0 / u.size.y; var h = here_at(px); let plain = S(px, 0.0);
  var a = vec2f(m_x(h), m_y(h)); var b = vec2f(m_x2(h), m_y2(h)); var shine = 0.0;
  if (HIGH) {
    let e = 1.5; let up = m_high(h);
    let slope = vec2f(m_high(here_at(px + vec2f(e, 0.0))) - up, m_high(here_at(px + vec2f(0.0, e))) - up) * u.size.y / e;
    let bend = slope * m_bend(h); a -= bend; b -= bend;
    shine = m_shine(h) * pow(max(dot(normalize(vec3f(-slope * 0.35, 1.0)), normalize(vec3f(-0.42, -0.62, 1.4))), 0.0), 48.0);
  }
  let near_ = clamp(min(length(dpdx(a)), length(dpdy(a))) * u.size.y, 1.0, 8.0);
  let got = take(to_px(a), to_px(b), clamp(m_next(h), 0.0, 1.0), near_, h, px);
  let c = got.c / max(got.a, vec3f(1e-3));
  h.n_red = c.r; h.n_green = c.g; h.n_blue = c.b; h.n_bright = lum(c); h.n_ink = got.a.g; h = later(h);
  let tone = ramp(m_tone(h));
  var o = vec3f(m_red(h), m_green(h), m_blue(h)) * m_gain(h) + m_lift(h);
  o = clamp(mix(o, tone, clamp(m_paint(h), 0.0, 1.0)), vec3f(0.0), vec3f(1.0));
  o = min(o * (1.0 + u.cur2.y), vec3f(1.0));
  if (WORDS && !OWN_INK) { o = plain * (1.0 - got.a) + o * got.a; }
  o = screen(screen(o, tone * max(m_glow(h), 0.0)), vec3f(1.0, 0.97, 0.92) * shine);
  o = mix(plain, o, clamp(m_show(h), 0.0, 1.0) * (1.0 - u.cur.z));
  // A change begins with nothing but the old clip and ends with nothing but the new one, unless a flat colour
  // lies right before it or after it: neither clip may be seen for a moment then.
  if (TWO) {
    let bare = i32(u.pts[2].w); let come = select(smoothstep(0.0, 0.04, every(4)), 1.0, (bare & 1) != 0);
    let go = select(smoothstep(0.96, 1.0, every(4)), 0.0, (bare & 2) != 0); o = mix(mix(plain, o, come), T(px, 0.0), go);
  }
  return o;
}
