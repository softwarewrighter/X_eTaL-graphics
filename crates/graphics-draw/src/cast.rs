//! A frame's shadows: what of its things casts them, drawn into the
//! maps of its lights before the frame's pass.

use graphics_lights::{Caster, Lights};
use graphics_metrics::FrameCounters;
use graphics_shadows::Shadows;

use crate::Item;

/// What of `items` casts shadows: the opaque lit meshes, grids and
/// sets (sprites, skies, sprays and translucent things do not).
pub fn casters<'a>(items: &'a [Item<'_>]) -> Vec<Caster<'a>> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Lit(mesh, _) => mesh.caster(),
            Item::Instances(set, _) => set.caster(),
            _ => None,
        })
        .collect()
}

/// Draw `items`' shadows into `lights`' maps (their uniforms and the
/// lights already updated for the frame): the draws; nothing when
/// nothing casts or no light has maps.
pub fn cast(
    shadows: &Shadows,
    encoder: &mut wgpu::CommandEncoder,
    lights: &Lights,
    items: &[Item<'_>],
) -> FrameCounters {
    shadows.cast(encoder, &lights.maps, &casters(items))
}
