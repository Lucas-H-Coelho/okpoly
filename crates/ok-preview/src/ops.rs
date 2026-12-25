//! Operações `put`/`get`/`stat` sobre o store local de prévias.
//!
//! `put` grava os bytes do arquivo e o `meta.json` (TTL padrão de
//! [`ok_core::DEFAULT_TTL_SECS`] quando nenhum é informado); `get`
//! devolve metadados e bytes; `stat` devolve apenas os metadados.
//! Expiração/`gc` entram em PREV-2.2, por isso `get` ainda não
//! checa TTL aqui.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::store::{PreviewMeta, preview_dir, read_meta, write_meta};

/// Store local de prévias, enraizado em `root`.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// Cria um `Store` enraizado em `root`.
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Grava `data` como prévia `id` com nome `name`.
    ///
    /// Valida `name` com [`ok_core::sanitize_relative_path`] e resolve
    /// o destino com [`ok_core::resolve_within`] dentro de
    /// `preview_dir`, gravando os bytes e o `meta.json` via
    /// [`write_meta`]. Quando `ttl` é `None`, usa
    /// [`ok_core::DEFAULT_TTL_SECS`].
    pub fn put(
        &self,
        id: &str,
        name: &str,
        content_type: &str,
        data: &[u8],
        ttl: Option<Duration>,
    ) -> ok_core::Result<PreviewMeta> {
        let sanitized = ok_core::sanitize_relative_path(name)?;
        let dir = preview_dir(&self.root, id);
        let path = ok_core::resolve_within(&dir, &sanitized)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, data)?;

        let ttl_secs = ttl.map_or(ok_core::DEFAULT_TTL_SECS, |duration| duration.as_secs());
        let created_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .map_err(|_| ok_core::OkError::execution("SystemTime anterior à época Unix"))?;

        let meta = PreviewMeta {
            id: id.to_owned(),
            name: sanitized.to_string_lossy().into_owned(),
            content_type: content_type.to_owned(),
            created_unix,
            ttl_secs,
            size: data.len() as u64,
        };
        write_meta(&dir, &meta)?;
        Ok(meta)
    }

    /// Devolve `(metadados, bytes)` da prévia `id`.
    ///
    /// Sem checagem de expiração (PREV-2.2). Id inexistente devolve
    /// erro de I/O ao ler o `meta.json`.
    pub fn get(&self, id: &str) -> ok_core::Result<(PreviewMeta, Vec<u8>)> {
        let dir = preview_dir(&self.root, id);
        let meta = read_meta(&dir)?;
        let path = ok_core::resolve_within(&dir, Path::new(&meta.name))?;
        let data = std::fs::read(path)?;
        Ok((meta, data))
    }

    /// Devolve os metadados da prévia `id`.
    pub fn stat(&self, id: &str) -> ok_core::Result<PreviewMeta> {
        read_meta(&preview_dir(&self.root, id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn unique_temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ok-preview-prev-2-1-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn put_get_round_trip_bytes_identicos() {
        let root = unique_temp_dir("put-get-round-trip");
        let store = Store::new(root.clone());
        let data = b"bytes da previa".to_vec();

        let meta = store
            .put("abc123", "boom.ogg", "audio/ogg", &data, None)
            .expect("put");
        assert_eq!(meta.id, "abc123");
        assert_eq!(meta.name, "boom.ogg");
        assert_eq!(meta.content_type, "audio/ogg");
        assert_eq!(meta.size, data.len() as u64);

        let (read_meta, read_data) = store.get("abc123").expect("get");
        assert_eq!(read_data, data);
        assert_eq!(read_meta, meta);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stat_devolve_meta_com_size_e_ttl_default_600() {
        let root = unique_temp_dir("stat-ttl-default");
        let store = Store::new(root.clone());
        let data = b"12345".to_vec();

        store
            .put("def456", "a.png", "image/png", &data, None)
            .expect("put");

        let meta = store.stat("def456").expect("stat");
        assert_eq!(meta.id, "def456");
        assert_eq!(meta.name, "a.png");
        assert_eq!(meta.content_type, "image/png");
        assert_eq!(meta.size, 5);
        assert_eq!(meta.ttl_secs, 600);
        assert_eq!(meta.ttl_secs, ok_core::DEFAULT_TTL_SECS);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn put_com_ttl_customizado_persiste_o_valor() {
        let root = unique_temp_dir("put-ttl-custom");
        let store = Store::new(root.clone());

        let meta = store
            .put(
                "ghi789",
                "x.wav",
                "audio/wav",
                b"abc",
                Some(Duration::from_secs(42)),
            )
            .expect("put com ttl customizado");
        assert_eq!(meta.ttl_secs, 42);

        let stat_meta = store.stat("ghi789").expect("stat");
        assert_eq!(stat_meta.ttl_secs, 42);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn get_de_id_inexistente_devolve_erro() {
        let root = unique_temp_dir("get-inexistente");
        let store = Store::new(root.clone());

        let error = store
            .get("nao-existe")
            .expect_err("get inexistente deve falhar");
        assert_eq!(error.exit_code(), 1);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn put_rejeita_name_com_parent_dir() {
        let root = unique_temp_dir("put-rejeita-parent-dir");
        let store = Store::new(root.clone());

        for name in ["../secret", "a/../../b"] {
            let error = store
                .put("jkl012", name, "text/plain", b"abc", None)
                .expect_err("put com `..` deve falhar");
            assert_eq!(error.exit_code(), 2, "name: {name:?}");
        }

        let _ = std::fs::remove_dir_all(&root);
    }
}
