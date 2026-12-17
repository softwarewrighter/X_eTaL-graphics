//! Skinning on the GPU (graphics-skinning) against the CPU reference
//! (graphics-skin): the skinned tube (tests/fixtures/skinned) bent at
//! two joints, every posed vertex read back and compared.

use std::path::Path;

use glam::Mat4;
use graphics_core::{Backend, Error};
use graphics_math::Vertex;
use graphics_skinning::Skinning;
use graphics_tree::Tree;
use graphics_wgpu::Gpu;

/// The backend under test (XETAL_GFX_BACKEND, else the platform's
/// primary), as tests/common's, which also holds the goldens.
fn gpu() -> Option<Gpu> {
    let backend = match std::env::var("XETAL_GFX_BACKEND") {
        Ok(name) => name.parse().unwrap_or_else(|e| panic!("{e}")),
        Err(_) => Backend::Auto,
    };
    match Gpu::new(backend) {
        Ok(g) => Some(g),
        Err(Error::NoAdapter(b)) => {
            eprintln!("SKIP: no {b} adapter on this host");
            None
        }
        Err(e) => panic!("cannot open the GPU: {e}"),
    }
}

/// `buffer`'s bytes as vertices, read back.
fn read(gpu: &Gpu, buffer: &wgpu::Buffer) -> Vec<Vertex> {
    let size = buffer.size();
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("skin readback"),
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(buffer, 0, &staging, 0, size);
    gpu.queue.submit([encoder.finish()]);
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let bytes = staging.slice(..).get_mapped_range().unwrap().to_vec();
    bytemuck::cast_slice(&bytes).to_vec()
}

/// A local row at x y z turned `degrees` about z.
fn row(y: f64, degrees: f64) -> [f64; 13] {
    let half = degrees.to_radians() / 2.0;
    [
        0.0,
        y,
        0.0,
        0.0,
        0.0,
        half.sin(),
        half.cos(),
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
        1.0,
    ]
}

#[test]
fn the_gpu_skins_the_tube_as_the_cpu_does() {
    let Some(gpu) = gpu() else { return };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/skinned/tube.glb");
    let model = graphics_gltf::load(&path).unwrap();
    let (mesh, skin) = (&model.meshes[0], &model.skins[0]);
    let influences = mesh.influences.as_ref().unwrap();
    let parents: Vec<i64> = model.nodes.iter().map(|n| n.parent).collect();
    let rest: Vec<f64> = model
        .nodes
        .iter()
        .flat_map(|n| n.rest.map(f64::from))
        .collect();
    let tree = Tree::new(&parents, &rest, &[]).unwrap();
    // the tube's node, the base, the bend and the tip turned 40 degrees
    let pose = [
        row(0.0, 0.0),
        row(0.0, 10.0),
        row(0.4, 40.0),
        row(0.4, 40.0),
    ]
    .concat();
    let matrices = skin.matrices(&tree.posed(&pose).unwrap().world).unwrap();
    let skinning = Skinning::new(&gpu.device, (&mesh.vertices, influences), 3).unwrap();
    // at rest until posed
    assert_eq!(read(&gpu, &skinning.posed), mesh.vertices);
    assert_eq!(skinning.pose(&gpu.queue, &matrices).unwrap(), 3 * 64);
    let on_gpu = read(&gpu, &skinning.posed);
    let on_cpu = graphics_skin::skinned(&mesh.vertices, influences, &matrices);
    assert_eq!(on_gpu.len(), on_cpu.len());
    for (k, (g, c)) in on_gpu.iter().zip(&on_cpu).enumerate() {
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        assert!(near(&g.position, &c.position), "vertex {k}: {g:?} {c:?}");
        assert!(near(&g.normal, &c.normal), "vertex {k}: {g:?} {c:?}");
        assert!(near(&g.tangent, &c.tangent), "vertex {k}: {g:?} {c:?}");
        assert_eq!((g.color, g.uv, g.layer), (c.color, c.uv, c.layer));
    }
    // the tip went around: its top is no longer straight up
    let top = on_gpu
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MIN, f32::max);
    assert!(top < 1.1, "{top}");
}

#[test]
fn a_wrong_pose_or_mesh_is_an_error_with_a_message() {
    let Some(gpu) = gpu() else { return };
    let v = [Vertex {
        position: [0.0; 3],
        normal: [0.0, 1.0, 0.0],
        color: [1.0; 3],
        uv: [0.0; 2],
        layer: 0,
        tangent: [0.0; 4],
    }];
    let one = graphics_skin::Influence::new([0; 4], [1.0, 0.0, 0.0, 0.0]).unwrap();
    let skinning = Skinning::new(&gpu.device, (&v, &[one]), 2).unwrap();
    assert_eq!(
        skinning.pose(&gpu.queue, &[Mat4::IDENTITY]).unwrap_err(),
        "skinning: 1 joint matrices for a skin of 2"
    );
    let none = Skinning::new(&gpu.device, (&[], &[]), 2).err().unwrap();
    assert!(none.contains("0 vertices"), "{none}");
    let short = Skinning::new(&gpu.device, (&v, &[]), 2).err().unwrap();
    assert!(short.contains("0 influences"), "{short}");
}
