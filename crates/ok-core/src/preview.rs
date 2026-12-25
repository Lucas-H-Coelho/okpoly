//! Identificador determinístico de prévia (`preview_id`).
//!
//! O id é o SHA-256 (hex) de uma serialização JSON canônica das
//! *entradas* do asset: `schema`, `kind`, `id`, `seed`, `sources` e
//! `params`. As saídas (`outputs`) são resultados, não entradas, e
//! portanto são excluídas: regenerar o mesmo asset com saídas
//! diferentes não muda o id da prévia.
//!
//! A estabilidade vem de duas fontes: `params` já é [`BTreeMap`]
//! (ordem de chaves fixa, independente da inserção) e a ordem dos
//! campos do JSON é a ordem de declaração de [`PreviewInput`].

use std::collections::BTreeMap;

use serde::Serialize;

use crate::hash::sha256_bytes;
use crate::manifest::{AssetManifest, ManifestSource};

/// Entradas canônicas de um asset, na ordem fixa usada no hash.
///
/// A ordem de declaração dos campos define a ordem dos campos no
/// JSON serializado por `serde_json::to_string`.
#[derive(Serialize)]
struct PreviewInput<'a> {
    schema: &'a str,
    kind: &'a str,
    id: &'a str,
    seed: u64,
    sources: &'a [ManifestSource],
    params: &'a BTreeMap<String, serde_json::Value>,
}

/// Calcula o `preview_id` determinístico de um manifest.
///
/// Mesma entrada gera sempre o mesmo id: a serialização JSON das
/// entradas é estável e o id é o SHA-256 (hex) dessa serialização.
/// Alterar `seed`, `params` ou qualquer outra entrada muda o id;
/// alterar apenas `outputs` não muda.
///
/// # Exemplos
///
/// ```
/// use std::collections::BTreeMap;
/// use ok_core::{preview_id, AssetManifest, ManifestSource};
///
/// let manifest = AssetManifest::new(
///     "audio",
///     "boom",
///     42,
///     vec![ManifestSource {
///         path: "boom.aok".to_owned(),
///         sha256: "abc123".to_owned(),
///     }],
///     Vec::new(),
///     BTreeMap::new(),
/// );
/// assert_eq!(preview_id(&manifest), preview_id(&manifest));
/// assert_eq!(preview_id(&manifest).len(), 64);
/// ```
pub fn preview_id(manifest: &AssetManifest) -> String {
    let input = PreviewInput {
        schema: &manifest.schema,
        kind: &manifest.kind,
        id: &manifest.id,
        seed: manifest.seed,
        sources: &manifest.sources,
        params: &manifest.params,
    };
    // Serializar esta estrutura (strings, inteiro, vetor e BTreeMap)
    // é infalível na prática; em caso de erro, cai para a string vazia
    // em vez de panicar, mantendo o id determinístico.
    let serialized = serde_json::to_string(&input).unwrap_or_default();
    sha256_bytes(serialized.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::ManifestOutput;

    fn sample_manifest() -> AssetManifest {
        let mut params = BTreeMap::new();
        // Inserção propositalmente fora de ordem: a serialização deve
        // ordená-la pela chave (BTreeMap).
        params.insert("volume".to_owned(), serde_json::json!(0.8));
        params.insert("duration_ms".to_owned(), serde_json::json!(1500));
        params.insert("format".to_owned(), serde_json::json!("ogg"));

        AssetManifest::new(
            "audio",
            "boom",
            42,
            vec![ManifestSource {
                path: "boom.aok".to_owned(),
                sha256: "abc123".to_owned(),
            }],
            vec![ManifestOutput {
                path: "boom.ogg".to_owned(),
                sha256: "def456".to_owned(),
                bytes: 18_342,
            }],
            params,
        )
    }

    #[test]
    fn mesmo_manifest_gera_mesmo_id() {
        let manifest = sample_manifest();
        assert_eq!(preview_id(&manifest), preview_id(&manifest));
        assert_eq!(preview_id(&manifest).len(), 64);
    }

    #[test]
    fn seed_diferente_gera_id_diferente() {
        let manifest = sample_manifest();
        let other = AssetManifest {
            seed: 43,
            ..sample_manifest()
        };
        assert_ne!(preview_id(&manifest), preview_id(&other));
    }

    #[test]
    fn params_diferentes_geram_id_diferente() {
        let manifest = sample_manifest();
        let mut params = manifest.params.clone();
        params.insert("volume".to_owned(), serde_json::json!(0.9));
        let other = AssetManifest {
            params,
            ..sample_manifest()
        };
        assert_ne!(preview_id(&manifest), preview_id(&other));
    }

    #[test]
    fn ordem_de_insercao_dos_params_nao_afeta_id() {
        let manifest = sample_manifest();
        let mut params = BTreeMap::new();
        params.insert("format".to_owned(), serde_json::json!("ogg"));
        params.insert("duration_ms".to_owned(), serde_json::json!(1500));
        params.insert("volume".to_owned(), serde_json::json!(0.8));
        let reordered = AssetManifest {
            params,
            ..sample_manifest()
        };
        assert_eq!(preview_id(&manifest), preview_id(&reordered));
    }

    #[test]
    fn outputs_diferentes_nao_afeta_id() {
        let manifest = sample_manifest();
        let other = AssetManifest {
            outputs: vec![ManifestOutput {
                path: "boom-alt.ogg".to_owned(),
                sha256: "999aaa".to_owned(),
                bytes: 1,
            }],
            ..sample_manifest()
        };
        assert_eq!(preview_id(&manifest), preview_id(&other));
    }
}
