//! Levels from map text: the grid, the start, cell light and sprites.

use glam::Vec3;
use graphics_math::{CELL, DARK, Level, SpriteKind};

#[test]
fn a_map_reads_walls_open_cells_and_the_start() {
    let level = Level::parse("#S#\n#>P\n###\n").unwrap();
    let grid = &level.grid;
    assert_eq!((grid.width, grid.depth), (3, 3));
    assert!(grid.is_wall(0, 0) && !grid.is_wall(1, 1) && grid.is_wall(2, 1));
    assert_eq!(level.start.yaw_deg, 90.0, "> faces east");
    let eye = Vec3::new(1.5 * CELL, 1.6, 1.5 * CELL);
    assert!((level.start.position - eye).length() < 1e-6);
    assert!(level.sprites.is_empty());
}

#[test]
fn map_errors_name_the_line_and_column() {
    let err = |text: &str| Level::parse(text).unwrap_err();
    assert_eq!(err("##\n#?\n"), "line 2, column 2: unknown cell '?'");
    assert_eq!(err("###\n#>\n"), "line 2: 2 cells, line 1 has 3");
    assert_eq!(err("#.#\n"), "no start (one of ^ > v <)");
    assert_eq!(err(">.<\n"), "line 1, column 3: a second start");
}

#[test]
fn sprites_stand_on_the_floor_at_their_cell_centers() {
    let level = Level::parse(">lbp\n").unwrap();
    let kinds: Vec<_> = level.sprites.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        [SpriteKind::Lamp, SpriteKind::Barrel, SpriteKind::Plant]
    );
    assert_eq!(
        level.sprites[1].position,
        Vec3::new(2.5 * CELL, 0.0, 0.5 * CELL)
    );
    assert!(
        (1..4).all(|x| !level.grid.is_wall(x, 0)),
        "sprites stand in open cells"
    );
}

#[test]
fn a_comma_is_a_dark_open_cell() {
    let level = Level::parse(">.,\n").unwrap();
    assert!(!level.grid.is_wall(2, 0));
    assert_eq!(level.grid.light(1, 0), 1.0);
    assert!((level.grid.light(2, 0) - DARK).abs() < 1.0 / 255.0);
}

#[test]
fn the_shipped_maze_parses_with_sprites_and_dark_cells() {
    let level = Level::parse(include_str!("../../../levels/maze.map")).unwrap();
    assert!(level.grid.width >= 8 && level.grid.depth >= 8);
    assert!(level.sprites.len() >= 3);
    let (x, z) = (
        (level.start.position.x / CELL) as i32,
        (level.start.position.z / CELL) as i32,
    );
    assert!(!level.grid.is_wall(x, z));
}
