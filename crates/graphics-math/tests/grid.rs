//! Grid levels: cells of open floor or walls, built into one mesh, read
//! from a map text, and walls the camera cannot walk into.

use glam::Vec3;
use graphics_math::{CELL, FirstPerson, Grid, Material, WALL_HEIGHT, grid_mesh};

const ROOM: [u8; 9] = [B, B, B, B, O, B, B, B, B];

const O: u8 = 0;
const B: u8 = Material::Brick as u8;

fn quads(grid: &Grid) -> usize {
    let (vertices, indices) = grid_mesh(grid).unwrap();
    assert_eq!(vertices.len() % 4, 0);
    assert_eq!(indices.len(), vertices.len() / 4 * 6);
    vertices.len() / 4
}

#[test]
fn bad_grids_are_errors_not_panics() {
    assert!(Grid::new(0, 3, vec![]).unwrap_err().contains("size"));
    assert!(Grid::new(2, 2, vec![O; 3]).unwrap_err().contains("4 cells"));
    assert!(Grid::new(1, 1, vec![9]).unwrap_err().contains("code 9"));
}

#[test]
fn only_wall_faces_toward_open_cells_are_built() {
    // one open cell walled in: 4 wall faces, a floor and a ceiling
    let room = Grid::new(3, 3, vec![B, B, B, B, O, B, B, B, B]).unwrap();
    assert_eq!(quads(&room), 6);
    // two open cells side by side: 6 wall faces, 2 floors, 2 ceilings
    let hall = Grid::new(4, 3, [vec![B; 4], vec![B, O, O, B], vec![B; 4]].concat()).unwrap();
    assert_eq!(quads(&hall), 10);
    // an open cell at the edge: the outside is not drawn
    assert_eq!(quads(&Grid::new(1, 1, vec![O]).unwrap()), 2);
}

#[test]
fn faces_point_into_open_cells_and_floor_and_ceiling_bound_the_room() {
    let room = Grid::new(3, 3, vec![B, B, B, B, O, B, B, B, B]).unwrap();
    let (vertices, _) = grid_mesh(&room).unwrap();
    let center = Vec3::new(1.5 * CELL, WALL_HEIGHT / 2.0, 1.5 * CELL);
    for v in &vertices {
        let p = Vec3::from(v.position);
        let n = Vec3::from(v.normal);
        assert!((center - p).dot(n) > 0.0, "a face looking away: {v:?}");
        assert!(p.y >= 0.0 && p.y <= WALL_HEIGHT);
        if n.y == 0.0 {
            assert_eq!(v.layer, Material::Brick as u32);
        }
    }
}

#[test]
fn outside_the_grid_is_wall() {
    let g = Grid::new(1, 1, vec![O]).unwrap();
    assert!(!g.is_wall(0, 0));
    assert!(g.is_wall(-1, 0) && g.is_wall(1, 0) && g.is_wall(0, 5));
}

#[test]
fn walls_stop_the_camera_and_it_slides_along_them() {
    // a corridor along x: open cells (1..=3, 1), walls around
    let rows = [vec![B; 5], vec![B, O, O, O, B], vec![B; 5]].concat();
    let g = Grid::new(5, 3, rows).unwrap();
    let r = 0.3;
    let at = Vec3::new(2.5 * CELL, 1.6, 1.5 * CELL);
    // straight into the north wall: stops short of it by the radius
    let north = g.slide(at, Vec3::new(0.0, 0.0, -5.0), r);
    assert!((north.z - (CELL + r)).abs() < 1e-4, "{north}");
    // diagonally: blocked north, still moving east
    let diagonal = g.slide(at, Vec3::new(0.5, 0.0, -5.0), r);
    assert!((diagonal.x - (at.x + 0.5)).abs() < 1e-4, "{diagonal}");
    // in the open: the whole way
    let east = g.slide(at, Vec3::new(1.0, 0.0, 0.0), r);
    assert!((east - (at + Vec3::X)).length() < 1e-4);
    let _ = FirstPerson::default();
}

#[test]
fn cell_light_scales_the_open_cell_and_the_walls_facing_it() {
    let lit = Grid::new(3, 3, ROOM.to_vec()).unwrap();
    assert_eq!(lit.light(1, 1), 1.0, "lit by default");
    let dark = lit
        .clone()
        .with_light(vec![255, 255, 255, 255, 51, 255, 255, 255, 255])
        .unwrap();
    assert!((dark.light(1, 1) - 0.2).abs() < 1e-6);
    let (bright, _) = grid_mesh(&lit).unwrap();
    let (dim, _) = grid_mesh(&dark).unwrap();
    for (b, d) in bright.iter().zip(&dim) {
        for c in 0..3 {
            assert!((d.color[c] - b.color[c] * 0.2).abs() < 1e-6, "{b:?} {d:?}");
        }
    }
    assert!(
        lit.with_light(vec![255; 4])
            .unwrap_err()
            .contains("9 cells")
    );
}

#[test]
fn the_shipped_maze_builds() {
    let level = graphics_math::Level::parse(include_str!("../../../levels/maze.map")).unwrap();
    assert!(quads(&level.grid) > 100);
}
