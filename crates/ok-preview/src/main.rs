//! CLI `okshot`: `serve`, `put`, `show`, `gc`, `stat`.
//!
//! Parse manual de `std::env::args` (sem clap). Com `--json`, toda
//! saída é o envelope [`ok_core::Envelope`] serializado com
//! `serde_json`; sem `--json`, linha legível. Códigos de saída via
//! [`ok_core::exit_code_for_result`] (2 uso/validação, 1 execução).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ok_core::{Envelope, OkError, Result};
use ok_preview::{
    DEFAULT_MAX_STORE_BYTES, DEFAULT_PORT, PreviewMeta, Store, bind, default_store_root, id_for,
    install_signal_handlers, preview_dir, serve,
};
use serde::Serialize;

#[derive(Debug, Clone, Default)]
struct Args {
    json: bool,
    port: Option<u16>,
    root: Option<PathBuf>,
    name: Option<String>,
    content_type: Option<String>,
    ttl: Option<String>,
    positional: Vec<String>,
}

#[derive(Debug, Serialize)]
struct PutOutput {
    id: String,
    path: String,
    url: String,
    expires_at: u64,
}

#[derive(Debug, Serialize)]
struct MetaOutput {
    id: String,
    name: String,
    content_type: String,
    created_unix: u64,
    ttl_secs: u64,
    size: u64,
    path: String,
    url: String,
    expires_at: u64,
}

#[derive(Debug, Serialize)]
struct GcOutput {
    removed: usize,
}

#[derive(Debug, Serialize)]
struct ServeOutput {
    port: u16,
    root: String,
    url: String,
}

fn usage() -> ! {
    eprintln!(
        "uso: okshot <serve|put|show|gc|stat> [opções]\n\
         \n\
         serve [--port N] [--root DIR]\n\
         put <file> [--name N] [--type CT] [--ttl T] [--port N] [--root DIR]\n\
         show <id> [--root DIR]\n\
         gc [--root DIR]\n\
         stat <id> [--root DIR]\n\
         \n\
         flags globais: --json"
    );
    std::process::exit(2);
}

fn take_flag_value<I: Iterator<Item = String>>(
    flag: &str,
    inline_value: Option<String>,
    iter: &mut I,
) -> Result<String> {
    if let Some(value) = inline_value {
        return Ok(value);
    }
    iter.next()
        .ok_or_else(|| OkError::usage(format!("flag {flag} exige um valor")))
}

fn parse_args() -> Result<Args> {
    let mut args = Args::default();
    let mut iter = std::env::args().skip(1).peekable();
    while let Some(arg) = iter.next() {
        // Formas --flag=valor e --flag valor.
        let (flag, inline_value) = match arg.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => {
                (flag.to_owned(), Some(value.to_owned()))
            }
            _ => (arg.clone(), None),
        };
        match flag.as_str() {
            "--json" => {
                if inline_value.is_some() {
                    return Err(OkError::usage("--json não aceita valor"));
                }
                args.json = true;
            }
            "--port" => {
                let value = take_flag_value("--port", inline_value, &mut iter)?;
                args.port = Some(
                    value
                        .parse::<u16>()
                        .map_err(|_| OkError::usage(format!("--port inválida: {value}")))?,
                );
            }
            "--root" => {
                args.root = Some(PathBuf::from(take_flag_value(
                    "--root",
                    inline_value,
                    &mut iter,
                )?));
            }
            "--name" => {
                args.name = Some(take_flag_value("--name", inline_value, &mut iter)?);
            }
            "--type" => {
                args.content_type = Some(take_flag_value("--type", inline_value, &mut iter)?);
            }
            "--ttl" => {
                args.ttl = Some(take_flag_value("--ttl", inline_value, &mut iter)?);
            }
            "--help" | "-h" | "help" => usage(),
            other if other.starts_with('-') => {
                return Err(OkError::usage(format!("flag desconhecida: {other}")));
            }
            other => args.positional.push(other.to_owned()),
        }
    }
    Ok(args)
}

fn is_json_in_raw_args() -> bool {
    std::env::args().any(|arg| arg == "--json" || arg.starts_with("--json="))
}

fn emit_json<T: Serialize>(json: bool, data: T, human: String) -> Result<()> {
    if json {
        let envelope = Envelope::success(data);
        println!("{}", serde_json::to_string(&envelope)?);
    } else {
        println!("{human}");
    }
    Ok(())
}

fn resolve_root(args: &Args) -> Result<PathBuf> {
    match &args.root {
        Some(root) => Ok(root.clone()),
        None => default_store_root(),
    }
}

fn url_for(port: u16, id: &str) -> String {
    format!("http://127.0.0.1:{port}/p/{id}")
}

fn meta_output(root: &Path, port: u16, meta: &PreviewMeta) -> MetaOutput {
    MetaOutput {
        id: meta.id.clone(),
        name: meta.name.clone(),
        content_type: meta.content_type.clone(),
        created_unix: meta.created_unix,
        ttl_secs: meta.ttl_secs,
        size: meta.size,
        path: preview_dir(root, &meta.id)
            .join(&meta.name)
            .display()
            .to_string(),
        url: url_for(port, &meta.id),
        expires_at: meta.created_unix.saturating_add(meta.ttl_secs),
    }
}

fn content_type_for(name: &str) -> String {
    let ext = Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp3" => "audio/mpeg",
        "json" => "application/json",
        "txt" => "text/plain",
        "gltf" => "model/gltf+json",
        "glb" => "model/gltf-binary",
        _ => "application/octet-stream",
    }
    .to_owned()
}

fn run_put(args: &Args) -> Result<()> {
    let Some(file) = args.positional.get(1) else {
        return Err(OkError::usage("put exige <file>"));
    };
    if args.positional.len() != 2 {
        return Err(OkError::usage("put aceita apenas um <file>"));
    }
    let root = resolve_root(args)?;
    let port = args.port.unwrap_or(DEFAULT_PORT);
    let data = std::fs::read(file)?;
    let name = match &args.name {
        Some(name) => name.clone(),
        None => Path::new(file)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty())
            .ok_or_else(|| OkError::usage(format!("nome de arquivo inválido: {file}")))?,
    };
    let content_type = match &args.content_type {
        Some(ct) => ct.clone(),
        None => content_type_for(&name),
    };
    let ttl: Option<Duration> = match &args.ttl {
        Some(raw) => Some(ok_core::parse_ttl(raw)?),
        None => None,
    };
    // Id via `id_for` com o hash do conteúdo como source; determinístico
    // para (name, conteúdo).
    let id = id_for(
        "preview",
        &name,
        0,
        vec![ok_core::ManifestSource {
            path: name.clone(),
            sha256: ok_core::sha256_bytes(&data),
        }],
        BTreeMap::new(),
    );
    let meta = Store::with_max_bytes(root.clone(), DEFAULT_MAX_STORE_BYTES).put(
        &id,
        &name,
        &content_type,
        &data,
        ttl,
    )?;
    let output = PutOutput {
        id: meta.id.clone(),
        path: preview_dir(&root, &meta.id)
            .join(&meta.name)
            .display()
            .to_string(),
        url: url_for(port, &meta.id),
        expires_at: meta.created_unix.saturating_add(meta.ttl_secs),
    };
    emit_json(
        args.json,
        &output,
        format!(
            "{} {} {} expires_at={}",
            output.id, output.path, output.url, output.expires_at
        ),
    )
}

fn run_show(args: &Args) -> Result<()> {
    let Some(id) = args.positional.get(1) else {
        return Err(OkError::usage("show exige <id>"));
    };
    if args.positional.len() != 2 {
        return Err(OkError::usage("show aceita apenas um <id>"));
    }
    let root = resolve_root(args)?;
    let port = args.port.unwrap_or(DEFAULT_PORT);
    let (meta, _data) = Store::new(root.clone()).get(id)?;
    let output = meta_output(&root, port, &meta);
    emit_json(
        args.json,
        &output,
        format!(
            "{} {} {} size={} ttl_secs={} created_unix={} expires_at={} {}",
            output.id,
            output.name,
            output.content_type,
            output.size,
            output.ttl_secs,
            output.created_unix,
            output.expires_at,
            output.url
        ),
    )
}

fn run_stat(args: &Args) -> Result<()> {
    let Some(id) = args.positional.get(1) else {
        return Err(OkError::usage("stat exige <id>"));
    };
    if args.positional.len() != 2 {
        return Err(OkError::usage("stat aceita apenas um <id>"));
    }
    let root = resolve_root(args)?;
    let port = args.port.unwrap_or(DEFAULT_PORT);
    let meta = Store::new(root.clone()).stat(id)?;
    let output = meta_output(&root, port, &meta);
    emit_json(
        args.json,
        &output,
        format!(
            "{} {} {} size={} ttl_secs={} created_unix={} expires_at={} {}",
            output.id,
            output.name,
            output.content_type,
            output.size,
            output.ttl_secs,
            output.created_unix,
            output.expires_at,
            output.url
        ),
    )
}

fn run_gc(args: &Args) -> Result<()> {
    if args.positional.len() != 1 {
        return Err(OkError::usage("gc não aceita argumentos posicionais"));
    }
    let root = resolve_root(args)?;
    let removed = Store::new(root).gc()?;
    emit_json(
        args.json,
        GcOutput { removed },
        format!("removidos: {removed}"),
    )
}

fn run_serve(args: &Args) -> Result<()> {
    if args.positional.len() != 1 {
        return Err(OkError::usage("serve não aceita argumentos posicionais"));
    }
    let root = resolve_root(args)?;
    let port = args.port.unwrap_or(DEFAULT_PORT);
    let listener = bind(port)?;
    // Shutdown graceful: handlers de SIGINT/SIGTERM setam a flag
    // (registrados uma única vez por processo); `serve` retorna
    // `Ok(())` ao ver a flag e o processo termina com exit 0.
    let shutdown = Arc::new(AtomicBool::new(false));
    install_signal_handlers(shutdown.clone());
    emit_json(
        args.json,
        ServeOutput {
            port,
            root: root.display().to_string(),
            url: format!("http://127.0.0.1:{port}"),
        },
        format!(
            "servindo em http://127.0.0.1:{port} root={}",
            root.display()
        ),
    )?;
    serve(
        listener,
        Store::with_max_bytes(root, DEFAULT_MAX_STORE_BYTES),
        shutdown,
    )
}

fn dispatch(args: &Args) -> Result<()> {
    let Some(command) = args.positional.first() else {
        return Err(OkError::usage(
            "subcomando ausente: serve, put, show, gc ou stat",
        ));
    };
    match command.as_str() {
        "serve" => run_serve(args),
        "put" => run_put(args),
        "show" => run_show(args),
        "gc" => run_gc(args),
        "stat" => run_stat(args),
        other => Err(OkError::usage(format!("subcomando desconhecido: {other}"))),
    }
}

fn main() -> std::process::ExitCode {
    let result: Result<()> = parse_args().and_then(|args| dispatch(&args));
    let code = ok_core::exit_code_for_result(&result);
    match result {
        Ok(()) => std::process::ExitCode::from(ok_core::EXIT_SUCCESS as u8),
        Err(error) => {
            if is_json_in_raw_args() {
                let envelope: Envelope<serde_json::Value> = Envelope::failure(error);
                if let Ok(json) = serde_json::to_string(&envelope) {
                    println!("{json}");
                }
            } else {
                eprintln!("{error}");
            }
            std::process::ExitCode::from(code as u8)
        }
    }
}
