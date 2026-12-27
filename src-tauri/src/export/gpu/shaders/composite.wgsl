// One output frame: background, then the screen panel in the zoomed scene, then the camera panel in
// output space. The screen and the camera arrive as nv12 (an R8 luma and an Rg8 chroma texture, both
// with mips), so scaling happens on luma with a real kernel and colour is converted once, at the end.

struct Uniforms {
    screen: vec4<f32>,   // panel min.xy, max.xy in output UV, before the zoom
    camera: vec4<f32>,   // panel min.xy, max.xy in output UV
    view: vec4<f32>,     // zoom centre.xy, 1 / zoom, zoom
    size: vec4<f32>,     // screen panel w, h, camera panel w, h (px)
    shape: vec4<f32>,    // screen radius, camera radius (px), screen alpha, camera alpha
    ring: vec4<f32>,     // width (px), rgb 0..1; width 0 = none
    live: vec4<f32>,     // the part of the live picture the panel shows, min.xy max.xy in its UV
    span: vec4<f32>,     // the same for the outgoing layout's picture
    cam: vec4<f32>,      // the same for the camera: a centred crop shaped like its panel
    weight: vec4<f32>,   // live over the outgoing clip, live over the outgoing layout, the picture's w, h (px)
    foot: vec4<f32>,     // source texels per output pixel: live.xy, span.xy
    cam_foot: vec4<f32>, // camera.xy, 1 when the camera is drawn by itself later, _
    screen_k: vec4<f32>, // color::Matrix::decode of the recording
    cam_k: vec4<f32>,    // color::Matrix::decode of the webcam
    light: vec4<f32>,    // how bright the recording and the webcam are, _, _
};

@group(0) @binding(0) var bg_tex: texture_2d<f32>;
@group(0) @binding(1) var live_y: texture_2d<f32>;
@group(0) @binding(2) var live_c: texture_2d<f32>;
@group(0) @binding(3) var clip_y: texture_2d<f32>;
@group(0) @binding(4) var clip_c: texture_2d<f32>;
@group(0) @binding(5) var span_y: texture_2d<f32>;
@group(0) @binding(6) var span_c: texture_2d<f32>;
@group(0) @binding(7) var cam_y: texture_2d<f32>;
@group(0) @binding(8) var cam_c: texture_2d<f32>;
@group(0) @binding(9) var samp: sampler;
@group(0) @binding(10) var<uniform> u: Uniforms;

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let x = f32((vi << 1u) & 2u);
    let y = f32(vi & 2u);
    return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

// Catmull-Rom: exact at 1:1, sharp when enlarging.
fn cubic(d: f32) -> f32 {
    let a = abs(d);
    if (a < 1.0) { return (1.5 * a - 2.5) * a * a + 1.0; }
    if (a < 2.0) { return ((2.5 - 0.5 * a) * a - 4.0) * a + 2.0; }
    return 0.0;
}

// Luma at `uv`. When a pixel covers more than one texel the kernel widens with it, and past two
// texels it moves down a mip, so the loop never exceeds 8 by 8. Reads stop at the shown part's edge.
fn luma(t: texture_2d<f32>, uv: vec2<f32>, shown: vec4<f32>, foot: vec2<f32>) -> f32 {
    let top = i32(textureNumLevels(t)) - 1;
    let lod = clamp(i32(floor(log2(max(max(foot.x, foot.y), 1.0)) + 0.001)), 0, top);
    let dims = vec2<f32>(textureDimensions(t, lod));
    let f = max(foot / exp2(f32(lod)), vec2<f32>(1.0, 1.0));
    let p = uv * dims - vec2<f32>(0.5, 0.5);
    let lo = vec2<i32>(ceil(shown.xy * dims - vec2<f32>(0.01, 0.01)));
    let hi = max(vec2<i32>(floor(shown.zw * dims + vec2<f32>(0.01, 0.01))) - vec2<i32>(1, 1), lo);
    let a = vec2<i32>(ceil(p - 2.0 * f));
    let b = min(vec2<i32>(floor(p + 2.0 * f)), a + vec2<i32>(8, 8));
    var sum = 0.0;
    var total = 0.0;
    for (var y = a.y; y <= b.y; y = y + 1) {
        let wy = cubic((f32(y) - p.y) / f.y);
        for (var x = a.x; x <= b.x; x = x + 1) {
            let w = wy * cubic((f32(x) - p.x) / f.x);
            sum = sum + w * textureLoad(t, clamp(vec2<i32>(x, y), lo, hi), lod).r;
            total = total + w;
        }
    }
    return clamp(sum / max(total, 0.0001), 0.0, 1.0);
}

// Chroma at `uv`. H.264 puts chroma samples on the left luma column, a quarter texel left of centre.
fn chroma(t: texture_2d<f32>, uv: vec2<f32>, shown: vec4<f32>, foot: vec2<f32>) -> vec2<f32> {
    let dims = vec2<f32>(textureDimensions(t, 0));
    let half = vec2<f32>(0.5, 0.5) / dims;
    let at = clamp(uv + vec2<f32>(0.25 / dims.x, 0.0), shown.xy + half, max(shown.zw - half, shown.xy + half));
    let lod = log2(max(max(foot.x, foot.y) * 0.5, 1.0));
    return textureSampleLevel(t, samp, at, lod).rg;
}

fn nv12(y: texture_2d<f32>, c: texture_2d<f32>, at: vec2<f32>, shown: vec4<f32>, foot: vec2<f32>) -> vec3<f32> {
    let uv = shown.xy + at * (shown.zw - shown.xy);
    return vec3<f32>(luma(y, uv, shown, foot), chroma(c, uv, shown, foot));
}

fn rgb(yuv: vec3<f32>, k: vec4<f32>) -> vec4<f32> {
    let l = 1.164384 * (yuv.x - 16.0 / 255.0);
    let cb = yuv.y - 128.0 / 255.0;
    let cr = yuv.z - 128.0 / 255.0;
    let c = vec3<f32>(l + k.x * cr, l - k.y * cb - k.z * cr, l + k.w * cb);
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

fn lit(c: vec4<f32>, light: f32) -> vec4<f32> {
    return vec4<f32>(min(c.rgb * light, vec3<f32>(1.0)), c.a);
}

// Signed distance (px) from a panel-local point to its rounded edge: negative inside.
fn edge(p: vec2<f32>, size: vec2<f32>, r: f32) -> f32 {
    let half = size * 0.5;
    let rr = min(r, min(size.x, size.y) * 0.5);
    let q = abs(p - half) - (half - vec2<f32>(rr, rr));
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - rr;
}

@fragment
fn fs_main(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let p = pos.xy / u.weight.zw;
    let base = u.view.xy + (p - vec2<f32>(0.5, 0.5)) * u.view.z;
    var color = textureSampleLevel(bg_tex, samp, base, 0.0);

    let in_screen = (base - u.screen.xy) / (u.screen.zw - u.screen.xy);
    // The edge is feathered over one OUTPUT pixel at any zoom, hence the multiply.
    let cover = clamp(0.5 - edge(in_screen * u.size.xy, u.size.xy, u.shape.x) * u.view.w, 0.0, 1.0) * u.shape.z;
    if (cover > 0.0) {
        let at = clamp(in_screen, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
        var yuv = nv12(live_y, live_c, at, u.live, u.foot.xy);
        if (u.weight.x < 0.999) {
            yuv = mix(nv12(clip_y, clip_c, at, u.live, u.foot.xy), yuv, u.weight.x);
        }
        if (u.weight.y < 0.999) {
            yuv = mix(nv12(span_y, span_c, at, u.span, u.foot.zw), yuv, u.weight.y);
        }
        color = mix(color, lit(rgb(yuv, u.screen_k), u.light.x), cover);
    }

    if (u.shape.w > 0.001 && u.cam_foot.z < 0.5) {
        let c = camera(p);
        color = vec4<f32>(color.rgb * (1.0 - c.a) + c.rgb, 1.0);
    }
    return vec4<f32>(color.rgb, 1.0);
}

// The camera panel alone, premultiplied.
fn camera(p: vec2<f32>) -> vec4<f32> {
    let in_cam = (p - u.camera.xy) / (u.camera.zw - u.camera.xy);
    let d = edge(in_cam * u.size.zw, u.size.zw, u.shape.y);
    let cov = clamp(0.5 - d, 0.0, 1.0) * u.shape.w;
    if (cov <= 0.0) { return vec4<f32>(0.0); }
    let at = clamp(in_cam, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    var c = lit(rgb(nv12(cam_y, cam_c, at, u.cam, u.cam_foot.xy), u.cam_k), u.light.y).rgb;
    var a = cov;
    if (u.ring.x > 0.0) {
        let band = clamp((u.ring.x + d) / max(u.ring.x, 1.0), 0.0, 1.0) * step(d, 0.5) * step(-u.ring.x, d) * cov;
        c = mix(c * cov, u.ring.yzw, band);
        a = mix(cov, 1.0, band);
        return vec4<f32>(c, a);
    }
    return vec4<f32>(c * cov, a);
}

@fragment
fn fs_cam(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    return camera(pos.xy / u.weight.zw);
}
