//! Envelope `--json` `{ok, data, error}` para saída de CLIs `ok-*`.
//!
//! Em sucesso, o JSON contém `ok: true` e `data`; em falha, `ok: false`
//! e `error` com `message` e `exit_code`. Campos `None` são omitidos
//! da serialização.

use serde::{Deserialize, Serialize};

use crate::{OkError, Result};

/// Erro serializável dentro de um [`Envelope`] de falha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EnvelopeError {
    /// Mensagem do erro (formato `Display` do [`OkError`]).
    pub message: String,
    /// Código de saída correspondente ([`OkError::exit_code`]).
    pub exit_code: i32,
}

/// Envelope de resposta `--json`: `{ok, data, error}`.
///
/// `data` só aparece em sucesso e `error` só em falha, pois ambos
/// usam `skip_serializing_if` para `None`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope<T> {
    /// `true` em sucesso, `false` em falha.
    pub ok: bool,
    /// Payload de sucesso; ausente em falha.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    /// Detalhe da falha; ausente em sucesso.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<EnvelopeError>,
}

impl<T> Envelope<T> {
    /// Cria um envelope de sucesso com `data`.
    pub fn success(data: T) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error: None,
        }
    }

    /// Cria um envelope de falha a partir de um [`OkError`].
    pub fn failure(error: OkError) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(EnvelopeError {
                message: error.to_string(),
                exit_code: error.exit_code(),
            }),
        }
    }
}

/// Converte um [`Result`] em [`Envelope`]: `Ok` vira sucesso e
/// `Err` vira falha com o exit code do erro.
pub fn envelope_from_result<T>(result: Result<T>) -> Envelope<T> {
    match result {
        Ok(data) => Envelope::success(data),
        Err(error) => Envelope::failure(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn sucesso_serializa_ok_true_com_data_e_sem_error() {
        let envelope = Envelope::success(42_u32);
        let json = serde_json::to_value(&envelope).expect("serializar envelope");
        assert_eq!(json["ok"], Value::Bool(true));
        assert_eq!(json["data"], Value::Number(42.into()));
        assert!(json.get("error").is_none(), "{json}");
    }

    #[test]
    fn falha_de_execucao_serializa_ok_false_sem_data_com_error_e_exit_1() {
        let envelope: Envelope<u32> = Envelope::failure(OkError::execution("falhou"));
        let json = serde_json::to_value(&envelope).expect("serializar envelope");
        assert_eq!(json["ok"], Value::Bool(false));
        assert!(json.get("data").is_none(), "{json}");
        assert_eq!(json["error"]["exit_code"], Value::Number(1.into()));
        assert!(
            json["error"]["message"]
                .as_str()
                .is_some_and(|m| m.contains("falhou")),
            "{json}"
        );
    }

    #[test]
    fn falha_de_uso_serializa_exit_code_2() {
        let envelope: Envelope<u32> = Envelope::failure(OkError::usage("argumento inválido"));
        let json = serde_json::to_value(&envelope).expect("serializar envelope");
        assert_eq!(json["ok"], Value::Bool(false));
        assert!(json.get("data").is_none(), "{json}");
        assert_eq!(json["error"]["exit_code"], Value::Number(2.into()));
        assert!(
            json["error"]["message"]
                .as_str()
                .is_some_and(|m| m.contains("argumento inválido")),
            "{json}"
        );
    }

    #[test]
    fn envelope_from_result_preserva_sucesso_e_falha() {
        let ok: Envelope<u32> = envelope_from_result(Ok(7));
        assert!(ok.ok);
        assert_eq!(ok.data, Some(7));
        assert_eq!(ok.error, None);

        let err: Envelope<u32> = envelope_from_result(Err(OkError::usage("seed inválida")));
        assert!(!err.ok);
        assert_eq!(err.data, None);
        assert_eq!(err.error.as_ref().map(|e| e.exit_code), Some(2));
    }

    #[test]
    fn envelope_faz_round_trip_sem_perda() {
        let envelope = Envelope::success("ok".to_string());
        let json = serde_json::to_string(&envelope).expect("serializar");
        let back: Envelope<String> = serde_json::from_str(&json).expect("desserializar");
        assert_eq!(envelope, back);
    }
}
