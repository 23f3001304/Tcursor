//# ambient
// The colours of the window spill onto the wall behind it.
fn fx(px: vec2f, s: f32) -> vec3f {
  let c = S(px, 0.0); let t = u.size.z; let on = cover(px); let wide = mix(60.0, 420.0, opt(0)); let beat = 1.0 + 0.30 * opt(1) * sin(t * 3.4) + 0.12 * opt(1) * sin(t * 7.1); var glow = vec3f(0.0); var d = 0.0;
  if (u.pics.z > 0.5) { glow = S(px, 7.0); } else {
    let p = at(u.inv, px).xy; d = max(box(p - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x), 0.0); let q = clamp(p, vec2f(70.0), u.win.xy - 70.0) / u.win.xy; glow = textureSampleLevel(apps, samp, q, i32(u.pics.y), 7.0).rgb * 0.6 + textureSampleLevel(apps, samp, mix(q, vec2f(0.5), 0.3), i32(u.pics.y), 8.0).rgb * 0.4;
  }
  let l = lum(glow); glow = clamp(mix(vec3f(l), glow, 2.1), vec3f(0.0), vec3f(1.4)); if (opt(2) > 0.5) { glow = u.tint.rgb * 1.2; } let fall_ = exp(-d / wide) * beat;
  return mix(screen(c * mix(1.0, 0.62, s), glow * fall_ * (0.55 + 0.75 * s)), c, on);
}
//# sunbeams
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let c = S(px, 0.0); let t = u.size.z; let kind = i32(opt(0) + 0.5); var from_ = vec2f(-0.10, -0.25); if (kind == 1) { from_.x = 0.5; from_.y = -0.4; } if (kind == 2) { from_.x = 1.10; } let sun = from_ * u.size.xy; let d = sun - px; let far = length(d) / H; let a = atan2(d.y, d.x);
  var beam = 0.0; let j = hash(px) ; for (var i = 0; i < 24; i++) { let q = px + d * (f32(i) + j) / 24.0 * mix(0.25, 0.85, opt(1)); let m = S(q, 3.0); beam += smoothstep(0.42, 0.95, lum(m)) * (1.0 - f32(i) / 30.0); } beam /= 24.0;
  let w = a * 11.0; let ray = pow(0.5 * noise(vec2f(w, t * 0.16)) + 0.5 * noise(vec2f(w * 2.7 + 9.0, -t * 0.22)), 1.7) * 2.4; let reach = exp(-far * mix(1.7, 0.35, opt(1))); let dust = smoothstep(0.985, 1.0, noise(px / H * 90.0 + vec2f(t * 0.6, -t * 0.4))) * 0.5;
  let light = u.tint.rgb * (ray * reach * (0.75 + 0.9 * beam) + dust * ray * reach) * (0.35 + 0.95 * s); return screen(c * mix(1.0, 0.80, s), light);
}
//# aurora
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let c = S(px, 0.0); let q = px / H; let t = u.size.z * mix(0.15, 0.9, opt(1)); let on = cover(px); var sky = vec3f(0.0); let tall = mix(0.18, 0.62, opt(0));
  for (var i = 0; i < 4; i++) {
    let f = f32(i); let x = q.x * (1.1 + 0.25 * f) + f * 3.7; let base = 0.34 + 0.13 * f - 0.05 * f * f + 0.11 * sin(x * 1.7 + t * 0.7 + f) + 0.07 * sin(x * 3.9 - t * 0.9 + f * 2.0); let up = base - q.y; let ray = 0.35 + 0.65 * pow(noise(vec2f(x * 15.0 + sin(q.y * 3.0 + t) * 0.6, t * 0.5 + f * 5.0)), 1.4) + 0.4 * noise(vec2f(x * 46.0, t * 0.8));
    let body = smoothstep(-0.028, 0.012, up) * exp(-max(up, 0.0) / (tall * (0.35 + 0.55 * noise(vec2f(x * 3.0, t * 0.3 + f))))); let hue = clamp(up / tall * 1.25, 0.0, 1.0); sky += mix(u.tint.rgb, u.tint2.rgb, hue) * body * ray * (0.62 - 0.09 * f);
  }
  let night = c * mix(vec3f(1.0), vec3f(0.24, 0.30, 0.46), min(s * 1.4, 1.0)); let star_ = step(0.9975, hash(floor(px / (2.0 * H / 1080.0)))) * (0.4 + 0.6 * hash(floor(px))) * smoothstep(0.62, 0.1, q.y); let wall = screen(night + star_ * 0.8 * s, sky * (0.55 + 0.95 * s) * smoothstep(1.0, 0.45, q.y));
  return mix(wall, screen(c * mix(1.0, 0.90, s), S(px, 7.0) * 0.0 + u.tint.rgb * 0.07 * s * (0.7 + 0.3 * sin(q.x * 3.0 + t))), on);
}
//# caustics
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let c = S(px, 0.0); let t = u.size.z * mix(0.3, 1.5, opt(1)) + 23.0; let p = px / H * mix(13.0, 4.5, opt(0)); let p0 = p - TAU * floor(p / TAU) - 250.0; var q = p0; var v = 1.0; let k = 0.005;
  for (var n = 0; n < 5; n++) { let w = t * (1.0 - 3.5 / f32(n + 1)); q = p0 + vec2f(cos(w - q.x) + sin(w + q.y), sin(w - q.y) + cos(w + q.x)); v += 1.0 / length(vec2f(p0.x / (sin(q.x + w) / k), p0.y / (cos(q.y + w) / k))); }
  v = 1.17 - pow(v / 5.0, 1.4); let light = clamp(pow(abs(v), 8.0), 0.0, 1.0); return screen(c * mix(vec3f(1.0), mix(vec3f(0.62, 0.78, 0.92), u.tint.rgb, 0.25), 0.75 * s), mix(u.tint.rgb, vec3f(1.0), light * 0.6) * light * (0.30 + 0.85 * s));
}
//# prism
fn rainbow(h: f32) -> vec3f { let x = clamp(h, 0.0, 1.0); return clamp(vec3f(1.5 - abs(x * 4.6 - 0.55) * 1.15, 1.35 - abs(x * 4.0 - 1.75), 1.35 - abs(x * 4.2 - 3.05)), vec3f(0.0), vec3f(1.0)) * smoothstep(0.0, 0.10, x) * smoothstep(1.0, 0.86, x); }
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; var c = S(px, 0.0); let t = u.size.z; let q = spin(px / H - vec2f(0.88, 0.5), mix(-1.1, 0.2, opt(0))); let soft = mix(0.6, 2.4, opt(1)); var sum = vec3f(0.0); let n = i32(floor(mix(1.0, 6.0, opt(2)) + 0.5));
  for (var i = 0; i < 6; i++) { if (i >= n) { break; } let f = f32(i); let mid = (hash(vec2f(f, 1.0)) - 0.5) * 1.5 + 0.05 * sin(t * 0.35 + f * 2.0) + select(0.0, 0.06, i == 0); let wide = (0.05 + 0.11 * hash(vec2f(f, 2.0))) * soft; let bend = 0.10 * q.x * q.x * (hash(vec2f(f, 3.0)) - 0.5); let h = (q.y - mid + bend + q.x * 0.05 * (hash(vec2f(f, 4.0)) - 0.5)) / wide + 0.5; let along = smoothstep(-1.1, -0.2 + 0.4 * hash(vec2f(f, 5.0)), q.x) * smoothstep(1.2, 0.2 - 0.3 * hash(vec2f(f, 6.0)), q.x); sum += rainbow(h) * along * (0.45 + 0.55 * hash(vec2f(f, 7.0))); }
  return screen(c * mix(1.0, 0.80, s), sum * (0.25 + 0.75 * s));
}
//# edge-light
fn fx(px: vec2f, s: f32) -> vec3f {
  let c = S(px, 0.0); var p = at(u.inv, px).xy - u.win.xy * 0.5; var half = u.win.xy * 0.5; var r = u.look.x; if (u.pics.z > 0.5) { p = (px - u.size.xy * 0.5) / u.wall.w; half = u.size.xy * 0.5 / u.wall.w - 8.0; r = 30.0; } let d = box(p, half, r); let pos = around(p, half); let n = floor(opt(2) + 0.5); let run = u.size.z * mix(0.06, 0.55, opt(1)); let wide = mix(3.0, 12.0, opt(0)); var on = 0.0; var hue = 0.0;
  for (var i = 0; i < 3; i++) { if (f32(i) > n) { break; } let lag = fract(run + f32(i) / (n + 1.0) - pos); let b = exp(-lag * (2.6 + 3.2 * n)) + exp(-pow(min(lag, 1.0 - lag) / 0.006, 2.0)); on += b; hue = max(hue, exp(-lag * 16.0)); }
  let col = mix(u.tint2.rgb, u.tint.rgb, hue); let core = exp(-pow(d / wide, 2.0)); let halo = exp(-abs(d) / (wide * 6.0)) * 0.5 + exp(-abs(d) / (wide * 26.0)) * 0.30; let dim = c * mix(1.0, 0.70, s * step(d, 0.0) * 0.4 + s * step(0.0, d) * 0.9);
  return screen(screen(dim, col * halo * on * (0.4 + s)), mix(col, vec3f(1.0), 0.55) * core * on);
}
//# mirror-ball
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let c = S(px, 0.0); let t = u.size.z * mix(0.05, 0.6, opt(2)); let q = px / H - vec2f(0.889, -0.62); let r = length(q); let a = atan2(q.x, q.y); let n = mix(34.0, 13.0, opt(1)); var sum = vec3f(0.0);
  for (var k = 0; k < 2; k++) { let f = f32(k); let v = vec2f(a * n * (1.0 + 0.35 * f) / 1.6 + t * 6.0 * (1.0 - 2.0 * f), (log(r) * n * 0.72) + f * 0.5); let id = floor(v); let w = (fract(v) - 0.5) * vec2f(1.0, 1.12); let on = step(0.45, hash(id + f * 31.0)); let shape_ = 1.0 - smoothstep(0.16, 0.34, box(w, vec2f(0.24, 0.20), 0.12) + 0.24); let tw = 0.55 + 0.45 * sin(t * 9.0 + hash(id) * 40.0); let tone = select(pal(opt(0) - 1.0, 1 + i32(hash(id + 9.0) * 3.99)), vec3f(1.0, 0.95, 0.86), opt(0) < 0.5); sum += tone * shape_ * on * tw * (0.85 - 0.3 * f); }
  return screen(c * mix(vec3f(1.0), vec3f(0.30, 0.32, 0.44), min(s * 1.25, 1.0)), sum * (0.40 + 0.75 * s));
}
//# rain
fn drop(uv: vec2f, t: f32, amount: f32) -> vec3f { // running drops with a trail
  let a = vec2f(6.0, 1.0); var q = uv; q.y -= t * 0.30; let grid = vec2f(a.x * 2.0, a.y); var id = floor(q * grid); let shift = hash(vec2f(id.x, 5.0)); q.y += shift; id = floor(q * grid); let n = vec3f(hash(id), hash(id + 3.7), hash(id + 8.1)); let st = fract(q * grid) - vec2f(0.5, 0.0); if (n.z > amount) { return vec3f(0.0); }
  var x = n.x - 0.5; let y = uv.y * 20.0; let wig = sin(y + sin(y)); x += wig * (0.5 - abs(x)) * (n.z - 0.5); x *= 0.7; let ti = fract(t * 0.55 + n.z * 7.0); let yy = (smoothstep(0.0, 0.85, ti) * smoothstep(1.0, 0.85, ti) - 0.5) * 0.9 + 0.5; let p = vec2f(x, yy); let d = length((st - p) * a.yx * vec2f(1.0, 1.0)); let main_ = smoothstep(0.40, 0.0, d * 1.0);
  let r = sqrt(smoothstep(1.0, yy, st.y)); let cd = abs(st.x - x); var trail = smoothstep(0.23 * r, 0.15 * r * r, cd); let ahead = smoothstep(-0.02, 0.02, st.y - yy); trail *= ahead * r * r; let small = fract(uv.y * 10.0) + (st.y - 0.5); let dd = length(st - vec2f(x, small)); let droplets = smoothstep(0.30, 0.0, dd) * 0.5; return vec3f(main_ + droplets * r * ahead * step(cd, 0.25), trail, 0.0);
}
fn still_drops(uv: vec2f, t: f32, amount: f32) -> f32 { let q = uv * 40.0; let id = floor(q); let f = fract(q) - 0.5; let n = vec3f(hash(id + 1.0), hash(id + 2.0), hash(id + 5.0)); let p = (n.xy - 0.5) * 0.7; let fade = smoothstep(0.0, 0.1, fract(t * 0.4 + n.z)) * smoothstep(1.0, 0.3, fract(t * 0.4 + n.z)); return smoothstep(0.30, 0.0, length(f - p)) * step(1.0 - amount * 0.55, fract(n.z * 10.0)) * fade; }
fn wet(uv: vec2f, t: f32, amount: f32) -> vec2f { let a = drop(uv, t, amount); let b = drop(uv * 1.85 + 3.0, t * 1.1, amount); return vec2f(smoothstep(0.28, 1.0, still_drops(uv, t, amount) + a.x + b.x), max(a.y, b.y)); }
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let uv = px / H * 1.0; let t = u.size.z * 0.8; let amount = mix(0.35, 1.0, opt(0)); let e = vec2f(0.0016, 0.0); let m = wet(uv, t, amount); let n = vec2f(wet(uv + e, t, amount).x, wet(uv + e.yx, t, amount).x) - m.x; let fog = mix(0.0, 4.2, opt(1)) * (1.0 - min(m.x * 1.6 + m.y, 1.0)); let on = 0.35 + s;
  var c = S(clamp(px - n * 150.0 * on * H / 1080.0 * 2.0, vec2f(1.0), u.size.xy - 1.0), fog); c = c * mix(vec3f(1.0), vec3f(0.80, 0.87, 0.97), 0.8 * s) + (n.x + n.y) * -0.35 * on; return c;
}
//# day
fn fx(px: vec2f, s: f32) -> vec3f {
  let c = S(px, 0.0); let q = px / u.size.xy; let kind = i32(opt(0) + 0.5); var x = fract(u.size.z / 6.0); if (kind == 1) { x = 0.02 + 0.30 * smoothstep(0.05, 0.85, x); } if (kind == 2) { x = 0.58 + 0.34 * smoothstep(0.05, 0.85, x); }
  var keys = array<vec3f, 6>(vec3f(0.30, 0.36, 0.62), vec3f(1.12, 0.80, 0.66), vec3f(1.04, 1.02, 0.97), vec3f(1.05, 1.0, 0.92), vec3f(1.18, 0.70, 0.46), vec3f(0.30, 0.36, 0.62)); let f = x * 5.0; let i = i32(floor(f)); let g = smoothstep(0.0, 1.0, fract(f)); let tone = mix(keys[i], keys[min(i + 1, 5)], g);
  let sun = vec2f(mix(-0.2, 1.2, (x - 0.08) / 0.82), 0.95 - 1.15 * sin(clamp((x - 0.08) / 0.82, 0.0, 1.0) * 3.14159)); let d = (q - sun) * vec2f(1.6, 1.0); let up = smoothstep(0.02, 0.2, x) * smoothstep(0.98, 0.80, x); let night = 1.0 - up; let light = exp(-dot(d, d) * 1.5) * up;
  var o = c * mix(vec3f(1.0), tone, s * 1.2); o = screen(o, mix(vec3f(1.0, 0.45, 0.16), vec3f(1.0, 0.95, 0.84), smoothstep(0.1, 0.4, 0.5 - abs(x - 0.5))) * light * 0.50 * (0.4 + s)); let moon = distance(px / u.size.y, vec2f(1.50, 0.16)); let lamp = smoothstep(0.55, 0.95, lum(c)) * night * 0.16;
  return screen(o, vec3f(0.80, 0.88, 1.0) * night * s * (exp(-moon * 6.0) * 0.35) + vec3f(1.0, 0.78, 0.5) * lamp);
}
//# flare
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let c = S(px, 0.0); let t = u.size.z; let q = px / H; let w = u.size.x / H; let sun = vec2f(mix(0.08, w - 0.08, opt(0)) + 0.05 * sin(t * 0.6), 0.12 + 0.02 * sin(t * 0.9)); let d = q - sun; let r = length(d); let mid = vec2f(w * 0.5, 0.5); let line = mid - sun; let k = mix(0.6, 1.5, opt(1));
  let spikes = pow(noise(vec2f(atan2(d.y, d.x) * 7.0, t * 0.2)), 3.0) * exp(-r * 3.4) * 0.9; var o = u.tint.rgb * (exp(-r * 5.5 / k) * 0.85 + spikes) + vec3f(1.0) * exp(-r * r / (0.0022 * k)); o += u.tint.rgb * exp(-abs(d.y) / 0.006) * exp(-abs(d.x) / (0.55 * k)) * 0.75 * opt(2) * 1.6; o += vec3f(0.5, 0.75, 1.0) * exp(-pow((r - 0.31 * k) / 0.012, 2.0)) * 0.10;
  for (var i = 0; i < 6; i++) { var ghosts = array<vec3f, 6>(vec3f(0.3, 0.8, 0.6), vec3f(0.35, 0.55, 1.0), vec3f(1.0, 0.6, 0.3), vec3f(0.3, 0.9, 0.8), vec3f(1.0, 0.4, 0.4), vec3f(0.5, 0.6, 1.0)); let f = f32(i); let g = sun + line * (0.55 + 0.42 * f); let rad = (0.018 + 0.060 * hash(vec2f(f, 2.0))) * k; let e = hex((spin(q - g, 0.3)) / (rad * 2.0) + 0.0); let v = spin(q - g, 0.3) / rad; let hx = max(abs(v.x), dot(abs(v), vec2f(0.5, 0.866))); let body = (1.0 - smoothstep(0.92, 1.0, hx)) * (0.45 + 0.55 * smoothstep(0.3, 1.0, hx)); o += mix(u.tint.rgb, ghosts[i], 0.6) * body * 0.13; }
  return screen(c * mix(1.0, 0.90, s), o * (0.35 + s));
}
//# two-lights
fn fx(px: vec2f, s: f32) -> vec3f {
  let H = u.size.y; let c = S(px, 0.0); let q = px / H; let w = u.size.x / H; let t = u.size.z; let sway = opt(1) * 0.5; let g = lum(c); let base = mix(c, vec3f(g), 0.45 * s) * mix(1.0, 0.30, min(opt(0) * (0.5 + s), 1.0)); var o = base;
  let a = q - vec2f(-0.05, -0.12); let b = q - vec2f(w + 0.05, -0.12); let aa = atan2(a.y, a.x) - 0.62 + sway * sin(t * 0.9) * 0.6; let ab = atan2(b.y, -b.x) - 0.62 + sway * sin(t * 1.1 + 2.0) * 0.6; let ca = exp(-pow(aa / 0.42, 2.0)) * exp(-length(a) * 0.42); let cb = exp(-pow(ab / 0.42, 2.0)) * exp(-length(b) * 0.42);
  let lit_ = c * 1.25 + 0.05; o = screen(o, u.tint.rgb * lit_ * ca * 1.25); o = screen(o, u.tint2.rgb * lit_ * cb * 1.25); let haze = (0.6 + 0.4 * fbm(q * 3.0 + t * 0.15)); return screen(o, (u.tint.rgb * ca + u.tint2.rgb * cb) * 0.20 * haze * s * 1.4);
}
//# old-screen
fn fx(px: vec2f, s: f32) -> vec3f {
  let W = u.size.xy; let k = opt(0) * 0.26; var q = (px / W - 0.5) * 2.0; q *= 1.0 + k * (q.yx * q.yx) * vec2f(0.8, 1.1); q *= 1.0 + k * 0.10; let e = 1.0 - smoothstep(0.985, 1.0, max(abs(q.x), abs(q.y))); let p = (q * 0.5 + 0.5) * W; let t = u.size.z; let line = max(W.y / mix(360.0, 130.0, opt(1)), 3.0); let roll = exp(-pow((fract(p.y / W.y - t * 0.17) - 0.5) / 0.05, 2.0)); let shift = (1.2 + 2.0 * roll) * W.y / 1080.0;
  var c = vec3f(S(p + vec2f(shift, 0.0), 0.6).r, S(p, 0.6).g, S(p - vec2f(shift, 0.0), 0.6).b); let kind = i32(opt(2) + 0.5); let l = lum(c); if (kind == 1) { c = vec3f(0.18, 1.0, 0.42) * (0.08 + l * 0.95); } if (kind == 2) { c = vec3f(1.0, 0.66, 0.16) * (0.08 + l * 0.95); }
  let scan = 0.5 + 0.5 * cos(p.y / line * TAU); let grid = fract(px.x / 3.0); let mask = vec3f(step(grid, 0.34), step(0.33, grid) * step(grid, 0.67), step(0.66, grid)) * 0.5 + 0.72; c = c * mix(1.0, 0.45 + 0.75 * scan, min(s * 1.3, 1.0)) * mix(vec3f(1.0), mask, 0.55 * s) * (1.0 + 0.10 * roll) * (0.98 + 0.03 * sin(t * 60.0)); c = screen(c, S(p, 4.0) * 0.22 * s);
  let v = q * q; c *= 1.0 - 0.45 * s * (v.x * v.x + v.y * v.y); return mix(vec3f(0.012, 0.014, 0.018), c, e) + vec3f(1.0) * 0.05 * smoothstep(0.7, 0.0, length((q - vec2f(-0.5, -0.7)) * vec2f(0.7, 1.6))) * e * opt(0);
}
//# leak
fn fx(px: vec2f, s: f32) -> vec3f {
  let q = px / u.size.y; let c = S(px, 0.0); let t = u.size.z * mix(0.1, 0.7, opt(0)); let w = u.size.x / u.size.y; let a = fbm(q * vec2f(0.75, 1.1) + vec2f(t * 0.35, -t * 0.12)); let b = fbm(q * vec2f(1.1, 0.7) + vec2f(4.0 - t * 0.28, t * 0.2)); let edge = max(smoothstep(0.55 * w, 0.0, q.x), smoothstep(0.45 * w, w, q.x)) * 0.6 + smoothstep(0.65, 0.0, q.y) * 0.35;
  let l = smoothstep(0.42, 0.92, a + edge * 0.45); let m = smoothstep(0.46, 0.95, b + edge * 0.40); return screen(c * mix(vec3f(1.0), vec3f(1.04, 0.97, 0.90), s), (u.tint.rgb * l + u.tint2.rgb * m * 0.8) * (0.15 + 0.62 * s));
}
//# air
fn fx(px: vec2f, s: f32) -> vec3f { let c = S(px, 0.0); let kind = i32(opt(0) + 0.5); return c * select(mix(vec3f(1.0), vec3f(0.92, 0.95, 1.0), s), mix(vec3f(1.0), vec3f(0.34, 0.40, 0.58), min(s * 1.4, 1.0)), kind == 1); }
//# behind
// Words on the wall, half hidden by the window. The window's shadow falls on them.
fn fx(px: vec2f, s: f32) -> vec3f {
  let c = S(px, 0.0); let on = cover(px); let w = seen(textureSampleLevel(s2, samp, px / u.size.xy, 0.0)); var sh = 0.0; if (u.pics.z < 0.5) { let p = at(u.fall, px); sh = clamp(soft_box(p.xy - u.win.xy * 0.5, u.win.xy * 0.5, 20.0, u.shade.x) * u.look.w, 0.0, 0.9); }
  let back_ = c * mix(1.0, 0.72, s); return mix(back_ * (1.0 - w.a) + w.rgb * mix(vec3f(1.0), vec3f(0.10, 0.13, 0.22), sh), c, on);
}
//# letters-cut
fn fx(px: vec2f, s: f32) -> vec3f {
  let w = textureSampleLevel(s2, samp, turned_px(px) / u.size.xy, 0.0).a; let e = smoothstep(0.0, 0.25, u.knob.y) * (1.0 - smoothstep(0.75, 1.0, u.knob.y)); let sh = textureSampleLevel(s2, samp, turned_px(px - vec2f(-3.0, -5.0) * u.size.y / 1080.0) / u.size.xy, 0.0).a;
  let c = mix(S(px, 0.0), u.tint.rgb * (1.0 + u.cur2.y), e * 0.88 * (1.0 - u.cur.z)); return mix(c, T(px, 0.0) * mix(1.0, mix(0.62, 1.0, sh), e), w);
}
