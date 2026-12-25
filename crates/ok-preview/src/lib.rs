//! Barramento de prévias temporárias: guardar arquivos por hash, servir por
//! HTTP local e expirar por TTL.

mod ops;
mod store;

pub use ops::{Store, is_expired_meta};
pub use store::{
    PreviewMeta, default_store_root, id_for, preview_dir, read_meta, store_root_for, write_meta,
};
