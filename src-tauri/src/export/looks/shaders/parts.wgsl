// Looks of one key that are on together. The first pass changes what lies around all of their parts,
// the ones after it leave that alone, so nobody's part is darkened by somebody else.
struct Part { mid: vec2f, half: vec2f, spot: vec2f, show: f32, size: f32, corner: f32, p: f32, lift: f32, b: f32, opt: vec4f, tint: vec3f, s: f32, tint2: vec3f, a: f32 };
fn parts() -> i32 { return i32(u.size.w + 0.5); }
fn part(i: i32) -> Part {
  let k = i * 6; let r = u.pts[k]; let h = u.pts[k + 1]; let e = u.pts[k + 2]; let t = u.pts[k + 4]; let n = u.pts[k + 5];
  return Part((r.xy + r.zw) * 0.5, (r.zw - r.xy) * 0.5, h.xy, h.z, h.w, e.x, e.y, e.z, e.w, u.pts[k + 3], t.rgb, t.w, n.rgb, n.w);
}
// How much of its darkness a look may still add here: what others have made already counts, and what
// they keep bright stays bright.
fn dusk(p: vec2f) -> f32 {
  let left = 1.0 - u.cur2.x; var k = left;
  for (var i = 0; i < 8; i++) {
    let r = u.cards[i]; let on = u.lifts[i]; if (on.x <= 0.0) { continue; }
    k = min(k, left * mix(1.0, smoothstep(on.z, on.w, box(p - (r.xy + r.zw) * 0.5, (r.zw - r.xy) * 0.5, on.y)), on.x));
  }
  return k;
}
// How much of its own drawing a look shows in the pass it shares.
fn mine() -> f32 { return select(1.0, u.pts[1].z, parts() > 0); }
// Keeps a change out of one more part. `out` is 0 inside it, `on` is how far that look is in, `most` how
// far the one is that changes the most.
fn kept(left: f32, out: f32, on: f32, most: f32) -> f32 { return min(left, mix(1.0, out, clamp(on / max(most, 1e-5), 0.0, 1.0))); }

