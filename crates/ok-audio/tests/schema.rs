use ok_audio::schema;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("tests/fixtures/{name}"))
        .unwrap_or_else(|e| panic!("fixture {name} deve existir: {e}"))
}

#[test]
fn valid_fixture_parses() {
    let doc = schema::parse(&fixture("valid.aok")).expect("valid.aok deve ser aceito");
    assert_eq!(doc.version, 1);
    assert_eq!(doc.sample_rate, 48_000);
    assert_eq!(doc.channels, 1);
    assert_eq!(doc.seed, Some(42));
    assert_eq!(doc.instruments.len(), 2);
    let sequencer = doc.sequencer.expect("valid.aok tem sequencer");
    assert_eq!(sequencer.steps.len(), 3);
}

#[test]
fn invalid_version_fails_with_exit_code_2() {
    let err =
        schema::parse(&fixture("invalid-version.aok")).expect_err("version 2 deve ser rejeitada");
    assert_eq!(err.exit_code(), 2);
}

#[test]
fn invalid_duplicate_name_fails_with_exit_code_2() {
    let err = schema::parse(&fixture("invalid-duplicate-name.aok"))
        .expect_err("nome duplicado deve ser rejeitado");
    assert_eq!(err.exit_code(), 2);
}

#[test]
fn invalid_note_fails_with_exit_code_2() {
    let err = schema::parse(&fixture("invalid-note.aok")).expect_err("nota H4 deve ser rejeitada");
    assert_eq!(err.exit_code(), 2);
}

#[test]
fn invalid_gain_fails_with_exit_code_2() {
    let err = schema::parse(&fixture("invalid-gain.aok")).expect_err("gain 1.5 deve ser rejeitado");
    assert_eq!(err.exit_code(), 2);
}

#[test]
fn truncated_json_fails_with_exit_code_1() {
    let text = fixture("valid.aok");
    let truncated = &text[..text.len() / 2];
    let err = schema::parse(truncated).expect_err("JSON truncado deve falhar");
    assert_eq!(err.exit_code(), 1);
}
