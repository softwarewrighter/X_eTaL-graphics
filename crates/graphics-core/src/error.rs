//! Errors as values with messages; nothing here panics.

use std::fmt;

use crate::{Backend, Platform};

/// What can go wrong choosing a backend or an adapter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A name that is no backend.
    UnknownBackend(String),
    /// A real backend this platform does not offer.
    Unavailable {
        backend: Backend,
        platform: Platform,
    },
    /// The backend is offered, but no adapter answered.
    NoAdapter(Backend),
    /// The GPU refused or failed an operation.
    Gpu(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownBackend(name) => {
                write!(f, "unknown backend '{name}' (valid: ")?;
                list(f, &Backend::ALL)?;
                f.write_str(")")
            }
            Error::Unavailable { backend, platform } => {
                write!(
                    f,
                    "backend '{backend}' is not available on {platform} (available: "
                )?;
                list(f, platform.backends())?;
                f.write_str(")")
            }
            Error::NoAdapter(b) => write!(
                f,
                "no {b} adapter found (is a {b} driver installed and the GPU supported?)"
            ),
            Error::Gpu(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

fn list(f: &mut fmt::Formatter<'_>, backends: &[Backend]) -> fmt::Result {
    let names: Vec<&str> = backends.iter().map(|b| b.name()).collect();
    f.write_str(&names.join(", "))
}
