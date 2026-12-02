//! Grid levels: cells of open floor or walls, built into one mesh, read
//! from a map text, and walls the camera cannot walk into.

use glam::Vec3;
use graphics_math::{CELL, FirstPerson, Grid, Material, WALL_HEIGHT, grid_mesh};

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
fn a_map_reads_walls_open_cells_and_the_start() {
    let (grid, start) = Grid::parse("#S#\n#>P\n###\n").unwrap();
    assert_eq!((grid.width, grid.depth), (3, 3));
    assert!(grid.is_wall(0, 0) && !grid.is_wall(1, 1) && grid.is_wall(2, 1));
    assert_eq!(start.yaw_deg, 90.0, "> faces east");
    let eye = Vec3::new(1.5 * CELL, 1.6, 1.5 * CELL);
    assert!((start.position - eye).length() < 1e-6);
}

#[test]
fn map_errors_name_the_line_and_column() {
    assert_eq!(
        Grid::parse("##\n#?\n").unwrap_err(),
        "line 2, column 2: unknown cell '?'"
    );
    assert_eq!(
        Grid::parse("###\n#>\n").unwrap_err(),
        "line 2: 2 cells, line 1 has 3"
    );
    assert_eq!(
        Grid::parse("#.#\n").unwrap_err(),
        "no start (one of ^ > v <)"
    );
    assert_eq!(
        Grid::parse(">.<\n").unwrap_err(),
        "line 1, column 3: a second start"
    );
}

#[test]
fn the_shipped_maze_parses_and_starts_in_the_open() {
    let (grid, start) = Grid::parse(include_str!("../../../levels/maze.map")).unwrap();
    assert!(grid.width >= 8 && grid.depth >= 8);
    assert!(quads(&grid) > 100);
    let cell = |p: Vec3| ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
    let (x, z) = cell(start.position);
    assert!(!grid.is_wall(x, z));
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
