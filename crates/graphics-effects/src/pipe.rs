//! What the sky and the sprays share: their pipeline, and the camera
//! seen as world to clip (a camera's model taken out).

use glam::Mat4;
use graphics_camera::CameraUniforms;
use graphics_scenes::depth_state;

/// How a pipeline meets depth and what is behind.
pub(crate) struct Meets {
    /// Tested against depth (else drawn everywhere).
    pub depth: bool,
    /// Added to what is behind (else replacing it).
    pub add: bool,
}

/// A pipeline of `source` (vs_main, fs_main) for `format`, its rows
/// laid out as `buffers`, never writing depth.
pub(crate) fn pipeline(
    (device, format): (&wgpu::Device, wgpu::TextureFormat),
    (label, source): (&str, &str),
    buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
    meets: Meets,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    let blend = wgpu::BlendState {
        color: add,
        alpha: add,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers,
        },
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            depth_write_enabled: Some(false),
            ..depth_state(meets.depth)
        }),
        multisample: graphics_targets::multisample(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                blend: meets.add.then_some(blend),
                ..format.into()
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// `camera` as world to clip: its model taken out of its
/// model-view-projection (a model the cube's view turns).
pub(crate) fn world_to_clip(camera: &CameraUniforms) -> Mat4 {
    let model = Mat4::from_cols_array_2d(&camera.model);
    Mat4::from_cols_array_2d(&camera.mvp) * model.inverse()
}

/// A uniform buffer holding `bytes`, and its bind group as group 0 of
/// `pipeline`.
pub(crate) fn uniform(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    bytes: &[u8],
) -> (wgpu::Buffer, wgpu::BindGroup) {
    use wgpu::util::DeviceExt;
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("effect"),
        contents: bytes,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("effect"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (buffer, group)
}
