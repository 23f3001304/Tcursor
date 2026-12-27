// Letters made of something: a pattern from formulas, and light on a rounded edge. The functions `own_...`
// are written by `ink/free/own` for one text.
struct Mine { x: f32, y: f32, u: f32, v: f32, e: f32, t: f32, i: f32, r: f32, p: f32 };
struct Say { tone: f32, light: f32, cover: f32, rgb: vec3f };

fn mine(i: I, at_: vec2f, d: f32) -> Mine {
  let em = max(i.own.z, 1.0); let size = own_size(i32(i.own.w + 0.5) % 10); let q = i.own.xy + at_; let uv = q / max(i.own2.xy, vec2f(1.0)) * 0.5 + 0.5;
  let s = q / em / size.x; let nth = floor(i.own2.z);
  return Mine(s.x, s.y, uv.x, uv.y, -d / em, u.size.z * size.y, nth, (i.own2.z - nth) * 1.0009775, i.own2.w);
}
// What a studio with a bright ceiling, a dark wall and a pale floor looks like in polished metal.
fn studio(n: vec3f, m: Mine) -> f32 {
  let y = n.y * 0.62 + (m.v - 0.5) * 0.36 + n.x * 0.10 + 0.05 * sin(m.x * 1.7 + m.t * 0.7);
  let top = smoothstep(0.10, -0.42, y); let floor_ = smoothstep(0.02, 0.50, y); let line_ = exp(-pow((y + 0.02) / 0.05, 2.0));
  return 0.42 + 1.05 * top * top + 0.55 * floor_ - 0.16 * line_ + 0.55 * exp(-pow((y + 0.30 + 0.10 * n.x) / 0.06, 2.0));
}

fn stuffed(i: I, d: f32, dx: vec2f, dy: vec2f) -> vec4f {
  let n = i32(i.own.w + 0.5); let which = n % 10; let look = own_look(which); let em = max(i.own.z, 1.0);
  if (n > 10) { return paint(i) * clamp(own_say(which, mine(i, i.p, d)).cover, 0.0, 1.0); }
  // The pattern is looked at in four places of the pixel, so its own edges are smooth.
  var o = array<vec2f, 4>(vec2f(-0.125, -0.375), vec2f(0.375, -0.125), vec2f(0.125, 0.375), vec2f(-0.375, 0.125)); var sum = vec4f(0.0);
  for (var j = 0; j < 4; j++) {
    let at_ = o[j]; let s = own_say(which, mine(i, i.p + dx * at_.x + dy * at_.y, d)); var c = vec4f(0.0);
    let own_tone = own_has(which); if (own_tone.x) { c = ramp(i, s.tone); } else { c = paint(i); }
    var rgb = c.rgb / max(c.a, 1e-4); if (own_tone.y) { rgb = clamp(s.rgb, vec3f(0.0), vec3f(1.0)); }
    rgb = mix(rgb * (1.0 + clamp(s.light, -1.0, 0.0)), vec3f(1.0), clamp(s.light, 0.0, 1.0));
    sum += vec4f(rgb, 1.0) * c.a * clamp(s.cover, 0.0, 1.0);
  }
  sum *= 0.25; if (look.x + look.y + look.z + look.w <= 0.0 || sum.a <= 0.0) { return sum; }
  let m = mine(i, i.p, d); var lean = vec2f(0.0);
  if (look.x > 0.0) {
    // The slope of the edge, looked at a little inside so that it does not follow the last row of dots.
    let h = 0.016 * em; let at_ = i.p; let wide = 0.03 + 0.10 * look.x;
    let g = vec2f(letter(at_ + vec2f(h, 0.0), i) - letter(at_ - vec2f(h, 0.0), i), letter(at_ + vec2f(0.0, h), i) - letter(at_ - vec2f(0.0, h), i)) / (2.0 * h);
    let q = 1.0 - clamp(m.e / wide, 0.0, 1.0); lean += g * q / sqrt(1.12 - q * q) * (0.5 + 0.9 * look.x);
  }
  if (look.w > 0.0) {
    let h = 0.012; let a = vec2f(h * em, 0.0); let b = vec2f(0.0, h * em);
    let g = vec2f(own_high(which, mine(i, i.p + a, d)) - own_high(which, mine(i, i.p - a, d)), own_high(which, mine(i, i.p + b, d)) - own_high(which, mine(i, i.p - b, d)));
    lean -= clamp(g / (2.0 * h) * 0.06, vec2f(-2.5), vec2f(2.5));
  }
  let normal = normalize(vec3f(lean, 1.0)); let way = normalize(vec3f(-0.50 + 0.16 * sin(u.size.z * 0.6), -0.78, 0.86));
  let lit = clamp(dot(normal, way) / way.z, 0.0, 1.9); var rgb = sum.rgb / sum.a;
  let shade = mix(0.42, 1.0, min(lit, 1.0)); rgb = mix(rgb * shade, vec3f(1.0), max(lit - 1.0, 0.0) * 0.38);
  if (look.z > 0.0) { let s = studio(normal, m); let base = sum.rgb / sum.a; let deep = base * base * mix(0.30, 0.78, min(s, 1.0)); rgb = mix(rgb, mix(mix(deep, base, min(s, 1.0) * min(s, 1.0)), vec3f(1.0), clamp((s - 1.0) * 0.8, 0.0, 0.9)), look.z); }
  if (look.y > 0.0) {
    let half_ = normalize(way + vec3f(0.0, 0.0, 1.0)); let k = max(dot(normal, half_), 0.0);
    rgb += vec3f(pow(k, 70.0) * smoothstep(0.02, 0.3, length(lean)) * 0.95 + pow(k, 14.0) * 0.10) * look.y;
  }
  return vec4f(clamp(rgb, vec3f(0.0), vec3f(1.0)) * sum.a, sum.a);
}
