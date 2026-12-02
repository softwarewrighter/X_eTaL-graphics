//! Changing a resource in place, under the same id.

use crate::{IdError, Registry};

impl<T> Registry<T> {
    /// The resource `id` names, to change, if it is live and of this kind.
    pub fn get_mut(&mut self, id: i64) -> Result<&mut T, IdError> {
        let slot = self.check(id)?;
        self.slots[slot].value.as_mut().ok_or(IdError::Released(id))
    }
}
