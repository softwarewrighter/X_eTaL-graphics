//! Drawing the casters into every layer of the maps.

use graphics_lights::{Caster, ShadowMaps};
use graphics_metrics::FrameCounters;

use crate::pipelines::pipelines;

pub struct Shadows {
    pipelines: [wgpu::RenderPipeline; 3],
}

impl Shadows {
    pub fn new(device: &wgpu::Device) -> Self {
        Shadows {
            pipelines: pipelines(device),
        }
    }

    /// A pass a layer of `maps`, each drawing every one of `casters`
    /// (their uniforms already sent for the frame): the draws.
    pub fn cast(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        maps: &ShadowMaps,
        casters: &[Caster<'_>],
    ) -> FrameCounters {
        let mut draws = 0;
        for (view, group, offset) in maps.layers() {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_bind_group(1, group, &[offset]);
            for c in casters {
                self.draw(&mut pass, c);
                draws += 1;
            }
        }
        FrameCounters {
            draw_calls: draws,
            bytes_uploaded: 0,
        }
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, c: &Caster<'_>) {
        let kind = c.rows.map_or(0, |(_, full, _)| 1 + usize::from(full));
        pass.set_pipeline(&self.pipelines[kind]);
        pass.set_bind_group(0, c.group, &[]);
        pass.set_vertex_buffer(0, c.vertices.slice(..));
        let instances = match c.rows {
            Some((rows, _, count)) => {
                pass.set_vertex_buffer(1, rows.slice(..));
                count
            }
            None => 1,
        };
        pass.set_index_buffer(c.indices.0.slice(..), c.indices.1);
        pass.draw_indexed(0..c.index_count, 0, 0..instances);
    }
}
