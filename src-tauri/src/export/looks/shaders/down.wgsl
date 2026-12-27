@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, 1.0 - f32(i & 2u) * 2.0, 0.0, 1.0);
}
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let t = 1.0 / vec2f(textureDimensions(src));
  let c = pos.xy * 2.0 * t;
  var s = textureSampleLevel(src, samp, c, 0.0) * 4.0;
  for (var i = 0; i < 4; i++) {
    let o = vec2f(f32(i % 2) * 2.0 - 1.0, f32(i / 2) * 2.0 - 1.0);
    s += textureSampleLevel(src, samp, c + o * t * 1.5, 0.0) * 3.0;
  }
  return s / 16.0;
}
