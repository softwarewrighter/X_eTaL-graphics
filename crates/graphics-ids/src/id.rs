//! Packing an id into an X_eTaL Int: the kind in bits 40-47, the
//! slot's generation in bits 24-39, the slot in bits 0-23. Every id is
//! positive and below 2^48, so it also survives a trip through a Float.

use std::fmt;

use crate::Kind;

const SLOT_BITS: u32 = 24;
const GENERATION_BITS: u32 = 16;

/// The most slots a registry holds.
pub const MAX_SLOTS: u32 = 1 << SLOT_BITS;

pub(crate) fn pack(kind: Kind, generation: u16, slot: u32) -> i64 {
    ((kind as i64) << (SLOT_BITS + GENERATION_BITS))
        | (i64::from(generation) << SLOT_BITS)
        | i64::from(slot)
}

/// (kind code, generation, slot), if `id` has the shape of an id.
pub(crate) fn unpack(id: i64) -> Option<(u8, u16, u32)> {
    let kind = id >> (SLOT_BITS + GENERATION_BITS);
    if id <= 0 || kind == 0 || kind > 0xff {
        return None;
    }
    let generation = ((id >> SLOT_BITS) & 0xffff) as u16;
    Some((
        kind as u8,
        generation,
        (id & i64::from(MAX_SLOTS - 1)) as u32,
    ))
}

/// Why an id was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdError {
    /// Not the shape of a graphics id (zero, negative, no kind).
    NotAnId(i64),
    /// An id of another kind.
    WrongKind { id: i64, is: Kind, want: Kind },
    /// The right kind, but no resource was ever made with it.
    Unknown(i64),
    /// The resource was released (or its slot reused since).
    Released(i64),
    /// The registry is full.
    Full(Kind),
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdError::NotAnId(id) => write!(f, "{id} is not a graphics id"),
            IdError::WrongKind { id, is, want } => write!(f, "id {id} is a {is}, not a {want}"),
            IdError::Unknown(id) => write!(f, "no resource has id {id}"),
            IdError::Released(id) => match Kind::of(*id) {
                Some(kind) => write!(f, "{kind} id {id} was released"),
                None => write!(f, "id {id} was released"),
            },
            IdError::Full(kind) => write!(f, "too many {kind} resources (at most {MAX_SLOTS})"),
        }
    }
}

impl std::error::Error for IdError {}
