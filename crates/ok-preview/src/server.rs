//! Servidor HTTP std-only em `127.0.0.1`.
//!
//! `GET /health` responde 200 com body `ok`; `GET /p/<id>` e
//! `GET /p/<id>/<name>` servem prévias do [`Store`]: 200 com o
//! `Content-Type` do `meta.json`, 404 para id inexistente / name
//! divergente e 410 para prévia expirada. Nunca lista diretórios:
//! qualquer outra rota ou método responde 404.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use crate::ops::Store;

/// Porta padrão do servidor de prévias.
pub const DEFAULT_PORT: u16 = 4180;

/// Intervalo padrão do GC automático do servidor, em segundos.
pub const DEFAULT_GC_INTERVAL_SECS: u64 = 60;

/// Intervalo de polling do loop principal quando não há conexões
/// pendentes (`WouldBlock`), em milissegundos.
pub const POLL_INTERVAL_MS: u64 = 100;

/// Resposta HTTP simples: status numérico, cabeçalhos e corpo em bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Status HTTP (ex.: `200`, `404`).
    pub status: u16,
    /// Cabeçalhos `(nome, valor)`, na ordem de envio.
    pub headers: Vec<(String, String)>,
    /// Corpo da resposta (bytes crus, pode ser binário).
    pub body: Vec<u8>,
}

impl Response {
    /// Serializa a resposta como bytes HTTP/1.1.
    ///
    /// Adiciona `Content-Length` e `Connection: close` ao fim dos
    /// cabeçalhos já presentes.
    fn render(&self) -> Vec<u8> {
        let reason = match self.status {
            200 => "OK",
            404 => "Not Found",
            410 => "Gone",
            _ => "OK",
        };
        let mut out = format!("HTTP/1.1 {} {reason}\r\n", self.status).into_bytes();
        for (name, value) in &self.headers {
            out.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
        }
        out.extend_from_slice(
            format!(
                "Content-Length: {}\r\nConnection: close\r\n\r\n",
                self.body.len()
            )
            .as_bytes(),
        );
        out.extend_from_slice(&self.body);
        out
    }
}

/// Liga em `127.0.0.1:port` e devolve o [`TcpListener`].
///
/// `port = 0` escolhe uma porta efêmera (útil em testes).
pub fn bind(port: u16) -> ok_core::Result<TcpListener> {
    Ok(TcpListener::bind(("127.0.0.1", port))?)
}

fn text_response(status: u16, body: &str) -> Response {
    Response {
        status,
        headers: vec![("Content-Type".to_owned(), "text/plain".to_owned())],
        body: body.as_bytes().to_vec(),
    }
}

fn not_found() -> Response {
    text_response(404, "not found")
}

fn is_expired_error(error: &ok_core::OkError) -> bool {
    matches!(
        error,
        ok_core::OkError::Execution { message } if message.starts_with("prévia expirada")
    ) || error.to_string().contains("prévia expirada")
}

/// Serve uma prévia via `store.get(id)`: 200 com `Content-Type` do
/// meta e bytes do arquivo; 410 se expirada; 404 nos demais erros.
/// Quando `name` é `Some`, ele já foi validado com
/// [`ok_core::sanitize_relative_path`] e só serve se igual a
/// `meta.name` (senão 404).
fn preview_response(store: &Store, id: &str, name: Option<PathBuf>) -> Response {
    match store.get(id) {
        Ok((meta, data)) => {
            if name
                .as_ref()
                .is_some_and(|requested| requested.to_string_lossy() != meta.name)
            {
                return not_found();
            }
            Response {
                status: 200,
                headers: vec![("Content-Type".to_owned(), meta.content_type)],
                body: data,
            }
        }
        Err(error) if is_expired_error(&error) => text_response(410, "gone"),
        Err(_) => not_found(),
    }
}

/// Roteia a requisição bruta e devolve a resposta correspondente.
///
/// Descarte a query string (`?...`) do path. `GET /health`: 200 com
/// body `ok` e `Content-Type: text/plain`. `GET /p/<id>` e
/// `GET /p/<id>/<name>`: via [`preview_response`]. Qualquer outra
/// rota ou método → 404.
pub fn handle_request(store: &Store, request: &str) -> Response {
    let mut parts = request.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let raw_path = parts.next().unwrap_or("");
    let path = raw_path.split('?').next().unwrap_or("");

    if method != "GET" {
        return not_found();
    }
    if path == "/health" {
        return text_response(200, "ok");
    }
    let Some(rest) = path.strip_prefix("/p/") else {
        return not_found();
    };
    if rest.is_empty() {
        return not_found();
    }
    let (id, name) = match rest.split_once('/') {
        Some((id, name)) => (id, Some(name)),
        None => (rest, None),
    };
    if id.is_empty() {
        return not_found();
    }
    let Some(name) = name else {
        return preview_response(store, id, None);
    };
    if name.is_empty() {
        return not_found();
    }
    let Ok(sanitized) = ok_core::sanitize_relative_path(name) else {
        return not_found();
    };
    preview_response(store, id, Some(sanitized))
}

/// Thread de GC automático: dorme `interval`, roda `store.gc()`
/// (ignorando erros) e sai quando `shutdown` é `true`, verificando a
/// flag antes de dormir e após acordar.
fn gc_loop(store: Store, shutdown: Arc<AtomicBool>, interval: Duration) {
    while !shutdown.load(Ordering::SeqCst) {
        std::thread::sleep(interval);
        if shutdown.load(Ordering::SeqCst) {
            return;
        }
        let _ = store.gc();
    }
}

/// Serve com o intervalo padrão de GC ([`DEFAULT_GC_INTERVAL_SECS`]).
///
/// Liga o listener em modo não-bloqueante, spawna a thread de GC
/// automático e atende conexões até `shutdown` ser `true` (então
/// retorna `Ok(())`) ou até erro de [`TcpListener::accept`] /
/// [`handle_connection`] (então retorna o erro).
pub fn serve(
    listener: TcpListener,
    store: Store,
    shutdown: Arc<AtomicBool>,
) -> ok_core::Result<()> {
    serve_with_gc_interval(
        listener,
        store,
        shutdown,
        Duration::from_secs(DEFAULT_GC_INTERVAL_SECS),
    )
}

/// Serve com intervalo de GC explícito (útil em testes).
pub fn serve_with_gc_interval(
    listener: TcpListener,
    store: Store,
    shutdown: Arc<AtomicBool>,
    gc_interval: Duration,
) -> ok_core::Result<()> {
    listener.set_nonblocking(true)?;
    std::thread::spawn({
        let gc_store = store.clone();
        let gc_shutdown = shutdown.clone();
        move || gc_loop(gc_store, gc_shutdown, gc_interval)
    });

    loop {
        if shutdown.load(Ordering::SeqCst) {
            return Ok(());
        }
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                stream.set_nonblocking(false)?;
                handle_connection(&mut stream, &store)?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if shutdown.load(Ordering::SeqCst) {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(POLL_INTERVAL_MS));
                if shutdown.load(Ordering::SeqCst) {
                    return Ok(());
                }
            }
            Err(error) => return Err(error.into()),
        }
    }
}

#[cfg(unix)]
static SHUTDOWN: OnceLock<Arc<AtomicBool>> = OnceLock::new();

#[cfg(unix)]
extern "C" fn on_signal(_signum: i32) {
    if let Some(flag) = SHUTDOWN.get() {
        flag.store(true, Ordering::SeqCst);
    }
}

#[cfg(unix)]
unsafe extern "C" {
    fn signal(signum: i32, handler: usize) -> usize;
}

/// Registra handlers de SIGINT (2) e SIGTERM (15) que setam `shutdown`.
///
/// O handler é registrado uma única vez por processo: a primeira
/// instalação vence e chamadas seguintes são ignoradas. O handler só
/// faz `shutdown.store(true, Ordering::SeqCst)` (sem I/O/alloc).
#[cfg(unix)]
pub fn install_signal_handlers(shutdown: Arc<AtomicBool>) {
    if SHUTDOWN.set(shutdown).is_err() {
        return;
    }
    unsafe {
        signal(2, on_signal as *const () as usize);
        signal(15, on_signal as *const () as usize);
    }
}

/// No-op fora de unix.
#[cfg(not(unix))]
pub fn install_signal_handlers(_shutdown: Arc<AtomicBool>) {}

fn handle_connection(stream: &mut TcpStream, store: &Store) -> ok_core::Result<()> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = [0_u8; 1024];
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.windows(4).any(|window| window == b"\r\n\r\n") || buffer.len() >= 8192 {
            break;
        }
    }
    let request = String::from_utf8_lossy(&buffer);
    let response = handle_request(store, &request);
    stream.write_all(&response.render())?;
    stream.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Duration;

    fn unique_temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("ok-preview-prev-3-2-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn empty_store(name: &str) -> (PathBuf, Store) {
        let root = unique_temp_dir(name);
        (root.clone(), Store::new(root))
    }

    #[test]
    fn health_responde_200_com_body_ok() {
        let (_root, store) = empty_store("health");
        let response = handle_request(&store, "GET /health HTTP/1.1\r\n\r\n");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, b"ok".to_vec());
        assert!(
            response
                .headers
                .iter()
                .any(|(name, value)| name == "Content-Type" && value == "text/plain"),
            "headers: {:?}",
            response.headers
        );
        let _ = std::fs::remove_dir_all(&_root);
    }

    #[test]
    fn rota_desconhecida_responde_404() {
        let (_root, store) = empty_store("rota-desconhecida");
        assert_eq!(
            handle_request(&store, "GET /nao-existe HTTP/1.1\r\n\r\n").status,
            404
        );
        assert_eq!(handle_request(&store, "GET / HTTP/1.1\r\n\r\n").status, 404);
        assert_eq!(
            handle_request(&store, "POST /health HTTP/1.1\r\n\r\n").status,
            404
        );
        assert_eq!(
            handle_request(&store, "GET /health/extra HTTP/1.1\r\n\r\n").status,
            404
        );
        assert_eq!(handle_request(&store, "").status, 404);
        assert_eq!(
            handle_request(&store, "GET /p/ HTTP/1.1\r\n\r\n").status,
            404
        );
        let _ = std::fs::remove_dir_all(&_root);
    }

    #[test]
    fn get_por_id_responde_200_com_content_type_e_bytes_identicos() {
        let (root, store) = empty_store("get-por-id");
        let data = vec![0_u8, 1, 2, 250, 251, 0, b'a'];
        store
            .put("abc123", "boom.ogg", "audio/ogg", &data, None)
            .expect("put");

        let response = handle_request(&store, "GET /p/abc123 HTTP/1.1\r\n\r\n");
        assert_eq!(response.status, 200, "resposta: {response:?}");
        assert_eq!(response.body, data);
        assert!(
            response
                .headers
                .iter()
                .any(|(name, value)| name == "Content-Type" && value == "audio/ogg"),
            "headers: {:?}",
            response.headers
        );

        // Query string é descartada.
        let with_query = handle_request(&store, "GET /p/abc123?foo=bar HTTP/1.1\r\n\r\n");
        assert_eq!(with_query.status, 200);
        assert_eq!(with_query.body, data);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn get_por_id_e_name_correto_200_e_errado_404() {
        let (root, store) = empty_store("get-id-name");
        let data = b"conteudo da previa".to_vec();
        store
            .put("def456", "a.png", "image/png", &data, None)
            .expect("put");

        let ok = handle_request(&store, "GET /p/def456/a.png HTTP/1.1\r\n\r\n");
        assert_eq!(ok.status, 200, "resposta: {ok:?}");
        assert_eq!(ok.body, data);
        assert!(
            ok.headers
                .iter()
                .any(|(name, value)| name == "Content-Type" && value == "image/png"),
            "headers: {:?}",
            ok.headers
        );

        let wrong = handle_request(&store, "GET /p/def456/outro.png HTTP/1.1\r\n\r\n");
        assert_eq!(wrong.status, 404, "name errado deve ser 404: {wrong:?}");

        let traversal = handle_request(&store, "GET /p/def456/../secret HTTP/1.1\r\n\r\n");
        assert_eq!(traversal.status, 404, "name com `..` deve ser 404");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn get_id_inexistente_responde_404() {
        let (root, store) = empty_store("id-inexistente");
        assert_eq!(
            handle_request(&store, "GET /p/nao-existe HTTP/1.1\r\n\r\n").status,
            404
        );
        assert_eq!(
            handle_request(&store, "GET /p/nao-existe/a.png HTTP/1.1\r\n\r\n").status,
            404
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn traversal_por_id_responde_404_e_nao_vaza_segredo_fora_do_root() {
        let base = unique_temp_dir("traversal-http");
        std::fs::create_dir_all(&base).expect("criar base");
        let root = base.join("store");
        let store = Store::new(root.clone());
        let secret_path = base.join("segredo.txt");
        std::fs::write(&secret_path, b"SEGREDO-FORA-DO-ROOT").expect("escrever segredo");
        store
            .put("legit", "a.txt", "text/plain", b"conteudo", None)
            .expect("put legítimo");

        for request in [
            "GET /p/.. HTTP/1.1\r\n\r\n",
            "GET /p/../x HTTP/1.1\r\n\r\n",
            "GET /p/../segredo.txt HTTP/1.1\r\n\r\n",
            "GET /p/legit/../segredo.txt HTTP/1.1\r\n\r\n",
            "GET /p/%2e%2e HTTP/1.1\r\n\r\n",
        ] {
            let response = handle_request(&store, request);
            assert_eq!(response.status, 404, "request {request:?}: {response:?}");
            assert!(
                !response
                    .body
                    .windows(b"SEGREDO".len())
                    .any(|w| w == b"SEGREDO"),
                "segredo vazou em {request:?}: {response:?}"
            );
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn get_expirado_responde_410() {
        let (root, store) = empty_store("expirado");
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

        let response = handle_request(&store, "GET /p/exp001 HTTP/1.1\r\n\r\n");
        assert_eq!(response.status, 410, "resposta: {response:?}");
        let by_name = handle_request(&store, "GET /p/exp001/a.txt HTTP/1.1\r\n\r\n");
        assert_eq!(by_name.status, 410, "resposta: {by_name:?}");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn integracao_bind_porta_efemera_e_get_health() {
        let (root, store) = empty_store("integracao");
        let listener = bind(0).expect("bind na porta 0");
        let addr = listener.local_addr().expect("endereço local");
        assert_eq!(addr.ip().to_string(), "127.0.0.1");
        assert_ne!(addr.port(), 0);

        std::thread::spawn(move || {
            let _ = serve(listener, store, Arc::new(AtomicBool::new(false)));
        });

        let mut stream = TcpStream::connect(addr).expect("conectar ao servidor");
        stream
            .write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .expect("escrever requisição");
        let mut raw = String::new();
        stream.read_to_string(&mut raw).expect("ler resposta");
        assert!(
            raw.starts_with("HTTP/1.1 200"),
            "status line inesperada: {raw:?}"
        );
        assert!(
            raw.contains("Content-Type: text/plain"),
            "resposta: {raw:?}"
        );
        assert!(raw.ends_with("ok"), "resposta: {raw:?}");

        let _ = std::fs::remove_dir_all(&root);
    }

    fn health_response(addr: std::net::SocketAddr) -> String {
        let mut stream = TcpStream::connect(addr).expect("conectar ao servidor");
        stream
            .write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .expect("escrever requisição");
        let mut raw = String::new();
        stream.read_to_string(&mut raw).expect("ler resposta");
        raw
    }

    #[test]
    fn gc_periodico_remove_expirado_e_servidor_continua_servindo() {
        let (root, store) = empty_store("gc-periodico");
        store
            .put(
                "exp001",
                "a.txt",
                "text/plain",
                b"oi",
                Some(Duration::from_secs(1)),
            )
            .expect("put com TTL de 1 s");
        let listener = bind(0).expect("bind na porta 0");
        let addr = listener.local_addr().expect("endereço local");
        let shutdown = Arc::new(AtomicBool::new(false));
        let flag = shutdown.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = serve_with_gc_interval(listener, store, flag, Duration::from_millis(200));
            let _ = tx.send(result);
        });

        std::thread::sleep(Duration::from_millis(1_600));
        assert!(
            !root.join("exp001").exists(),
            "GC automático deve remover a prévia expirada"
        );
        let raw = health_response(addr);
        assert!(
            raw.starts_with("HTTP/1.1 200"),
            "health deve continuar respondendo 200: {raw:?}"
        );

        shutdown.store(true, Ordering::SeqCst);
        let result = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("serve deve retornar após a flag de shutdown");
        assert!(result.is_ok(), "serve deve retornar Ok(()): {result:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn shutdown_por_flag_retorna_ok() {
        let (_root, store) = empty_store("shutdown-flag");
        let listener = bind(0).expect("bind na porta 0");
        let shutdown = Arc::new(AtomicBool::new(false));
        let flag = shutdown.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(serve(listener, store, flag));
        });
        std::thread::sleep(Duration::from_millis(100));
        shutdown.store(true, Ordering::SeqCst);
        let result = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("serve deve retornar após a flag de shutdown");
        assert!(result.is_ok(), "serve deve retornar Ok(()): {result:?}");
        let _ = std::fs::remove_dir_all(&_root);
    }
}
