@group(1) @binding(0) var s0: texture_2d<f32>;
@group(1) @binding(1) var s1: texture_2d<f32>;
@group(1) @binding(2) var s2: texture_2d<f32>;

fn S(px: vec2f, lod: f32) -> vec3f { return textureSampleLevel(s0, samp, turned_px(px) / u.size.xy, lod).rgb; }
fn T(px: vec2f, lod: f32) -> vec3f { return textureSampleLevel(s1, samp, turned_px(px) / u.size.xy, lod).rgb; }

// The colour of a whole square, the same at every size of picture. `next` mixes in the coming one.
fn square(m: vec2f, g: f32, next: f32) -> vec3f {
  let lod = max(log2(g * 0.25), 0.0); var c = vec3f(0.0);
  for (var i = 0; i < 16; i++) { let q = m + (vec2f(f32(i % 4), f32(i / 4)) - 1.5) * 0.25 * g; if (next < 1.0) { c += S(q, lod) * (1.0 - next); } if (next > 0.0) { c += T(q, lod) * next; } }
  return c / 16.0;
}

// Words and shapes drawn for this moment, laid over the picture.
fn words(px: vec2f, c: vec3f) -> vec3f { let w = seen(textureSampleLevel(s2, samp, turned_px(px) / u.size.xy, 0.0)); return c * (1.0 - w.a) + w.rgb; }

// A lens blur: a disc of samples in linear light, bright points grow into discs.
fn lens(px: vec2f, coc: f32) -> vec3f {
  if (coc < 0.5) { return S(px, 0.0); }
  let lod = max(log2(coc * 0.30), 0.0);
  let spin = hash(px) * 0.35;
  var sum = vec3f(0.0); var all = 0.0;
  for (var i = 0; i < 56; i++) {
    let f = f32(i);
    let a = f * 2.3999632 + spin;
    let c = S(px + vec2f(cos(a), sin(a)) * sqrt((f + 0.5) / 56.0) * coc, lod);
    let l = lum(c);
    let w = 1.0 + 5.0 * l * l * l * l;
    sum += c * c * w; all += w;
  }
  return sqrt(sum / all);
}

fn spring(t: f32, speed: f32, fade: f32) -> f32 { return exp(-fade * t) * cos(speed * t) * smoothstep(0.0, 0.035, t); }

fn mirrored(px: vec2f) -> vec2f { let q = px / u.size.xy; return (1.0 - abs(1.0 - (q - 2.0 * floor(q * 0.5)))) * u.size.xy; }
// The pointer lies on a picture of its own, drawn as if the window were flat, so it bends with the window here.
fn hand(uv: vec2f) -> vec4f { let on = step(vec2f(0.0), uv) * step(uv, vec2f(1.0)); return textureSampleLevel(hand_t, samp, uv, 0.0) * on.x * on.y; }
fn pointer(px: vec2f, under: vec3f) -> vec3f {
  if (u.cur.w <= 0.001) { return under; }
  let q = at(u.inv, px); if (q.z <= 0.0) { return under; }
  let n = max(i32(u.move_.w), 1); let j = hash(px) - 0.5; var a = vec4f(0.0);
  for (var i = 0; i < n; i++) {
    let t = select((f32(i) + 0.5 + j) / f32(n), 0.0, n == 1);
    a += hand((q.xy - (u.cur2.zw - u.cur.xy) * t) * u.layer.xy + u.layer.zw);
  }
  a *= u.cur.w / f32(n);
  return under * (1.0 - a.a) + a.rgb;
}

// Where the nearest point of a box's edge lies, 0 to 1, clockwise from the top left.
fn around(q: vec2f, half: vec2f) -> f32 {
  let c = clamp(q, -half, half); let all = 4.0 * (half.x + half.y);
  if (half.y - abs(c.y) < half.x - abs(c.x)) {
    if (c.y < 0.0) { return (c.x + half.x) / all; }
    return (3.0 * half.x + 2.0 * half.y - c.x) / all;
  }
  if (c.x > 0.0) { return (2.0 * half.x + c.y + half.y) / all; }
  return (4.0 * half.x + 3.0 * half.y - c.y) / all;
}
fn card(px: vec2f, under: vec3f) -> vec3f {
  let up = u.rect2.y; let c = (u.rect.xy + u.rect.zw) * 0.5; let half = (u.rect.zw - u.rect.xy) * 0.5;
  let r = u.rect2.x;
  let p = at(u.back, px); let dx = at(u.back, px + vec2f(1, 0)).xy - p.xy; let dy = at(u.back, px + vec2f(0, 1)).xy - p.xy;
  let fw = max(sqrt(dot(dx, dx) + dot(dy, dy)) * 0.75, 1e-3);
  var o = under;
  let far = soft_box(p.xy - c - vec2f(0.0, 46.0 * up), half, r, 1.0 + 34.0 * up);
  let near = soft_box(p.xy - c - vec2f(0.0, 10.0 * up), half, r, 1.0 + 8.0 * up);
  o = mix(o, o * vec3f(0.06, 0.09, 0.18), clamp((far * 0.72 + near * 0.35) * smoothstep(0.0, 0.25, up), 0.0, 0.9));
  let d = box(p.xy - c, half, r);
  let cover = clamp(0.5 - d / fw, 0.0, 1.0) * smoothstep(0.0, 0.04, up);
  if (cover <= 0.0) { return o; }
  var w = app(p.xy, dx, dy);
  let l = dot((p.xy - c) / half, normalize(vec2f(1.0, 0.7)));
  w = screen(w, vec3f(1.0, 0.96, 0.9) * 0.26 * exp(-pow((l - u.rect2.w) / 0.30, 2.0)) * up);
  w = screen(w, vec3f(1.0) * exp(-pow((d + fw * 1.2) / (fw * 1.2), 2.0)) * 0.75 * up);
  return mix(o, w, cover);
}
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let c = pointer(pos.xy, mix(S(pos.xy, 0.0), fx(turned_px(pos.xy), u.knob.x), u.flip.w));
  return vec4f(clamp(c, vec3f(0.0), vec3f(1.0)) + (hash(pos.xy + 0.37) - 0.5) / 255.0, 1.0);
}

// Six-sided cells of width 1: how far to the edge, then the middle of the cell.
fn hex(p: vec2f) -> vec3f {
  let s = vec2f(1.0, 1.7320508); let a = p - s * (floor(p / s) + 0.5); let b0 = p - s * 0.5; let b = b0 - s * (floor(b0 / s) + 0.5);
  let g = select(b, a, dot(a, a) < dot(b, b)); let q = abs(g); return vec3f(0.5 - max(dot(q, s * 0.5), q.x), p - g);
}
// Noise with sharp crests, for ice and light on water.
fn ridge(p: vec2f) -> f32 { var q = p; var v = 0.0; var a = 0.5; for (var i = 0; i < 4; i++) { v += a * (1.0 - abs(noise(q) * 2.0 - 1.0)); q = mat2x2f(1.6, 1.2, -1.2, 1.6) * q + 3.1; a *= 0.5; } return v; }
fn star(p: vec2f, r: f32) -> f32 { let a = atan2(p.x, -p.y); let k = 6.2831853 / 5.0; let q = length(p) * vec2f(cos(a - k * floor(0.5 + a / k)), abs(sin(a - k * floor(0.5 + a / k)))); let e = vec2f(r, 0.0); let v = vec2f(r * 0.42 * 0.809, r * 0.42 * 0.588); let n = normalize(vec2f(v.y, e.x - v.x)); return dot(q - e, n); }
fn heart(q: vec2f) -> f32 { let p = vec2f(abs(q.x), 0.55 - q.y); if (p.y + p.x > 1.0) { return length(p - vec2f(0.25, 0.75)) - 0.35355; } let a = p - vec2f(0.0, 1.0); let b = p - 0.5 * max(p.x + p.y, 0.0); return sqrt(min(dot(a, a), dot(b, b))) * sign(p.x - p.y); }
