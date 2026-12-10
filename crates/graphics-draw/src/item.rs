//! A thing a frame draws, and the order a frame's things are drawn in.

use graphics_instanced::{Instances, Rig};
use graphics_math::{CameraUniforms, Surface, draw_order};
use graphics_metrics::FrameCounters;
use graphics_scenes::{Filter, LitMesh, Sprites, Triangle};

/// One thing a frame draws.
pub enum Item<'a> {
    Flat(&'a Triangle),
    /// A lit mesh or a grid, named for messages.
    Lit(&'a LitMesh, &'static str),
    Sprites(&'a Sprites),
    /// A set of instances, or one of a tree's, named for messages.
    Instances(&'a Instances, &'static str),
}

impl<'a> Item<'a> {
    /// A tree's sets, each an item of its own.
    pub fn tree(rig: &'a Rig) -> Vec<Item<'a>> {
        rig.sets
            .iter()
            .map(|s| Item::Instances(s, "tree"))
            .collect()
    }

    /// What it is, if it needs a camera (every lit thing does).
    pub fn needs_camera(&self) -> Option<&'static str> {
        match self {
            Item::Flat(_) => None,
            Item::Lit(_, what) => Some(what),
            Item::Sprites(_) => Some("sprites item"),
            Item::Instances(_, what) => Some(what),
        }
    }

    /// Upload what it needs for `camera` (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        match self {
            Item::Flat(_) => FrameCounters::default(),
            Item::Lit(mesh, _) => mesh.update(queue, camera),
            Item::Sprites(s) => s.update(queue, camera),
            Item::Instances(i, _) => i.update(queue, camera),
        }
    }

    /// Whether it is translucent, and its center (where it is sorted from).
    fn sorting(&self) -> (bool, [f32; 3]) {
        let of = |s: &Surface, c: [f32; 3]| (s.translucent(), c);
        match self {
            Item::Lit(mesh, _) => of(&mesh.surface, mesh.center),
            Item::Instances(i, _) => of(&i.surface, i.center),
            Item::Flat(_) | Item::Sprites(_) => (false, [0.0; 3]),
        }
    }

    /// Record it into an open pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        match self {
            Item::Flat(flat) => flat.draw(pass),
            Item::Lit(mesh, _) => mesh.draw(pass, filter),
            Item::Sprites(s) => s.draw(pass, filter),
            Item::Instances(i, _) => i.draw(pass, filter),
        }
    }
}

/// `items` in the order to draw them, seen from `eye`: the opaque ones
/// as given, then the translucent ones the farthest first.
pub fn ordered<'b, 'a>(items: &'b [Item<'a>], eye: [f32; 3]) -> Vec<&'b Item<'a>> {
    let keys: Vec<(bool, [f32; 3])> = items.iter().map(Item::sorting).collect();
    draw_order(&keys, eye)
        .into_iter()
        .map(|k| &items[k])
        .collect()
}
