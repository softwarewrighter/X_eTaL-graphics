//! An emitter's particles at a time: worked out from the time alone (so
//! any frame can be drawn, and drawn again the same), born at its rate,
//! gone after their life, rising and falling as thrown.

use graphics_effects::{Emitter, particles};

fn fountain() -> Emitter {
    Emitter::from_row(&[
        0.0, 1.0, 0.0, 10.0, 2.0, 3.0, 0.3, 4.0, 0.1, 0.4, 0.6, 1.0, 0.8,
    ])
    .unwrap()
}

#[test]
fn a_row_of_thirteen_floats_is_an_emitter() {
    let e = fountain();
    assert_eq!(e.origin, [0.0, 1.0, 0.0]);
    assert_eq!(
        (e.rate, e.life, e.speed, e.spread, e.gravity, e.size),
        (10.0, 2.0, 3.0, 0.3, 4.0, 0.1)
    );
    assert_eq!(e.color, [0.4, 0.6, 1.0, 0.8]);
    assert_eq!(e.most(), 21);
}

#[test]
fn particles_are_born_at_the_rate_and_live_their_life() {
    let e = fountain();
    assert_eq!(particles(&e, 0.0).len(), 1);
    assert_eq!(particles(&e, 0.55).len(), 6);
    // after two seconds, the first have gone: 20 alive at any time
    assert_eq!(particles(&e, 10.0).len(), 20);
    assert!(particles(&e, 10.0).len() <= e.most());
    assert!(particles(&e, -1.0).is_empty());
}

#[test]
fn the_same_time_gives_the_same_particles() {
    let e = fountain();
    assert_eq!(particles(&e, 3.25), particles(&e, 3.25));
}

#[test]
fn a_particle_is_thrown_up_and_falls_back_fading() {
    let e = fountain();
    // the one born at 0, seen as it ages
    let at = |t: f64| particles(&e, t)[0];
    let (early, top, late) = (at(0.1), at(0.6), at(1.9));
    assert!(early.position[1] > 1.0, "thrown upward");
    assert!(top.position[1] > early.position[1]);
    assert!(late.position[1] < top.position[1], "falling back");
    assert!(late.color[3] < early.color[3], "fading");
    assert!(late.size > early.size, "spreading");
    // within the cone: never more sideways than its spread allows
    let side = (top.position[0].powi(2) + top.position[2].powi(2)).sqrt();
    assert!(side < 0.6 * 3.0 * 1.25 * 0.715, "{side}");
}

#[test]
fn bad_emitters_are_errors_with_messages() {
    assert_eq!(
        Emitter::from_row(&[1.0; 12]).unwrap_err(),
        "spray: 12 Floats, where it takes 13 (x y z rate life speed spread gravity size r g b alpha)"
    );
    let mut row = [
        0.0, 1.0, 0.0, 10.0, 2.0, 3.0, 0.3, 4.0, 0.1, 0.4, 0.6, 1.0, 0.8,
    ];
    row[3] = 0.0;
    assert_eq!(
        Emitter::from_row(&row).unwrap_err(),
        "spray: rate 0: it must be more than 0"
    );
    row[3] = 100000.0;
    row[4] = 10.0;
    assert_eq!(
        Emitter::from_row(&row).unwrap_err(),
        "spray: rate 100000 by life 10 is 1000000 particles alive at once; at most 100000"
    );
    (row[3], row[4]) = (10.0, 2.0);
    row[6] = 1.5;
    assert_eq!(
        Emitter::from_row(&row).unwrap_err(),
        "spray: spread 1.5: it must be from 0 to 1"
    );
}
