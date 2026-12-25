use std::path::PathBuf;
use std::process::{Command, Output};

fn unique_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ok-preview-cli-prev-4-1-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn run_okshot(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_okshot"))
        .args(args)
        .output()
        .expect("executar okshot")
}

fn stdout_json(output: &Output) -> serde_json::Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(text.trim()).unwrap_or_else(|err| {
        panic!(
            "stdout não é JSON válido ({err}): {text:?} stderr: {:?}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

#[test]
fn put_json_emite_envelope_com_id_path_url_e_expires_at_e_stat_devolve_meta() {
    let root = unique_temp_dir("put-stat");
    std::fs::create_dir_all(&root).expect("criar root");
    let file = root.join("hello.txt");
    std::fs::write(&file, b"hello okshot").expect("escrever arquivo de entrada");

    let root_arg = root.display().to_string();
    let output = run_okshot(&[
        "put",
        file.to_str().expect("path utf8"),
        "--type",
        "text/plain",
        "--ttl",
        "600",
        "--port",
        "4180",
        "--root",
        &root_arg,
        "--json",
    ]);
    assert!(
        output.status.success(),
        "put falhou: stdout={:?} stderr={:?}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let json = stdout_json(&output);
    assert_eq!(json["ok"], serde_json::json!(true), "{json}");
    let data = &json["data"];
    let id = data["id"]
        .as_str()
        .expect("data.id deve ser string")
        .to_owned();
    assert!(!id.is_empty(), "{json}");
    assert!(
        data["path"].as_str().is_some_and(|p| !p.is_empty()),
        "{json}"
    );
    assert_eq!(
        data["url"],
        serde_json::json!(format!("http://127.0.0.1:4180/p/{id}")),
        "{json}"
    );
    let expires_at = data["expires_at"]
        .as_u64()
        .expect("data.expires_at deve ser número");
    assert!(expires_at > 0, "{json}");

    // O arquivo gravado deve existir no path reportado.
    let path = data["path"].as_str().expect("data.path");
    assert!(
        std::path::Path::new(path).is_file(),
        "path {path} não existe"
    );

    let stat = run_okshot(&["stat", &id, "--root", &root_arg, "--json"]);
    assert!(
        stat.status.success(),
        "stat falhou: stdout={:?} stderr={:?}",
        String::from_utf8_lossy(&stat.stdout),
        String::from_utf8_lossy(&stat.stderr)
    );
    let stat_json = stdout_json(&stat);
    assert_eq!(stat_json["ok"], serde_json::json!(true), "{stat_json}");
    assert_eq!(
        stat_json["data"]["id"],
        serde_json::json!(id),
        "{stat_json}"
    );
    assert_eq!(
        stat_json["data"]["name"],
        serde_json::json!("hello.txt"),
        "{stat_json}"
    );
    assert_eq!(
        stat_json["data"]["content_type"],
        serde_json::json!("text/plain"),
        "{stat_json}"
    );
    assert_eq!(
        stat_json["data"]["size"],
        serde_json::json!(12),
        "{stat_json}"
    );
    assert_eq!(
        stat_json["data"]["ttl_secs"],
        serde_json::json!(600),
        "{stat_json}"
    );
    assert_eq!(
        stat_json["data"]["expires_at"],
        serde_json::json!(expires_at),
        "{stat_json}"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn gc_json_devolve_contagem_zero_em_store_vazio() {
    let root = unique_temp_dir("gc-zero");
    let root_arg = root.display().to_string();
    let output = run_okshot(&["gc", "--root", &root_arg, "--json"]);
    assert!(
        output.status.success(),
        "gc falhou: stdout={:?} stderr={:?}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let json = stdout_json(&output);
    assert_eq!(json["ok"], serde_json::json!(true), "{json}");
    assert_eq!(json["data"]["removed"], serde_json::json!(0), "{json}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn erro_de_uso_com_json_emite_envelope_de_erro_e_exit_code_2() {
    let output = run_okshot(&["put", "--json"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let json = stdout_json(&output);
    assert_eq!(json["ok"], serde_json::json!(false), "{json}");
    assert_eq!(json["error"]["exit_code"], serde_json::json!(2), "{json}");
}
