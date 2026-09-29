// Highlight masks. Concatenated onto fx.wgsl by fx_gpu_pipeline.rs, so `u` is fx.wgsl's.
// Slot i is u.mask[3i..3i+2]; b.w is 1 for a used slot and 0 for an empty one.
fn rrect_sd(p: vec2<f32>, mn: vec2<f32>, mx: vec2<f32>, r: f32) -> f32 {
  let c = (mn + mx) * 0.5;
  let hb = (mx - mn) * 0.5 - vec2<f32>(r, r);
  let q = abs(p - c) - hb;
  return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn mask_cov(p: vec2<f32>, i: i32) -> f32 {
  let a = u.mask[i * 3];
  let b = u.mask[i * 3 + 1];
  let sd = rrect_sd(p, a.xy, a.zw, b.x);
  return clamp(0.5 - sd / max(b.y, 1.0), 0.0, 1.0) * u.mask[i * 3 + 2].y;
}

fn mask_fx(col: vec3<f32>, px: vec2<f32>) -> vec3<f32> {
  var c = col;
  for (var i = 0; i < 8; i = i + 1) {
    let m = u.mask[i * 3 + 2];
    if (u.mask[i * 3 + 1].w > 0.5) {
      c = c * (1.0 - m.x * m.y * (1.0 - mask_cov(px, i)));
    }
  }
  return c;
}
