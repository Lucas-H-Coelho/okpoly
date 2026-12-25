//! Hash SHA-256 em hex minúsculo, para bytes e para arquivos.
//!
//! `sha256_file` lê o arquivo em streaming (chunks via [`BufReader`]),
//! sem carregar o conteúdo inteiro em memória.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

/// Formata um digest SHA-256 como hex minúsculo.
fn hex_digest(digest: [u8; 32]) -> String {
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

/// Calcula o SHA-256 de `data` e devolve o hex minúsculo.
///
/// # Exemplos
///
/// ```
/// use ok_core::sha256_bytes;
///
/// assert_eq!(
///     sha256_bytes(b"abc"),
///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
/// );
/// ```
pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex_digest(hasher.finalize().into())
}

/// Calcula o SHA-256 do arquivo em `path` e devolve o hex minúsculo.
///
/// Lê o arquivo em streaming, em chunks, em vez de carregá-lo inteiro
/// em memória. Propaga erros de I/O (arquivo ausente, permissão etc.).
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(hex_digest(hasher.finalize().into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn sha256_bytes_vazio() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256_bytes_abc() {
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn sha256_bytes_hello_world() {
        assert_eq!(
            sha256_bytes(b"hello world"),
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
    }

    #[test]
    fn sha256_file_arquivo_temporario() {
        let path = std::env::temp_dir().join(format!("ok-core-sha256-{}.bin", std::process::id()));
        fs::write(&path, b"hello world").expect("escrever arquivo temporário");

        let result = sha256_file(&path);
        let cleanup = fs::remove_file(&path);

        assert_eq!(
            result.expect("ler arquivo temporário"),
            "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
        );
        cleanup.expect("remover arquivo temporário");
    }
}
