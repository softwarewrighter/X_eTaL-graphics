//! An emitter, and its particles at any time: each is born at the
//! emitter's rate, thrown at its speed within its cone about straight
//! up (the direction and speed from the particle's number, so the same
//! every time), falls with its gravity, spreads and fades until its
//! life is over. Nothing is stepped: a time gives its particles.

use std::f64::consts::TAU;

/// The most particles one emitter may have alive at once.
const MOST: f64 = 100_000.0;

/// Where particles come from and how they go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emitter {
    pub origin: [f32; 3],
    /// Particles a second.
    pub rate: f32,
    /// Seconds each lives.
    pub life: f32,
    /// Meters a second each is thrown at (a quarter more or less).
    pub speed: f32,
    /// The cone thrown within: 0 straight up, 1 anywhere above.
    pub spread: f32,
    /// Meters a second squared pulling down (below 0, lifting).
    pub gravity: f32,
    /// Meters across when born (twice that when its life is over).
    pub size: f32,
    /// Linear r g b (its brightness) and alpha when born.
    pub color: [f32; 4],
}

/// One particle as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub position: [f32; 3],
    pub size: f32,
    pub color: [f32; 4],
}

impl Emitter {
    /// An emitter from 13 Floats: x y z rate life speed spread gravity
    /// size r g b alpha.
    pub fn from_row(row: &[f64]) -> Result<Emitter, String> {
        let [
            x,
            y,
            z,
            rate,
            life,
            speed,
            spread,
            gravity,
            size,
            r,
            g,
            b,
            a,
        ] = row
        else {
            return Err(format!(
                "spray: {} Floats, where it takes 13 (x y z rate life speed spread gravity size r g b alpha)",
                row.len()
            ));
        };
        check([*rate, *life, *speed, *spread, *size], [*r, *g, *b, *a])?;
        let f = |v: &f64| *v as f32;
        Ok(Emitter {
            origin: [f(x), f(y), f(z)],
            rate: f(rate),
            life: f(life),
            speed: f(speed),
            spread: f(spread),
            gravity: f(gravity),
            size: f(size),
            color: [f(r), f(g), f(b), f(a)],
        })
    }

    /// The most particles it has alive at once.
    pub fn most(&self) -> usize {
        (f64::from(self.rate) * f64::from(self.life)).floor() as usize + 1
    }
}

/// Whether an emitter's numbers can be: rate, life and size more than
/// 0, not too many alive at once, spread from 0 to 1, speed and color
/// not negative.
fn check([rate, life, speed, spread, size]: [f64; 5], color: [f64; 4]) -> Result<(), String> {
    for (name, v) in [("rate", rate), ("life", life), ("size", size)] {
        if v.is_nan() || v <= 0.0 {
            return Err(format!("spray: {name} {v}: it must be more than 0"));
        }
    }
    if rate * life > MOST {
        return Err(format!(
            "spray: rate {rate} by life {life} is {} particles alive at once; at most {MOST}",
            rate * life
        ));
    }
    if !(0.0..=1.0).contains(&spread) {
        return Err(format!("spray: spread {spread}: it must be from 0 to 1"));
    }
    if std::iter::once(speed)
        .chain(color)
        .any(|c| c.is_nan() || c < 0.0)
    {
        return Err("spray: speed and color must not be negative".to_string());
    }
    Ok(())
}

/// Three numbers from 0 to 1 for particle `k` (splitmix64).
fn chance(k: u64) -> [f64; 3] {
    let mut z = k
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(0x2545_F491_4F6C_DD1D);
    [0, 1, 2].map(|_| {
        z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = z;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (x ^ (x >> 31)) as f64 / u64::MAX as f64
    })
}

/// `e`'s particles alive at `time` seconds, the oldest first.
pub fn particles(e: &Emitter, time: f64) -> Vec<Particle> {
    let (rate, life) = (f64::from(e.rate), f64::from(e.life));
    if time < 0.0 {
        return Vec::new();
    }
    let last = (time * rate).floor() as u64;
    let first = ((time - life) * rate).floor().max(-1.0) as i64 + 1;
    (first as u64..=last)
        .filter_map(|k| {
            let age = time - k as f64 / rate;
            (age < life).then(|| particle(e, k, age))
        })
        .collect()
}

/// Particle `k` of `e`, `age` seconds old.
fn particle(e: &Emitter, k: u64, age: f64) -> Particle {
    let [u1, u2, u3] = chance(k);
    let cos = 1.0 - f64::from(e.spread) * u1;
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    let speed = f64::from(e.speed) * (0.75 + 0.5 * u3);
    let (s, c) = (TAU * u2).sin_cos();
    let v = [sin * c, cos, sin * s].map(|d| d * speed);
    let fall = 0.5 * f64::from(e.gravity) * age * age;
    let o = e.origin.map(f64::from);
    let position = [
        o[0] + v[0] * age,
        o[1] + v[1] * age - fall,
        o[2] + v[2] * age,
    ];
    let grown = age / f64::from(e.life);
    let [r, g, b, a] = e.color;
    Particle {
        position: position.map(|p| p as f32),
        size: e.size * (1.0 + grown as f32),
        color: [r, g, b, a * (1.0 - grown as f32)],
    }
}
