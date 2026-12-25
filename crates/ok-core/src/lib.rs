//! Fundação compartilhada do monorepo okpoly.

mod conventions;
mod hash;
mod manifest;
mod preview;

pub use conventions::{
    AUDIO_SAMPLE_RATE_HZ, LENGTH_UNIT_NAME, METERS_PER_UNIT, MILLISECONDS_PER_SECOND,
    SAMPLES_PER_MILLISECOND, SECONDS_PER_MILLISECOND, UP_AXIS_INDEX, UP_AXIS_NAME, ms_to_samples,
    ms_to_seconds, samples_to_ms, seconds_to_ms,
};

pub use hash::{sha256_bytes, sha256_file};
pub use manifest::{AssetManifest, ManifestOutput, ManifestSource, SCHEMA_VERSION};
pub use preview::preview_id;
