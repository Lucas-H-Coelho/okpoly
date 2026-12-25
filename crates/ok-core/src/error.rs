//! Erros padrão do monorepo, com mapeamento para códigos de saída.
//!
//! Convenção de exit codes (usada por todas as CLIs `ok-*`):
//!
//! - `0` — sucesso ([`EXIT_SUCCESS`]);
//! - `1` — erro de execução ([`EXIT_EXECUTION`]): falha durante a
//!   operação, incluindo I/O e JSON;
//! - `2` — erro de uso ou validação ([`EXIT_USAGE`]): entrada inválida
//!   ou argumentos incorretos, antes de qualquer efeito colateral.
//!
//! O alias [`Result`] é o único tipo de resultado de erro das crates
//! do monorepo; conversões via `?` de [`std::io::Error`] e
//! [`serde_json::Error`] caem em [`OkError`] com exit code `1`.

use thiserror::Error;

/// Código de saída de sucesso.
pub const EXIT_SUCCESS: i32 = 0;

/// Código de saída de erro de execução.
pub const EXIT_EXECUTION: i32 = 1;

/// Código de saída de erro de uso ou validação.
pub const EXIT_USAGE: i32 = 2;

/// Resultado padrão das crates do monorepo.
///
/// É um alias de `std::result::Result<T, OkError>`; prefira-o a
/// declarar `Result<T, ...>` com outro tipo de erro, para que o
/// mapeamento de exit code via [`OkError::exit_code`] seja uniforme.
pub type Result<T> = std::result::Result<T, OkError>;

/// Erro padrão do monorepo.
///
/// A categoria de cada variante define o exit code devolvido por
/// [`OkError::exit_code`]: uso/validação → `2`, execução → `1`.
#[derive(Debug, Error)]
pub enum OkError {
    /// Argumentos ou uso inválido (exit code `2`).
    #[error("uso inválido: {message}")]
    Usage {
        /// Contexto da falha de uso, exibido na mensagem.
        message: String,
    },

    /// Entrada inválida detectada na validação (exit code `2`).
    #[error("validação falhou: {message}")]
    Validation {
        /// Contexto da falha de validação, exibido na mensagem.
        message: String,
    },

    /// Falha durante a execução (exit code `1`).
    #[error("erro de execução: {message}")]
    Execution {
        /// Contexto da falha, exibido na mensagem.
        message: String,
    },

    /// Erro de I/O convertido de [`std::io::Error`] (exit code `1`).
    #[error("erro de I/O: {0}")]
    Io(#[from] std::io::Error),

    /// Erro de JSON convertido de [`serde_json::Error`] (exit code `1`).
    #[error("erro de JSON: {0}")]
    Json(#[from] serde_json::Error),
}

impl OkError {
    /// Cria um erro de uso (exit code `2`).
    pub fn usage(message: impl Into<String>) -> Self {
        Self::Usage {
            message: message.into(),
        }
    }

    /// Cria um erro de validação (exit code `2`).
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
        }
    }

    /// Cria um erro de execução (exit code `1`).
    pub fn execution(message: impl Into<String>) -> Self {
        Self::Execution {
            message: message.into(),
        }
    }

    /// Código de saída correspondente a esta categoria de erro.
    ///
    /// - uso/validação → [`EXIT_USAGE`] (`2`);
    /// - execução, I/O e JSON → [`EXIT_EXECUTION`] (`1`).
    ///
    /// # Exemplos
    ///
    /// ```
    /// use ok_core::{EXIT_USAGE, OkError};
    ///
    /// assert_eq!(OkError::usage("argumento ausente").exit_code(), EXIT_USAGE);
    /// ```
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Usage { .. } | Self::Validation { .. } => EXIT_USAGE,
            Self::Execution { .. } | Self::Io(_) | Self::Json(_) => EXIT_EXECUTION,
        }
    }
}

/// Código de saída de um [`Result`]: `0` em sucesso, senão o exit
/// code do erro ([`OkError::exit_code`]).
pub fn exit_code_for_result<T>(result: &Result<T>) -> i32 {
    match result {
        Ok(_) => EXIT_SUCCESS,
        Err(error) => error.exit_code(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error as IoError, ErrorKind};

    #[test]
    fn uso_mapeia_para_exit_code_2() {
        let error = OkError::usage("argumento --seed ausente");
        assert_eq!(error.exit_code(), 2);
        assert_eq!(error.exit_code(), EXIT_USAGE);
    }

    #[test]
    fn validacao_mapeia_para_exit_code_2() {
        let error = OkError::validation("seed fora do intervalo");
        assert_eq!(error.exit_code(), 2);
        assert_eq!(error.exit_code(), EXIT_USAGE);
    }

    #[test]
    fn execucao_mapeia_para_exit_code_1() {
        let error = OkError::execution("falha ao gerar o asset");
        assert_eq!(error.exit_code(), 1);
        assert_eq!(error.exit_code(), EXIT_EXECUTION);
    }

    #[test]
    fn io_mapeia_para_exit_code_1_e_preserva_contexto() {
        let source = IoError::new(ErrorKind::NotFound, "arquivo ausente: manifest.json");
        let error = OkError::from(source);
        assert_eq!(error.exit_code(), 1);
        let message = error.to_string();
        assert!(message.contains("erro de I/O"), "{message}");
        assert!(
            message.contains("arquivo ausente: manifest.json"),
            "{message}"
        );
    }

    #[test]
    fn json_mapeia_para_exit_code_1_e_preserva_contexto() {
        let source = serde_json::from_str::<serde_json::Value>("{invalido")
            .expect_err("JSON inválido deve falhar");
        let error = OkError::from(source);
        assert_eq!(error.exit_code(), 1);
        let message = error.to_string();
        assert!(message.contains("erro de JSON"), "{message}");
        assert!(message.contains("key"), "{message}");
    }

    #[test]
    fn display_contem_o_contexto_de_cada_variante() {
        assert!(
            OkError::usage("uso: okpoly --help")
                .to_string()
                .contains("uso: okpoly --help")
        );
        assert!(
            OkError::validation("id vazio")
                .to_string()
                .contains("id vazio")
        );
        assert!(
            OkError::execution("disco cheio")
                .to_string()
                .contains("disco cheio")
        );
    }

    #[test]
    fn conversao_de_io_e_json_via_question_mark() {
        fn de_io() -> Result<String> {
            let bytes = std::fs::read("/caminho/inexistente/okpoly")?;
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }

        fn de_json() -> Result<serde_json::Value> {
            Ok(serde_json::from_str::<serde_json::Value>("não é json")?)
        }

        assert_eq!(de_io().expect_err("I/O deve falhar").exit_code(), 1);
        assert_eq!(de_json().expect_err("JSON deve falhar").exit_code(), 1);
    }

    #[test]
    fn resultado_de_sucesso_mapeia_para_exit_code_0() {
        let result: Result<u32> = Ok(42);
        assert_eq!(exit_code_for_result(&result), 0);
        assert_eq!(exit_code_for_result(&result), EXIT_SUCCESS);
    }

    #[test]
    fn resultado_de_erro_mapeia_pelo_exit_code_do_erro() {
        let usage: Result<()> = Err(OkError::usage("flag desconhecida"));
        assert_eq!(exit_code_for_result(&usage), 2);

        let execution: Result<()> = Err(OkError::execution("falhou"));
        assert_eq!(exit_code_for_result(&execution), 1);
    }
}
