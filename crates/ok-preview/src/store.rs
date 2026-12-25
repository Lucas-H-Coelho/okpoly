//! Layout do store local de prévias.
//!
//! Cada prévia vive em `<root>/<id>/`, com `meta.json` ao lado do
//! arquivo da prévia. O `root` padrão é `~/.cache/okpoly/previews`
//! (ver [`store_root_for`] e [`default_store_root`]).
//!
//! Este módulo só define o layout e o `meta.json`: `put`/`get`/`stat`/
//! `gc`, HTTP e CLI entram em cartões seguintes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Nome do arquivo de metadados dentro de cada diretório de prévia.
const META_FILENAME: &str = "meta.json";

/// Metadados de uma prévia, gravados em `meta.json`.
///
/// Serialização JSON via `serde`; a leitura é a operação inversa de
/// [`write_meta`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewMeta {
    /// Id determinístico da prévia (ver [`id_for`]).
    pub id: String,
    /// Nome do arquivo da prévia dentro do diretório.
    pub name: String,
    /// Tipo de conteúdo do arquivo (ex.: `image/png`).
    pub content_type: String,
    /// Instante de criação, em segundos desde a época Unix.
    pub created_unix: u64,
    /// Tempo de vida da prévia, em segundos.
    pub ttl_secs: u64,
    /// Tamanho do arquivo da prévia, em bytes.
    pub size: u64,
}

/// Raiz do store a partir do diretório home: `<home>/.cache/okpoly/previews`.
pub fn store_root_for(home: &Path) -> PathBuf {
    home.join(".cache").join("okpoly").join("previews")
}

/// Raiz do store a partir da variável de ambiente `HOME`.
///
/// Devolve erro de execução ([`ok_core::OkError::execution`], exit code
/// `1`) quando `HOME` está ausente ou vazia.
pub fn default_store_root() -> ok_core::Result<PathBuf> {
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() => Ok(store_root_for(Path::new(&home))),
        _ => Err(ok_core::OkError::execution(
            "variável de ambiente HOME ausente ou vazia",
        )),
    }
}

/// Diretório de uma prévia: `<root>/<id>`.
pub fn preview_dir(root: &Path, id: &str) -> PathBuf {
    root.join(id)
}

/// Grava `meta.json` em `dir`, criando `dir` (e pais) se necessário.
pub fn write_meta(dir: &Path, meta: &PreviewMeta) -> ok_core::Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(META_FILENAME);
    let json = serde_json::to_string_pretty(meta)?;
    std::fs::write(path, json)?;
    Ok(())
}

/// Lê `meta.json` de `dir`.
pub fn read_meta(dir: &Path) -> ok_core::Result<PreviewMeta> {
    let path = dir.join(META_FILENAME);
    let json = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&json)?)
}

/// Id determinístico de uma prévia a partir das entradas do asset.
///
/// Constrói o [`ok_core::AssetManifest`] equivalente às entradas
/// canônicas (kind, id, seed, sources, params — saídas vazias, pois
/// não entram no hash) e devolve [`ok_core::preview_id`] dele: mesma
/// entrada gera sempre o mesmo id; params diferentes geram id
/// diferente.
pub fn id_for(
    kind: &str,
    id: &str,
    seed: u64,
    sources: Vec<ok_core::ManifestSource>,
    params: BTreeMap<String, serde_json::Value>,
) -> String {
    let manifest = ok_core::AssetManifest::new(kind, id, seed, sources, Vec::new(), params);
    ok_core::preview_id(&manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn unique_temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ok-preview-prev-1-2-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn sample_params() -> BTreeMap<String, serde_json::Value> {
        let mut params = BTreeMap::new();
        params.insert("volume".to_owned(), serde_json::json!(0.8));
        params.insert("format".to_owned(), serde_json::json!("ogg"));
        params
    }

    fn sample_sources() -> Vec<ok_core::ManifestSource> {
        vec![ok_core::ManifestSource {
            path: "boom.aok".to_owned(),
            sha256: "abc123".to_owned(),
        }]
    }

    #[test]
    fn meta_round_trip_write_read() {
        let root = unique_temp_dir("meta-round-trip");
        let dir = preview_dir(&root, "abc123");

        let meta = PreviewMeta {
            id: "abc123".to_owned(),
            name: "boom.ogg".to_owned(),
            content_type: "audio/ogg".to_owned(),
            created_unix: 1_700_000_000,
            ttl_secs: 600,
            size: 18_342,
        };

        write_meta(&dir, &meta).expect("gravar meta.json");
        assert!(dir.join("meta.json").is_file(), "meta.json deve existir");

        let read_back = read_meta(&dir).expect("ler meta.json");
        assert_eq!(read_back, meta);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn layout_store_root_e_preview_dir() {
        let root = store_root_for(Path::new("/home/exemplo"));
        assert_eq!(root, PathBuf::from("/home/exemplo/.cache/okpoly/previews"));
        assert_eq!(preview_dir(&root, "deadbeef"), root.join("deadbeef"));
    }

    #[test]
    fn id_deterministico_para_mesma_entrada() {
        let first = id_for("audio", "boom", 42, sample_sources(), sample_params());
        let second = id_for("audio", "boom", 42, sample_sources(), sample_params());
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
    }

    #[test]
    fn id_diferente_para_params_diferentes() {
        let base = id_for("audio", "boom", 42, sample_sources(), sample_params());
        let mut other_params = sample_params();
        other_params.insert("volume".to_owned(), serde_json::json!(0.9));
        let other = id_for("audio", "boom", 42, sample_sources(), other_params);
        assert_ne!(base, other);
    }
}
