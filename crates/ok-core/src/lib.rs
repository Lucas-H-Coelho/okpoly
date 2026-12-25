//! Fundação compartilhada do monorepo okpoly.

mod conventions;
mod envelope;
mod error;
mod hash;
mod manifest;
mod paths;
mod preview;
mod seed;
mod ttl;

pub use conventions::{
    AUDIO_SAMPLE_RATE_HZ, LENGTH_UNIT_NAME, METERS_PER_UNIT, MILLISECONDS_PER_SECOND,
    SAMPLES_PER_MILLISECOND, SECONDS_PER_MILLISECOND, UP_AXIS_INDEX, UP_AXIS_NAME, ms_to_samples,
    ms_to_seconds, samples_to_ms, seconds_to_ms,
};

pub use envelope::{Envelope, EnvelopeError, envelope_from_result};
pub use error::{EXIT_EXECUTION, EXIT_SUCCESS, EXIT_USAGE, OkError, Result, exit_code_for_result};
pub use hash::{sha256_bytes, sha256_file};
pub use manifest::{AssetManifest, ManifestOutput, ManifestSource, SCHEMA_VERSION};
pub use paths::{resolve_within, sanitize_relative_path};
pub use preview::preview_id;
pub use seed::{DEFAULT_SEED, parse_seed, resolve_seed};
pub use ttl::{DEFAULT_TTL_SECS, expires_at, format_ttl, is_expired, parse_ttl};
