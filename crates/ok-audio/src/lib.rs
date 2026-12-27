//! Crate `ok-audio`: schema `.aok` v1 e validador.
//!
//! Apenas schema e validação (AUD-1). Render DSP, WAV/OGG, análise,
//! prévia e CLI chegam em cartões seguintes.

pub mod schema;

pub use schema::Aok;
