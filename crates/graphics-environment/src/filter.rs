//! An environment's levels, each blurred as a rougher surface sees it
//! (GGX), and its irradiance (cosine-weighted, as a diffuse surface
//! sees it), worked out by summing over the sharpest level.

use glam::Vec3;
use std::f32::consts::PI;

use crate::map::{direction, sky};

/// How many levels: roughness 0, 1/4, 1/2, 3/4 and 1.
pub const LEVELS: usize = 5;
/// The sharpest level's width (its height is half).
const WIDTH: usize = 64;

/// One map: r g b a (a 1) a texel, rows from the top.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub texels: Vec<[f32; 4]>,
}

/// The environment as the lit shaders read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Environment {
    /// Roughness k / (LEVELS - 1) at level k, each half the last's size.
    pub levels: Vec<Level>,
    /// The light a diffuse surface facing each way gets (32 by 16).
    pub irradiance: Level,
}

/// A texel's direction and the share of the sphere it covers.
struct Texel {
    d: Vec3,
    color: Vec3,
    area: f32,
}

impl Environment {
    /// The environment of a sky of `colors` (zenith, horizon, ground).
    pub fn of_sky(colors: &[[f32; 3]; 3]) -> Environment {
        let source = Level::made(WIDTH, |d| sky(colors, d));
        let texels = texels(&source);
        let mut levels = vec![source];
        for k in 1..LEVELS {
            let alpha = (k as f32 / (LEVELS - 1) as f32).powi(2);
            let weight = |n: Vec3, l: Vec3| ggx(n, l, alpha);
            levels.push(Level::made(WIDTH >> k, |n| blurred(&texels, n, weight)));
        }
        let cosine = |n: Vec3, l: Vec3| n.dot(l).max(0.0);
        let irradiance = Level::made(WIDTH / 2, |n| blurred(&texels, n, cosine));
        Environment { levels, irradiance }
    }
}

impl Level {
    /// A level `width` across of what `color` gives each texel's center.
    fn made(width: usize, color: impl Fn(Vec3) -> [f32; 3]) -> Level {
        let height = width / 2;
        let texels = (0..width * height)
            .map(|i| {
                let at = [
                    ((i % width) as f32 + 0.5) / width as f32,
                    ((i / width) as f32 + 0.5) / height as f32,
                ];
                let [r, g, b] = color(direction(at));
                [r, g, b, 1.0]
            })
            .collect();
        Level {
            width,
            height,
            texels,
        }
    }
}

fn texels(level: &Level) -> Vec<Texel> {
    let rows = level.height as f32;
    let step = (2.0 * PI / level.width as f32) * (PI / rows);
    (0..level.texels.len())
        .map(|i| {
            let at = [
                ((i % level.width) as f32 + 0.5) / level.width as f32,
                ((i / level.width) as f32 + 0.5) / rows,
            ];
            let [r, g, b, _] = level.texels[i];
            Texel {
                d: direction(at),
                color: Vec3::new(r, g, b),
                area: step * (at[1] * PI).sin(),
            }
        })
        .collect()
}

/// The mean of `texels` around `n`, each weighted by `weight(n, its
/// direction)` and its area.
fn blurred(texels: &[Texel], n: Vec3, weight: impl Fn(Vec3, Vec3) -> f32) -> [f32; 3] {
    let (sum, total) = texels.iter().fold((Vec3::ZERO, 0.0), |(sum, total), t| {
        let w = weight(n, t.d) * t.area;
        (sum + t.color * w, total + w)
    });
    (sum / total.max(f32::MIN_POSITIVE)).to_array()
}

/// GGX's lobe about `n` (seen from `n` itself), toward `l`, times n.l.
fn ggx(n: Vec3, l: Vec3, alpha: f32) -> f32 {
    let nl = n.dot(l);
    if nl <= 0.0 {
        return 0.0;
    }
    let nh2 = (1.0 + nl) / 2.0;
    let a2 = alpha * alpha;
    let d = nh2 * (a2 - 1.0) + 1.0;
    a2 / (PI * d * d) * nl
}
