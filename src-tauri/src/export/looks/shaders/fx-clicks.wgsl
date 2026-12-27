//# crack
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0 || h.z > 2.0) { continue; }
    let k = h.w; let d = (px - h.xy) / k; let r = length(d) + 0.01;
    let far = 190.0 + 260.0 * s;
    let front = min(h.z * 2400.0, far);
    let heal = select(mix(far * 1.1, -60.0, smoothstep(0.95, 1.55, h.z)), far * 1.1 * step(h.z, 1.72) - 60.0 * step(1.72, h.z), opt(1) > 0.5);
    let on = (1.0 - smoothstep(front - 30.0, front, r)) * (1.0 - smoothstep(heal - 50.0, heal, r));
    if (on <= 0.0) { continue; }
    let N = floor(mix(8.0, 25.0, opt(0)));
    let a = (atan2(d.y, d.x) / TAU + 0.5) * N;
    var side = 0.0; var id = 0.0; var near = 1e4;
    for (var i = -1; i < 2; i++) { // the spokes wander a little on their way out
      let q = floor(a) + f32(i); let w = (q + N) % N;
      let edge = q + 0.75 * (hash(vec2f(w, 1.0 + h.x * 0.001)) - 0.5) + 0.42 * (noise(vec2f(w * 7.3, r * 0.030)) - 0.5);
      let gap = a - edge;
      if (gap >= 0.0) { id = w; }
      near = min(near, abs(gap) / N * TAU * r);
    }
    var ring = 0.0; var step_ = 20.0; var last = 0.0;
    for (var j = 0; j < 7; j++) {
      let rr = step_ * (0.72 + 0.56 * hash(vec2f(id, f32(j) + 3.0)));
      let tilt = rr * (1.0 + 0.16 * (fract(a) - 0.5));
      if (hash(vec2f(id * 3.1, f32(j))) > 0.24) { near = min(near, abs(r - tilt)); if (r > tilt) { ring = f32(j) + 1.0; } }
      step_ *= 1.72;
    }
    let shard = vec2f(id, ring);
    let lean = vec2f(hash(shard), hash(shard + 8.3)) - 0.5;
    let push = on * (0.35 + s) * k;
    c = S(px + lean * 21.0 * push + d / r * 4.0 * push, 0.0) * (1.0 + (lean.x + lean.y) * 0.30 * on);
    let e = near * k;
    let thin = 1.0 - 0.55 * r / far;
    c = mix(c, c * vec3f(0.20, 0.25, 0.38), (1.0 - smoothstep(0.2, 1.9, e)) * 0.72 * on * thin);
    c = screen(c, vec3f(0.85, 0.95, 1.0) * (1.0 - smoothstep(0.0, 1.4, abs(e - 2.4))) * 0.75 * on * thin);
    c = screen(c, vec3f(1.0) * exp(-r * r / 160.0) * on * 0.8);
  }
  return c;
}
//# flip-tiles
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  let side = mix(24.0, 74.0, opt(0));
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0) { continue; }
    let k = h.w; let g = (px - h.xy) / (k * side) + 0.5;
    let id = floor(g); var f = g - id - 0.5;
    let away = length(id) * side;
    if (away > 170.0 + 220.0 * s) { continue; }
    let t = clamp((h.z - away / 560.0) / 0.78, 0.0, 1.0);
    if (t <= 0.0 || t >= 1.0) { continue; }
    let e = t * t * (3.0 - 2.0 * t); let a = e * TAU;
    let ax = normalize(id + vec2f(0.001, 0.0004)); // each tile turns over away from the click
    let x = dot(f, ax); let y = dot(f, vec2f(-ax.y, ax.x));
    let ca = cos(a); let near = 1.0 + x / max(abs(ca), 0.08) * sin(a) * 0.42;
    let q = ax * (x / max(abs(ca), 0.02) * near) + vec2f(-ax.y, ax.x) * y * near;
    let up = sin(e * 3.14159);
    c = mix(c * 0.16, vec3f(0.02, 0.04, 0.09), 0.5);
    let d = box(q, vec2f(0.5 - 0.02 * up), 0.02 + 0.10 * up) * side * k * max(abs(ca), 0.05);
    if (d > 0.5) { continue; }
    var tile: vec3f;
    if (ca > 0.0) { tile = S(h.xy + (id + q) * side * k, 0.0); }
    else {
      tile = mix(u.tint2.rgb, u.tint.rgb, clamp(away / 260.0 + q.y * 0.3, 0.0, 1.0));
      tile = mix(tile, vec3f(1.0, 0.93, 0.84), 1.0 - smoothstep(0.13, 0.16, length(q)));
    }
    let shine = sin(a) * 0.5;
    tile = screen(tile * (1.0 - 0.45 * abs(sin(a))), vec3f(1.0, 0.96, 0.9) * max(shine, 0.0) * 0.5);
    c = mix(c, tile, clamp(0.5 - d, 0.0, 1.0));
  }
  return c;
}
//# black-hole
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0 || h.z > 1.75) { continue; }
    let on = smoothstep(0.0, 0.30, h.z) * (1.0 - smoothstep(1.12, 1.34, h.z));
    let R = 40.0 * h.w * on * (0.55 + 0.8 * s) + 0.001;
    let d = px - h.xy; let r = max(length(d), 0.01);
    if (on > 0.001) {
      let bend = 1.0 - 2.5 * R * R / (r * r);
      let turn = 3.8 * opt(0) * on * exp(-r / (R * 3.4));
      c = S(h.xy + spin(d * bend, turn), clamp(R / r, 0.0, 1.5));
      c *= mix(1.0, smoothstep(R * 0.9, R * 5.2, r) * 0.72 + 0.28, on);
      let q = spin(d, 0.28) / R;
      let e = vec2f(q.x, q.y * 4.6); let rd = length(e);
      let streak = 0.45 + 0.95 * fbm(vec2f(rd * 3.6, atan2(e.y, e.x) * 1.4 - h.z * 9.0) + 3.0);
      let disc = smoothstep(1.45, 1.8, rd) * (1.0 - smoothstep(2.6, 5.0, rd)) * streak * (1.0 - 0.13 * q.x);
      let heat = mix(u.tint.rgb, mix(u.tint.rgb, vec3f(1.0, 0.97, 0.90), 0.75), clamp(1.9 - rd * 0.42 + streak * 0.25, 0.0, 1.0));
      let halo = exp(-pow((r / R - 1.28) / 0.13, 2.0)) * (0.75 + 0.4 * fbm(vec2f(atan2(d.y, d.x) * 2.0 - h.z * 6.0, 2.0)));
      let back = disc * smoothstep(0.98, 1.06, r / R) * step(q.y, 0.0);
      c = mix(c, vec3f(0.0), 1.0 - smoothstep(0.95, 1.03, r / R));
      c = screen(c, heat * back * 1.2); c = screen(c, mix(u.tint.rgb, vec3f(1.0), 0.6) * halo);
      c = mix(c, heat * 1.1, clamp(disc * step(0.0, q.y), 0.0, 1.0));
    }
    let t = h.z - 1.30;
    if (t > 0.0) {
      let edge = t * 900.0 * h.w; let w = 26.0 * h.w;
      let ring = exp(-pow((r - edge) / w, 2.0)) * exp(-5.0 * t);
      c = S(px - d / r * ring * 26.0 * h.w, 0.0);
      c = screen(c, mix(u.tint.rgb, vec3f(1.0), 0.4) * (ring * 0.7 + exp(-r * r / (1800.0 * h.w * h.w)) * exp(-13.0 * t)));
    }
  }
  return c;
}
//# lightning
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0 || h.z > 0.85) { continue; }
    let k = h.w; let d = (px - h.xy) / k; let r = length(d);
    let frame = floor(h.z * 24.0);
    let live = (1.0 - smoothstep(0.35, 0.80, h.z)) * (0.62 + 0.38 * hash(vec2f(frame, 2.0)));
    c = mix(c, c * vec3f(0.10, 0.15, 0.34), clamp(live * 2.5 * opt(1), 0.0, 0.94) * (0.45 + 0.55 * exp(-r / 420.0)));
    var glow = 0.0; var core = 0.0;
    for (var i = 0; i < 9; i++) {
      let f = f32(i); if (f > 2.0 + 7.0 * opt(0)) { continue; } let seed = f * 13.7 + floor(frame / 2.0) * 5.3;
      let a = (f + 0.8 * hash(vec2f(seed, 1.0))) / 9.0 * TAU;
      let long = (110.0 + 260.0 * hash(vec2f(seed, 4.0))) * (0.55 + 0.75 * s) * smoothstep(0.0, 0.05, h.z + 0.01);
      let dir = vec2f(cos(a), sin(a)); let l = dot(d, dir);
      if (l < -6.0 || l > long + 20.0) { continue; }
      let part = clamp(l / long, 0.0, 1.0);
      let sway = ((noise(vec2f(l / 34.0, seed)) - 0.5) * 78.0 + (noise(vec2f(l / 10.0, seed + 40.0)) - 0.5) * 24.0 + (noise(vec2f(l / 3.5, seed + 80.0)) - 0.5) * 7.0) * sin(min(part * 1.5 + 0.02, 1.0) * 1.57);
      let off = abs(dot(d, vec2f(-dir.y, dir.x)) - sway) + max(l - long, 0.0);
      let fork = abs(dot(d, vec2f(-dir.y, dir.x)) - sway - (l - long * 0.45) * (0.8 * hash(vec2f(seed, 6.0)) - 0.4) - (noise(vec2f(l / 8.0, seed + 11.0)) - 0.5) * 18.0) + 60.0 * step(l, long * 0.45) + max(l - long * 0.9, 0.0);
      let thin = 1.0 - 0.75 * part;
      core += exp(-pow(off / (1.5 * thin + 0.5), 2.0)) + 0.6 * exp(-pow(fork / 1.1, 2.0));
      glow += (exp(-off / 10.0) * 0.55 + exp(-off / 42.0) * 0.16 + exp(-fork / 9.0) * 0.25) * thin;
    }
    c = screen(c, u.tint.rgb * glow * live * 1.3);
    c = screen(c, vec3f(0.92, 0.98, 1.0) * min(core, 1.0) * min(live * 1.5, 1.0));
    c = screen(c, mix(u.tint.rgb, vec3f(1.0), 0.6) * exp(-r * r / 700.0) * live + vec3f(0.6, 0.8, 1.0) * 0.55 * (1.0 - smoothstep(0.0, 0.07, h.z)));
  }
  return c;
}
//# ink
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0) { continue; }
    let t = h.z; let d = (px - h.xy) / h.w;
    if (length(d) > 420.0) { continue; }
    let R = (95.0 + 190.0 * s) * mix(0.6, 1.4, opt(0)) * (1.0 - exp(-2.7 * t)) + 4.0;
    let go = smoothstep(0.0, 0.5, t);
    var w = d + (vec2f(fbm(d / 62.0 + vec2f(1.7, -t * 0.55)), fbm(d / 62.0 + vec2f(8.2, 3.1 + t * 0.5))) - 0.47) * 150.0 * go;
    w += (vec2f(fbm(w / 24.0 + t * 0.35), fbm(w / 24.0 + vec2f(4.0, 9.0) - t * 0.3)) - 0.47) * 52.0 * go;
    let body = 1.0 - smoothstep(R * 0.30, R, length(w));
    let wisp = fbm(w / 21.0 + 2.0);
    let gone = 1.0 - smoothstep(0.75, 1.9, t + wisp * 0.5);
    let den = clamp(body * (0.35 + 1.35 * wisp) * 1.5, 0.0, 1.0) * gone;
    let q = clamp(fbm(w / 48.0 + 7.0) * 1.9 - 0.45, 0.0, 1.0);
    var ink = mix(u.tint.rgb, screen(u.tint.rgb, vec3f(0.16, 0.34, 0.10)), q);
    ink = mix(ink, u.tint2.rgb, smoothstep(0.45, 0.72, fbm(w / 40.0 + 21.0)) * 0.95);
    ink = screen(ink, vec3f(0.35) * smoothstep(0.55, 0.05, den));
    c = mix(c, ink, den * 0.95);
  }
  return c;
}
//# confetti
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0) { continue; }
    let r = distance(px, h.xy) / h.w; let edge = 120.0 * (1.0 - exp(-7.0 * h.z));
    c = mix(c, vec3f(1.0, 0.72, 0.36), exp(-pow((r - edge) / 5.0, 2.0)) * exp(-6.0 * h.z));
  }
  return c;
}
//# sparks
fn fx(px: vec2f, s: f32) -> vec3f {
  var c = S(px, 0.0);
  for (var n = 0; n < 4; n++) {
    let h = u.hits[n];
    if (h.z < 0.0) { continue; }
    let r = distance(px, h.xy) / h.w;
    let dark = smoothstep(0.0, 0.05, h.z) * (1.0 - smoothstep(0.45, 1.25, h.z));
    let lamp = exp(-r / 120.0) * exp(-2.6 * h.z);
    c = mix(c, c * (vec3f(0.13, 0.13, 0.22) + u.tint.rgb * 1.2 * lamp), dark * min(opt(1) * 1.84, 1.0));
    c = screen(c, mix(u.tint.rgb, vec3f(1.0), 0.5) * (exp(-r * r / 420.0) * exp(-6.5 * h.z) + exp(-r / 60.0) * exp(-9.0 * h.z) * 0.6) * smoothstep(0.0, 0.02, h.z));
  }
  return c;
}
