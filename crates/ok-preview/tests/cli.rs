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

#[cfg(unix)]
#[test]
fn serve_shutdown_graceful_por_sigterm() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};

    let root = unique_temp_dir("sigterm");
    let root_arg = root.display().to_string();
    let mut child: Child = Command::new(env!("CARGO_BIN_EXE_okshot"))
        .args(["serve", "--port", "4181", "--root", &root_arg])
        .spawn()
        .expect("spawn okshot serve");

    // Poll em /health até responder 200 ou timeout (sem sleep fixo longo).
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut healthy = false;
    while Instant::now() < deadline {
        if let Ok(mut stream) = TcpStream::connect("127.0.0.1:4181") {
            let _ = stream.write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
            let mut raw = String::new();
            if stream.read_to_string(&mut raw).is_ok() && raw.starts_with("HTTP/1.1 200") {
                healthy = true;
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(healthy, "servidor não respondeu /health em 10 s");

    let pid = child.id().to_string();
    let status = Command::new("kill")
        .args(["-TERM", &pid])
        .status()
        .expect("kill disponível");
    assert!(status.success(), "kill -TERM falhou: {status:?}");

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut exit_status = None;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) => {
                exit_status = Some(status);
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(err) => panic!("falha ao aguardar término do processo: {err}"),
        }
    }
    let status = exit_status.expect("processo não terminou após SIGTERM em 10 s");
    assert!(
        status.success(),
        "shutdown graceful deve terminar com exit 0, obtido: {status:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}
