//! Helpers de TTL (tempo de vida) para pré­vias e outros artefatos
//! temporários.
//!
//! Aceita segundos puros (`"600"`), `"600s"`, `"10m"` e `"1h"`; entrada
//! inválida é erro de validação (exit code `2`), antes de qualquer efeito
//! colateral.

use std::time::{Duration, SystemTime};

use crate::{OkError, Result};

/// TTL padrão de prévia, em segundos (10 minutos).
pub const DEFAULT_TTL_SECS: u64 = 600;

/// Parseia um TTL textual para [`Duration`].
///
/// Aceita segundos puros (`"600"`), `"600s"`, `"10m"` e `"1h"`.
///
/// Rejeita com [`OkError::validation`] (exit code `2`) entradas vazias,
/// negativas, não-numéricas, com sufixo desconhecido (ex.: `"1d"`) ou que
/// causam overflow ao converter para segundos.
pub fn parse_ttl(input: &str) -> Result<Duration> {
    if input.is_empty() {
        return Err(OkError::validation("TTL vazio"));
    }

    let (number_part, multiplier) = match input.as_bytes().last() {
        Some(b's') => (&input[..input.len() - 1], 1_u64),
        Some(b'm') => (&input[..input.len() - 1], 60_u64),
        Some(b'h') => (&input[..input.len() - 1], 3_600_u64),
        Some(byte) if byte.is_ascii_alphabetic() => {
            return Err(OkError::validation(format!(
                "sufixo de TTL desconhecido: {input}"
            )));
        }
        _ => (input, 1_u64),
    };

    if number_part.is_empty() || !number_part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(OkError::validation(format!("TTL inválido: {input}")));
    }

    let value: u64 = number_part
        .parse()
        .map_err(|_| OkError::validation(format!("TTL inválido: {input}")))?;
    let total_secs = value
        .checked_mul(multiplier)
        .ok_or_else(|| OkError::validation(format!("TTL excede o máximo: {input}")))?;

    Ok(Duration::from_secs(total_secs))
}

/// Formata um [`Duration`] como TTL canônico.
///
/// Usa a maior unidade que divide exatamente o total em segundos:
/// `3600` → `"1h"`, `600` → `"10m"`, `90` → `"90s"`.
pub fn format_ttl(duration: Duration) -> String {
    let secs = duration.as_secs();
    if duration.subsec_nanos() == 0 {
        if secs > 0 && secs.is_multiple_of(3_600) {
            return format!("{}h", secs / 3_600);
        }
        if secs > 0 && secs.is_multiple_of(60) {
            return format!("{}m", secs / 60);
        }
    }
    format!("{secs}s")
}

/// Instante de expiração: `created + ttl`.
pub fn expires_at(created: SystemTime, ttl: Duration) -> SystemTime {
    created + ttl
}

/// `true` quando `now >= created + ttl` (no vencimento já está expirado).
pub fn is_expired(created: SystemTime, ttl: Duration, now: SystemTime) -> bool {
    now >= expires_at(created, ttl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ttl_secs_e_600() {
        assert_eq!(DEFAULT_TTL_SECS, 600);
    }

    #[test]
    fn parse_ttl_aceita_segundos_puros_e_sufixos() {
        assert_eq!(parse_ttl("600").expect("600"), Duration::from_secs(600));
        assert_eq!(parse_ttl("600s").expect("600s"), Duration::from_secs(600));
        assert_eq!(parse_ttl("10m").expect("10m"), Duration::from_secs(600));
        assert_eq!(parse_ttl("1h").expect("1h"), Duration::from_secs(3_600));
    }

    #[test]
    fn parse_ttl_rejeita_invalidos_com_exit_code_2() {
        for input in ["-1", "abc", "1d", ""] {
            let error = parse_ttl(input).expect_err("TTL inválido deve falhar");
            assert_eq!(error.exit_code(), 2, "input: {input:?}");
        }
    }

    #[test]
    fn parse_ttl_rejeita_overflow() {
        // Número maior que u64::MAX.
        let error = parse_ttl("99999999999999999999999999").expect_err("overflow deve falhar");
        assert_eq!(error.exit_code(), 2);
        // u64::MAX em horas estoura ao multiplicar por 3600.
        let error = parse_ttl("18446744073709551615h").expect_err("overflow deve falhar");
        assert_eq!(error.exit_code(), 2);
    }

    #[test]
    fn format_ttl_usa_maior_unidade_que_divide_exatamente() {
        assert_eq!(format_ttl(Duration::from_secs(3_600)), "1h");
        assert_eq!(format_ttl(Duration::from_secs(600)), "10m");
        assert_eq!(format_ttl(Duration::from_secs(90)), "90s");
    }

    #[test]
    fn format_e_parse_sao_ida_e_volta() {
        for secs in [3_600_u64, 600, 90] {
            let duration = Duration::from_secs(secs);
            let parsed = parse_ttl(&format_ttl(duration)).expect("round-trip");
            assert_eq!(parsed, duration, "secs: {secs}");
        }
    }

    #[test]
    fn expiracao_antes_no_vencimento_e_depois() {
        let created = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000);
        let ttl = Duration::from_secs(DEFAULT_TTL_SECS as u64);

        assert_eq!(expires_at(created, ttl), created + ttl);

        let before = created + Duration::from_secs(599);
        assert!(!is_expired(created, ttl, before));

        let at = created + ttl;
        assert!(is_expired(created, ttl, at));

        let after = created + Duration::from_secs(601);
        assert!(is_expired(created, ttl, after));
    }
}
