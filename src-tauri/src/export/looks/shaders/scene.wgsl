// The wallpaper, the shadow and the window in its new place.
@group(1) @binding(0) var s0: texture_2d<f32>;
@group(1) @binding(1) var s1: texture_2d<f32>;
@fragment fn fs_scene(@builtin(position) pos: vec4f) -> @location(0) vec4f { return vec4f(scene(pos.xy, 1.0), 1.0); }
// The picture as the engine drew it (s1) lies under the first and the last moment, so nothing jumps.
// It has no pointer on it: where the shape paints one, this picture gets the same one at its old place.
@fragment fn fs_join(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let uv = pos.xy / u.size.xy; let hand = textureSampleLevel(hand_t, samp, uv, 0.0) * u.cur.w;
  let flat_ = textureSampleLevel(s1, samp, uv, 0.0).rgb * (1.0 - hand.a) + hand.rgb;
  return vec4f(mix(flat_, textureSampleLevel(s0, samp, uv, 0.0).rgb, u.flip.w), 1.0);
}
