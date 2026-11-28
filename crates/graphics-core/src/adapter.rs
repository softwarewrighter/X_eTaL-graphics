//! What `xetal-gfx info` reports, as data with a stable JSON schema
//! (schema 1); the bench tooling reads it.

use serde::Serialize;

use crate::{Capabilities, Profile, classify};

/// The JSON schema version; bump it when a key changes meaning.
pub const SCHEMA: u32 = 1;

/// One adapter: identity, driver, capabilities and computed profile.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AdapterReport {
    pub name: String,
    pub backend: String,
    pub device_type: String,
    pub driver: String,
    pub driver_info: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub profile: Profile,
    pub capabilities: Capabilities,
}

impl AdapterReport {
    /// A report whose profile is classified from `capabilities`.
    pub fn new(
        name: String,
        backend: String,
        device_type: String,
        (driver, driver_info): (String, String),
        (vendor_id, device_id): (u32, u32),
        capabilities: Capabilities,
    ) -> Self {
        let profile = classify(&capabilities);
        AdapterReport {
            name,
            backend,
            device_type,
            driver,
            driver_info,
            vendor_id,
            device_id,
            profile,
            capabilities,
        }
    }
}

/// Every adapter found for one request.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InfoReport {
    pub schema: u32,
    pub platform: String,
    pub requested: String,
    pub backend: String,
    pub adapters: Vec<AdapterReport>,
}

impl InfoReport {
    /// A report of `adapters` for `requested`, resolved to `backend`.
    pub fn new(
        platform: &str,
        requested: &str,
        backend: &str,
        adapters: Vec<AdapterReport>,
    ) -> Self {
        InfoReport {
            schema: SCHEMA,
            platform: platform.to_string(),
            requested: requested.to_string(),
            backend: backend.to_string(),
            adapters,
        }
    }
}
