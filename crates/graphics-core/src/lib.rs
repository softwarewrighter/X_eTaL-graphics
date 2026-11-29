//! GPU-free types shared by every part of X_eTaL-graphics: backend
//! names, the platforms and what each offers, capability profiles and
//! errors. Nothing here touches a GPU, so all of it is unit-tested on
//! any host.

mod adapter;
mod backend;
mod caps;
mod driver;
mod error;
mod platform;
mod profile;

pub use adapter::{AdapterReport, InfoReport, SCHEMA};
pub use backend::Backend;
pub use caps::{Capabilities, Feature, KeyLimits};
pub use driver::Driver;
pub use error::Error;
pub use platform::Platform;
pub use profile::{Profile, classify};
