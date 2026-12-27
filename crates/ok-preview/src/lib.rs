//! Barramento de prévias temporárias: guardar arquivos por hash, servir por
//! HTTP local e expirar por TTL.

mod ops;
mod server;
mod store;

pub use ops::{DEFAULT_MAX_STORE_BYTES, Store, is_expired_meta};
pub use server::{
    DEFAULT_GC_INTERVAL_SECS, DEFAULT_PORT, Response, bind, handle_request,
    install_signal_handlers, serve, serve_with_gc_interval,
};
pub use store::{
    PreviewMeta, default_store_root, id_for, preview_dir, read_meta, store_root_for, write_meta,
};
