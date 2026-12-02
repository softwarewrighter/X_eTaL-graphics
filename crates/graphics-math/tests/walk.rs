//! The walk scene's level: a floor and blocks, one mesh.

use glam::Vec3;
use graphics_math::{Block, FirstPerson, blocks_mesh, walk_blocks};

#[test]
fn a_block_mesh_has_24_vertices_and_36_indices_per_block() {
    let blocks = walk_blocks();
    let (vertices, indices) = blocks_mesh(&blocks);
    assert_eq!(vertices.len(), 24 * blocks.len());
    assert_eq!(indices.len(), 36 * blocks.len());
    assert!(indices.iter().all(|&i| (i as usize) < vertices.len()));
}

#[test]
fn every_vertex_lies_on_its_block_with_a_unit_normal() {
    let block = Block::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.5, 1.0, 2.0), [0.5; 3]);
    let (vertices, _) = blocks_mesh(&[block]);
    for v in &vertices {
        let p = Vec3::from(v.position) - block.center;
        let n = Vec3::from(v.normal);
        assert!((n.length() - 1.0).abs() < 1e-6);
        assert!((p.dot(n) - block.half.dot(n.abs())).abs() < 1e-5, "{p} {n}");
        assert_eq!(v.color, [0.5; 3]);
    }
}

#[test]
fn the_floor_top_is_at_height_0_and_the_level_is_bounded() {
    let blocks = walk_blocks();
    let floor = blocks[0];
    assert!((floor.center.y + floor.half.y).abs() < 1e-6);
    assert!(blocks.len() >= 10, "a level worth walking through");
    for b in &blocks {
        let far = (b.center.abs() + b.half).max_element();
        assert!(far <= 20.0, "block out of the level: {b:?}");
    }
}

#[test]
fn the_start_camera_is_at_eye_height_and_inside_no_block() {
    let start = FirstPerson::default();
    assert!((start.position.y - 1.6).abs() < 1e-6);
    assert!(walk_blocks().iter().all(|b| !b.contains(start.position)));
    let ahead = start.position + start.forward() * 3.0;
    assert!(
        walk_blocks().iter().all(|b| !b.contains(ahead)),
        "room to walk"
    );
}
