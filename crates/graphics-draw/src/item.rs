//! A thing a frame draws, and the order a frame's things are drawn in.

use graphics_effects::{Sky, Spray};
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
    /// Drawn first, behind everything.
    Sky(&'a Sky),
    /// Drawn last, added to what is behind.
    Spray(&'a Spray),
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
            Item::Sky(_) => Some("sky"),
            Item::Spray(_) => Some("spray"),
        }
    }

    /// Upload what it needs for `camera` (before the pass).
    pub fn update(&self, queue: &wgpu::Queue, camera: &CameraUniforms) -> FrameCounters {
        match self {
            Item::Flat(_) => FrameCounters::default(),
            Item::Lit(mesh, _) => mesh.update(queue, camera),
            Item::Sprites(s) => s.update(queue, camera),
            Item::Instances(i, _) => i.update(queue, camera),
            Item::Sky(sky) => sky.update(queue, camera),
            Item::Spray(spray) => spray.update(queue, camera),
        }
    }

    /// When it is drawn (0 the sky, 1 the rest, 2 sprays); whether it
    /// is translucent, and its center (where it is sorted from).
    fn sorting(&self) -> (u8, bool, [f32; 3]) {
        let of = |s: &Surface, c: [f32; 3]| (1, s.translucent(), c);
        match self {
            Item::Lit(mesh, _) => of(&mesh.surface, mesh.center),
            Item::Instances(i, _) => of(&i.surface, i.center),
            Item::Flat(_) | Item::Sprites(_) => (1, false, [0.0; 3]),
            Item::Sky(_) => (0, false, [0.0; 3]),
            Item::Spray(_) => (2, false, [0.0; 3]),
        }
    }

    /// Record it into an open pass.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, filter: Filter) -> FrameCounters {
        match self {
            Item::Flat(flat) => flat.draw(pass),
            Item::Lit(mesh, _) => mesh.draw(pass, filter),
            Item::Sprites(s) => s.draw(pass, filter),
            Item::Instances(i, _) => i.draw(pass, filter),
            Item::Sky(sky) => sky.draw(pass),
            Item::Spray(spray) => spray.draw(pass),
        }
    }
}

/// `items` in the order to draw them, seen from `eye`: skies, the
/// opaque ones as given, the translucent ones the farthest first, then
/// sprays.
pub fn ordered<'b, 'a>(items: &'b [Item<'a>], eye: [f32; 3]) -> Vec<&'b Item<'a>> {
    let keys: Vec<(u8, bool, [f32; 3])> = items.iter().map(Item::sorting).collect();
    let keys = &keys;
    let at = |when: u8| (0..items.len()).filter(move |&k| keys[k].0 == when);
    let middle: Vec<usize> = at(1).collect();
    let sorted: Vec<(bool, [f32; 3])> = middle.iter().map(|&k| (keys[k].1, keys[k].2)).collect();
    at(0)
        .chain(draw_order(&sorted, eye).into_iter().map(|k| middle[k]))
        .chain(at(2))
        .map(|k| &items[k])
        .collect()
}

/// Upload what each of `items` needs for `camera` (before the pass):
/// the bytes sent, or an error naming one that needs a camera when
/// there is none.
pub fn update_all(
    items: &[Item<'_>],
    queue: &wgpu::Queue,
    camera: Option<&CameraUniforms>,
) -> Result<u64, String> {
    let mut sent = 0;
    for item in items {
        let Some(what) = item.needs_camera() else {
            continue;
        };
        let u = camera.ok_or_else(|| format!("a {what} needs a camera (camera id 0 is none)"))?;
        sent += item.update(queue, u).bytes_uploaded;
    }
    Ok(sent)
}
