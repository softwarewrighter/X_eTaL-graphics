//! The one open graphics, and reading X_eTaL's arguments.

use std::sync::{Mutex, PoisonError};

use graphics_ops::Graphics;
use xetal_ext_sdk::{OwnedError, Value, float_vector, number};

static GRAPHICS: Mutex<Option<Graphics>> = Mutex::new(None);

/// Replace the open graphics.
pub(crate) fn install(graphics: Graphics) {
    *GRAPHICS.lock().unwrap_or_else(PoisonError::into_inner) = Some(graphics);
}

/// Run `f` on the open graphics; its error is the program's mistake.
pub(crate) fn with<R>(f: impl FnOnce(&mut Graphics) -> Result<R, String>) -> Result<R, OwnedError> {
    let mut open = GRAPHICS.lock().unwrap_or_else(PoisonError::into_inner);
    let graphics = open
        .as_mut()
        .ok_or_else(|| OwnedError::failure("graphics is not open: call open first"))?;
    f(graphics).map_err(OwnedError::invalid_argument)
}

/// A whole number as an Int (an id, a size, an index).
pub(crate) fn whole(x: f64, what: &str) -> Result<i64, OwnedError> {
    match x.fract() == 0.0 && x.abs() < 2f64.powi(53) {
        true => Ok(x as i64),
        false => Err(OwnedError::invalid_argument(format!("{x} is not {what}"))),
    }
}

/// A resource id: one whole number.
pub(crate) fn id(v: &Value) -> Result<i64, OwnedError> {
    whole(number(v)?, "a graphics id")
}

/// A numeric array's elements as whole numbers, and its shape.
pub(crate) fn ints(v: &Value, what: &str) -> Result<(Vec<usize>, Vec<i64>), OwnedError> {
    let (shape, data) = float_vector(v)?;
    let data = data
        .into_iter()
        .map(|x| whole(x, what))
        .collect::<Result<_, _>>()?;
    Ok((shape, data))
}

/// A numeric array's elements (any shape, row by row).
pub(crate) fn floats(v: &Value) -> Result<Vec<f64>, OwnedError> {
    Ok(float_vector(v)?.1)
}
