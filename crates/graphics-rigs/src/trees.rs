//! The trees of an open graphics, seen with the GPU they are made on:
//! loading one from a GLB, finding a node by name, reading the rows a
//! pose by rows starts from.

use std::path::Path;

use graphics_ids::Registry;
use graphics_instanced::Rig;
use graphics_scenes::Materials;

use crate::rig_from;

pub struct Trees<'a> {
    pub gpu: (&'a wgpu::Device, &'a wgpu::Queue, wgpu::TextureFormat),
    pub materials: &'a Materials,
    pub rigs: &'a mut Registry<Rig>,
}

impl Trees<'_> {
    /// The GLB at `path` as a tree: its id.
    pub fn gltf(&mut self, path: &str) -> Result<i64, String> {
        let model = graphics_gltf::load(Path::new(path))?;
        let rig = rig_from(self.gpu, model, self.materials)?;
        self.rigs.insert(rig).map_err(|e| e.to_string())
    }

    /// The first node of tree `id` named `name`, counted from 1 (as
    /// parents are).
    pub fn node(&self, id: i64, name: &str) -> Result<i64, String> {
        let tree = self.rigs.get(id).map_err(|e| e.to_string())?.tree();
        match tree.node(name) {
            Some(k) => Ok(k as i64 + 1),
            None => Err(format!("tree {id} has no node named {name:?}")),
        }
    }

    /// Tree `id`'s rest rows (a local row a node, 13 Floats each).
    pub fn rest(&self, id: i64) -> Result<Vec<f64>, String> {
        Ok(self
            .rigs
            .get(id)
            .map_err(|e| e.to_string())?
            .tree()
            .rest_rows())
    }
}
