//! Helper de `--seed`: parse e resolução com valor padrão.
//!
//! Seeds são inteiros `u64` não negativos; entrada inválida é erro
//! de uso (exit code `2`), antes de qualquer efeito colateral.

use crate::{OkError, Result};

/// Seed padrão quando `--seed` não é informado.
pub const DEFAULT_SEED: u64 = 0;

/// Parseia uma seed textual para `u64`.
///
/// Rejeita entradas vazias, não-inteiras e negativas com
/// [`OkError::usage`] (exit code `2`).
pub fn parse_seed(input: &str) -> Result<u64> {
    if input.is_empty() {
        return Err(OkError::usage("seed vazia"));
    }
    input
        .parse::<u64>()
        .map_err(|_| OkError::usage(format!("seed inválida: {input}")))
}

/// Resolve a seed efetiva a partir do valor bruto de `--seed`.
///
/// `None` devolve [`DEFAULT_SEED`]; `Some` é parseado via [`parse_seed`].
pub fn resolve_seed(input: Option<&str>) -> Result<u64> {
    match input {
        None => Ok(DEFAULT_SEED),
        Some(value) => parse_seed(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_seed_aceita_inteiro() {
        assert_eq!(parse_seed("42").expect("seed válida"), 42);
        assert_eq!(parse_seed("0").expect("seed zero"), 0);
    }

    #[test]
    fn parse_seed_rejeita_negativo_nao_inteiro_e_vazio() {
        for input in ["-1", "abc", ""] {
            let error = parse_seed(input).expect_err("seed inválida deve falhar");
            assert_eq!(error.exit_code(), 2, "input: {input:?}");
        }
    }

    #[test]
    fn resolve_seed_sem_argumento_devolve_default() {
        assert_eq!(resolve_seed(None).expect("default"), DEFAULT_SEED);
        assert_eq!(resolve_seed(None).expect("default"), 0);
    }

    #[test]
    fn resolve_seed_com_argumento_parseia_e_propaga_erro() {
        assert_eq!(resolve_seed(Some("42")).expect("seed válida"), 42);
        let error = resolve_seed(Some("-1")).expect_err("seed negativa deve falhar");
        assert_eq!(error.exit_code(), 2);
    }
}
