//! Constantes de convenção canônicas do monorepo.
//!
//! Estas constantes centralizam as decisões já tomadas em
//! `docs/formats.md` e `docs/architecture.md`, para que todas as crates
//! usem os mesmos valores em vez de duplicá-los:
//!
//! - comprimento: metro (1 unidade = 1 m);
//! - eixo vertical: Y-up, mão direita (glTF 2.0);
//! - áudio: taxa de amostragem de 48 kHz;
//! - tempo: milissegundos (ms) e segundos (s), com os fatores de
//!   conversão entre eles e entre amostras e ms.
//!
//! Detalhes não especificados nos docs não foram inventados: apenas os
//! valores acima e as conversões aritméticas diretas entre eles.

/// Nome da unidade canônica de comprimento: o metro.
pub const LENGTH_UNIT_NAME: &str = "m";

/// Quantos metros corresponde a uma unidade de comprimento canônica.
///
/// Os formatos canônicos (glTF 2.0) usam metros: 1 unidade = 1 m.
pub const METERS_PER_UNIT: f64 = 1.0;

/// Nome do eixo vertical canônico: `Y` (Y-up).
pub const UP_AXIS_NAME: &str = "Y";

/// Índice do eixo vertical em um vetor `[x, y, z]`: o segundo componente.
///
/// Convém ao sistema Y-up, mão direita, usado pelo glTF 2.0.
pub const UP_AXIS_INDEX: usize = 1;

/// Taxa de amostragem de áudio canônica, em Hz (48 kHz).
///
/// É a taxa do WAV mestre de `ok-audio` (ver `docs/formats.md`).
pub const AUDIO_SAMPLE_RATE_HZ: u32 = 48_000;

/// Quantos milissegundos há em um segundo.
pub const MILLISECONDS_PER_SECOND: f64 = 1_000.0;

/// Quantos segundos há em um milissegundo.
pub const SECONDS_PER_MILLISECOND: f64 = 0.001;

/// Quantas amostras de áudio há em um milissegundo, à taxa canônica.
///
/// Derivado de [`AUDIO_SAMPLE_RATE_HZ`]: 48 000 amostras/s ÷ 1 000 ms/s.
pub const SAMPLES_PER_MILLISECOND: f64 = 48.0;

/// Converte milissegundos para segundos.
///
/// # Exemplos
///
/// ```
/// use ok_core::ms_to_seconds;
///
/// assert_eq!(ms_to_seconds(1_000.0), 1.0);
/// assert_eq!(ms_to_seconds(250.0), 0.25);
/// ```
pub fn ms_to_seconds(ms: f64) -> f64 {
    ms * SECONDS_PER_MILLISECOND
}

/// Converte segundos para milissegundos.
///
/// # Exemplos
///
/// ```
/// use ok_core::seconds_to_ms;
///
/// assert_eq!(seconds_to_ms(1.0), 1_000.0);
/// assert_eq!(seconds_to_ms(0.25), 250.0);
/// ```
pub fn seconds_to_ms(seconds: f64) -> f64 {
    seconds * MILLISECONDS_PER_SECOND
}

/// Converte uma quantidade de amostras de áudio para milissegundos,
/// à taxa canônica de [`AUDIO_SAMPLE_RATE_HZ`].
///
/// # Exemplos
///
/// ```
/// use ok_core::samples_to_ms;
///
/// assert_eq!(samples_to_ms(48_000), 1_000.0);
/// assert_eq!(samples_to_ms(48), 1.0);
/// ```
pub fn samples_to_ms(samples: u64) -> f64 {
    samples as f64 / SAMPLES_PER_MILLISECOND
}

/// Converte milissegundos para uma quantidade de amostras de áudio,
/// à taxa canônica de [`AUDIO_SAMPLE_RATE_HZ`].
///
/// O resultado é arredondado para o inteiro mais próximo, pois o
/// número de amostras é sempre inteiro.
///
/// # Exemplos
///
/// ```
/// use ok_core::ms_to_samples;
///
/// assert_eq!(ms_to_samples(1_000.0), 48_000);
/// assert_eq!(ms_to_samples(1.0), 48);
/// ```
pub fn ms_to_samples(ms: f64) -> u64 {
    (ms * SAMPLES_PER_MILLISECOND).round() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comprimento_canonico_e_o_metro() {
        assert_eq!(LENGTH_UNIT_NAME, "m");
        assert_eq!(METERS_PER_UNIT, 1.0);
    }

    #[test]
    fn eixo_vertical_e_o_y() {
        assert_eq!(UP_AXIS_NAME, "Y");
        assert_eq!(UP_AXIS_INDEX, 1);
    }

    #[test]
    fn taxa_de_amostragem_e_48_khz() {
        assert_eq!(AUDIO_SAMPLE_RATE_HZ, 48_000);
        assert_eq!(SAMPLES_PER_MILLISECOND, 48.0);
    }

    #[test]
    fn fatores_de_tempo_ms_e_s() {
        assert_eq!(MILLISECONDS_PER_SECOND, 1_000.0);
        assert_eq!(SECONDS_PER_MILLISECOND, 0.001);
    }

    #[test]
    fn ms_para_s_valores() {
        assert_eq!(ms_to_seconds(0.0), 0.0);
        assert_eq!(ms_to_seconds(1_000.0), 1.0);
        assert_eq!(ms_to_seconds(250.0), 0.25);
        assert_eq!(ms_to_seconds(1.0), 0.001);
    }

    #[test]
    fn s_para_ms_valores() {
        assert_eq!(seconds_to_ms(0.0), 0.0);
        assert_eq!(seconds_to_ms(1.0), 1_000.0);
        assert_eq!(seconds_to_ms(0.25), 250.0);
        assert_eq!(seconds_to_ms(0.001), 1.0);
    }

    #[test]
    fn ms_para_s_e_volta_preserva_o_valor() {
        for ms in [0.0, 1.0, 250.0, 250.5, 1_000.0, 60_000.0] {
            assert_eq!(seconds_to_ms(ms_to_seconds(ms)), ms);
        }
    }

    #[test]
    fn s_para_ms_e_volta_preserva_o_valor() {
        for seconds in [0.0, 0.001, 0.25, 1.0, 60.0] {
            assert_eq!(ms_to_seconds(seconds_to_ms(seconds)), seconds);
        }
    }

    #[test]
    fn amostras_para_ms_valores() {
        assert_eq!(samples_to_ms(0), 0.0);
        assert_eq!(samples_to_ms(48), 1.0);
        assert_eq!(samples_to_ms(48_000), 1_000.0);
    }

    #[test]
    fn ms_para_amostras_valores() {
        assert_eq!(ms_to_samples(0.0), 0);
        assert_eq!(ms_to_samples(1.0), 48);
        assert_eq!(ms_to_samples(1_000.0), 48_000);
    }

    #[test]
    fn amostras_para_ms_e_volta_preserva_a_quantidade() {
        for samples in [0_u64, 1, 48, 48_001, 48_000, 96_000] {
            assert_eq!(ms_to_samples(samples_to_ms(samples)), samples);
        }
    }
}
