// The silk waves of TCursor's logo as a wallpaper. knob.y is the hour (0 night, 1 day), knob.z the clock.
fn sea_wave(k: i32) -> vec3f {
  var w = array<vec3f, 6>(vec3f(1.0, 0.79, 0.54), vec3f(1.0, 0.60, 0.35), vec3f(0.043, 0.31, 0.47), vec3f(0.05, 0.455, 0.64), vec3f(0.086, 0.64, 0.77), vec3f(0.53, 0.88, 0.88));
  return w[k];
}
fn sea_night(c: vec3f) -> vec3f { let l = dot(c, vec3f(0.3, 0.55, 0.15)); return mix(vec3f(0.04, 0.09, 0.21), vec3f(0.17, 0.38, 0.70), l) * (0.35 + 0.75 * l); }
fn sea_dusk(c: vec3f) -> vec3f { let l = dot(c, vec3f(0.3, 0.55, 0.15)); return mix(vec3f(0.10, 0.27, 0.47), vec3f(1.0, 0.47, 0.36), smoothstep(-0.2, 0.3, c.r - c.b)) * (0.42 + 0.72 * l); }
fn sea_hour(c: vec3f) -> vec3f { let d = u.knob.y; if (d < 0.5) { return mix(sea_night(c), sea_dusk(c), d * 2.0); } return mix(sea_dusk(c), c, d * 2.0 - 1.0); }
fn crest(i: f32, x: f32) -> f32 {
  let t = 2.0 + 0.62 * (sin((u.knob.z - 2.0) + i * 0.9) - sin(i * 0.9));
  return 0.15 * sin(x * 1.9 + i * 1.7 + t * (0.62 + 0.07 * i)) + 0.075 * sin(x * 3.3 - i * 2.3 + t * (0.41 + 0.09 * i)) + 0.03 * sin(x * 6.1 + i * 0.9 - t * 0.8);
}
fn sea(px: vec2f) -> vec3f {
  let low = min(u.size.x, u.size.y); let dawn = u.knob.y; let one = 2.0 / low;
  let p = vec2f(px.x * 2.0 - u.size.x, u.size.y - px.y * 2.0) / low;
  let q = vec2f(cos(0.07) * p.x - sin(0.07) * p.y, sin(0.07) * p.x + cos(0.07) * p.y);
  var col = sea_hour(mix(vec3f(1.0, 0.80, 0.55), vec3f(1.0, 0.60, 0.36), smoothstep(1.2, 0.1, q.y))) * mix(0.8, 1.0, dawn);
  let cell = floor(p * 5.5); let dot_ = fract(p * 5.5) - 0.5 - 0.5 * (vec2f(hash(cell), hash(cell + 7.0)) - 0.5);
  col += 0.5 * step(0.62, hash(cell + 3.0)) * (1.0 - dawn) * exp(-dot(dot_, dot_) * 700.0) * (0.6 + 0.4 * sin(u.size.z * 0.9 + cell.x * 2.0));
  var lift = array<f32, 6>(0.18, 0.12, 0.06, 0.0, 0.0, 0.0);
  for (var k = 0; k < 6; k++) {
    let i = f32(k); let v = i / 5.0; let x = q.x * 1.05; let y0 = mix(0.72, -0.92, v) + lift[k];
    let h = crest(i, x); var d = q.y - y0 - h; let s = (crest(i, x + 0.01) - h) / 0.01;
    d /= sqrt(1.0 + s * s);
    col *= 1.0 - 0.55 * exp(-max(d, 0.0) / 0.13) * (0.55 + 0.45 * v);
    let hi = sea_hour(sea_wave(k)); let lo = mix(hi * hi, hi, 0.55) * 0.74; let z = max(-d, 0.0); let face = clamp(0.5 - 0.62 * s, 0.0, 1.0);
    var f = mix(hi, lo, smoothstep(0.0, 0.62, z)) * (0.80 + 0.42 * face);
    f += hi * 0.38 * pow(0.5 + 0.5 * cos(z * 13.0 - s * 2.4 - i * 1.3), 6.0) * exp(-z * 1.8);
    f *= 1.0 + 0.045 * sin(z * 150.0 + sin(x * 5.0 + i) * 3.0 + s * 6.0) * smoothstep(0.0, 0.05, z) * smoothstep(0.012, 0.004, one);
    f += mix(vec3f(0.5, 0.6, 0.9), vec3f(1.0, 0.97, 0.92), dawn) * (0.34 * exp(-z / 0.012) + 0.13 * exp(-z / 0.06)) * (0.35 + 0.65 * face);
    col = mix(col, f, smoothstep(one, -one, d));
  }
  return col;
}
@fragment fn fs_sea(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let under = textureSampleLevel(wall_t, samp, pos.xy / u.size.xy, 0.0).rgb;
  let c = clamp(sea(pos.xy), vec3f(0.0), vec3f(1.0)) + (hash(pos.xy + 0.37) - 0.5) / 255.0;
  return vec4f(mix(under, c, u.flip.w), 1.0);
}
