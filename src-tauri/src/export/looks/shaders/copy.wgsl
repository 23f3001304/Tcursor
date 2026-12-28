// A picture as it is, texel for texel.
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
struct Out { @builtin(position) pos: vec4f, @location(0) uv: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
  let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return Out(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  return textureLoad(src, vec2i(pos.xy), 0);
}
// The mean of many pictures of a page. INVARIANT: what was full in every one of them is full again. A sum of fractions
// ends a hair below one, and what lies under the page would show through.
@fragment fn fs_mean(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let c = textureLoad(src, vec2i(pos.xy), 0); return c / select(1.0, c.a, c.a > 0.99);
}
// Into eight bits: less than half a step of noise that stands still, or a soft light would show its steps as rings.
// What came from eight bits stays exactly as it was.
@fragment fn fs_last(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let n = fract(52.9829189 * fract(dot(pos.xy, vec2f(0.06711056, 0.00583715)))) - 0.5;
  let c = textureLoad(src, vec2i(pos.xy), 0); return vec4f(c.rgb + n * 0.98 / 255.0, c.a);
}
// Half the size: a read in the middle of four texels is their mean.
@fragment fn fs_half(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  return textureSampleLevel(src, samp, pos.xy * 2.0 / vec2f(textureDimensions(src)), 0.0);
}
// All of it, however large the picture is that it goes to.
@fragment fn fs_fit(@location(0) uv: vec2f) -> @location(0) vec4f {
  return textureSampleLevel(src, samp, uv, 0.0);
}
