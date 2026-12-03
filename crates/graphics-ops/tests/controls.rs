//! The controls a program polls: keys held by name in any case, drags
//! summed until taken, scripted events applied as a window would.

use graphics_ops::{CONTROL_KEYS, Controls};

fn with(drag: (f64, f64), held: &[&str]) -> Vec<f64> {
    let mut v = vec![drag.0, drag.1];
    v.extend(CONTROL_KEYS.map(|k| f64::from(u8::from(held.contains(&k)))));
    v
}

#[test]
fn scripted_keys_are_held_and_drags_summed_until_taken() {
    let c = Controls::default();
    for e in [
        "keydown W",
        "keydown space",
        "drag 3 4",
        "drag 1 -1",
        "frame",
        "drag x 1",
    ] {
        c.script(e);
    }
    assert_eq!(c.take(), with((4.0, 3.0), &["w", "space"]));
    c.script("keyup w");
    assert_eq!(c.take(), with((0.0, 0.0), &["space"]));
}

#[test]
fn a_window_presses_drags_and_lets_go() {
    let c = Controls::default();
    c.key("ArrowLeft", true);
    c.key("Shift", true);
    c.drag(-2.0, 5.0);
    assert_eq!(c.take(), with((-2.0, 5.0), &["arrowleft", "shift"]));
    c.clear();
    assert_eq!(c.take(), with((0.0, 0.0), &[]));
}
