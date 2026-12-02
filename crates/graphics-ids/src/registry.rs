//! A registry of one kind of resource: ids handed out on insert,
//! checked on every use, refused once released.

use crate::id::{MAX_SLOTS, pack, unpack};
use crate::{IdError, Kind};

pub(crate) struct Slot<T> {
    pub(crate) generation: u16,
    pub(crate) value: Option<T>,
}

pub struct Registry<T> {
    kind: Kind,
    pub(crate) slots: Vec<Slot<T>>,
    free: Vec<u32>,
}

impl<T> Registry<T> {
    pub fn new(kind: Kind) -> Self {
        Registry {
            kind,
            slots: Vec::new(),
            free: Vec::new(),
        }
    }

    /// Keep `value`; its id, or an error when the registry is full.
    pub fn insert(&mut self, value: T) -> Result<i64, IdError> {
        let slot = match self.free.pop() {
            Some(slot) => slot,
            None if (self.slots.len() as u32) < MAX_SLOTS => {
                self.slots.push(Slot {
                    generation: 0,
                    value: None,
                });
                self.slots.len() as u32 - 1
            }
            None => return Err(IdError::Full(self.kind)),
        };
        let entry = &mut self.slots[slot as usize];
        entry.value = Some(value);
        Ok(pack(self.kind, entry.generation, slot))
    }

    /// The resource `id` names, if it is live and of this kind.
    pub fn get(&self, id: i64) -> Result<&T, IdError> {
        let slot = self.check(id)?;
        self.slots[slot].value.as_ref().ok_or(IdError::Released(id))
    }

    /// Give up the resource `id` names; the id is refused from now on.
    pub fn release(&mut self, id: i64) -> Result<T, IdError> {
        let slot = self.check(id)?;
        let entry = &mut self.slots[slot];
        let value = entry.value.take().ok_or(IdError::Released(id))?;
        entry.generation = entry.generation.wrapping_add(1);
        self.free.push(slot as u32);
        Ok(value)
    }

    /// How many resources are live.
    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The slot `id` names, checking its shape, kind and generation.
    pub(crate) fn check(&self, id: i64) -> Result<usize, IdError> {
        let (code, generation, slot) = unpack(id).ok_or(IdError::NotAnId(id))?;
        let is = Kind::of(id).ok_or(IdError::NotAnId(id))?;
        if code != self.kind as u8 {
            return Err(IdError::WrongKind {
                id,
                is,
                want: self.kind,
            });
        }
        let entry = self.slots.get(slot as usize).ok_or(IdError::Unknown(id))?;
        match entry.generation == generation {
            true => Ok(slot as usize),
            false => Err(IdError::Released(id)),
        }
    }
}
