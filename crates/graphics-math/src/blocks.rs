//! Levels made of axis-aligned blocks (a floor, pillars, walls), built
//! into one mesh: the walk scene's level.

use glam::Vec3;

use crate::mesh::{FACES, Vertex, push_face};

/// An axis-aligned box of one color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub center: Vec3,
    /// Half its size along each axis.
    pub half: Vec3,
    pub color: [f32; 3],
}

impl Block {
    pub fn new(center: Vec3, half: Vec3, color: [f32; 3]) -> Self {
        Block {
            center,
            half,
            color,
        }
    }

    /// Whether `p` is inside the block (its surface included).
    pub fn contains(&self, p: Vec3) -> bool {
        ((p - self.center).abs() - self.half).max_element() <= 0.0
    }
}

/// Every block as one mesh: 24 vertices and 36 indices a block.
pub fn blocks_mesh(blocks: &[Block]) -> (Vec<Vertex>, Vec<u16>) {
    let mut mesh = (
        Vec::with_capacity(24 * blocks.len()),
        Vec::with_capacity(36 * blocks.len()),
    );
    for b in blocks {
        for (normal, _) in FACES {
            push_face(&mut mesh, (b.center, b.half), normal, b.color);
        }
    }
    mesh
}

const FLOOR: [f32; 3] = [0.28, 0.27, 0.25];
const STONE: [f32; 3] = [0.62, 0.58, 0.50];
const BRICK: [f32; 3] = [0.66, 0.34, 0.26];
const SLATE: [f32; 3] = [0.30, 0.40, 0.52];

/// The walk scene: a 30 by 30 floor whose top is at height 0, a ring
/// of eight pillars around the center, a low wall with a gap to the
/// north, and a few crates to walk around. An original layout.
pub fn walk_blocks() -> Vec<Block> {
    let b = |x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32, c| {
        Block::new(Vec3::new(x, y, z), Vec3::new(hx, hy, hz), c)
    };
    let mut blocks = vec![b(0.0, -0.25, 0.0, 15.0, 0.25, 15.0, FLOOR)];
    for i in 0..8 {
        let a = (i as f32 * 45.0 + 22.5).to_radians();
        let (x, z) = (a.sin() * 4.5, -a.cos() * 4.5);
        blocks.push(b(x, 1.5, z, 0.35, 1.5, 0.35, STONE));
    }
    blocks.push(b(-5.5, 0.75, -10.0, 4.0, 0.75, 0.4, BRICK));
    blocks.push(b(5.5, 0.75, -10.0, 4.0, 0.75, 0.4, BRICK));
    blocks.push(b(-9.0, 0.5, 3.0, 0.5, 0.5, 0.5, SLATE));
    blocks.push(b(-8.2, 0.4, 4.1, 0.4, 0.4, 0.4, SLATE));
    blocks.push(b(8.5, 0.6, -2.0, 0.6, 0.6, 0.6, SLATE));
    blocks.push(b(0.0, 0.3, 0.0, 1.0, 0.3, 1.0, STONE));
    blocks
}
