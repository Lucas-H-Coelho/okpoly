//! Crate `ok-audio`: schema `.aok` v1, motor DSP determinístico e WAV.
//!
//! AUD-1 (schema/validador) e AUD-2 (DSP + WAV 16/24-bit). OGG,
//! análise, prévia e CLI chegam em cartões seguintes.

pub mod dsp;
pub mod schema;
pub mod wav;

pub use dsp::{render, render_samples};
pub use schema::Aok;
pub use wav::{BitDepth, encode_wav};
