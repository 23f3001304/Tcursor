use super::tests::all_functions;
use super::*;
use crate::export::gpu::device::shared_device;
use wgpu::*;

const NAMES: [&str; 3] = ["x", "t", "i"];
const POINTS: usize = 24;

fn point(i: usize) -> [f32; 3] {
    let i = i as f32;
    [i * 0.37 - 3.1, i * 0.11 - 0.6, (i * 0.7).floor()]
}

// The same values worked out by the graphics card, one after the other for every formula.
fn drawn(all: &[Formula]) -> Option<Vec<f32>> {
    let (device, queue) = shared_device()?;
    let mut code = help();
    let mut calls = String::new();
    for (i, f) in all.iter().enumerate() {
        code += &f.wgsl(&format!("own_{i}"), &NAMES);
        calls += &format!("  out[{i}u * {POINTS}u + id.x] = own_{i}(p.x, p.y, p.z);\n");
    }
    code += "@group(0) @binding(0) var<storage, read_write> out: array<f32>;\n";
    code += &format!(
        "@compute @workgroup_size({POINTS}) fn main(@builtin(global_invocation_id) id: vec3u) {{\n  \
         let n = f32(id.x); let p = vec3f(n * 0.37 - 3.1, n * 0.11 - 0.6, floor(n * 0.7));\n{calls}}}\n"
    );
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(code.into()),
    });
    let pipe = device.create_compute_pipeline(&ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: "main",
        compilation_options: Default::default(),
        cache: None,
    });
    let size = (all.len() * POINTS * 4) as u64;
    let buffer = |usage| {
        device.create_buffer(&BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let out = buffer(BufferUsages::STORAGE | BufferUsages::COPY_SRC);
    let back = buffer(BufferUsages::MAP_READ | BufferUsages::COPY_DST);
    let group = device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout: &pipe.get_bind_group_layout(0),
        entries: &[BindGroupEntry {
            binding: 0,
            resource: out.as_entire_binding(),
        }],
    });
    let mut work = device.create_command_encoder(&Default::default());
    {
        let mut pass = work.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    work.copy_buffer_to_buffer(&out, 0, &back, 0, size);
    queue.submit([work.finish()]);
    back.slice(..)
        .map_async(MapMode::Read, |r| r.expect("the values can be read"));
    device.poll(Maintain::Wait);
    let bytes = back.slice(..).get_mapped_range().to_vec();
    let four = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    Some(bytes.chunks_exact(4).map(four).collect())
}

// A letter is moved by the one and coloured by the other, so both must mean the same.
#[test]
fn the_graphics_card_works_out_the_same() {
    let mut texts = all_functions();
    texts.push("a = fbm(x * 3, t * 3); b = noise(a * 9, i); if(b > 0.5, a, b * 2)".into());
    texts.push("0 - x + spring(t) * (i % 3)".into());
    let read = |t: &String| Formula::read(t, &NAMES).unwrap();
    let all: Vec<Formula> = texts.iter().map(read).collect();
    let Some(got) = drawn(&all) else {
        eprintln!("no graphics card, nothing compared");
        return;
    };
    for (i, f) in all.iter().enumerate() {
        for p in 0..POINTS {
            let (mine, its) = (f.eval(&point(p)), got[i * POINTS + p]);
            let far = (mine - its).abs() / mine.abs().max(1.0);
            assert!(
                far < 2e-3,
                "{} at {:?}: {mine} and {its}",
                texts[i],
                point(p)
            );
        }
    }
}
