// The word of the effect. INVARIANT: each letter fills its own field of the sheet, `L_APART` pixels away from the
// next ones, as `letters.rs` draws it. Its rows hold the fields, the hole,
// the widest place, and the box of every letter.
const L_APART = 5.0;
// How much of `p` one pixel covers. Where cells meet, `p` jumps, but only across one of the two ways.
fn l_foot(p: vec2f) -> f32 { return max(min(length(dpdx(p)), length(dpdy(p))), 1e-5); }
// The same for one side of a box. Such a jump is far more than a pixel ever covers.
fn l_side(v: f32) -> f32 { let f = length(vec2f(dpdx(v), dpdy(v))); return select(max(f, 1e-5), 1.0 / u.size.y, f > 0.4); }
fn l_sheet(at_: vec2f, lod: f32) -> f32 { return textureSampleLevel(s2, samp, at_ / u.size.xy, lod).a; }
// The ink of a letter at a place in its box, of which a pixel covers `foot`. Drawn larger than it lies there it
// would have soft edges, so they are made as steep as an edge of one pixel is.
fn l_ink(i: i32, q: vec2f, foot: vec2f) -> f32 {
  let fields = u.pts[19].yz; let across = i32(fields.x); let room = u.size.xy / fields; let own = room - 2.0 * L_APART;
  let at_ = vec2f(f32(i % across), f32(i / across)) * room + L_APART + q * own; let e = max(foot * own, vec2f(1e-4));
  let a = l_sheet(at_, log2(max(sqrt(e.x * e.y), 1.0))); let least = min(e.x, e.y); if (least >= 1.0) { return a; }
  let dx = vec2f(0.5, 0.0); let dy = vec2f(0.0, 0.5);
  let steep = length(vec2f(l_sheet(at_ + dx, 0.0) - l_sheet(at_ - dx, 0.0), l_sheet(at_ + dy, 0.0) - l_sheet(at_ - dy, 0.0)) * e);
  return clamp((a - 0.5) * clamp(1.0 / max(steep, 1e-4), 1.0, 1.0 / least) + 0.5, 0.0, 1.0);
}
fn l_word(p: vec2f, foot: f32) -> f32 {
  var a = 0.0; let n = i32(u.pts[19].x);
  for (var i = 0; i < n; i++) {
    let b = u.pts[22 + i]; let size = b.zw - b.xy; let q = (p - b.xy) / size; let f = vec2f(foot) / size;
    if (all(q > -f) && all(q < 1.0 + f)) { a = max(a, l_ink(i, q, f)); }
  }
  return a;
}
fn p_words(uv: vec2f, lod: f32) -> f32 { return l_word((uv - 0.5) * u.size.xy / u.size.y, exp2(lod) / u.size.y); }
fn p_word(x: f32, y: f32, r: f32) -> f32 { let p = vec2f(x, y); return l_word(p, max(r, l_foot(p))); }
fn p_letter_at(i: f32, a: f32, b: f32) -> f32 {
  let q = vec2f(a, b); let n = u.pts[19].x; let f = vec2f(l_side(a), l_side(b));
  if (n < 0.5 || any(q < -f) || any(q > 1.0 + f)) { return 0.0; }
  return l_ink(i32(f_mod(floor(i + 0.5), n)), q, f);
}
fn p_word_hole(x: f32, y: f32) -> f32 {
  let p = vec2f(x, y); let c = u.pts[20]; let far = abs(p - c.xy) - c.zw * 1.08; if (max(far.x, far.y) > 0.0) { return 0.0; }
  let ink = l_word(p, l_foot(p)); return select(1.0 - ink, ink, u.pts[19].w > 0.5);
}
