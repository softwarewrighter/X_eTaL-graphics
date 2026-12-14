//! The open graphics: one GPU, the registries of its resources, and
//! what the last frame cost.

use graphics_core::{Backend, Error};
use graphics_ids::{IdError, Kind, Registry};
use graphics_instanced::{Instances, Rig};
use graphics_math::{Camera, Grid};
use graphics_metrics::FrameCounters;
use graphics_post::HDR;
use graphics_scenes::{LitMesh, Materials, Sprites, Triangle};
use graphics_stage::{Stage, Staging};
use graphics_wgpu::{FORMAT, Gpu, capabilities_of};

use crate::render::Target;

/// An error as the message X_eTaL sees.
pub(crate) fn text<E: ToString>(e: E) -> String {
    e.to_string()
}

/// A mesh: flat (clip space, unlit) or lit (seen through a camera).
pub(crate) enum Mesh {
    Flat(Triangle),
    Lit(LitMesh),
}

/// What the program has drawn so far, and what the last frame cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Metrics {
    /// Frames rendered since open.
    pub frames: u64,
    /// Draw calls in the last frame.
    pub draw_calls: u64,
    /// Bytes uploaded to the GPU in the last frame: the cameras, and
    /// instance rows written since the frame before.
    pub bytes_uploaded: u64,
    /// Resources live now (targets, meshes, grids, sprites, sets of
    /// instances, cameras).
    pub live: u64,
}

pub struct Graphics {
    pub(crate) gpu: Gpu,
    pub(crate) materials: Materials,
    pub(crate) targets: Registry<Target>,
    pub(crate) meshes: Registry<Mesh>,
    pub(crate) grids: Registry<(Grid, LitMesh)>,
    pub(crate) sprites: Registry<Sprites>,
    pub(crate) instances: Registry<Instances>,
    pub(crate) trees: Registry<Rig>,
    pub(crate) cameras: Registry<Camera>,
    /// Lights, skies and sprays.
    pub(crate) stage: Stage,
    pub(crate) frames: u64,
    pub(crate) last: FrameCounters,
    /// Bytes written since the last frame, counted in the next.
    pub(crate) pending: u64,
}

impl Graphics {
    /// Open the GPU of `backend` (a name as `xetal-gfx --backend`
    /// takes; "auto" is the platform's primary).
    pub fn open(backend: &str) -> Result<Graphics, Error> {
        let gpu = Gpu::new(backend.parse::<Backend>()?)?;
        let materials = Materials::new(&gpu.device, &gpu.queue);
        let stage = Stage::new(&gpu.device, FORMAT);
        Ok(Graphics {
            gpu,
            materials,
            targets: Registry::new(Kind::Window),
            meshes: Registry::new(Kind::Mesh),
            grids: Registry::new(Kind::Grid),
            sprites: Registry::new(Kind::Sprites),
            instances: Registry::new(Kind::Instances),
            trees: Registry::new(Kind::Tree),
            cameras: Registry::new(Kind::Camera),
            stage,
            frames: 0,
            last: FrameCounters::default(),
            pending: 0,
        })
    }

    /// The backend's name (metal, vulkan, ...).
    pub fn backend(&self) -> &'static str {
        self.gpu.backend().name()
    }

    /// The optional features the adapter has, by name.
    pub fn capabilities(&self) -> Vec<String> {
        let caps = capabilities_of(&self.gpu.adapter);
        caps.features.iter().map(|f| f.name().to_string()).collect()
    }

    pub fn metrics(&self) -> Metrics {
        let live = self.targets.len()
            + self.meshes.len()
            + self.grids.len()
            + self.sprites.len()
            + self.instances.len()
            + self.trees.len()
            + self.cameras.len();
        Metrics {
            frames: self.frames,
            draw_calls: u64::from(self.last.draw_calls),
            bytes_uploaded: self.last.bytes_uploaded,
            live: live as u64,
        }
    }

    /// The lights, skies and sprays, with the GPU they are made on:
    /// make and change them (graphics-stage's Staging).
    pub fn staging(&mut self) -> Staging<'_> {
        Staging {
            gpu: (&self.gpu.device, &self.gpu.queue, HDR),
            stage: &mut self.stage,
        }
    }

    /// Free the resource `id` names; the id is refused from now on.
    pub fn release(&mut self, id: i64) -> Result<(), String> {
        let gone = match Kind::of(id) {
            None => Err(IdError::NotAnId(id)),
            Some(Kind::Window) => self.targets.release(id).map(drop),
            Some(Kind::Mesh) => self.meshes.release(id).map(drop),
            Some(Kind::Grid) => self.grids.release(id).map(drop),
            Some(Kind::Sprites) => self.sprites.release(id).map(drop),
            Some(Kind::Camera) => self.cameras.release(id).map(drop),
            Some(Kind::Instances) => self.instances.release(id).map(drop),
            Some(Kind::Tree) => self.trees.release(id).map(drop),
            Some(Kind::Lights | Kind::Sky | Kind::Spray) => {
                self.stage.release(id).unwrap_or(Err(IdError::Unknown(id)))
            }
            Some(Kind::Texture) => Err(IdError::Unknown(id)),
        };
        gone.map_err(|e| e.to_string())
    }
}
