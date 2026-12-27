export const VERT = `#version 300 es
void main() {
  gl_Position = vec4(vec2[3](vec2(-1, -1), vec2(3, -1), vec2(-1, 3))[gl_VertexID], 0, 1);
}`;

export const FRAG = `#version 300 es
precision highp float;
out vec4 O;
uniform vec2 R, sun, hit, jelly, splashAt, room, layers, lean;
uniform vec3 skin, cradle;
uniform float T, beat, E, C, view, sunR, turn, stretch, loose, morph, wob, dawn, flow, tilt, shade, splash;
uniform float grown, corner, glint, stars, halo;
uniform float cols[5], rise[6];

const vec2 L = normalize(vec2(-.55, .83));
const vec3 RED = vec3(1., .235, .165), INK = vec3(.105, .110, .128);

const vec3 WAVES[6] = vec3[6](vec3(1., .79, .54), vec3(1., .60, .35), vec3(.043, .31, .47),
  vec3(.05, .455, .64), vec3(.086, .64, .77), vec3(.53, .88, .88));
vec3 wave(int k) { return WAVES[k]; }
vec3 night(vec3 c) {
  float l = dot(c, vec3(.3, .55, .15));
  return mix(vec3(.04, .09, .21), vec3(.17, .38, .70), l) * (.35 + .75 * l);
}
vec3 dusk(vec3 c) {
  float l = dot(c, vec3(.3, .55, .15));
  return mix(vec3(.10, .27, .47), vec3(1., .47, .36), smoothstep(-.2, .3, c.r - c.b)) * (.42 + .72 * l);
}
vec3 hour(vec3 c) {
  return dawn < .5 ? mix(night(c), dusk(c), dawn * 2.) : mix(dusk(c), c, dawn * 2. - 1.);
}
mat2 rot(float a) { float c = cos(a), s = sin(a); return mat2(c, s, -s, c); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(41.3, 289.1))) * 43758.5); }
float smin(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.) / max(k, 1e-4);
  return min(a, b) - h * h * k * .25;
}
float box(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;
  return min(max(q.x, q.y), 0.) + length(max(q, 0.)) - r;
}
float squircle(vec2 p) {
  vec2 q = abs(p);
  float f = pow(pow(q.x, 5.) + pow(q.y, 5.), .2);
  vec2 g = pow(q, vec2(4.)) / max(pow(f, 4.), 1e-5);
  return (f - 1.) / max(length(g), 1e-3);
}
float tile(vec2 p) {
  if (grown >= 1.) return box(p, room, corner);
  if (morph >= 1. && wob == 0. && grown <= 0.) return squircle(p);
  float d = mix(box(p, mix(vec2(1.06, .31), vec2(.985), morph), mix(.31, .47, morph)), squircle(p),
    smoothstep(.75, 1., morph));
  float a = atan(p.y, p.x);
  d -= wob * (.6 * sin(3. * a + beat * 9.) + .4 * sin(5. * a - beat * 7.));
  return mix(smin(d, length(p - skin.xy) - skin.z, .42), box(p, room, corner), grown);
}
float ripple(vec2 p) {
  float r = length(p - hit), a = 0.;
  if (C >= 0.) {
    float h = r - C * 1.35;
    a += .085 * exp(-h * h * 9.) * cos(h * 8.) * exp(-C * .9) * smoothstep(0., .25, r + C);
  }
  return a + E * .016 * sin(r * 8. - T * 3.2) * exp(-r * .9);
}
float crest(float i, float x) {
  float t = 2. + .62 * (sin((T - 2.) + i * .9) - sin(i * .9));
  return .15 * sin(x * 1.9 + i * 1.7 + t * (.62 + .07 * i))
    + .075 * sin(x * 3.3 - i * 2.3 + t * (.41 + .09 * i)) + .03 * sin(x * 6.1 + i * .9 - t * .8);
}
float swell(float i, float x, float y0) {
  float h = crest(i, x);
  if (cradle.z <= 0. || i < 1.5 || i > 3.5) return h;
  vec2 c = rot(tilt) * vec2(cradle.x, cradle.y - (i - 2.) * .34);
  float dx = x / 1.05 - c.x, w = cradle.z * smoothstep(1.5, .45, abs(dx));
  return mix(h, c.y - y0 + tan(tilt) * dx + .16 * dx * dx + .10 * h, w);
}
float bars(vec2 p) {
  float d = 1e3;
  for (int k = 0; k < 5; k++) {
    float i = float(k), c = cols[k], l = abs(sin(beat * 5.3 + i * 1.7)) * abs(sin(beat * 2.1 + i));
    float hw = mix(.027, .235, c), top = mix(.05 + .13 * l, -.22 + .42 * l, c), low = mix(-.05 - .13 * l, -1.7, c);
    vec2 mid = vec2(mix(.30 + i * .11, -.84 + i * .42, c), .5 * (top + low));
    d = smin(d, box(p - mid, vec2(hw, .5 * (top - low)), min(hw, .2)), .3 * flow + .02);
  }
  return d;
}
vec3 lit(vec3 c, float d, vec2 g, float w) {
  float e = 1. - smoothstep(0., w, -d), k = dot(g, L) * e;
  c *= 1. + .10 * (smoothstep(0., w * 2., -d) - .5);
  return c + max(k, 0.) * vec3(.42) + min(k, 0.) * c * .75;
}

void main() {
  vec2 p = (gl_FragCoord.xy * 2. - R) / min(R.x, R.y) * view / max(jelly, vec2(.01)), e = vec2(.004, 0.);
  float px = 2. * view / min(R.x, R.y) / max(min(jelly.x, jelly.y), .01);
  float tl = tile(p), inside = smoothstep(px, -px, tl), open = smoothstep(.45, 1., morph), cover = 0.;
  vec2 q = rot(tilt) * p;
  q.y += ripple(p) * open;

  // The nearest wave that hides this pixel. Nothing behind it can be seen, so nothing behind it is drawn.
  int start = int(layers.x);
  float tops[6];
  for (int k = int(layers.y); k >= int(layers.x); k--) {
    tops[k] = 0.;
    if (rise[k] <= -2.4 && flow >= 1.) continue;
    float i = float(k), u = i / 5., y0 = mix(.72, -.92, u) + rise[k] + lean.y * (.25 + u);
    tops[k] = swell(i, (q.x + lean.x * (.25 + u)) * 1.05, y0);
    if (flow >= 1. && q.y - y0 - tops[k] < -3. * px) { start = k; break; }
  }

  float ink = step(layers.x, 0.);
  vec3 col = vec3(0.);
  if (ink > 0. && start == 0) {
    vec3 sky = mix(vec3(1., .80, .55), vec3(1., .60, .36), smoothstep(1.2, .1, q.y));
    sky = hour(sky) * mix(.8, 1., dawn);
    vec2 cell = floor(p * 5.5), at = fract(p * 5.5) - .5 - .5 * (vec2(hash(cell), hash(cell + 7.)) - .5);
    sky += stars * step(.62, hash(cell + 3.)) * (1. - dawn) * exp(-dot(at, at) * 700.) * (.6 + .4 * sin(beat * 4. + cell.x * 2.));
    col = mix(INK * mix(1.35, .85, smoothstep(.4, -.4, p.y)), sky, open);
  }

  vec2 sp = rot(-turn) * (p - sun);
  sp /= vec2(1. + stretch, 1. / (1. + stretch));
  float dr = length(sp) - sunR;
  float glow = (.22 + 1.2 * dawn * (1. - dawn) + E * .22 * (.6 + .4 * sin(T * 4.))) * open * halo;

  for (int k = 0; k < 6; k++) {
    float i = float(k), u = i / 5.;
    if (k < start || i > layers.y) continue;
    if (k == 2) {
      col += RED * glow * exp(-max(dr, 0.) * 3.2);
      float a = smoothstep(px, -px, dr);
      vec3 s = mix(RED * 1.12, RED * .86, smoothstep(.36, -.36, (p.y - sun.y) / max(sunR, .01) * .6));
      s *= 1. + E * .10 * sin(T * 4.);
      col = mix(col, lit(s, dr, normalize(p - sun + 1e-5), min(.05, sunR * .3)), a);
      ink = mix(ink, 1., a);
      cover = a * loose;
    }
    if (k == 4 && splash >= 0.) {
      for (int j = 0; j < 7; j++) {
        float n = float(j) - 3.;
        vec2 c = p - splashAt - vec2(n * .42, 1.75 + .55 * sin(n * 2.4)) * splash - vec2(n * .05, 0.) + vec2(0., 2.5) * splash * splash;
        float dd = length(c) - (.022 + .020 * abs(sin(n * 1.9))) * smoothstep(1.1, .6, splash) * smoothstep(0., .1, splash);
        float a = smoothstep(px, -px, dd) * smoothstep(1.05, .9, splash);
        vec3 w = mod(n, 2.) == 0. ? RED : wave(5);
        col = mix(col, lit(mix(mix(w, night(w) * 1.5, .5), w, dawn), dd, normalize(c + 1e-5), .03), a);
        cover = max(cover, a);
        ink = mix(ink, 1., a);
      }
    }
    bool front = k == 5 && flow < 1.;
    if (rise[k] <= -2.4 && !front) continue;
    vec2 far = lean * (.25 + u);
    float x = (q.x + far.x) * 1.05, y0 = mix(.72, -.92, u) + rise[k] + far.y, h = tops[k], d = q.y - y0 - h;
    if (!front && d > 1.2) continue;
    float s = (swell(i, x + .01, y0) - h) / .01, paint = 1.;
    d /= sqrt(1. + s * s);
    if (front) {
      d = mix(bars(p), d, flow);
      paint = clamp(cols[2], 0., 1.);
    }
    float under = 1. - .55 * exp(-max(d, 0.) / .13) * (.55 + .45 * u) * paint;
    col *= under;
    ink = 1. - (1. - ink) * under;
    vec3 hi = hour(wave(k)), lo = mix(hi * hi, hi, .55) * .74;
    float z = max(-d, 0.), face = clamp(.5 - .62 * s, 0., 1.);
    vec3 f = mix(hi, lo, smoothstep(0., .62, z)) * (.80 + .42 * face);
    f += hi * .38 * pow(.5 + .5 * cos(z * 13. - s * 2.4 - i * 1.3), 6.) * exp(-z * 1.8);
    f *= 1. + .045 * sin(z * 150. + sin(x * 5. + i) * 3. + s * 6.) * smoothstep(0., .05, z) * smoothstep(.012, .004, px);
    f += mix(vec3(.5, .6, .9), vec3(1., .97, .92), dawn) * (.34 * exp(-z / .012) + .13 * exp(-z / .06)) * (.35 + .65 * face);
    float near = (p.x - sun.x) / max(sunR, .05);
    f += RED * glint * exp(-near * near * .5) * (.5 + .5 * sin(z * 46. - s * 5. + T * 1.5)) * exp(-z * 2.2) * step(1.5, i);
    float a = smoothstep(px, -px, d);
    col = mix(col, mix(vec3(.93), f, paint), a);
    ink = mix(ink, 1., a);
    cover *= 1. - a;
  }

  if (tl < -.04) {
    O = vec4(col, ink);
    return;
  }
  float edge = (1. - smoothstep(0., .03, -tl)) * (1. - cover);
  vec2 g = normalize(vec2(tile(p + e.xy) - tile(p - e.xy), tile(p + e.yx) - tile(p - e.yx)) + 1e-5);
  col += max(dot(g, L), 0.) * edge * .30;
  col *= 1. - max(-dot(g, L), 0.) * edge * .4;
  inside = max(inside, cover);
  float drop = .34 * pow(smoothstep(.17, -.10, tile(p * vec2(1.03, 1.) + vec2(0., .05))), 1.6) * shade;
  O = vec4(col * inside, ink * inside + (1. - inside) * drop);
}`;
