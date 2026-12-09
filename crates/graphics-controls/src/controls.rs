//! What a player is doing, as a program polls it: the keys held down
//! (by name, lower case) and how far the mouse was dragged since the
//! program last asked. A window's event handler writes it on one thread
//! while the program reads it on another, so it locks itself. The keys
//! reported and their order are those of X_eTaL-extensions' scene, so
//! a program moves between the two packages unchanged.

use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The keys [`Controls::take`] reports, in order.
pub const CONTROL_KEYS: [&str; 10] = [
    "w",
    "a",
    "s",
    "d",
    "space",
    "shift",
    "arrowleft",
    "arrowright",
    "arrowup",
    "arrowdown",
];

#[derive(Default)]
struct State {
    held: BTreeSet<String>,
    drag: (f64, f64),
}

#[derive(Default)]
pub struct Controls {
    state: Mutex<State>,
}

impl Controls {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A key went down (`true`) or up, by any case of its name.
    pub fn key(&self, name: &str, down: bool) {
        let name = name.to_lowercase();
        let mut s = self.state();
        if down {
            s.held.insert(name);
        } else {
            s.held.remove(&name);
        }
    }

    /// Every key let go (the window lost the keyboard).
    pub fn clear(&self) {
        self.state().held.clear();
    }

    /// The mouse was dragged by `dx`, `dy` pixels.
    pub fn drag(&self, dx: f64, dy: f64) {
        let mut s = self.state();
        s.drag.0 += dx;
        s.drag.1 += dy;
    }

    /// Applies a scripted event (`keydown w`, `keyup w`, `drag 10 -4`)
    /// as a window would have; other events change nothing.
    pub fn script(&self, event: &str) {
        let mut words = event.split_whitespace();
        match (words.next(), words.next(), words.next()) {
            (Some("keydown"), Some(k), None) => self.key(k, true),
            (Some("keyup"), Some(k), None) => self.key(k, false),
            (Some("drag"), Some(x), Some(y)) => {
                if let (Ok(x), Ok(y)) = (x.parse(), y.parse()) {
                    self.drag(x, y);
                }
            }
            _ => {}
        }
    }

    /// The drag since last asked (then cleared), then 1 or 0 for each
    /// of [`CONTROL_KEYS`].
    pub fn take(&self) -> Vec<f64> {
        let mut s = self.state();
        let mut v = vec![s.drag.0, s.drag.1];
        s.drag = (0.0, 0.0);
        let held = |k: &&str| f64::from(u8::from(s.held.contains(*k)));
        v.extend(CONTROL_KEYS.iter().map(held));
        v
    }
}
