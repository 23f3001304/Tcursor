// The finished frame as tightly packed bytes, so the encoder's pipe takes them as they are. `nv12`
// writes BT.709 limited range with chroma on the left luma column (color::bgra_to_nv12 is the CPU
// twin); `bgra` copies the pixels.
@group(0) @binding(0) var pic: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> bytes: array<u32>;
@group(0) @binding(2) var<uniform> dims: vec4<u32>; // width, height, words to write, words per dispatch row

const K = vec3<f32>(0.2126, 0.7152, 0.0722);

fn px(x: i32, y: i32) -> vec3<f32> {
    return textureLoad(pic, clamp(vec2<i32>(x, y), vec2<i32>(0, 0), vec2<i32>(dims.xy) - vec2<i32>(1, 1)), 0).rgb;
}

fn chroma(x: i32, y: i32) -> vec2<f32> {
    let c = (px(x - 1, y) + px(x - 1, y + 1) + 2.0 * (px(x, y) + px(x, y + 1)) + px(x + 1, y) + px(x + 1, y + 1)) / 8.0;
    let l = dot(c, K);
    return vec2<f32>(c.b - l, c.r - l) * 224.0 / (2.0 * vec2<f32>(1.0 - K.z, 1.0 - K.x)) + 128.0;
}

@compute @workgroup_size(64)
fn nv12(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x + id.y * dims.w;
    if (i >= dims.z) { return; }
    let luma_bytes = dims.x * dims.y;
    var word = 0u;
    for (var b = 0u; b < 4u; b = b + 1u) {
        let at = i * 4u + b;
        var v = 0.0;
        if (at < luma_bytes) {
            v = 16.0 + 219.0 * dot(px(i32(at % dims.x), i32(at / dims.x)), K);
        } else {
            let c = at - luma_bytes;
            let x = c % dims.x;
            let uv = chroma(i32(x & 0xfffffffeu), i32(c / dims.x) * 2);
            v = select(uv.x, uv.y, (x & 1u) == 1u);
        }
        word = word | (u32(clamp(floor(v + 0.5), 0.0, 255.0)) << (8u * b));
    }
    bytes[i] = word;
}

@compute @workgroup_size(64)
fn bgra(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x + id.y * dims.w;
    if (i >= dims.z) { return; }
    let c = vec4<u32>(round(textureLoad(pic, vec2<i32>(i32(i % dims.x), i32(i / dims.x)), 0) * 255.0));
    bytes[i] = c.b | (c.g << 8u) | (c.r << 16u) | (c.a << 24u);
}
