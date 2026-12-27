//! Schema `.aok` v1: tipos serde, [`parse`] e [`validate`].
//!
//! Regras de validação devolvem [`ok_core::OkError::validation`]
//! (exit 2); JSON malformado devolve [`ok_core::OkError::Json`]
//! (exit 1) via conversão de [`serde_json::Error`].

use std::collections::HashSet;

use ok_core::{OkError, Result};
use serde::{Deserialize, Serialize};

fn default_sample_rate() -> u32 {
    48_000
}

fn default_channels() -> u32 {
    1
}

fn default_detune_cents() -> f64 {
    0.0
}

/// Documento `.aok` v1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aok {
    pub version: u64,
    #[serde(default = "default_sample_rate")]
    pub sample_rate: u32,
    #[serde(default = "default_channels")]
    pub channels: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master: Option<Master>,
    pub instruments: Vec<Instrument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequencer: Option<Sequencer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Master {
    pub gain: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    pub name: String,
    pub oscillator: Oscillator,
    pub adsr: Adsr,
    pub gain: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<Filter>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OscillatorType {
    Sine,
    Square,
    Sawtooth,
    Triangle,
    Noise,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Oscillator {
    #[serde(rename = "type")]
    pub type_: OscillatorType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency: Option<f64>,
    #[serde(default = "default_detune_cents")]
    pub detune_cents: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adsr {
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterType {
    Lowpass,
    Highpass,
    Bandpass,
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filter {
    #[serde(rename = "type")]
    pub type_: FilterType,
    pub cutoff_hz: f64,
    pub resonance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sequencer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f64>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub instrument: String,
    pub note: String,
    pub start_step: i64,
    pub duration_steps: i64,
    pub velocity: f64,
}

/// Faz o parse de `text` como documento `.aok` v1 e valida o resultado.
///
/// JSON malformado resulta em [`OkError::Json`] (exit 1); conteúdo
/// estruturalmente válido mas fora das regras resulta em
/// [`OkError::validation`] (exit 2).
pub fn parse(text: &str) -> Result<Aok> {
    let doc: Aok = serde_json::from_str(text)?;
    validate(&doc)?;
    Ok(doc)
}

/// Valida um documento já desserializado, sem tocar em JSON.
pub fn validate(doc: &Aok) -> Result<()> {
    if doc.version != 1 {
        return Err(OkError::validation(format!(
            "version deve ser exatamente 1, recebido {}",
            doc.version
        )));
    }
    if doc.sample_rate != 48_000 {
        return Err(OkError::validation(format!(
            "sample_rate deve ser 48000, recebido {}",
            doc.sample_rate
        )));
    }
    if !matches!(doc.channels, 1 | 2) {
        return Err(OkError::validation(format!(
            "channels deve ser 1 ou 2, recebido {}",
            doc.channels
        )));
    }
    if doc.instruments.is_empty() {
        return Err(OkError::validation("instruments não pode ser vazio"));
    }

    let mut names: HashSet<&str> = HashSet::new();
    for instrument in &doc.instruments {
        if instrument.name.is_empty() {
            return Err(OkError::validation("nome de instrumento vazio"));
        }
        if !names.insert(instrument.name.as_str()) {
            return Err(OkError::validation(format!(
                "nome de instrumento duplicado: {}",
                instrument.name
            )));
        }
        validate_gain(
            instrument.gain,
            &format!("gain do instrumento {}", instrument.name),
        )?;
        validate_adsr(&instrument.adsr, &instrument.name)?;
        validate_oscillator(&instrument.oscillator, &instrument.name)?;
        if let Some(filter) = &instrument.filter {
            validate_filter(
                filter,
                &format!("filtro do instrumento {}", instrument.name),
            )?;
        }
    }

    if let Some(master) = &doc.master {
        validate_gain(master.gain, "gain do master")?;
        if let Some(filter) = &master.filter {
            validate_filter(filter, "filtro do master")?;
        }
    }

    if let Some(sequencer) = &doc.sequencer {
        if let Some(bpm) = sequencer.bpm
            && !(20.0..=300.0).contains(&bpm)
        {
            return Err(OkError::validation(format!("bpm fora de 20..=300: {bpm}")));
        }
        for step in &sequencer.steps {
            if !names.contains(step.instrument.as_str()) {
                return Err(OkError::validation(format!(
                    "step referencia instrumento inexistente: {}",
                    step.instrument
                )));
            }
            if !is_valid_note(&step.note) {
                return Err(OkError::validation(format!(
                    "nota malformada: {}",
                    step.note
                )));
            }
            if step.start_step < 0 {
                return Err(OkError::validation(format!(
                    "start_step negativo: {}",
                    step.start_step
                )));
            }
            if step.duration_steps < 1 {
                return Err(OkError::validation(format!(
                    "duration_steps deve ser >= 1: {}",
                    step.duration_steps
                )));
            }
            if !(0.0..=1.0).contains(&step.velocity) {
                return Err(OkError::validation(format!(
                    "velocity fora de 0..=1: {}",
                    step.velocity
                )));
            }
        }
    }

    Ok(())
}

fn validate_gain(gain: f64, context: &str) -> Result<()> {
    if !(0.0..=1.0).contains(&gain) {
        return Err(OkError::validation(format!(
            "{context} fora de 0..=1: {gain}"
        )));
    }
    Ok(())
}

fn validate_adsr(adsr: &Adsr, name: &str) -> Result<()> {
    if !(0.0..).contains(&adsr.attack) {
        return Err(OkError::validation(format!(
            "attack do instrumento {name} deve ser >= 0.0: {}",
            adsr.attack
        )));
    }
    if !(0.0..).contains(&adsr.decay) {
        return Err(OkError::validation(format!(
            "decay do instrumento {name} deve ser >= 0.0: {}",
            adsr.decay
        )));
    }
    if !(0.0..=1.0).contains(&adsr.sustain) {
        return Err(OkError::validation(format!(
            "sustain do instrumento {name} fora de 0..=1: {}",
            adsr.sustain
        )));
    }
    if !(0.0..).contains(&adsr.release) {
        return Err(OkError::validation(format!(
            "release do instrumento {name} deve ser >= 0.0: {}",
            adsr.release
        )));
    }
    Ok(())
}

fn validate_oscillator(oscillator: &Oscillator, name: &str) -> Result<()> {
    if oscillator.type_ != OscillatorType::Noise {
        let Some(frequency) = oscillator.frequency else {
            return Err(OkError::validation(format!(
                "frequency ausente para oscilador {name} de tipo {:?}",
                oscillator.type_
            )));
        };
        if !(20.0..=20_000.0).contains(&frequency) {
            return Err(OkError::validation(format!(
                "frequency do instrumento {name} fora de 20..=20000: {frequency}"
            )));
        }
    }
    if !(-100.0..=100.0).contains(&oscillator.detune_cents) {
        return Err(OkError::validation(format!(
            "detune_cents do instrumento {name} fora de -100..=100: {}",
            oscillator.detune_cents
        )));
    }
    Ok(())
}

fn validate_filter(filter: &Filter, context: &str) -> Result<()> {
    if !(20.0..=24_000.0).contains(&filter.cutoff_hz) {
        return Err(OkError::validation(format!(
            "cutoff_hz de {context} fora de 20..=24000: {}",
            filter.cutoff_hz
        )));
    }
    if !(0.0..=1.0).contains(&filter.resonance) {
        return Err(OkError::validation(format!(
            "resonance de {context} fora de 0..=1: {}",
            filter.resonance
        )));
    }
    Ok(())
}

/// Nota válida: letra `A`-`G` maiúscula, opcional `#` ou `b`, oitava
/// de um único dígito `0`-`9` (ex.: `C4`, `A#3`, `Bb2`, `C0`, `C9`).
pub fn is_valid_note(note: &str) -> bool {
    let bytes = note.as_bytes();
    if bytes.len() != 2 && bytes.len() != 3 {
        return false;
    }
    if !matches!(bytes[0], b'A'..=b'G') {
        return false;
    }
    match bytes.len() {
        2 => bytes[1].is_ascii_digit(),
        _ => matches!(bytes[1], b'#' | b'b') && bytes[2].is_ascii_digit(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_doc() -> &'static str {
        r#"{
          "version": 1,
          "instruments": [
            {
              "name": "lead",
              "oscillator": { "type": "sawtooth", "frequency": 440.0, "detune_cents": 0.0 },
              "adsr": { "attack": 0.01, "decay": 0.1, "sustain": 0.7, "release": 0.2 },
              "gain": 0.5
            }
          ]
        }"#
    }

    fn parse_err(text: &str) -> OkError {
        parse(text).expect_err("esperava erro de parse/validação")
    }

    #[test]
    fn defaults_sample_rate_e_channels_quando_ausentes() {
        let doc = parse(base_doc()).expect("documento mínimo deve ser válido");
        assert_eq!(doc.sample_rate, 48_000);
        assert_eq!(doc.channels, 1);
        assert_eq!(doc.seed, None);
        assert!(doc.master.is_none());
        assert!(doc.sequencer.is_none());
    }

    #[test]
    fn notas_validas_bemol_e_oitava_9() {
        assert!(is_valid_note("Bb2"));
        assert!(is_valid_note("C9"));
        assert!(is_valid_note("C4"));
        assert!(is_valid_note("A#3"));
        assert!(is_valid_note("C0"));
    }

    #[test]
    fn notas_invalidas_duplo_digito_e_minuscula() {
        assert!(!is_valid_note("C10"));
        assert!(!is_valid_note("c4"));
        assert!(!is_valid_note("H4"));
        assert!(!is_valid_note(""));
        assert!(!is_valid_note("C"));
        assert!(!is_valid_note("Cb10"));
    }

    #[test]
    fn step_com_instrumento_inexistente_e_rejeitado() {
        let text = r#"{
          "version": 1,
          "instruments": [
            { "name": "lead",
              "oscillator": { "type": "sine", "frequency": 440.0 },
              "adsr": { "attack": 0.01, "decay": 0.1, "sustain": 0.7, "release": 0.2 },
              "gain": 0.5 }
          ],
          "sequencer": { "bpm": 120.0, "steps": [
            { "instrument": "ghost", "note": "C4", "start_step": 0, "duration_steps": 1, "velocity": 0.9 }
          ] }
        }"#;
        let err = parse_err(text);
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn filtro_cutoff_zero_e_rejeitado() {
        let text = r#"{
          "version": 1,
          "instruments": [
            { "name": "lead",
              "oscillator": { "type": "sine", "frequency": 440.0 },
              "adsr": { "attack": 0.01, "decay": 0.1, "sustain": 0.7, "release": 0.2 },
              "gain": 0.5,
              "filter": { "type": "lowpass", "cutoff_hz": 0.0, "resonance": 0.1 } }
          ]
        }"#;
        let err = parse_err(text);
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn oscilador_sem_frequency_e_rejeitado() {
        let text = r#"{
          "version": 1,
          "instruments": [
            { "name": "lead",
              "oscillator": { "type": "sine" },
              "adsr": { "attack": 0.01, "decay": 0.1, "sustain": 0.7, "release": 0.2 },
              "gain": 0.5 }
          ]
        }"#;
        assert_eq!(parse_err(text).exit_code(), 2);
    }

    #[test]
    fn validate_reutilizavel_apos_parse() {
        let doc = parse(base_doc()).expect("documento válido");
        validate(&doc).expect("validate deve aceitar o que parse aceitou");
    }
}
