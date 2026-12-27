// What is laid over the window's own picture. `at_` goes from 0 to 1 across the window.
@group(1) @binding(0) var s0: texture_2d<f32>;
struct On { @builtin(position) pos: vec4f, @location(0) at_: vec2f };
@vertex fn vs_onto(@builtin(vertex_index) i: u32) -> On {
  let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u)); return On(vec4f(q.x * 2.0 - 1.0, 1.0 - q.y * 2.0, 0.0, 1.0), q);
}
// The pointer. It was drawn on the flat picture, as large as it is there.
@fragment fn fs_hand(v: On) -> @location(0) vec4f {
  let uv = v.at_ * u.win.xy * u.layer.xy + u.layer.zw; let on = step(vec2f(0.0), uv) * step(uv, vec2f(1.0));
  return textureSampleLevel(hand_t, samp, uv, 0.0) * on.x * on.y * u.cur.w;
}
// The part of a finished shape's picture that is the window. Half a pixel at its edges already belongs
// to what lies around it. How much of it shows is up to the blending.
@fragment fn fs_keep(v: On) -> @location(0) vec4f {
  let size = u.win.xy * u.wall.w; let lo = (u.size.xy - size) * 0.5;
  let px = clamp(lo + v.at_ * size, lo + 0.5, lo + size - 0.5); let one = size * fwidth(v.at_);
  let c = textureSampleLevel(s0, samp, px / u.size.xy, max(log2(max(one.x, one.y)), 0.0));
  let a = clamp(c.a, 0.0, 1.0); return vec4f(clamp(c.rgb, vec3f(0.0), vec3f(a)), a);
}
