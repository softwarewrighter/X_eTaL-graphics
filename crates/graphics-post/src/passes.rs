//! One post pass (a triangle over its target), and the bloom's passes.

use crate::attachments::Attachments;
use crate::post::Post;

/// Draw `pipeline` with `group` over all of `target` (cleared first).
pub(crate) fn pass(
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    (pipeline, group): (&wgpu::RenderPipeline, &wgpu::BindGroup),
) {
    draw(
        encoder,
        target,
        (pipeline, group),
        wgpu::LoadOp::Clear(wgpu::Color::BLACK),
    );
}

fn draw(
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    (pipeline, group): (&wgpu::RenderPipeline, &wgpu::BindGroup),
    load: wgpu::LoadOp<wgpu::Color>,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("post pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}

/// The bloom of `drawn`: halved level by level, then each level spread
/// over and added to the one above; the passes it took.
pub(crate) fn bloom(post: &Post, encoder: &mut wgpu::CommandEncoder, drawn: &Attachments) -> u32 {
    let count = drawn.levels.len();
    for k in 0..count {
        pass(encoder, &drawn.levels[k], (&post.down, &drawn.down[k]));
    }
    for k in (1..count).rev() {
        let target = &drawn.levels[k - 1];
        draw(
            encoder,
            target,
            (&post.up, &drawn.up[k]),
            wgpu::LoadOp::Load,
        );
    }
    (2 * count - 1) as u32
}
