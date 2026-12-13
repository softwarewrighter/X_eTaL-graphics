//! What moves in the rooms: a steady light over each brazier (first:
//! they cast shadows); lights wandering over them, each about a place
//! of its own (spread evenly over the map), bobbing up and down, in six
//! colors; fire rising from
//! the braziers and water thrown up by the fountain. demos/05-rooms.xtl
//! works out the same.

use std::f64::consts::TAU;

use graphics_clusters::PointLight;

use crate::RoomMap;
use crate::map::CELL;

/// The moving lights' colors, in turn.
const PALETTE: [[f64; 3]; 6] = [
    [1.0, 0.85, 0.6],
    [1.0, 0.45, 0.15],
    [0.2, 0.8, 1.0],
    [0.9, 0.25, 0.8],
    [0.35, 1.0, 0.35],
    [0.3, 0.4, 1.0],
];
/// How far a moving light reaches, and a brazier's.
const REACH: f64 = 2.5;
const TORCH_REACH: f64 = 6.0;
const TORCH: [f64; 3] = [2.5, 1.4, 0.6];

/// A brazier's light each, then `count` moving lights at `time` seconds.
/// Past 64, the more there are, the dimmer each.
pub fn lights(map: &RoomMap, count: usize, time: f64) -> Vec<PointLight> {
    let (w, d) = (map.width as f64, map.depth as f64);
    let strength = 2.0 * (64.0 / count.max(64) as f64).powf(0.75);
    let cell = f64::from(CELL);
    let moving = (0..count).map(|k| {
        let kf = k as f64;
        let u = (0.5 + kf * 0.618_033_988_7).fract();
        let v = (0.5 + kf * 0.754_877_666_2).fract();
        let x = (1.0 + u * (w - 2.0)) * cell + 1.2 * (time * (0.5 + 0.3 * u) + TAU * v).sin();
        let z = (1.0 + v * (d - 2.0)) * cell + 1.2 * (time * (0.4 + 0.3 * v) + TAU * u).cos();
        let y = 1.2 + 0.6 * (0.7 * time + kf).sin();
        light([x, y, z], REACH, PALETTE[k % 6].map(|c| c * strength))
    });
    let torches = map.torches.iter().map(|t| {
        let [x, _, z] = t.map(f64::from);
        light([x, 1.0, z], TORCH_REACH, TORCH)
    });
    torches.chain(moving).collect()
}

fn light(p: [f64; 3], radius: f64, color: [f64; 3]) -> PointLight {
    PointLight {
        position: p.map(|c| c as f32),
        radius: radius as f32,
        color: color.map(|c| c as f32),
    }
}

/// The sprays as graphics-effects' emitter rows (x y z rate life speed
/// spread gravity size r g b alpha): fire over each brazier, then the
/// fountain's water.
pub fn sprays(map: &RoomMap) -> Vec<[f64; 13]> {
    let at = |p: &[f32; 3], y: f64| [f64::from(p[0]), y, f64::from(p[2])];
    let fire = map.torches.iter().map(|t| {
        let [x, y, z] = at(t, 0.75);
        [
            x, y, z, 60.0, 0.8, 0.8, 0.35, -1.5, 0.18, 1.0, 0.45, 0.12, 0.7,
        ]
    });
    let water = map.fountains.iter().map(|f| {
        let [x, y, z] = at(f, 0.6);
        [
            x, y, z, 120.0, 1.4, 3.2, 0.15, 6.0, 0.08, 0.35, 0.55, 0.8, 0.6,
        ]
    });
    fire.chain(water).collect()
}
