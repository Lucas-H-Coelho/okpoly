//! Operações `put`/`get`/`stat`/`gc` sobre o store local de prévias.
//!
//! `put` grava os bytes do arquivo e o `meta.json` (TTL padrão de
//! [`ok_core::DEFAULT_TTL_SECS`] quando nenhum é informado); `get`
//! devolve metadados e bytes, com expiração preguiçosa (prévia vencida
//! vira erro de expiração); `stat` devolve apenas os metadados; `gc`
//! remove os diretórios vencidos.

use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::store::{PreviewMeta, preview_dir, read_meta, write_meta};

/// Lock global que serializa `put` por toda a operação (validação até
/// a escrita do `meta.json`), evitando intercalação de arquivos e
/// metadados em puts concorrentes do mesmo id.
static PUT_LOCK: Mutex<()> = Mutex::new(());

/// Valida um id de prévia: deve ser um único componente `Normal`,
/// sem separadores, absoluto, `.`, `..`, vazio ou NUL.
fn validate_preview_id(id: &str) -> ok_core::Result<()> {
    if id.is_empty() {
        return Err(ok_core::OkError::validation("id de prévia vazio"));
    }
    if id.contains('\0') {
        return Err(ok_core::OkError::validation("id de prévia contém NUL"));
    }
    if id.contains('/') || id.contains('\\') {
        return Err(ok_core::OkError::validation(format!(
            "id de prévia não pode conter separador de caminho: {id}"
        )));
    }
    if Path::new(id).is_absolute() {
        return Err(ok_core::OkError::validation(format!(
            "id de prévia absoluto não permitido: {id}"
        )));
    }
    let mut components = Path::new(id).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(ok_core::OkError::validation(format!(
            "id de prévia inválido: {id}"
        ))),
    }
}

/// `true` quando `path` existe e é um symlink (sem seguir o alvo).
fn is_symlink(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink())
}

/// Rejeita se qualquer prefixo de `path` a partir de `base` (inclusive
/// `base` e `path` quando existente) for um symlink.
fn reject_symlink_chain(base: &Path, path: &Path) -> ok_core::Result<()> {
    let mut current = base.to_path_buf();
    if is_symlink(&current) {
        return Err(ok_core::OkError::validation(format!(
            "caminho é symlink: {}",
            current.display()
        )));
    }
    if let Ok(relative) = path.strip_prefix(base) {
        for component in relative.components() {
            current.push(component);
            if is_symlink(&current) {
                return Err(ok_core::OkError::validation(format!(
                    "caminho é symlink: {}",
                    current.display()
                )));
            }
        }
    }
    Ok(())
}

/// Limite padrão de disco do store, em bytes (1 GiB).
pub const DEFAULT_MAX_STORE_BYTES: u64 = 1_073_741_824;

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
    max_bytes: Option<u64>,
}

impl Store {
    /// Cria um `Store` enraizado em `root`, sem limite de disco.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            max_bytes: None,
        }
    }

    /// Cria um `Store` enraizado em `root` com limite de disco `max_bytes`.
    pub fn with_max_bytes(root: PathBuf, max_bytes: u64) -> Self {
        Self {
            root,
            max_bytes: Some(max_bytes),
        }
    }

    /// Soma `meta.size` de todas as entradas legíveis de `root`.
    ///
    /// Entradas sem `meta.json` legível são ignoradas; um `root`
    /// inexistente vale como total `0`.
    fn current_total_bytes(&self) -> ok_core::Result<u64> {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(error.into()),
        };
        let mut total = 0_u64;
        for entry in entries {
            let Ok(entry) = entry else {
                continue;
            };
            if let Ok(meta) = read_meta(&entry.path()) {
                total = total.saturating_add(meta.size);
            }
        }
        Ok(total)
    }

    /// Verifica o limite de disco antes de gravar, se houver limite.
    ///
    /// Re-put do mesmo `id` substitui a prévia anterior: o `size` da
    /// prévia existente com o mesmo `id` é subtraído do total antes da
    /// comparação. Quando excedido, devolve erro de execução (exit 1)
    /// sem escrever arquivo nem `meta.json`.
    fn check_disk_limit(&self, id: &str, data_len: u64) -> ok_core::Result<()> {
        let Some(max_bytes) = self.max_bytes else {
            return Ok(());
        };
        let mut total = self.current_total_bytes()?;
        if let Ok(previous) = read_meta(&preview_dir(&self.root, id)) {
            total = total.saturating_sub(previous.size);
        }
        if total.saturating_add(data_len) > max_bytes {
            return Err(ok_core::OkError::execution(format!(
                "limite de disco excedido: total {total} + novo {data_len} > limite {max_bytes}"
            )));
        }
        Ok(())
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
        let _guard = PUT_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.put_locked(id, name, content_type, data, ttl)
    }

    fn put_locked(
        &self,
        id: &str,
        name: &str,
        content_type: &str,
        data: &[u8],
        ttl: Option<Duration>,
    ) -> ok_core::Result<PreviewMeta> {
        validate_preview_id(id)?;
        let sanitized = ok_core::sanitize_relative_path(name)?;
        self.check_disk_limit(id, data.len() as u64)?;
        let dir = preview_dir(&self.root, id);
        let path = ok_core::resolve_within(&dir, &sanitized)?;
        reject_symlink_chain(&dir, &path)?;
        if is_symlink(&dir.join("meta.json")) {
            return Err(ok_core::OkError::validation("meta.json é symlink"));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Reconfere após criar pais: diretório da prévia ou destino
        // que passaram a ser symlink não devem ser seguidos.
        reject_symlink_chain(&dir, &path)?;
        if is_symlink(&dir.join("meta.json")) {
            return Err(ok_core::OkError::validation("meta.json é symlink"));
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
        validate_preview_id(id)?;
        let dir = preview_dir(&self.root, id);
        if is_symlink(&dir) {
            return Err(ok_core::OkError::validation(format!(
                "diretório da prévia é symlink: {}",
                dir.display()
            )));
        }
        let meta = read_meta(&dir)?;
        if is_expired_meta(&meta, SystemTime::now()) {
            return Err(ok_core::OkError::execution(format!(
                "prévia expirada: {id}"
            )));
        }
        let path = ok_core::resolve_within(&dir, Path::new(&meta.name))?;
        reject_symlink_chain(&dir, &path)?;
        let data = std::fs::read(path)?;
        Ok((meta, data))
    }

    /// Devolve os metadados da prévia `id`.
    pub fn stat(&self, id: &str) -> ok_core::Result<PreviewMeta> {
        validate_preview_id(id)?;
        let dir = preview_dir(&self.root, id);
        if is_symlink(&dir) {
            return Err(ok_core::OkError::validation(format!(
                "diretório da prévia é symlink: {}",
                dir.display()
            )));
        }
        read_meta(&dir)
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
            if is_symlink(&path) {
                continue;
            }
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
    fn limite_de_disco_bloqueia_put_sem_escrever() {
        let root = unique_temp_dir("limite-disco");
        let store = Store::with_max_bytes(root.clone(), 10);

        store
            .put("a1", "a.txt", "text/plain", b"123456", None)
            .expect("put de 6 bytes ok");
        let error = store
            .put("b2", "b.txt", "text/plain", b"123456", None)
            .expect_err("segundo put de 6 bytes deve falhar");
        assert_eq!(error.exit_code(), 1, "{error}");
        assert!(
            error.to_string().contains("limite de disco excedido"),
            "mensagem: {error}"
        );
        assert!(
            !preview_dir(&root, "b2").exists(),
            "diretório da prévia rejeitada não deve ser criado"
        );

        store
            .put("c3", "c.txt", "text/plain", b"1234", None)
            .expect("put de 4 bytes ok (total 10)");
        let error = store
            .put("d4", "d.txt", "text/plain", b"1", None)
            .expect_err("put de 1 byte deve falhar (total 11 > 10)");
        assert_eq!(error.exit_code(), 1, "{error}");
        assert!(!preview_dir(&root, "d4").exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn limite_de_disco_reput_subtrai_size_antigo() {
        let root = unique_temp_dir("limite-disco-reput");
        let store = Store::with_max_bytes(root.clone(), 10);

        store
            .put("x", "x.txt", "text/plain", b"123456", None)
            .expect("put inicial de 6 bytes");
        let meta = store
            .put("x", "x.txt", "text/plain", b"12345678", None)
            .expect("re-put de 8 bytes ok (size antigo subtraído)");
        assert_eq!(meta.size, 8);
        assert_eq!(store.stat("x").expect("stat").size, 8);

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

    #[test]
    fn put_get_stat_rejeitam_ids_com_traversal_sem_criar_diretorios() {
        let base = unique_temp_dir("traversal-id");
        let root = base.join("store");
        let store = Store::new(root.clone());

        for id in ["../evil", "..", "a/b", "", ".", "/abs", "a\\b", "a\u{0}b"] {
            let error = store
                .put(id, "a.txt", "text/plain", b"x", None)
                .expect_err(&format!("put id {id:?} deve falhar"));
            assert_eq!(error.exit_code(), 2, "put id {id:?}: {error}");
            let error = store
                .get(id)
                .expect_err(&format!("get id {id:?} deve falhar"));
            assert_eq!(error.exit_code(), 2, "get id {id:?}: {error}");
            let error = store
                .stat(id)
                .expect_err(&format!("stat id {id:?} deve falhar"));
            assert_eq!(error.exit_code(), 2, "stat id {id:?}: {error}");
        }
        // Nenhum diretório criado dentro nem fora de root.
        assert!(!root.exists(), "root não deve ser criado em ids inválidos");
        assert!(
            !base.join("evil").exists(),
            "evil fora de root não deve existir"
        );
        assert!(!base.join("a").exists(), "a fora de root não deve existir");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn puts_concorrentes_mesmo_id_deixam_estado_coerente() {
        let root = unique_temp_dir("concorrente-mesmo-id");
        let store = Store::new(root.clone());
        let payloads: Vec<Vec<u8>> = (0..8_u32)
            .map(|i| vec![b'a' + i as u8; (i as usize + 1) * 10])
            .collect();
        let mut handles = Vec::new();
        for payload in &payloads {
            let store = store.clone();
            let payload = payload.clone();
            handles.push(std::thread::spawn(move || {
                store.put("shared", "a.txt", "text/plain", &payload, None)
            }));
        }
        for handle in handles {
            assert!(
                handle.join().expect("thread").is_ok(),
                "put concorrente deve ok"
            );
        }
        let (meta, data) = store.get("shared").expect("get após puts concorrentes");
        assert!(
            payloads.contains(&data),
            "data deve ser exatamente um payload completo, obtido len={}",
            data.len()
        );
        assert_eq!(meta.size, data.len() as u64);
        assert_eq!(meta.name, "a.txt");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn puts_concorrentes_ids_distintos_todos_round_trip() {
        let root = unique_temp_dir("concorrente-ids-distintos");
        let store = Store::new(root.clone());
        let mut handles = Vec::new();
        for i in 0..8 {
            let store = store.clone();
            handles.push(std::thread::spawn(move || {
                let id = format!("id-{i}");
                let data = format!("payload-{i}").into_bytes();
                store
                    .put(&id, "a.txt", "text/plain", &data, None)
                    .expect("put concorrente distinto");
                let (_meta, read) = store.get(&id).expect("get concorrente distinto");
                assert_eq!(read, data);
            }));
        }
        for handle in handles {
            handle.join().expect("thread");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn get_nao_segue_symlink_do_arquivo_para_fora_do_root() {
        use std::os::unix::fs::symlink;
        let base = unique_temp_dir("symlink-get");
        let root = base.join("store");
        let store = Store::new(root.clone());
        store
            .put("legit", "a.png", "image/png", b"conteudo-legitimo", None)
            .expect("put legítimo");
        let secret = base.join("segredo.txt");
        std::fs::write(&secret, b"SEGREDO-FORA-DO-ROOT").expect("escrever segredo");
        let target = preview_dir(&root, "legit").join("a.png");
        std::fs::remove_file(&target).expect("remover arquivo legítimo");
        symlink(&secret, &target).expect("criar symlink para segredo");
        let error = store.get("legit").expect_err("get via symlink deve falhar");
        assert_eq!(error.exit_code(), 2, "{error}");
        assert!(!error.to_string().contains("SEGREDO"), "{error}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn put_rejeita_diretorio_da_previa_symlink_sem_escrever_no_alvo() {
        use std::os::unix::fs::symlink;
        let base = unique_temp_dir("symlink-put-dir");
        let root = base.join("store");
        std::fs::create_dir_all(&root).expect("criar root");
        let outside = base.join("fora");
        std::fs::create_dir_all(&outside).expect("criar alvo externo");
        symlink(&outside, root.join("evil-id")).expect("criar symlink de diretório");
        let store = Store::new(root.clone());
        let error = store
            .put("evil-id", "a.png", "image/png", b"mal", None)
            .expect_err("put com diretório symlink deve falhar");
        assert_eq!(error.exit_code(), 2, "{error}");
        assert!(
            !outside.join("a.png").exists(),
            "nada deve ser escrito no alvo externo"
        );
        assert!(
            !outside.join("meta.json").exists(),
            "meta.json não deve vazar para o alvo externo"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn put_rejeita_arquivo_destino_symlink() {
        use std::os::unix::fs::symlink;
        let base = unique_temp_dir("symlink-put-file");
        let root = base.join("store");
        let store = Store::new(root.clone());
        store
            .put("file-link", "a.png", "image/png", b"primeiro", None)
            .expect("put inicial");
        let secret = base.join("segredo.txt");
        std::fs::write(&secret, b"original").expect("escrever alvo");
        let target = preview_dir(&root, "file-link").join("a.png");
        std::fs::remove_file(&target).expect("remover arquivo");
        symlink(&secret, &target).expect("criar symlink de arquivo");
        let error = store
            .put("file-link", "a.png", "image/png", b"segundo", None)
            .expect_err("re-put sobre symlink deve falhar");
        assert_eq!(error.exit_code(), 2, "{error}");
        assert_eq!(
            std::fs::read(&secret).expect("ler alvo"),
            b"original",
            "alvo externo não deve ser sobrescrito"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn gc_pula_entradas_symlink() {
        use std::os::unix::fs::symlink;
        let base = unique_temp_dir("symlink-gc");
        let root = base.join("store");
        std::fs::create_dir_all(&root).expect("criar root");
        let outside = base.join("fora");
        std::fs::create_dir_all(&outside).expect("criar alvo externo");
        let meta = PreviewMeta {
            id: "fora".to_owned(),
            name: "a.txt".to_owned(),
            content_type: "text/plain".to_owned(),
            created_unix: 0,
            ttl_secs: 1,
            size: 1,
        };
        write_meta(&outside, &meta).expect("gravar meta expirada fora");
        std::fs::write(outside.join("a.txt"), b"x").expect("escrever arquivo fora");
        symlink(&outside, root.join("link")).expect("criar symlink de entrada");
        let store = Store::new(root.clone());
        assert_eq!(store.gc().expect("gc"), 0, "gc deve pular symlink");
        assert!(outside.exists(), "alvo externo deve ser preservado");
        assert!(root.join("link").exists(), "symlink deve ser preservado");
        let _ = std::fs::remove_dir_all(&base);
    }
}
