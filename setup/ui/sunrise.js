// Built by tools/brand/build.mjs from src/shared/brand/sunrise. Do not edit.
"use strict";var Sunrise=(()=>{var U=Object.defineProperty;var ce=Object.getOwnPropertyDescriptor;var me=Object.getOwnPropertyNames;var pe=Object.prototype.hasOwnProperty;var ue=(e,n)=>{for(var t in n)U(e,t,{get:n[t],enumerable:!0})},fe=(e,n,t,o)=>{if(n&&typeof n=="object"||typeof n=="function")for(let r of me(n))!pe.call(e,r)&&r!==t&&U(e,r,{get:()=>n[r],enumerable:!(o=ce(n,r))||o.enumerable});return e};var he=e=>fe(U({},"__esModule",{value:!0}),e);var Re={};ue(Re,{HOP:()=>z,OPENING:()=>q,RIPPLES:()=>F,fit:()=>Q,grownAt:()=>O,hop:()=>j,opening:()=>S,play:()=>ae,progress:()=>H,rest:()=>d,sunrise:()=>L});var oe=`#version 300 es
void main() {
  gl_Position = vec4(vec2[3](vec2(-1, -1), vec2(3, -1), vec2(-1, 3))[gl_VertexID], 0, 1);
}`,re=`#version 300 es
precision highp float;
out vec4 O;
uniform vec2 R, sun, hit, jelly, splashAt, room, layers, lean;
uniform vec3 skin, cradle;
uniform float T, beat, E, C, view, sunR, turn, stretch, loose, morph, wob, dawn, flow, tilt, shade, splash;
uniform float grown, corner, glint, stars, halo;
uniform float cols[5], rise[6];

const vec2 L = normalize(vec2(-.55, .83));
const vec3 RED = vec3(1., .235, .165), INK = vec3(.105, .110, .128);

vec3 wave(int k) {
  return vec3[6](vec3(1., .79, .54), vec3(1., .60, .35), vec3(.043, .31, .47),
    vec3(.05, .455, .64), vec3(.086, .64, .77), vec3(.53, .88, .88))[k];
}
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

  vec3 sky = mix(vec3(1., .80, .55), vec3(1., .60, .36), smoothstep(1.2, .1, q.y));
  sky = hour(sky) * mix(.8, 1., dawn);
  vec2 cell = floor(p * 5.5), at = fract(p * 5.5) - .5 - .5 * (vec2(hash(cell), hash(cell + 7.)) - .5);
  sky += stars * step(.62, hash(cell + 3.)) * (1. - dawn) * exp(-dot(at, at) * 700.) * (.6 + .4 * sin(beat * 4. + cell.x * 2.));
  vec3 col = mix(INK * mix(1.35, .85, smoothstep(.4, -.4, p.y)), sky, open);
  float ink = step(layers.x, 0.);
  col *= ink;

  vec2 sp = rot(-turn) * (p - sun);
  sp /= vec2(1. + stretch, 1. / (1. + stretch));
  float dr = length(sp) - sunR;
  float glow = (.22 + 1.2 * dawn * (1. - dawn) + E * .22 * (.6 + .4 * sin(T * 4.))) * open * halo;

  for (int k = 0; k < 6; k++) {
    float i = float(k), u = i / 5.;
    if (i < layers.x || i > layers.y) continue;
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
    float x = (q.x + far.x) * 1.05, y0 = mix(.72, -.92, u) + rise[k] + far.y, h = swell(i, x, y0), d = q.y - y0 - h;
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

  float edge = (1. - smoothstep(0., .03, -tl)) * (1. - cover);
  vec2 g = normalize(vec2(tile(p + e.xy) - tile(p - e.xy), tile(p + e.yx) - tile(p - e.yx)) + 1e-5);
  col += max(dot(g, L), 0.) * edge * .30;
  col *= 1. - max(-dot(g, L), 0.) * edge * .4;
  inside = max(inside, cover);
  float drop = .34 * pow(smoothstep(.17, -.10, tile(p * vec2(1.03, 1.) + vec2(0., .05))), 1.6) * shade;
  O = vec4(col * inside, ink * inside + (1. - inside) * drop);
}`;var xe={energy:0,ripple:-1,hit:[0,0],view:1.22,shade:1,room:[1,1],corner:0,layers:[0,5],glint:0,stars:1,halo:1,cradle:[0,0,0],lean:[0,0]};function de(e){let n=e.createProgram();for(let[t,o]of[[e.VERTEX_SHADER,oe],[e.FRAGMENT_SHADER,re]]){let r=e.createShader(t);if(!r)return null;e.shaderSource(r,o),e.compileShader(r),e.attachShader(n,r)}return e.linkProgram(n),e.getProgramParameter(n,e.LINK_STATUS)?n:null}function L(e){let n=e.getContext("webgl2",{alpha:!0,antialias:!1,preserveDrawingBuffer:!0}),t=n&&de(n);if(!n||!t)return null;n.useProgram(t);let o=new Map,r=(i,s)=>{o.has(i)||o.set(i,n.getUniformLocation(t,i));let m=o.get(i)??null;typeof s=="number"?n.uniform1f(m,s):s.length===2?n.uniform2f(m,s[0],s[1]):s.length===3?n.uniform3f(m,s[0],s[1],s[2]):n.uniform1fv(m,s)};return(i,s)=>{let{time:m,energy:c,ripple:l,...v}={...xe,...s};n.viewport(0,0,e.width,e.height);for(let[g,f]of Object.entries(i))r(g,f);for(let[g,f]of Object.entries({T:m,E:c,C:l,...v}))r(g,f);r("R",[e.width,e.height]),n.drawArrays(n.TRIANGLES,0,3)}}var se=.004166666666666667;function K(e){let n=e.sun[1],t=e.sunR,o=e.dawn,r=0,i=0;return{follow(s,m){for(let c=m;c>0;c-=se){let l=Math.min(se,c);r+=((s.sun[1]-n)*60-r*11)*l,i+=((s.sunR-t)*60-i*11)*l,n+=r*l,t+=i*l}o+=(s.dawn-o)*(1-Math.exp(-3*m))},push(s){r+=s},pose:s=>({...s,sun:[s.sun[0],n],sunR:t,dawn:o,turn:Math.PI/2,stretch:Math.min(.25,Math.abs(r)*.08)})}}var q=4.4,z=1.6;var F=[1.95,2.9000000000000004],G={x:0,y:0,r:.58},T=[-.74,0],be=.135,ve=-2.5,ie=e=>Math.max(0,Math.min(1,e)),x=(e,n,t)=>e+(n-e)*t,b=(e,n,t)=>ie((e-n)/(t-n)),u=(e,n,t)=>{let o=b(e,n,t);return o*o*(3-2*o)},B=(e,n,t)=>1-(1-b(e,n,t))**3,X=(e,n,t)=>{let o=b(e,n,t)-1;return 1+2.7*o**3+1.7*o**2},P=(e,n)=>e<n?0:Math.exp(-5*(e-n))*Math.sin(15*(e-n));function d(e=G){return{sun:[e.x,e.y],sunR:e.r,turn:0,stretch:0,loose:0,skin:[0,0,-9],jelly:[1,1],morph:1,grown:0,tilt:.34,wob:0,dawn:1,flow:1,cols:[1,1,1,1,1],rise:[0,0,0,0,0,0],splash:-1,splashAt:[0,0],beat:0}}function H(e,n=G){let t=ie(e);return{...d(n),dawn:u(t,.1,1),sun:[n.x,x(n.from??-.1-n.r,n.y,t)]}}function j(e,n=G){if(e<0||e>=1.6)return d(n);let t=Math.sin(b(e,0,.16)*Math.PI),o=b(e,.12,.62),r=P(e,.62);return{...d(n),sun:[n.x,n.y+Math.min(.36,1-n.y-n.r)*4*o*(1-o)-.05*t-.1*r],turn:Math.PI/2,stretch:o>0&&o<1?.16*Math.abs(1-2*o):-.1*t-.12*r,loose:1,jelly:[1+.035*r,1-.035*r],splash:e>.62?e-.62:-1,splashAt:[n.x,n.y+.02],beat:e}}function we(e){let n=b(e,1,1.95),t=3.52-7.74*n,o=[x(T[0],0,n),3.52*n-3.87*n*n],r=Math.min(1,n*2.4);return{sun:o,turn:Math.atan2(t,-T[0]),stretch:.42*Math.min(1,Math.abs(t)/3),skin:[x(T[0],o[0],r*.8),o[1]*.75,x(.2,-.75,n*1.9)]}}function ye(e,n){let t=[0,0,-9];if(e<1){let i=u(e,.68,.9)*(1-u(e,.93,1));return{sun:[T[0],-.05*i],turn:0,stretch:.42*i,skin:t}}if(e<1.95)return we(e);if(e<2.45)return{sun:[x(0,n.x,u(e,1.95+.2,2.45)),x(-.35,-1,B(e,1.95,2.45))],turn:Math.PI/2,stretch:.3,skin:t};let o=P(e,2.45+.35),r=X(e,2.45,2.45+.75);return{sun:[n.x,x(-1,n.y,r)],turn:Math.PI/2,stretch:.3*(1-u(e,2.45,2.45+.4))-.16*o,skin:t}}function S(e,n=G,t=1){if(e>=4.4)return{...d(n),dawn:t};let o=e<.5?X(e,0,.5):1,r=1+.12*Math.max(0,Math.sin((e-.3)*11))*b(e,.3,.4)*(1-b(e,.62,.7)),i=.1*-P(e,1.38)+.09*P(e,1.95)-.06*P(e,2.45+.3),s=.12*P(e,1),m=e<2.45?x(be,.27,u(e,1,1.95)):x(.27,n.r,B(e,2.45,2.45+.6)),c=l=>ve*(1-B(e,l,l+.75));return{...d(n),...ye(e,n),sunR:m*r,loose:e<2.45+.9?1:0,jelly:[o*(1+i+s),o*(1-i-s)],morph:u(e,1.08,1.5),wob:.075*u(e,1,1.25)*(1-u(e,1.4,2.1)),dawn:t*u(e,2.45,2.45+.95),flow:u(e,1.6,2.05),cols:[0,1,2,3,4].map(l=>X(e,1.12+.04*l,1.56+.04*l)),rise:[c(2.5),c(2.58),c(1.72),c(1.62),c(1.52),x(.62,0,u(e,1.75,2.35))],splash:e>1.95?e-1.95:-1,splashAt:[0,-.3],beat:e}}var J=[1.45,2.15],Pe=4,ge=.62,Ee=2.2,N={from:3,to:.2,takes:1.5},ke=15;function O(e){let n=Math.max(0,Math.min(1,(e-J[0])/(J[1]-J[0])));return n*n*(3-2*n)}function Q(e,n,t=1){if(!n)return e;let o=r=>1+(r-1)*(1-t);return{...e,grown:t,loose:1,tilt:n.tilt,jelly:[o(e.jelly[0]),o(e.jelly[1])],rise:e.rise.map((r,i)=>r+n.lift[i])}}function ae(e,n={}){let{view:t=1.5,still:o=!1,home:r,opensTo:i="idle",frame:s,glint:m=0}=n,c=L(e);if(!c)return null;let l=(a,p)=>a==="progress"?H(p,r):d(r),v=l(i,0),g={x:v.sun[0],y:v.sun[1],r:v.sunR},f=null,V=1,E=null,Y=0,Z=-1/0,$=-1/0,M=null,ee=[0,0],C=[0,0],ne=2,A=0,_=performance.now(),W=0,D=(a,p,w)=>{let k=s?t+(s.view-t)*p:t,y=Q(a,s,p),R=[y.sun[0],s?.trough??0,s?.trough===void 0?0:p],h=s&&{room:s.room,corner:s.corner,cradle:R};c(y,{time:ne,energy:A,ripple:w,hit:[y.sun[0],-.2],view:k,glint:m,lean:C,...h})},te=a=>{if(W=requestAnimationFrame(te),a-_<ke||!f)return;let p=Math.min(.05,(a-_)/1e3);_=a,A+=((f==="recording"?1:0)-A)*Math.min(1,p*4),ne+=p*(.55+A*.9);for(let h of[0,1])C[h]+=(ee[h]-C[h])*(1-Math.exp(-5*p));if(M){let h=Math.min(1,(a-M.at)/1e3/N.takes),I=N.from+(N.to-N.from)*h;D(S(I,r),O(I),-1),h>=1&&M.over();return}let w=(a-Y)/1e3;if(f==="opening"){let h=S(w,g,v.dawn),I=F.filter(le=>le<=w).pop();E=K(h),D(h,O(w),I===void 0?-1:w-I),w>=4.4&&([f,V]=[i,0]);return}let k=l(f,V);E??=K(k),E.follow(k,p);let y=(a-Z)/1e3,R=Math.min(y-ge,(a-$)/1e3);D(y<1.6?j(y,r):E.pose(k),1,R>=0&&R<Pe?R:-1)};return o||(W=requestAnimationFrame(te)),{show(a,p=1){V=p,f!==a&&(Y=performance.now()),f=a,o&&D(a==="opening"?v:l(a,p),1,-1)},hop(){Z=performance.now()},nudge(){$=performance.now(),E?.push(Ee)},lean(a){ee=a},leave(){return o?Promise.resolve():new Promise(a=>{M={at:performance.now(),over:a}})},stop(){cancelAnimationFrame(W),e.getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext()}}}return he(Re);})();
