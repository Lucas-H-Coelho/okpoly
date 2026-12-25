//! Teste de reconciliação entre o JSON Schema publicado em `schemas/` e
//! os tipos de `ok-core` (`AssetManifest`, `ManifestSource`,
//! `ManifestOutput`).
//!
//! Não há crate de validação de JSON Schema no projeto; este teste
//! compara estruturalmente o schema (parseado com `serde_json`) com a
//! serialização real dos tipos. Qualquer divergência entre tipo e
//! schema faz o teste falhar.

use std::collections::{BTreeMap, BTreeSet};

use ok_core::{AssetManifest, ManifestOutput, ManifestSource, SCHEMA_VERSION};
use serde_json::Value;

const SCHEMA_JSON: &str = include_str!("../../../schemas/okpoly.asset.schema.json");

fn load_schema() -> Value {
    serde_json::from_str(SCHEMA_JSON).expect("schema deve ser JSON válido")
}

fn object<'a>(value: &'a Value, context: &str) -> &'a serde_json::Map<String, Value> {
    value
        .as_object()
        .unwrap_or_else(|| panic!("{context}: esperado objeto JSON"))
}

fn keys_of(value: &Value, context: &str) -> BTreeSet<String> {
    object(value, context).keys().cloned().collect()
}

fn required_set(value: &Value, context: &str) -> BTreeSet<String> {
    let required = value
        .get("required")
        .unwrap_or_else(|| panic!("{context}: campo `required` ausente"));
    let items = required
        .as_array()
        .unwrap_or_else(|| panic!("{context}: `required` deve ser um array"));
    items
        .iter()
        .map(|item| {
            item.as_str()
                .unwrap_or_else(|| panic!("{context}: entrada de `required` deve ser string"))
                .to_owned()
        })
        .collect()
}

fn expected_set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn sample_manifest() -> AssetManifest {
    let mut params = BTreeMap::new();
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
fn schema_e_draft_2020_12() {
    let schema = load_schema();
    assert_eq!(
        schema.get("$schema").and_then(Value::as_str),
        Some("https://json-schema.org/draft/2020-12/schema")
    );
    assert_eq!(schema.get("type").and_then(Value::as_str), Some("object"));
    assert_eq!(
        schema.get("additionalProperties"),
        Some(&Value::Bool(false))
    );
}

#[test]
fn schema_reconcilia_com_asset_manifest() {
    let schema = load_schema();
    let expected_fields = expected_set(&[
        "schema", "kind", "id", "seed", "sources", "outputs", "params",
    ]);

    // (1) `required` cobre todos os campos do tipo.
    assert_eq!(
        required_set(&schema, "top-level"),
        expected_fields,
        "required do schema deve cobrir exatamente os campos de AssetManifest"
    );

    // (2) `properties` contém as mesmas chaves.
    let properties = schema
        .get("properties")
        .expect("schema deve ter `properties`");
    assert_eq!(
        keys_of(properties, "properties"),
        expected_fields,
        "properties do schema devem ser exatamente os campos de AssetManifest"
    );

    // (3) O `const` de `schema` é `okpoly.asset/1`.
    let schema_property = properties
        .get("schema")
        .expect("properties deve ter `schema`");
    assert_eq!(
        schema_property.get("const").and_then(Value::as_str),
        Some("okpoly.asset/1"),
        "const de schema deve ser okpoly.asset/1"
    );
    assert_eq!(
        schema_property.get("const").and_then(Value::as_str),
        Some(SCHEMA_VERSION),
        "const de schema deve coincidir com SCHEMA_VERSION"
    );

    // Tipos dos campos escalares e de coleção.
    assert_eq!(
        properties
            .get("kind")
            .and_then(|p| p.get("type"))
            .and_then(Value::as_str),
        Some("string")
    );
    assert_eq!(
        properties
            .get("id")
            .and_then(|p| p.get("type"))
            .and_then(Value::as_str),
        Some("string")
    );
    assert_eq!(
        properties
            .get("seed")
            .and_then(|p| p.get("type"))
            .and_then(Value::as_str),
        Some("integer")
    );
    assert_eq!(
        properties
            .get("sources")
            .and_then(|p| p.get("type"))
            .and_then(Value::as_str),
        Some("array")
    );
    assert_eq!(
        properties
            .get("outputs")
            .and_then(|p| p.get("type"))
            .and_then(Value::as_str),
        Some("array")
    );
    assert_eq!(
        properties
            .get("params")
            .and_then(|p| p.get("type"))
            .and_then(Value::as_str),
        Some("object")
    );

    // (4) Um manifest de exemplo serializado tem exatamente as chaves do schema.
    let serialized = serde_json::to_value(sample_manifest()).expect("serializar manifest");
    assert_eq!(
        keys_of(&serialized, "manifest serializado"),
        expected_fields,
        "manifest serializado deve ter exatamente as chaves do schema"
    );
    assert_eq!(
        serialized.get("schema").and_then(Value::as_str),
        Some("okpoly.asset/1")
    );
}

#[test]
fn schema_reconcilia_com_fontes_e_saidas() {
    let schema = load_schema();
    let defs = schema.get("$defs").expect("schema deve ter `$defs`");

    let source_def = defs
        .get("ManifestSource")
        .expect("$defs deve ter ManifestSource");
    let source_fields = expected_set(&["path", "sha256"]);
    assert_eq!(required_set(source_def, "ManifestSource"), source_fields);
    assert_eq!(
        keys_of(
            source_def
                .get("properties")
                .expect("ManifestSource.properties"),
            "ManifestSource.properties"
        ),
        source_fields
    );
    assert_eq!(
        source_def.get("additionalProperties"),
        Some(&Value::Bool(false))
    );

    let output_def = defs
        .get("ManifestOutput")
        .expect("$defs deve ter ManifestOutput");
    let output_fields = expected_set(&["path", "sha256", "bytes"]);
    assert_eq!(required_set(output_def, "ManifestOutput"), output_fields);
    assert_eq!(
        keys_of(
            output_def
                .get("properties")
                .expect("ManifestOutput.properties"),
            "ManifestOutput.properties"
        ),
        output_fields
    );
    assert_eq!(
        output_def.get("additionalProperties"),
        Some(&Value::Bool(false))
    );
    assert_eq!(
        output_def
            .get("properties")
            .and_then(|p| p.get("bytes"))
            .and_then(|b| b.get("type"))
            .and_then(Value::as_str),
        Some("integer")
    );

    // `sources`/`outputs` referenciam as definições acima.
    let properties = schema.get("properties").expect("properties");
    assert_eq!(
        properties
            .get("sources")
            .and_then(|p| p.get("items"))
            .and_then(|i| i.get("$ref"))
            .and_then(Value::as_str),
        Some("#/$defs/ManifestSource")
    );
    assert_eq!(
        properties
            .get("outputs")
            .and_then(|p| p.get("items"))
            .and_then(|i| i.get("$ref"))
            .and_then(Value::as_str),
        Some("#/$defs/ManifestOutput")
    );

    // A serialização real de fonte e saída tem as mesmas chaves das definições.
    let manifest = sample_manifest();
    let source_json = serde_json::to_value(&manifest.sources[0]).expect("serializar fonte");
    assert_eq!(keys_of(&source_json, "fonte serializada"), source_fields);
    let output_json = serde_json::to_value(&manifest.outputs[0]).expect("serializar saída");
    assert_eq!(keys_of(&output_json, "saída serializada"), output_fields);
}
