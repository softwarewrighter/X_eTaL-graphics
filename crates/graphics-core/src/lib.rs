//! GPU-free types shared by every part of X_eTaL-graphics: backend
//! names, the platforms and what each offers, capability profiles and
//! errors. Nothing here touches a GPU, so all of it is unit-tested on
//! any host.

mod backend;
mod error;
mod platform;
mod profile;

pub use backend::Backend;
pub use error::Error;
pub use platform::Platform;
pub use profile::Profile;
