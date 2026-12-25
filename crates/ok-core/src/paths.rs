//! Sanitização de paths relativos.
//!
//! Paths aceitos são sempre relativos ao projeto: sem `..`, sem
//! caminho absoluto e sem escrita fora da raiz. Entrada inválida
//! é erro de validação ([`OkError::validation`], exit code `2`),
//! antes de qualquer efeito colateral.

use std::path::{Component, Path, PathBuf};

use crate::{OkError, Result};

/// Sanitiza um path textual para um [`PathBuf`] relativo seguro.
///
/// Rejeita com [`OkError::validation`] (exit code `2`):
///
/// - caminho vazio;
/// - NUL (`\0`) em qualquer posição;
/// - caminho absoluto: `/...`, `\\...` (UNC) ou prefixo Windows
///   tipo `C:` (com `/` ou `\`);
/// - qualquer componente `..` ([`Component::ParentDir`]), em
///   qualquer separador (`/` ou `\`).
///
/// Normaliza componentes `.` ([`Component::CurDir`]) removendo-os
/// e devolve um [`PathBuf`] relativo só com componentes normais.
pub fn sanitize_relative_path(input: &str) -> Result<PathBuf> {
    if input.is_empty() {
        return Err(OkError::validation("caminho vazio"));
    }
    if input.contains('\0') {
        return Err(OkError::validation("caminho contém NUL"));
    }
    if input.starts_with('/') || input.starts_with('\\') {
        return Err(OkError::validation(format!(
            "caminho absoluto não permitido: {input}"
        )));
    }
    let bytes = input.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return Err(OkError::validation(format!(
            "caminho com prefixo Windows não permitido: {input}"
        )));
    }

    // Trata `\` como separador também (Windows), para que
    // `..\secret` e `a\..\..\b` sejam vistos como traversal
    // mesmo em plataformas Unix, onde `\` seria um caractere comum.
    let normalized = input.replace('\\', "/");
    let path = Path::new(&normalized);

    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                return Err(OkError::validation(format!(
                    "caminho com `..` não permitido: {input}"
                )));
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => {
                return Err(OkError::validation(format!(
                    "caminho absoluto não permitido: {input}"
                )));
            }
            Component::Normal(part) => out.push(part),
        }
    }

    if out.as_os_str().is_empty() {
        return Err(OkError::validation(format!(
            "caminho sem componente válido: {input}"
        )));
    }
    Ok(out)
}

/// Resolve `relative` dentro de `root`, sem escapar da raiz.
///
/// Sanitiza `relative` via [`sanitize_relative_path`] e junta o
/// resultado a `root`. Depois verifica, apenas por componentes
/// (lexicamente, sem tocar no filesystem), que o resultado
/// permanece dentro de `root`; qualquer escape é rejeitado com
/// [`OkError::validation`] (exit code `2`).
pub fn resolve_within(root: &Path, relative: &Path) -> Result<PathBuf> {
    let relative_str = relative
        .to_str()
        .ok_or_else(|| OkError::validation("caminho relativo não é UTF-8 válido"))?;
    let sanitized = sanitize_relative_path(relative_str)?;
    let joined = root.join(&sanitized);

    // Verificação lexical por componentes: o resultado deve
    // começar exatamente com os componentes de `root`.
    let root_components: Vec<Component> = root.components().collect();
    let joined_components: Vec<Component> = joined.components().collect();
    if joined_components.len() < root_components.len()
        || joined_components[..root_components.len()]
            .iter()
            .zip(root_components.iter())
            .any(|(joined, root_component)| joined != root_component)
    {
        return Err(OkError::validation(format!(
            "caminho escapa da raiz: {} dentro de {}",
            relative.display(),
            root.display()
        )));
    }
    // Defesa em profundidade: nenhum componente `..` pode
    // aparecer no resultado, mesmo que `root` já o trouxesse.
    if joined_components
        .iter()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(OkError::validation(format!(
            "caminho com `..` não permitido: {}",
            relative.display()
        )));
    }
    Ok(joined)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_validation(input: &str) {
        let error = sanitize_relative_path(input).expect_err("deve rejeitar");
        assert_eq!(error.exit_code(), 2, "input: {input:?}");
    }

    #[test]
    fn aceita_path_relativo_simples() {
        let result = sanitize_relative_path("assets/boom.ogg").expect("válido");
        assert_eq!(result, PathBuf::from("assets/boom.ogg"));
    }

    #[test]
    fn normaliza_curdir_inicial() {
        let result = sanitize_relative_path("./assets/x").expect("válido");
        assert_eq!(result, PathBuf::from("assets/x"));
    }

    #[test]
    fn normaliza_curdir_interno() {
        let result = sanitize_relative_path("assets/./boom.ogg").expect("válido");
        assert_eq!(result, PathBuf::from("assets/boom.ogg"));
    }

    #[test]
    fn rejeita_traversal() {
        for input in ["../secret", "a/../../b", "a/../b"] {
            assert_validation(input);
        }
    }

    #[test]
    fn rejeita_traversal_com_barra_invertida() {
        for input in [r"..\secret", r"a\..\..\b", r"a\..\b"] {
            assert_validation(input);
        }
    }

    #[test]
    fn rejeita_absoluto() {
        for input in ["/etc/passwd", r"\\server\share", r"C:\x"] {
            assert_validation(input);
        }
    }

    #[test]
    fn rejeita_absoluto_windows_com_barra_frente() {
        assert_validation("C:/x");
        assert_validation("d:foo");
    }

    #[test]
    fn rejeita_vazio_e_nul() {
        assert_validation("");
        assert_validation("a\u{0}b");
        assert_validation("\u{0}");
    }

    #[test]
    fn rejeita_apenas_curdir() {
        assert_validation(".");
        assert_validation("./");
    }

    #[test]
    fn resolve_within_aceita_dentro_da_raiz() {
        let result = resolve_within(Path::new("/project"), Path::new("assets/x")).expect("dentro");
        assert_eq!(result, Path::new("/project/assets/x"));
    }

    #[test]
    fn resolve_within_aceita_raiz_relativa() {
        let result = resolve_within(Path::new("project"), Path::new("assets/x")).expect("dentro");
        assert_eq!(result, Path::new("project/assets/x"));
    }

    #[test]
    fn resolve_within_rejeita_escape() {
        let error = resolve_within(Path::new("/project"), Path::new("../x")).expect_err("escape");
        assert_eq!(error.exit_code(), 2);
        let error =
            resolve_within(Path::new("/project"), Path::new("a/../../x")).expect_err("escape");
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn resolve_within_rejeita_absoluto() {
        let error =
            resolve_within(Path::new("/project"), Path::new("/etc/passwd")).expect_err("absoluto");
        assert_eq!(error.exit_code(), 2);
    }
}
