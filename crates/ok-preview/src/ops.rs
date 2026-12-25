//! Operações `put`/`get`/`stat`/`gc` sobre o store local de prévias.
//!
//! `put` grava os bytes do arquivo e o `meta.json` (TTL padrão de
//! [`ok_core::DEFAULT_TTL_SECS`] quando nenhum é informado); `get`
//! devolve metadados e bytes, com expiração preguiçosa (prévia vencida
//! vira erro de expiração); `stat` devolve apenas os metadados; `gc`
//! remove os diretórios vencidos.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::store::{PreviewMeta, preview_dir, read_meta, write_meta};

/// `true` quando a prévia descrita por `meta` já venceu em `now`.
///
/// Reconstrói o instante de criação a partir de `meta.created_unix`
/// (`UNIX_EPOCH + created_unix`) e delega a comparação a
/// [`ok_core::is_expired`]; no vencimento (`now == created + ttl`) já
/// está expirada.
pub fn is_expired_meta(meta: &PreviewMeta, now: SystemTime) -> bool {
    let created = UNIX_EPOCH + Duration::from_secs(meta.created_unix);
    ok_core::is_expired(created, Duration::from_secs(meta.ttl_secs), now)
}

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
    /// Expiração preguiçosa: após ler o `meta.json`, se a prévia já
    /// venceu ([`is_expired_meta`]), devolve erro de execução
    /// `prévia expirada: <id>`. Id inexistente devolve erro de I/O
    /// ao ler o `meta.json`.
    pub fn get(&self, id: &str) -> ok_core::Result<(PreviewMeta, Vec<u8>)> {
        let dir = preview_dir(&self.root, id);
        let meta = read_meta(&dir)?;
        if is_expired_meta(&meta, SystemTime::now()) {
            return Err(ok_core::OkError::execution(format!(
                "prévia expirada: {id}"
            )));
        }
        let path = ok_core::resolve_within(&dir, Path::new(&meta.name))?;
        let data = std::fs::read(path)?;
        Ok((meta, data))
    }

    /// Devolve os metadados da prévia `id`.
    pub fn stat(&self, id: &str) -> ok_core::Result<PreviewMeta> {
        read_meta(&preview_dir(&self.root, id))
    }

    /// Remove os diretórios de prévias vencidas e devolve quantos
    /// foram removidos.
    ///
    /// Itera os filhos de `root`, lê o `meta.json` de cada um e
    /// ignora entradas sem `meta.json` legível. Um `root` inexistente
    /// vale como store vazio (`Ok(0)`).
    pub fn gc(&self) -> ok_core::Result<usize> {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(error.into()),
        };
        let now = SystemTime::now();
        let mut removed = 0_usize;
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            let Ok(meta) = read_meta(&path) else {
                continue;
            };
            if is_expired_meta(&meta, now) {
                std::fs::remove_dir_all(&path)?;
                removed += 1;
            }
        }
        Ok(removed)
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

    #[test]
    fn get_de_expirado_devolve_erro_de_expiracao() {
        let root = unique_temp_dir("get-expirado-ttl-1s");
        let store = Store::new(root.clone());

        store
            .put(
                "exp001",
                "a.txt",
                "text/plain",
                b"oi",
                Some(Duration::from_secs(1)),
            )
            .expect("put com TTL de 1 s");
        std::thread::sleep(Duration::from_millis(1_100));

        let error = store
            .get("exp001")
            .expect_err("get de expirado deve falhar");
        assert_eq!(error.exit_code(), 1);
        assert!(
            error.to_string().contains("prévia expirada: exp001"),
            "mensagem: {error}"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn gc_remove_expirado_e_preserva_fresco() {
        let root = unique_temp_dir("gc-remove-expirado");
        let store = Store::new(root.clone());

        store
            .put(
                "old001",
                "old.txt",
                "text/plain",
                b"velho",
                Some(Duration::from_secs(1)),
            )
            .expect("put vencido");
        store
            .put("fresh001", "fresh.txt", "text/plain", b"novo", None)
            .expect("put fresco");
        // Entrada sem meta.json legível: gc deve ignorá-la.
        std::fs::create_dir_all(root.join("lixo-sem-meta")).expect("criar dir sem meta");

        std::thread::sleep(Duration::from_millis(1_100));

        assert_eq!(store.gc().expect("gc"), 1);
        assert!(!preview_dir(&root, "old001").exists(), "vencido removido");
        assert!(root.join("lixo-sem-meta").exists(), "sem meta preservado");
        let (meta, data) = store.get("fresh001").expect("fresco preservado");
        assert_eq!(meta.id, "fresh001");
        assert_eq!(data, b"novo");

        assert_eq!(store.gc().expect("gc sem vencidos"), 0);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn is_expired_meta_antes_no_vencimento_e_depois() {
        let meta = PreviewMeta {
            id: "mno345".to_owned(),
            name: "a.txt".to_owned(),
            content_type: "text/plain".to_owned(),
            created_unix: 1_000,
            ttl_secs: 600,
            size: 1,
        };

        let before = UNIX_EPOCH + Duration::from_secs(1_599);
        assert!(!is_expired_meta(&meta, before));

        let at = UNIX_EPOCH + Duration::from_secs(1_600);
        assert!(is_expired_meta(&meta, at));

        let after = UNIX_EPOCH + Duration::from_secs(1_601);
        assert!(is_expired_meta(&meta, after));
    }
}
