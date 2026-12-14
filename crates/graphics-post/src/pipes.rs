//! The post passes' pipelines: one triangle over the target, no depth,
//! one sample, its bind group laid out from the shader.

pub(crate) const OCCLUSION: &str = include_str!("../../../shaders/wgsl/occlusion.wgsl");
pub(crate) const BLOOM: &str = include_str!("../../../shaders/wgsl/bloom.wgsl");
pub(crate) const COMPOSITE: &str = include_str!("../../../shaders/wgsl/composite.wgsl");

/// The color format ambient occlusion is kept in.
pub(crate) const OCCLUDED: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

/// A pipeline of `source`'s vs_main and `fragment` into `format`, added
/// to what is there when `add`.
pub(crate) fn pipeline(
    device: &wgpu::Device,
    (label, source, fragment): (&str, &str, &str),
    format: wgpu::TextureFormat,
    add: bool,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let one = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                blend: add.then_some(wgpu::BlendState {
                    color: one,
                    alpha: one,
                }),
                ..format.into()
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Linear, clamped at the edges.
pub(crate) fn sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("post"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    })
}

/// A bind group of `resources` in order, as group 0 of `pipeline`.
pub(crate) fn group(
    device: &wgpu::Device,
    pipeline: &wgpu::RenderPipeline,
    resources: &[wgpu::BindingResource<'_>],
) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry> = resources
        .iter()
        .enumerate()
        .map(|(k, r)| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: r.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("post"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    })
}
