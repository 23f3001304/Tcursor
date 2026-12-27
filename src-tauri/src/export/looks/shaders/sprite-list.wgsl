//# confetti
fn dab(q: vec2f, i: f32) -> Dab {
  let h = u.hits[i32(i) % 2]; let t = h.z; let k = h.w;
  if (t < 0.0 || rnd(i, 9.0) > 0.35 + u.knob.x) { return none(); }
  let a = -1.5708 + (rnd(i, 1.0) - 0.5) * 2.7; let v = (330.0 + 1150.0 * rnd(i, 2.0)) * k;
  let slow = 2.5 + 1.6 * rnd(i, 3.0); let run = (1.0 - exp(-slow * t)) / slow;
  let sway = sin(t * (4.0 + 5.0 * rnd(i, 4.0)) + i) * 17.0 * k * smoothstep(0.2, 0.9, t);
  let at_ = h.xy + vec2f(cos(a), sin(a)) * v * run + vec2f(sway, 330.0 * k * (t - (1.0 - exp(-1.7 * t)) / 1.7));
  let tumble = t * (7.0 + 11.0 * rnd(i, 5.0)) + i; let turn = t * (rnd(i, 6.0) - 0.5) * 9.0 + i * 2.1;
  let size = vec2f(5.2 + 4.8 * rnd(i, 7.0), 4.0 + 2.8 * rnd(i, 8.0)) * k * (1.0 - smoothstep(1.55, 2.15, t)) * smoothstep(0.0, 0.05, t);
  let p = spin(vec2f(q.x * size.x, q.y * size.y * cos(tumble)), turn);
  var list = array<vec3f, 6>(vec3f(1.0, 0.30, 0.22), vec3f(1.0, 0.63, 0.25), vec3f(1.0, 0.86, 0.45), vec3f(0.18, 0.60, 0.92), vec3f(0.10, 0.80, 0.68), vec3f(1.0, 0.52, 0.60));
  let mine = i32(rnd(i, 10.0) * 4.99);
  let col = select(pal(opt(0) - 1.0, mine), list[i32(rnd(i, 10.0) * 5.99)], opt(0) < 0.5) * (0.66 + 0.40 * abs(cos(tumble - 0.6)));
  return Dab(to_clip(at_ + p), q, vec4f(screen(col, vec3f(pow(max(cos(tumble - 0.9), 0.0), 22.0) * 0.6)), 1.0), vec4f(select(opt(1) * 0.35 - 0.1 + 0.05 * step(1.5, opt(1)) * (4.0 - opt(1) * 2.0), rnd(i, 11.0), opt(1) < 0.5), size, 0.0));
}
fn tone(d: Dab) -> vec4f {
  var a = 1.0;
  if (d.more.x > 0.70) { a = 1.0 - smoothstep(0.82, 1.0, length(d.uv)); }
  else if (d.more.x > 0.48) { a = 1.0 - smoothstep(0.24, 0.40, abs(d.uv.y - 0.55 * sin(d.uv.x * 5.0))); }
  return vec4f(d.col.rgb * a, a);
}
//# sparks
fn way(h: vec4f, a: f32, v: f32, t: f32) -> vec2f {
  let run = (1.0 - exp(-1.9 * t)) / 1.9;
  var p = vec2f(cos(a), sin(a)) * v * run + vec2f(0.0, 620.0 * t * t);
  let floor_ = 210.0 + 90.0 * sin(a * 7.0);
  if (p.y > floor_) { p.y = floor_ - abs(p.y - floor_) * 0.32; } // they bounce once
  return h.xy + p * h.w;
}
fn dab(q: vec2f, i: f32) -> Dab {
  let h = u.hits[i32(i) % 2]; let t = h.z;
  let life = 0.45 + 1.0 * rnd(i, 3.0) * rnd(i, 4.0) + 0.25 * rnd(i, 5.0);
  if (t < 0.0 || t > life || rnd(i, 9.0) > 0.35 + u.knob.x) { return none(); }
  let a = -1.5708 + (rnd(i, 1.0) - 0.5) * select(4.6, 6.28, opt(0) > 0.5); let v = 240.0 + 1050.0 * rnd(i, 2.0) * rnd(i, 7.0);
  let now = way(h, a, v, t); let was = way(h, a, v, max(t - 0.034, 0.0));
  let dir = normalize(now - was + vec2f(0.001, 0.0)); let wide = (1.0 + 1.5 * rnd(i, 6.0)) * h.w * 3.4;
  let p = mix(was, now, q.x * 0.5 + 0.5) + dir * q.x * wide + vec2f(-dir.y, dir.x) * q.y * wide;
  let left = 1.0 - t / life;
  let col = mix(u.tint.rgb * u.tint.rgb, mix(u.tint.rgb, vec3f(1.0, 0.97, 0.90), smoothstep(0.45, 0.95, left)), smoothstep(0.0, 0.5, left));
  return Dab(to_clip(p), q, vec4f(col, smoothstep(0.0, 0.25, left) * (0.7 + 0.3 * rnd(i, floor(t * 40.0)))), vec4f(length(now - was) / wide, 0.0, 0.0, 0.0));
}
fn tone(d: Dab) -> vec4f {
  let x = max(abs(d.uv.x) * (1.0 + d.more.x * 0.5) - d.more.x * 0.5, 0.0);
  let r = length(vec2f(x, d.uv.y));
  let core = 1.0 - smoothstep(0.16, 0.34, r); let glow = pow(max(1.0 - r, 0.0), 2.2) * 0.55;
  let head = 0.35 + 0.65 * (d.uv.x * 0.5 + 0.5);
  return vec4f((mix(d.col.rgb, vec3f(1.0, 0.96, 0.88), core * 0.6) * core + d.col.rgb * glow) * d.col.a * head, 0.0);
}
//# portal
fn dab(q: vec2f, i: f32) -> Dab {
  let R = u.rect.z; if (R < 6.0 || u.rect.w < 0.02) { return none(); }
  let life = 0.30 + 0.42 * rnd(i, 1.0); let clock = u.size.z / life + rnd(i, 2.0); let n = floor(clock); let t = fract(clock) * life;
  let a = TAU * rnd(i, n + 3.0); let v = (170.0 + 430.0 * rnd(i, n + 4.0)) * u.wall.w;
  let from_ = u.rect.xy + vec2f(cos(a), sin(a)) * R; let fly = normalize(vec2f(-sin(a), cos(a)) + vec2f(cos(a), sin(a)) * (0.25 + 0.55 * rnd(i, 6.0)));
  let now = from_ + fly * v * t + vec2f(0.0, 380.0 * u.wall.w * t * t); let was = now - fly * v * 0.045;
  let dir = normalize(now - was); let wide = (0.8 + 1.4 * rnd(i, 7.0)) * u.wall.w * 3.2;
  let p = mix(was, now, q.x * 0.5 + 0.5) + dir * q.x * wide + vec2f(-dir.y, dir.x) * q.y * wide;
  let left = 1.0 - t / life;
  return Dab(to_clip(p), q, vec4f(mix(u.tint.rgb, mix(u.tint.rgb, vec3f(1.0), 0.6), left), left * u.rect.w), vec4f(v * 0.045 / wide, 0.0, 0.0, 0.0));
}
fn tone(d: Dab) -> vec4f {
  let x = max(abs(d.uv.x) * (1.0 + d.more.x * 0.5) - d.more.x * 0.5, 0.0); let r = length(vec2f(x, d.uv.y));
  let core = 1.0 - smoothstep(0.14, 0.34, r);
  return vec4f((mix(u.tint.rgb, vec3f(1.0), 0.8) * core + d.col.rgb * pow(max(1.0 - r, 0.0), 2.0) * 0.7) * d.col.a, 0.0);
}
//# fireworks
fn dab(q: vec2f, i: f32) -> Dab {
  let n = i32(i); let h = u.hits[n % 2]; let shell = f32((n / 2) % 3); let k = h.w; let t0 = h.z - 0.10 * shell; if (h.z < 0.0) { return none(); }
  let up = vec2f((shell - 1.0) * 150.0 + (hash(vec2f(shell, h.x)) - 0.5) * 60.0, -150.0 - 75.0 * f32((n / 2) % 2 * 0) - 60.0 * hash(vec2f(shell, 4.0))) * k * mix(0.75, 1.35, u.knob.x); let rise = 0.40; let id = i * 0.5; let top = vec2f(up.x, max(up.y, -0.66 * h.y));
  var party = array<vec3f, 3>(vec3f(1.0, 0.36, 0.25), vec3f(0.35, 0.85, 1.0), vec3f(1.0, 0.82, 0.36));
  let col = mix(select(pal(opt(0) - 1.0, i32(shell) + 2), party[i32(shell)], opt(0) < 0.5), vec3f(1.0), 0.18);
  if (t0 < 0.0) { return none(); }
  if (t0 < rise) { if (rnd(id, 1.0) > 0.12) { return none(); } let g = t0 / rise - rnd(id, 2.0) * 0.20; if (g < 0.0) { return none(); } let e = 1.0 - pow(1.0 - g, 2.0); let r = 3.2 * k * (1.0 - rnd(id, 2.0)); return Dab(to_clip(h.xy + top * e + q * r), q, vec4f(vec3f(1.0, 0.9, 0.7), 1.0), vec4f(0.0)); }
  let t = t0 - rise; let a = rnd(id, 3.0) * TAU; let ring = sqrt(rnd(id, 4.0)); let v = (420.0 + 90.0 * rnd(id, 5.0)) * ring * k * mix(0.6, 1.5, opt(1)); let slow = 2.6;
  let tail = 0.075 * rnd(id, 6.0); let tt = max(t - tail, 0.0); let pos = h.xy + top + vec2f(cos(a), sin(a)) * v * (1.0 - exp(-slow * tt)) / slow + vec2f(0.0, 95.0 * k * tt * tt);
  let life = 0.95 + 0.5 * rnd(id, 7.0); let live = 1.0 - smoothstep(life * 0.45, life, t); let blink = mix(1.0, step(0.5, fract(t * 11.0 + rnd(id, 8.0))), smoothstep(0.55, 0.9, t / life)); let dir = normalize(vec2f(cos(a), sin(a)) * v * exp(-slow * tt) + vec2f(0.0, 190.0 * k * tt));
  let size = vec2f(1.0 + 9.0 * exp(-3.0 * t), 1.0) * 2.5 * k * (1.0 - tail * 6.0); let p = dir * q.x * size.x + vec2f(-dir.y, dir.x) * q.y * size.y;
  return Dab(to_clip(pos + p), q, vec4f(mix(col, vec3f(1.0), exp(-7.0 * t)) * 1.25 * live * blink, 1.0), vec4f(0.0));
}
fn tone(d: Dab) -> vec4f { let a = exp(-3.2 * dot(d.uv, d.uv)); return vec4f(d.col.rgb * a, a * 0.25); }
//# bubbles
fn dab(q: vec2f, i: f32) -> Dab {
  let h = u.hits[i32(i) % 2]; let t = h.z - rnd(i, 1.0) * 0.35; let k = h.w; if (h.z < 0.0 || t < 0.0) { return none(); }
  let life = 0.9 + 1.0 * rnd(i, 2.0); if (t > life) { return none(); } let r = mix(8.0, 34.0, pow(rnd(i, 3.0), 1.8)) * mix(0.6, 1.8, opt(1)) * k * (1.0 - pow(1.0 - min(t / 0.25, 1.0), 3.0)); let pop = smoothstep(life - 0.09, life, t);
  let a = -1.5708 + (rnd(i, 4.0) - 0.5) * 2.4; let go = 1.0 - exp(-2.4 * t); let at_ = h.xy + (vec2f(cos(a), sin(a)) * (40.0 + 150.0 * rnd(i, 5.0)) * go + vec2f(sin(t * 3.0 + i) * 14.0, -95.0 * t * (0.6 + rnd(i, 6.0)))) * k; let wob = 1.0 + 0.05 * sin(t * 9.0 + i);
  return Dab(to_clip(at_ + q * vec2f(wob, 2.0 - wob) * r * (1.0 + 0.35 * pop)), q, vec4f(u.tint.rgb, 1.0 - pop), vec4f(rnd(i, 7.0), t, r, 0.0));
}
fn tone(d: Dab) -> vec4f {
  let r = length(d.uv); let edge = 1.0 - smoothstep(1.0 - 3.0 / d.more.z, 1.0, r); let rim = pow(r, 6.0) * edge; let film = 0.5 + 0.5 * cos(vec3f(0.0, 2.1, 4.2) + r * 7.0 + d.uv.y * 3.5 + d.more.x * 6.0 + d.more.y * 2.0);
  let shine = exp(-length((d.uv - vec2f(-0.42, -0.48)) * vec2f(1.0, 1.6)) * 7.0) + 0.45 * exp(-length((d.uv - vec2f(0.46, 0.50)) * vec2f(1.5, 1.0)) * 8.0); let col = mix(d.col.rgb, film, 0.62);
  let a = (rim * 0.85 + 0.10 * edge) * d.col.a; return vec4f(col * a + vec3f(shine) * edge * d.col.a, clamp(a + shine * 0.8 * edge * d.col.a, 0.0, 1.0));
}
//# reactions
fn dab(q: vec2f, i: f32) -> Dab {
  let h = u.hits[i32(i) % 2]; let t = h.z - rnd(i, 1.0) * 0.55; let k = h.w; if (h.z < 0.0 || t < 0.0) { return none(); }
  let life = 1.0 + 0.55 * rnd(i, 2.0); if (t > life) { return none(); } let g = min(t / 0.28, 1.0) - 1.0; let grow = 1.0 + 2.9 * g * g * g + 1.9 * g * g; let r = mix(13.0, 30.0, rnd(i, 3.0)) * mix(0.7, 1.4, u.knob.x) * k * grow * (1.0 - smoothstep(life * 0.72, life, t));
  let at_ = h.xy + vec2f((rnd(i, 4.0) - 0.5) * 110.0 * (0.4 + t) + sin(t * 4.0 + i * 2.0) * 16.0, -30.0 - 230.0 * (1.0 - exp(-1.5 * t)) * (0.6 + 0.6 * rnd(i, 5.0))) * k;
  return Dab(to_clip(at_ + spin(q * r, sin(t * 3.5 + i) * 0.35)), q, vec4f(mix(u.tint.rgb, u.tint2.rgb, step(0.6, rnd(i, 6.0))), 1.0), vec4f(r, 0.0, 0.0, 0.0));
}
fn shape_(p: vec2f) -> f32 {
  let kind = i32(opt(0) + 0.5); if (kind == 0) { let q = vec2f(abs(p.x), 0.62 - p.y * 0.95) * vec2f(0.72, 0.72); if (q.y + q.x > 1.0) { return length(q - vec2f(0.25, 0.75)) - 0.35355; } let a = q - vec2f(0.0, 1.0); let b = q - 0.5 * max(q.x + q.y, 0.0); return sqrt(min(dot(a, a), dot(b, b))) * sign(q.x - q.y); }
  if (kind == 1) { let a = atan2(p.x, -p.y); let w = a - 1.2566371 * floor(0.5 + a / 1.2566371); let q = length(p) * vec2f(cos(w), abs(sin(w))); let v = vec2f(0.95 * 0.45 * 0.809, 0.95 * 0.45 * 0.588); return dot(q - vec2f(0.95, 0.0), normalize(vec2f(v.y, 0.95 - v.x))); }
  let q = abs(p); return min(max(q.x - 0.24, q.y - 0.82), max(q.y - 0.24, q.x - 0.82));
}
fn tone(d: Dab) -> vec4f { let e = 1.6 / max(d.more.x, 1.0); let sd = shape_(d.uv); let a = clamp(0.5 - sd / e, 0.0, 1.0); let light = 1.0 + 0.22 * (-d.uv.y); let gloss = exp(-length((d.uv - vec2f(-0.34, -0.34)) * vec2f(1.3, 2.0)) * 5.0) * 0.5; return vec4f((d.col.rgb * light + gloss) * a, a); }
//# air
fn dab(q: vec2f, i: f32) -> Dab {
  let kind = i32(opt(0) + 0.5); let t = u.size.z; let H = u.size.y; let W = u.size.x; let near = pow(rnd(i, 1.0), 2.2); let wind = (opt(2) - 0.5) * 2.0; var x = rnd(i, 2.0); var y = rnd(i, 3.0); var r = 0.0; var col = vec3f(1.0); var a = 1.0; var soft = 1.0; var turn = 0.0; var thin = 1.0;
  if (kind == 0) { y = fract(y + t * (0.07 + 0.16 * near)); x += wind * t * (0.05 + 0.12 * near) + 0.014 * sin(t * (0.8 + rnd(i, 4.0)) + i); r = mix(2.6, 15.0, near); a = mix(0.95, 0.60, near); soft = mix(0.3, 1.0, near); }
  if (kind == 1) { x += 0.05 * sin(t * (0.3 + 0.5 * rnd(i, 4.0)) + i) + wind * t * 0.02; y = 0.25 + 0.75 * y + 0.06 * sin(t * (0.4 + 0.6 * rnd(i, 5.0)) + i * 1.7); r = mix(16.0, 46.0, near); col = mix(vec3f(0.75, 1.0, 0.35), vec3f(1.0, 0.80, 0.35), rnd(i, 6.0)); a = pow(0.5 + 0.5 * sin(t * (1.2 + 1.6 * rnd(i, 7.0)) + i * 3.0), 2.0); soft = 2.0; }
  if (kind == 2) { x += 0.03 * sin(t * 0.3 + i) + wind * t * 0.02; y = fract(y - t * 0.012 * (0.3 + near)); r = mix(1.8, 8.0, near); col = vec3f(1.0, 0.92, 0.78); a = 0.25 + 0.6 * pow(0.5 + 0.5 * sin(t * 1.4 + i * 2.0), 3.0); soft = 1.0; }
  if (kind == 3) { y = fract(y + t * (0.06 + 0.09 * near)); x += wind * t * (0.06 + 0.10 * near) + 0.03 * sin(t * (0.9 + rnd(i, 4.0)) + i); r = mix(5.0, 18.0, near); col = mix(vec3f(1.0, 0.72, 0.78), vec3f(1.0, 0.90, 0.92), rnd(i, 6.0)); soft = 3.0; turn = t * (0.8 + rnd(i, 7.0)) + i; thin = 0.25 + 0.75 * abs(sin(t * (1.0 + rnd(i, 8.0)) + i)); }
  x = fract(x) * 1.1 - 0.05; r *= mix(0.55, 1.35, u.knob.x); let p = spin(q * vec2f(1.0, thin) * r * H / 1080.0, turn); return Dab(to_clip(vec2f(x * W, (y * 1.1 - 0.05) * H) + p), q, vec4f(col, a * min(0.5 + u.knob.x, 1.0)), vec4f(soft, 0.0, 0.0, 0.0));
}
fn tone(d: Dab) -> vec4f {
  let r = length(d.uv); if (d.more.x > 2.5) { let w = abs(d.uv.y) - 0.62 * (1.0 - d.uv.x * d.uv.x) * (1.0 - 0.35 * d.uv.x); let a = (1.0 - smoothstep(-0.08, 0.02, w)) * d.col.a; return vec4f(d.col.rgb * (0.86 + 0.18 * d.uv.x) * a, a); }
  if (d.more.x > 1.5) { let g = exp(-r * r * 6.0) * 0.75 + exp(-r * r * 90.0); let on = g * d.col.a * (1.0 - smoothstep(0.8, 1.0, r)); return vec4f(d.col.rgb * on, on * 0.2); } let a = (1.0 - smoothstep(1.0 - 0.9 * d.more.x, 1.0, r)) * d.col.a; return vec4f(d.col.rgb * a, a);
}
//# bokeh
fn dab(q: vec2f, i: f32) -> Dab {
  let t = u.size.z; let H = u.size.y; let x = fract(rnd(i, 1.0) + 0.02 * sin(t * 0.25 + i) + t * 0.006 * (rnd(i, 2.0) - 0.5)); let y = rnd(i, 3.0) + 0.04 * sin(t * (0.2 + 0.3 * rnd(i, 4.0)) + i * 2.0); let r = mix(0.018, 0.085, pow(rnd(i, 5.0), 1.6)) * mix(0.6, 1.7, opt(1)) * H; let on = 0.25 + 0.75 * pow(0.5 + 0.5 * sin(t * (0.4 + 0.7 * rnd(i, 6.0)) + i * 1.3), 1.5); let edge = smoothstep(0.10, 0.55, max(abs(x - 0.5), abs(y - 0.5)));
  return Dab(to_clip(vec2f(x * 1.1 - 0.05, y) * u.size.xy + q * r), q, vec4f(pal(opt(0), 1 + i32(rnd(i, 7.0) * 3.99)), on * (0.12 + 0.88 * edge) * (0.25 + 0.75 * u.knob.x)), vec4f(r, 0.0, 0.0, 0.0));
}
fn tone(d: Dab) -> vec4f { let a = atan2(d.uv.y, d.uv.x); let w = a - 0.7853982 * floor(a / 0.7853982 + 0.5); let r = length(d.uv) * mix(1.0, cos(w) / cos(0.3926991), 0.55); let in_ = 1.0 - smoothstep(1.0 - 4.0 / d.more.x, 1.0, r); let v = in_ * (0.42 + 0.36 * smoothstep(0.55, 0.98, r)) * d.col.a; return vec4f(d.col.rgb * v, v * 0.12); }
