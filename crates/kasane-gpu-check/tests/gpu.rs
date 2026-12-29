//! Runs the WGSL of kasane as wgpu compute shaders (Vulkan) and compares every result with the `f64` of the same crate.
//!
//! WGSL bounds the accuracy of `pow` but does not fix its bits, and lets an implementation assume no NaN or infinity, so the
//! inputs are finite and the results are compared within a tolerance, the largest difference measured on Mesa lavapipe
//! rounded up (printed by each test). A tolerance is a measurement on one driver, not a bound for other GPUs.
//!
//! Each test prints the adapter. Run with `--release`.

use kasane::{Srgb8, f32 as single, f64 as double, wgsl};
use wgpu::util::DeviceExt;

const WORKGROUP: u32 = 64;
const MAX_GROUPS_X: u32 = 1024;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

fn gpu() -> Gpu {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
        .expect("no Vulkan adapter");
    let info = adapter.get_info();
    println!(
        "adapter: {:?}, {:?}, driver {:?} {:?}",
        info.name, info.device_type, info.driver, info.driver_info
    );
    let limits = wgpu::Limits {
        max_storage_buffer_binding_size: 1 << 27,
        max_buffer_size: 1 << 27,
        ..wgpu::Limits::default()
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: limits,
        ..Default::default()
    }))
    .expect("cannot create the device");
    Gpu { device, queue }
}

impl Gpu {
    /// Runs `body` once per item (`i` is the item; `f(k)` reads input word `k` as an f32, `u(k)`
    /// as a u32; `put(k, x)` and `putu(k, x)` write output word `k`) after the WGSL `library`.
    fn run(&self, library: &str, body: &str, input: &[u32], items: usize, out_words: usize) -> Vec<u32> {
        let source = format!(
            "{library}
@group(0) @binding(0) var<storage, read> input: array<u32>;
@group(0) @binding(1) var<storage, read_write> output: array<u32>;
fn f(k: u32) -> f32 {{ return bitcast<f32>(input[k]); }}
fn u(k: u32) -> u32 {{ return input[k]; }}
fn put(k: u32, x: f32) {{ output[k] = bitcast<u32>(x); }}
fn putu(k: u32, x: u32) {{ output[k] = x; }}
@compute @workgroup_size({WORKGROUP})
fn main(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {{
    let i = gid.y * groups.x * {WORKGROUP}u + gid.x;
    if i >= {items}u {{ return; }}
    {body}
}}
"
        );
        let device = &self.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            cache: None,
        });
        let bytes: Vec<u8> = input.iter().flat_map(|w| w.to_le_bytes()).collect();
        let input_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: &bytes,
            usage: wgpu::BufferUsages::STORAGE,
        });
        let size = (out_words * 4) as u64;
        let output_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let read_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: input_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output_buf.as_entire_binding(),
                },
            ],
        });
        let groups = u32::try_from(items).unwrap().div_ceil(WORKGROUP);
        let (gx, gy) = if groups <= MAX_GROUPS_X {
            (groups, 1)
        } else {
            (MAX_GROUPS_X, groups.div_ceil(MAX_GROUPS_X))
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.dispatch_workgroups(gx, gy, 1);
        }
        encoder.copy_buffer_to_buffer(&output_buf, 0, &read_buf, 0, size);
        self.queue.submit([encoder.finish()]);
        let slice = read_buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map failed"));
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll failed");
        slice
            .get_mapped_range()
            .expect("mapped")
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
            .collect()
    }
}

fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

// Measured on Mesa lavapipe and rounded up
const SCREEN_CURVE: f64 = 5e-7;

/// The curve of sRGB both ways, against the `f64` of the crate: every value of a channel and back, both sides of the two
/// ends of the straight part, and values outside 0 to 1.
#[test]
fn the_curve_of_srgb_agrees_with_the_rust() {
    let g = gpu();
    let mut x: Vec<f32> = (0..=255u8).map(|v| f32::from(v) / 255.0).collect();
    for end in [0.04045_f32, 0.003_130_8, 0.0, 1.0] {
        x.extend([end.next_down(), end, end.next_up()]);
    }
    x.extend([-1e30, -1.0, -0.055, -0.01, 1.5]);
    let out = g.run(
        &format!("{}\n{}", wgsl::SRGB_TO_LINEAR, wgsl::LINEAR_TO_SRGB),
        "let v = vec3(f(i)); let l = srgb_to_linear(v); put(3u*i, l.x); put(3u*i+1u, linear_to_srgb(v).y);
    put(3u*i+2u, linear_to_srgb(l).z);",
        &bits(&x),
        x.len(),
        x.len() * 3,
    );
    let (mut decode, mut encode) = (0.0f64, 0.0f64);
    for (k, (&v, got)) in x.iter().zip(out.chunks_exact(3)).enumerate() {
        let [linear, coded, back] = [got[0], got[1], got[2]].map(f32::from_bits);
        assert!(linear.is_finite() && coded.is_finite(), "not finite: {v:e}");
        let want = double::srgb_to_linear(v.into());
        decode = decode.max((f64::from(linear) - want).abs() / want.abs().max(1.0));
        encode = encode.max((f64::from(coded) - double::linear_to_srgb(v.into())).abs());
        if k < 256 {
            assert!(((back - v) * 255.0).abs() < 0.5, "{v} comes back as {back}");
        }
    }
    println!(
        "the curve of sRGB: {} values, largest difference decoding {decode:e}, encoding {encode:e}",
        x.len()
    );
    assert!(
        decode <= SCREEN_CURVE && encode <= SCREEN_CURVE,
        "beyond the tolerance: decoding {decode:e}, encoding {encode:e}"
    );
}

// Measured on Mesa lavapipe and rounded up
const SCREEN_OKLAB: f64 = 1e-6;
const SCREEN_LUMA: f64 = 5e-7;

/// The colours of the screen (every fifth value of each channel): `OKLab` and luma of the WGSL against the `f64` of
/// the crate. Back from `OKLab` it is the same colour of the screen.
#[test]
fn colors_of_the_screen_agree_with_the_rust() {
    let g = gpu();
    let steps = || (0..=255u8).step_by(5);
    let colors: Vec<Srgb8> = steps()
        .flat_map(|r| steps().flat_map(move |g| steps().map(move |b| Srgb8 { r, g, b })))
        .collect();
    let input: Vec<f32> = colors
        .iter()
        .map(|&c| single::LinearRgb::from(c))
        .flat_map(|c| [c.r, c.g, c.b])
        .collect();
    let out = g.run(
        &[wgsl::OKLAB, wgsl::FROM_OKLAB, wgsl::LUMA].join("\n"),
        "let c = vec3(f(3u*i), f(3u*i+1u), f(3u*i+2u)); let l = oklab(c); let d = from_oklab(l);
    put(7u*i, l.x); put(7u*i+1u, l.y); put(7u*i+2u, l.z); put(7u*i+3u, luma(c));
    put(7u*i+4u, d.x); put(7u*i+5u, d.y); put(7u*i+6u, d.z);",
        &bits(&input),
        colors.len(),
        colors.len() * 7,
    );
    let (mut oklab, mut luma, mut others) = (0.0f64, 0.0f64, 0);
    for (&color, got) in colors.iter().zip(out.chunks_exact(7)) {
        let got: Vec<f32> = got.iter().map(|&w| f32::from_bits(w)).collect();
        assert!(got.iter().all(|v| v.is_finite()), "not finite: {color:?}, {got:?}");
        let want = double::Oklab::from(color);
        for (&got, want) in got.iter().zip([want.l, want.a, want.b]) {
            oklab = oklab.max((f64::from(got) - want).abs());
        }
        luma = luma.max((f64::from(got[3]) - double::LinearRgb::from(color).luminance().0).abs());
        let back = single::LinearRgb {
            r: got[4],
            g: got[5],
            b: got[6],
        };
        others += usize::from(back.to_srgb8() != color);
    }
    println!(
        "colors of the screen: {}, largest difference of oklab {oklab:e}, of luma {luma:e}; {others} come back as another",
        colors.len()
    );
    assert!(
        oklab <= SCREEN_OKLAB && luma <= SCREEN_LUMA && others == 0,
        "beyond the tolerance: oklab {oklab:e}, luma {luma:e}, others {others}"
    );
}

// Measured on Mesa lavapipe and rounded up. Near a cone response of 0 the cube root enlarges the rounding of `f32`
const WIDE_OKLAB: f64 = 8e-6;
const WIDE_FROM_OKLAB: f64 = 3e-6;

/// Outside the gamut the WGSL clamps where the Rust does not (`SPEC.md`): a negative cone response, and a component of the
/// linear colour below 0, are 0.
#[test]
fn colors_outside_the_gamut_are_clamped() {
    // The matrices of Björn Ottosson (THIRD_PARTY_NOTICES.md): the crate does not show the cone responses
    let mul = |m: [[f64; 3]; 3], v: [f64; 3]| m.map(|r| r[0] * v[0] + r[1] * v[1] + r[2] * v[2]);
    let to_lms = [
        [0.412_221_470_8, 0.536_332_536_3, 0.051_445_992_9],
        [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
        [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
    ];
    let to_lab = [
        [0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8],
        [1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9],
        [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0],
    ];
    let g = gpu();
    // Every 32nd of each component: the linear colour from -0.25 to 1.25, `OKLab` from (0, -0.375, -0.375) to
    // (1, 0.375, 0.375)
    let steps = || (0..=32u8).map(|v| f32::from(v) / 32.0);
    let input: Vec<f32> = steps()
        .flat_map(|x| steps().flat_map(move |y| steps().flat_map(move |z| [x, y, z])))
        .collect();
    let items = input.len() / 3;
    let source = [wgsl::OKLAB, wgsl::FROM_OKLAB].join("\n");
    let body = "let v = vec3(f(3u*i), f(3u*i+1u), f(3u*i+2u));
    let l = oklab(v * 1.5 - 0.25); put(6u*i, l.x); put(6u*i+1u, l.y); put(6u*i+2u, l.z);
    let c = from_oklab(vec3(v.x, v.y * 0.75 - 0.375, v.z * 0.75 - 0.375));
    put(6u*i+3u, c.x); put(6u*i+4u, c.y); put(6u*i+5u, c.z);";
    let out = g.run(&source, body, &bits(&input), items, items * 6);
    let (mut there, mut back, mut dark, mut below) = (0.0f64, 0.0f64, 0, 0);
    for (v, got) in input.chunks_exact(3).zip(out.chunks_exact(6)) {
        let got: Vec<f64> = got.iter().map(|&w| f32::from_bits(w).into()).collect();
        assert!(got.iter().all(|v| v.is_finite()), "not finite: {v:?}, {got:?}");
        let v = [v[0], v[1], v[2]].map(f64::from);
        let lms = mul(to_lms, v.map(|v| v * 1.5 - 0.25));
        dark += usize::from(lms.iter().any(|&v| v < 0.0));
        for (got, want) in got.iter().zip(mul(to_lab, lms.map(|v| v.max(0.0).cbrt()))) {
            there = there.max((got - want).abs());
        }
        let want = double::LinearRgb::from(double::Oklab {
            l: v[0],
            a: v[1] * 0.75 - 0.375,
            b: v[2] * 0.75 - 0.375,
        });
        let want = [want.r, want.g, want.b];
        below += usize::from(want.iter().any(|&v| v < 0.0));
        for (got, want) in got[3..].iter().zip(want) {
            back = back.max((got - want.max(0.0)).abs());
        }
    }
    println!(
        "outside the gamut: {items} values each way, {dark} with a negative cone response, {below} with a component below 0; \
         largest difference of oklab {there:e}, of from_oklab {back:e}"
    );
    assert!(dark > 0 && below > 0);
    assert!(
        there <= WIDE_OKLAB && back <= WIDE_FROM_OKLAB,
        "beyond the tolerance: clamped oklab {there:e}, from_oklab {back:e}"
    );
}
