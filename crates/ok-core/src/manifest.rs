//! Manifest de asset (`okpoly.asset/1`).
//!
//! Formato comum a todas as ferramentas: descreve o asset gerado, suas
//! fontes, saídas e parâmetros de geração. A serialização JSON é
//! determinística: `params` usa [`BTreeMap`], de modo que a ordem das
//! chaves não depende da ordem de inserção.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Versão do schema do manifest de asset.
pub const SCHEMA_VERSION: &str = "okpoly.asset/1";

/// Uma fonte de entrada de um asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestSource {
    /// Caminho da fonte, relativo ao projeto.
    pub path: String,
    /// Hash SHA-256 (hex) do conteúdo da fonte.
    pub sha256: String,
}

/// Uma saída gerada de um asset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestOutput {
    /// Caminho da saída, relativo ao projeto.
    pub path: String,
    /// Hash SHA-256 (hex) do conteúdo da saída.
    pub sha256: String,
    /// Tamanho da saída, em bytes.
    pub bytes: u64,
}

/// Manifest de um asset gerado (`okpoly.asset/1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetManifest {
    /// Versão do schema; deve ser [`SCHEMA_VERSION`] (`okpoly.asset/1`).
    pub schema: String,
    /// Tipo do asset: `audio`, `mesh`, `world`, `anim` ou `tex`.
    pub kind: String,
    /// Identificador do asset (ex.: `boom`).
    pub id: String,
    /// Seed de geração; mesma seed gera o mesmo asset.
    pub seed: u64,
    /// Fontes de entrada do asset.
    pub sources: Vec<ManifestSource>,
    /// Saídas geradas do asset.
    pub outputs: Vec<ManifestOutput>,
    /// Parâmetros de geração, em ordem estável (ordenados por chave).
    pub params: BTreeMap<String, serde_json::Value>,
}

impl AssetManifest {
    /// Cria um manifest com a versão de schema atual ([`SCHEMA_VERSION`]).
    pub fn new(
        kind: impl Into<String>,
        id: impl Into<String>,
        seed: u64,
        sources: Vec<ManifestSource>,
        outputs: Vec<ManifestOutput>,
        params: BTreeMap<String, serde_json::Value>,
    ) -> Self {
        Self {
            schema: SCHEMA_VERSION.to_owned(),
            kind: kind.into(),
            id: id.into(),
            seed,
            sources,
            outputs,
            params,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn round_trip_json_sem_perda() {
        let original = sample_manifest();
        let json = serde_json::to_string(&original).expect("serializar manifest");
        let deserialized: AssetManifest =
            serde_json::from_str(&json).expect("desserializar manifest");

        assert_eq!(deserialized, original);
        assert_eq!(deserialized.schema, SCHEMA_VERSION);
        assert_eq!(deserialized.schema, "okpoly.asset/1");
        assert!(json.contains("\"schema\":\"okpoly.asset/1\""));
    }

    #[test]
    fn serializacao_e_estavel_e_deterministica() {
        let manifest = sample_manifest();

        let first = serde_json::to_string(&manifest).expect("serializar (1ª vez)");
        let second = serde_json::to_string(&manifest).expect("serializar (2ª vez)");
        assert_eq!(first, second);

        // Ida e volta preserva os bytes serializados.
        let parsed: AssetManifest = serde_json::from_str(&first).expect("desserializar manifest");
        let reserialized = serde_json::to_string(&parsed).expect("resserializar manifest");
        assert_eq!(reserialized, first);

        // Ordem de inserção em `params` não afeta a saída: BTreeMap ordena.
        let mut other_params = BTreeMap::new();
        other_params.insert("format".to_owned(), serde_json::json!("ogg"));
        other_params.insert("duration_ms".to_owned(), serde_json::json!(1500));
        other_params.insert("volume".to_owned(), serde_json::json!(0.8));
        let reordered = AssetManifest {
            params: other_params,
            ..sample_manifest()
        };
        assert_eq!(
            serde_json::to_string(&reordered).expect("serializar reordenado"),
            first
        );
    }

    #[test]
    fn new_usa_schema_atual() {
        let manifest =
            AssetManifest::new("mesh", "crate", 1, Vec::new(), Vec::new(), BTreeMap::new());
        assert_eq!(manifest.schema, "okpoly.asset/1");
        assert!(manifest.sources.is_empty());
        assert!(manifest.outputs.is_empty());
        assert!(manifest.params.is_empty());
    }
}
