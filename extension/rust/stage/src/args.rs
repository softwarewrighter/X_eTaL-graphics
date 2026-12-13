//! Reading the functions' arguments.

use xetal_ext_graphics_state::floats;
use xetal_ext_sdk::{OwnedError, Value};

/// One Float: the second argument of a function taking an id and a
/// number.
pub(crate) fn number(v: &Value, what: &str) -> Result<f64, OwnedError> {
    match floats(v)?[..] {
        [x] => Ok(x),
        ref xs => Err(OwnedError::invalid_argument(format!(
            "{what} takes one number, got {}",
            xs.len()
        ))),
    }
}
