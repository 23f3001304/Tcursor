// What a formula can ask besides the colour at a place. Both kinds of parts have `p_see` and `to_px`.
fn p_blue_noise(i: f32, j: f32) -> f32 { return textureLoad(blue_t, vec2i(vec2f(f_mod(floor(i), 128.0), f_mod(floor(j), 128.0))), 0).r * 0.99609375 + 0.001953125; }

// One of the effect's own colours. Behind the last one it begins again.
fn p_tone(n: f32) -> vec3f { let all = i32(u.pts[0].w); if (all < 1) { return vec3f(1.0); } return u.pts[i32(f_mod(floor(n + 0.5), f32(all)))].rgb; }

// The nearest of the effect's own colours, as a place on their ramp. With a threshold it looks for the two that
// come nearest when they are mixed, and the threshold says which of them this pixel gets.
fn p_nearest(r: f32, g: f32, b: f32, level: f32) -> f32 {
  let n = i32(u.pts[0].w); if (n < 2) { return 0.0; }
  let w = vec3f(0.55, 0.77, 0.33); let c = vec3f(r, g, b) * w; var least = 1e9; var found = 0;
  for (var i = 0; i < n; i++) {
    let a = u.pts[i].rgb * w;
    if (level < 0.0) { let d = dot(c - a, c - a); if (d < least) { least = d; found = i; } continue; }
    for (var j = i; j < n; j++) {
      let way = u.pts[j].rgb * w - a; let long = dot(way, way); let f = clamp(dot(c - a, way) / max(long, 1e-6), 0.0, 1.0);
      let miss = c - a - way * f; let d = dot(miss, miss) + 0.12 * long * min(f, 1.0 - f); if (d < least) { least = d; found = select(i, j, f > level); }
    }
  }
  return f32(found) / f32(n - 1);
}

// The way the edges run, how strong they are, and how sure the way is. Without an edge it is a slant, as a hand would hatch.
fn p_edges(x: f32, y: f32, r: f32) -> vec3f {
  var l: array<f32, 16>; for (var i = 0; i < 16; i++) { l[i] = lum(p_see(x + (f32(i % 4) - 1.5) * r, y + (f32(i / 4) - 1.5) * r, r)); }
  var t = vec3f(2e-5);
  for (var i = 0; i < 9; i++) {
    let a = i + i / 3; let g = vec2f(l[a + 1] - l[a] + l[a + 5] - l[a + 4], l[a + 4] - l[a] + l[a + 5] - l[a + 1]) * 0.5; t += vec3f(g.x * g.x, g.x * g.y, g.y * g.y);
  }
  let d = length(vec2f(t.x - t.z, 2.0 * t.y)); return vec3f(0.5 * atan2(2.0 * t.y, t.x - t.z) + 1.5707963, sqrt((t.x + t.z) / 9.0), d / (t.x + t.z));
}
fn p_edge(x: f32, y: f32, r: f32) -> f32 {
  let a = p_see(x - r, y - r, r); let b = p_see(x, y - r, r); let c = p_see(x + r, y - r, r); let d = p_see(x - r, y, r);
  let e = p_see(x + r, y, r); let f = p_see(x - r, y + r, r); let g = p_see(x, y + r, r); let h = p_see(x + r, y + r, r);
  let gx = c + 2.0 * e + h - a - 2.0 * d - f; let gy = f + 2.0 * g + h - a - 2.0 * b - c; let m = sqrt(gx * gx + gy * gy); return clamp(max(m.r, max(m.g, m.b)) * 0.35, 0.0, 1.0);
}

// INVARIANT: every pixel of a run has to see the same run, so a line is cut into blocks of `RUN` steps, and a run
// never leaves its block. The cuts lie elsewhere on every line.
const RUN = 96;
fn p_sort(x: f32, y: f32, dx: f32, dy: f32, low: f32, high: f32) -> f32 {
  let way = vec2f(dx, dy) / max(length(vec2f(dx, dy)), 1e-6); let s = max(floor(u.size.y / 360.0 + 0.5), 1.0) / u.size.y; let p = vec2f(x, y);
  let along = dot(p, way) / s; let line_ = floor(dot(p, vec2f(-way.y, way.x)) * u.size.y + 0.25); let i = floor(along) + floor(f_rand(line_, 3.0) * f32(RUN));
  let me = i32(f_mod(i, f32(RUN))); let from_ = p + way * s * (floor(along) + 0.5 - along - f32(me)); var l: array<f32, 96>;
  for (var k = 0; k < RUN; k++) { let q = from_ + way * s * f32(k); l[k] = lum(p_see(q.x, q.y, 0.0)); }
  if (l[me] < low || l[me] > high) { return 0.0; }
  var a = me; while (a > 0 && l[max(a - 1, 0)] >= low && l[max(a - 1, 0)] <= high) { a--; }
  var b = me; while (b < RUN - 1 && l[min(b + 1, RUN - 1)] >= low && l[min(b + 1, RUN - 1)] <= high) { b++; }
  var many: array<i32, 48>; let wide = max(high - low, 1e-4);
  for (var k = a; k <= b; k++) { many[i32(clamp((l[k] - low) / wide, 0.0, 0.999) * 48.0)]++; }
  var left = me - a; var pile = 0; while (pile < 47 && left >= many[pile]) { left -= many[pile]; pile++; }
  for (var k = a; k <= b; k++) { if (i32(clamp((l[k] - low) / wide, 0.0, 0.999) * 48.0) == pile) { if (left == 0) { return f32(k - me) * s; } left--; } }
  return 0.0;
}

// The picture some seconds ago, out of the ones that were kept: one every `gap` seconds since the effect began. Between
// two of them they are mixed, and the newest one mixes into the picture as it is now.
const KEPT = 14;
fn kept(i: f32, uv: vec2f) -> vec3f { return textureSampleLevel(past_t, samp, uv, i32(i) % KEPT, 0.0).rgb; }
fn p_past(x: f32, y: f32, ago: f32) -> vec3f {
  let gap = u.pts[22].z; let newest = u.pts[23].x; let uv = turned_px(to_px(vec2f(x, y))) / u.size.xy; if (gap <= 0.0 || ago < 0.0005) { return p_see(x, y, 0.0); }
  let now = u.pts[22].y / gap; let t = clamp(now - ago / gap, 0.0, now); let i = min(floor(t + 0.001), newest); let a = kept(max(i, 0.0), uv);
  if (i >= newest) { return mix(a, p_see(x, y, 0.0), clamp((t - newest) / max(now - newest, 0.001), 0.0, 1.0)); }
  return mix(a, kept(i + 1.0, uv), clamp(t - i, 0.0, 1.0));
}
