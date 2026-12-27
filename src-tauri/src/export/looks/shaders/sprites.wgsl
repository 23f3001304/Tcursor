struct Dab { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) col: vec4f, @location(2) more: vec4f };
fn to_clip(px: vec2f) -> vec4f { return vec4f(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, 0.0, 1.0); }
fn none() -> Dab { return Dab(vec4f(2.0, 2.0, 2.0, 1.0), vec2f(0.0), vec4f(0.0), vec4f(0.0)); }
fn rnd(i: f32, k: f32) -> f32 { return hash(vec2f(i, k)); }
@vertex fn vs_dab(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Dab {
  var q = array<vec2f, 6>(vec2f(-1, -1), vec2f(1, -1), vec2f(-1, 1), vec2f(-1, 1), vec2f(1, -1), vec2f(1, 1));
  return dab(q[v], f32(i));
}
@fragment fn fs_dab(d: Dab) -> @location(0) vec4f { return tone(d) * u.flip.w; }
