// Real shapes in space. An effect gives `vert`, `paint` and `under`; places are px from the middle, z goes away from us.
@group(1) @binding(0) var s0: texture_2d<f32>;
@group(1) @binding(1) var s1: texture_2d<f32>;
@group(1) @binding(2) var dark: texture_2d<f32>;
struct V { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) n: vec3f, @location(2) p: vec3f, @location(3) more: vec4f };
const SUN = vec3f(-0.42, -0.62, -0.66);
fn S(px: vec2f, lod: f32) -> vec3f { return textureSampleLevel(s0, samp, turned_px(px) / u.size.xy, lod).rgb; }
fn T(px: vec2f, lod: f32) -> vec3f { return textureSampleLevel(s1, samp, turned_px(px) / u.size.xy, lod).rgb; }
// The two clips, sampled on a surface.
fn A(uv: vec2f, dx: vec2f, dy: vec2f) -> vec3f { return textureSampleGrad(s0, samp, mix(uv, 1.0 - uv, u.flip.xy), dx, dy).rgb; }
fn B(uv: vec2f, dx: vec2f, dy: vec2f) -> vec3f { return textureSampleGrad(s1, samp, mix(uv, 1.0 - uv, u.flip.xy), dx, dy).rgb; }
fn rnd(i: f32, k: f32) -> f32 { return hash(vec2f(i, k)); }
fn corner(v: u32) -> vec2f { var q = array<vec2f, 6>(vec2f(0, 0), vec2f(1, 0), vec2f(0, 1), vec2f(0, 1), vec2f(1, 0), vec2f(1, 1)); return q[v % 6u]; }
fn grid(v: u32, nx: u32, ny: u32) -> vec2f { let c = v / 6u; return (vec2f(f32(c % nx), f32(c / nx)) + corner(v)) / vec2f(f32(nx), f32(ny)); }
fn project(p: vec3f) -> vec4f { let w = (u.pics.w + p.z) / u.pics.w; let f = 1.0 - 2.0 * u.flip.xy; let q = (p.xy + u.cam.yz * w) * u.cam.x * 2.0 / u.size.xy; return vec4f(f.x * q.x, -f.y * q.y, (w - 0.05) * 1.0063, w); }
fn turned(n: vec3f) -> vec3f { return vec3f(dot(u.pose[0].xyz, n), dot(u.pose[1].xyz, n), dot(u.pose[2].xyz, n)); }
fn posed(p: vec3f) -> vec3f { return turned(p) + vec3f(u.pose[0].w, u.pose[1].w, u.pose[2].w); }
fn about_y(p: vec3f, a: f32) -> vec3f { return vec3f(cos(a) * p.x + sin(a) * p.z, p.y, -sin(a) * p.x + cos(a) * p.z); }
fn about_x(p: vec3f, a: f32) -> vec3f { return vec3f(p.x, cos(a) * p.y - sin(a) * p.z, sin(a) * p.y + cos(a) * p.z); }
fn about(p: vec3f, ax: vec3f, a: f32) -> vec3f { return p * cos(a) + cross(ax, p) * sin(a) + ax * dot(ax, p) * (1.0 - cos(a)); }
fn made(p: vec3f, n: vec3f, uv: vec2f, more: vec4f) -> V { return V(project(p), uv, n, p, more); }
struct Side { p: vec3f, n: vec3f };
// A box from -1 to 1. Its face towards us comes first, the one away from us last.
fn cube(v: u32) -> Side {
  let c = corner(v) * 2.0 - 1.0;
  switch (v / 6u) {
    case 0u: { return Side(vec3f(c, -1.0), vec3f(0, 0, -1)); }
    case 1u: { return Side(vec3f(-1.0, c), vec3f(-1, 0, 0)); }
    case 2u: { return Side(vec3f(1.0, c), vec3f(1, 0, 0)); }
    case 3u: { return Side(vec3f(c.x, -1.0, c.y), vec3f(0, -1, 0)); }
    case 4u: { return Side(vec3f(c.x, 1.0, c.y), vec3f(0, 1, 0)); }
    default: { return Side(vec3f(c, 1.0), vec3f(0, 0, 1)); }
  }
}
fn see(p: vec3f) -> vec3f { return normalize(vec3f(0.0, 0.0, -u.pics.w) - p); }
// Light on a surface. One that faces us straight keeps its own colour.
fn lit(c: vec3f, n: vec3f, p: vec3f, gloss: f32) -> vec3f {
  let l = normalize(SUN); let k = dot(n, l) / 0.661;
  let o = c * mix(vec3f(0.34, 0.38, 0.52), vec3f(1.0), clamp(k, 0.0, 1.0)) * (1.0 + 0.10 * clamp(k - 1.0, 0.0, 1.0));
  let h = max(dot(n, normalize(l + see(p))), 0.0);
  return screen(o, vec3f(1.0, 0.96, 0.90) * (pow(h, 70.0) + 0.25 * pow(h, 14.0) * smoothstep(1.0, 1.4, k)) * gloss);
}
// The pointer, painted on the window.
fn mark(p: vec2f, c: vec3f, dx: vec2f, dy: vec2f) -> vec3f {
  let uv = p * u.layer.xy + u.layer.zw; let on = step(vec2f(0.0), uv) * step(uv, vec2f(1.0));
  let a = textureSampleGrad(hand_t, samp, uv, dx * u.layer.xy, dy * u.layer.xy) * on.x * on.y * u.cur.w;
  return c * (1.0 - a.a) + a.rgb;
}
// How much of the window's picture there is at the place that is being painted, and how far a colour
// belongs to the shape itself and not to the wallpaper it was mixed with.
var<private> there: f32 = 1.0;
var<private> solid: f32 = 0.0;
// Goes to 0 where the window ends that a shape is handed on with.
var<private> brink: f32 = 1.0;
// The place on the window that was seen last, how large a pixel is there, and whether it is the window as it is now.
var<private> seat: vec4f = vec4f(0.0);
fn sat(p: vec2f, dx: vec2f, dy: vec2f) { seat = vec4f(p, max(length(dx), length(dy)), 1.0); }
// The window itself, without the shadow around the shape it holds.
fn sits() -> f32 { return smoothstep(0.55, 0.95, there); }
fn window(p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  sat(p, dx, dy);
  let fw = max(sqrt(dot(dx, dx) + dot(dy, dy)) * 0.75, 1e-3); let c = pane(p, dx, dy); there = c.a;
  return vec4f(mark(p, c.rgb, dx, dy), clamp(0.5 - box(p - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x) / fw, 0.0, 1.0));
}
// Screen 2 is the one that plays; the others are stills the user chose.
fn page(which: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  let n = i32(u.pics.x); let live = which == 2 || n == 0; let layer = select(1 + i32(u.win.w) + (which - i32(which > 2)) % max(n, 1), 0, live);
  let fw = max(sqrt(dot(dx, dx) + dot(dy, dy)) * 0.75, 1e-3);
  let t = textureSampleGrad(apps, samp, p / u.win.xy, layer, dx / u.win.xy, dy / u.win.xy); var c = t.rgb;
  if (live) { sat(p, dx, dy); let w = whole(t); there = w.a; c = mark(p, w.rgb, dx, dy); }
  return vec4f(c, clamp(0.5 - box(p - u.win.xy * 0.5, u.win.xy * 0.5, u.look.x) / fw, 0.0, 1.0));
}
fn shadow(px: vec2f, soft: f32) -> f32 {
  let r = soft * u.size.y / 1080.0; let lod = max(log2(r / 4.0 * 0.7), 0.0); var v = 0.0;
  for (var i = 0; i < 12; i++) { let a = f32(i) * 2.39996; v += textureSampleLevel(dark, samp, turned_px(px + vec2f(cos(a), sin(a)) * sqrt((f32(i) + 0.5) / 12.0) * r) / u.size.xy, lod).r; }
  return v / 12.0;
}
fn shaded(c: vec3f, px: vec2f, soft: f32, k: f32) -> vec3f { return mix(c, c * vec3f(0.05, 0.08, 0.16), clamp(shadow(px, soft) * k * u.win.z, 0.0, 0.95)); }
@vertex fn vs_mesh(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> V { return vert(v, i); }
@vertex fn vs_dark(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> V {
  var o = vert(v, i);
  o.pos = project(o.p + vec3f(SUN.xy / SUN.z * max(u.shade.w - o.p.z, 0.0), 0.0));
  return o;
}
@fragment fn fs_mesh(v: V) -> @location(0) vec4f { return paint(v, turned_px(v.pos.xy)); }
// How much of an object is at this place. Its shape on the window takes the place of the shadow.
fn shaped() -> f32 {
  let one = seat.z * f32(textureDimensions(dark).x) / u.win.x; return textureSampleLevel(dark, samp, seat.xy / u.win.xy, max(log2(max(one, 1e-6)), 0.0)).r * seat.w;
}
@fragment fn fs_cast(v: V) -> @location(0) vec4f { let a = paint(v, turned_px(v.pos.xy)).a; return vec4f(vec3f(shaped()), a); }
@fragment fn fs_dark(v: V) -> @location(0) vec4f { if (paint(v, v.pos.xy).a < 0.5 || there < 0.8) { discard; } return vec4f(1.0); }
@fragment fn fs_under(@builtin(position) pos: vec4f) -> @location(0) vec4f { return vec4f(under(turned_px(pos.xy)), 1.0); }
// A window that holds a shape can be half there, and a shape that will stand inside another one leaves
// its wallpaper behind. Both are laid over what is behind them instead of taking its place. Which of a
// pixel's four samples a surface covers is still up to its edge.
struct Laid { @location(0) c: vec4f, @builtin(sample_mask) mask: u32 };
fn laid(edge: f32, c: vec4f) -> Laid {
  var some = array<u32, 5>(0u, 1u, 9u, 13u, 15u); let n = i32(clamp(edge, 0.0, 1.0) * 4.0 + 0.5);
  if (n == 0 || there < 0.004) { discard; }
  return Laid(c * there, some[n]);
}
// The least of a colour that has to be there for it to look as it does over the plain wallpaper. A
// shadow is then black that is half there, and a place without one is not there at all.
fn lifted(px: vec2f, c: vec3f) -> vec4f {
  let s = S(px, 0.0); let less = (s - c) / max(s, vec3f(1e-3)); let more = (c - s) / max(1.0 - s, vec3f(1e-3)); let n = max(less, more);
  let a = clamp(max(solid, max(n.x, max(n.y, n.z))), 0.0, 1.0); return vec4f(max(c - s * (1.0 - a), vec3f(0.0)), a);
}
@fragment fn fs_cast_held(v: V) -> Laid { let a = paint(v, turned_px(v.pos.xy)).a; var o = laid(a, vec4f(0.0, 0.0, 0.0, 1.0)); o.c = vec4f(vec3f(shaped()), o.c.a); return o; }
@fragment fn fs_held(v: V) -> Laid { let c = paint(v, turned_px(v.pos.xy)); return laid(c.a, vec4f(c.rgb, 1.0)); }
// Only what lies on the window is handed on, so a shadow or a floor has to end before the window does.
fn ending(px: vec2f) -> f32 {
  let size = u.win.xy * u.wall.w; let far = size * 0.5 - abs(px - u.size.xy * 0.5); return smoothstep(0.0, size.y * 0.16, min(far.x, far.y));
}
@fragment fn fs_inner(v: V) -> Laid {
  let px = turned_px(v.pos.xy); solid = 1.0; brink = ending(px); let c = paint(v, px); return laid(c.a, lifted(px, c.rgb));
}
@fragment fn fs_inner_under(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  let px = turned_px(pos.xy); let c = lifted(px, under(px)); return c * max(solid, ending(px));
}
