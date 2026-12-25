//! Servidor HTTP std-only em `127.0.0.1`.
//!
//! Nesta etapa (PREV-3.1) só `GET /health` é roteado (200, body `ok`);
//! qualquer outra rota ou método responde 404. Rotas de prévias
//! (`/p/<id>`) entram em PREV-3.2.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

/// Porta padrão do servidor de prévias.
pub const DEFAULT_PORT: u16 = 4180;

/// Resposta HTTP simples: status numérico, cabeçalhos e corpo em texto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Status HTTP (ex.: `200`, `404`).
    pub status: u16,
    /// Cabeçalhos `(nome, valor)`, na ordem de envio.
    pub headers: Vec<(String, String)>,
    /// Corpo da resposta.
    pub body: String,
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
        out.extend_from_slice(self.body.as_bytes());
        out
    }
}

/// Liga em `127.0.0.1:port` e devolve o [`TcpListener`].
///
/// `port = 0` escolhe uma porta efêmera (útil em testes).
pub fn bind(port: u16) -> ok_core::Result<TcpListener> {
    Ok(TcpListener::bind(("127.0.0.1", port))?)
}

/// Roteia a requisição bruta e devolve a resposta correspondente.
///
/// Só `GET /health` tem rota: 200 com body `ok` e
/// `Content-Type: text/plain`. Qualquer outra rota ou método → 404.
pub fn handle_request(request: &str) -> Response {
    let mut parts = request.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    if method == "GET" && path == "/health" {
        Response {
            status: 200,
            headers: vec![("Content-Type".to_owned(), "text/plain".to_owned())],
            body: "ok".to_owned(),
        }
    } else {
        Response {
            status: 404,
            headers: vec![("Content-Type".to_owned(), "text/plain".to_owned())],
            body: "not found".to_owned(),
        }
    }
}

/// Atende conexões em loop até erro de [`TcpListener::accept`] ou I/O.
///
/// Lê a requisição até `\r\n\r\n` (buffer de 8 KiB), responde com
/// [`handle_request`] e fecha a conexão.
pub fn serve(listener: TcpListener) -> ok_core::Result<()> {
    for stream in listener.incoming() {
        let mut stream = stream?;
        handle_connection(&mut stream)?;
    }
    Ok(())
}

fn handle_connection(stream: &mut TcpStream) -> ok_core::Result<()> {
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
    let response = handle_request(&request);
    stream.write_all(&response.render())?;
    stream.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_responde_200_com_body_ok() {
        let response = handle_request("GET /health HTTP/1.1\r\n\r\n");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "ok");
        assert!(
            response
                .headers
                .iter()
                .any(|(name, value)| name == "Content-Type" && value == "text/plain"),
            "headers: {:?}",
            response.headers
        );
    }

    #[test]
    fn rota_desconhecida_responde_404() {
        assert_eq!(
            handle_request("GET /nao-existe HTTP/1.1\r\n\r\n").status,
            404
        );
        assert_eq!(handle_request("GET / HTTP/1.1\r\n\r\n").status, 404);
        assert_eq!(handle_request("POST /health HTTP/1.1\r\n\r\n").status, 404);
        assert_eq!(
            handle_request("GET /health/extra HTTP/1.1\r\n\r\n").status,
            404
        );
        assert_eq!(handle_request("").status, 404);
    }

    #[test]
    fn integracao_bind_porta_efemera_e_get_health() {
        let listener = bind(0).expect("bind na porta 0");
        let addr = listener.local_addr().expect("endereço local");
        assert_eq!(addr.ip().to_string(), "127.0.0.1");
        assert_ne!(addr.port(), 0);

        std::thread::spawn(move || {
            let _ = serve(listener);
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
    }
}
