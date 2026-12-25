//! Fundação compartilhada do monorepo okpoly.

mod hash;
mod manifest;

pub use hash::{sha256_bytes, sha256_file};
pub use manifest::{AssetManifest, ManifestOutput, ManifestSource, SCHEMA_VERSION};
