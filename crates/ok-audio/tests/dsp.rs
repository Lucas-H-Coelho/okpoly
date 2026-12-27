use ok_audio::schema::parse;
use ok_audio::{BitDepth, render, render_samples};
use ok_core::sha256_bytes;

fn fixture_doc() -> ok_audio::Aok {
    let text = std::fs::read_to_string("tests/fixtures/valid.aok").expect("fixture valid.aok");
    parse(&text).expect("valid.aok deve ser aceito")
}

fn doc_from(text: &str) -> ok_audio::Aok {
    parse(text).expect("doc deve ser válido")
}

fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(bytes[offset..offset + 2].try_into().unwrap())
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

#[test]
fn determinismo_seed_fixa_mesmo_hash_e_seed_diferente_difere() {
    let doc = fixture_doc();
    let a = render(&doc, Some(42), BitDepth::Sixteen).expect("render 1");
    let b = render(&doc, Some(42), BitDepth::Sixteen).expect("render 2");
    assert_eq!(a, b);
    assert_eq!(sha256_bytes(&a), sha256_bytes(&b));
    let other = render(&doc, Some(43), BitDepth::Sixteen).expect("render seed 43");
    assert_ne!(sha256_bytes(&a), sha256_bytes(&other));
}

#[test]
fn header_wav_16bit_campos_e_tamanho() {
    let doc = fixture_doc();
    let wav = render(&doc, Some(42), BitDepth::Sixteen).expect("render");
    assert_eq!(&wav[0..4], b"RIFF");
    assert_eq!(&wav[12..16], b"fmt ");
    assert_eq!(&wav[36..40], b"data");
    assert_eq!(u32_at(&wav, 24), 48_000);
    assert_eq!(u16_at(&wav, 22), 1); // channels conforme doc
    assert_eq!(u16_at(&wav, 34), 16);
    let data_size = u32_at(&wav, 40) as usize;
    assert_eq!(wav.len(), 44 + data_size);
    assert_eq!(u32_at(&wav, 4), 36 + data_size as u32);
}

#[test]
fn wav_24bit_header_e_payload() {
    let doc = fixture_doc();
    let wav = render(&doc, Some(42), BitDepth::TwentyFour).expect("render 24");
    assert_eq!(u16_at(&wav, 34), 24);
    let data_size = u32_at(&wav, 40) as usize;
    assert_eq!(wav.len(), 44 + data_size);
    assert!(data_size % 3 == 0, "payload 24-bit: 3 bytes por amostra");
    // samples mono: data_size / 3 == render_samples len
    assert_eq!(data_size / 3, render_samples(&doc, 42).len());
}

#[test]
fn pico_ate_um_no_fixture_valido() {
    let doc = fixture_doc();
    let samples = render_samples(&doc, 42);
    assert!(!samples.is_empty());
    assert!(samples.iter().all(|&s| (-1.0..=1.0).contains(&s)));
    assert!(samples.iter().any(|&s| s != 0.0));
}

#[test]
fn sequencer_vazio_zero_amostras_e_wav_somente_header() {
    let doc = doc_from(
        r#"{"version":1,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.2},"gain":0.5}],"sequencer":{"steps":[]}}"#,
    );
    assert!(render_samples(&doc, 1).is_empty());
    let wav = render(&doc, Some(1), BitDepth::Sixteen).expect("render vazio");
    assert_eq!(wav.len(), 44);
    assert_eq!(u32_at(&wav, 40), 0);
}

#[test]
fn sem_sequencer_renderiza_um_segundo_nao_zero() {
    let doc = doc_from(
        r#"{"version":1,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.2},"gain":0.5}]}"#,
    );
    let samples = render_samples(&doc, 1);
    assert_eq!(samples.len(), 48_000);
    assert!(samples.iter().any(|&s| s != 0.0));
    let energy: f64 = samples.iter().map(|&s| (s as f64).powi(2)).sum();
    assert!(energy > 0.0);
}

#[test]
fn nota_c4_um_step_nao_silencio_e_determinista() {
    let doc = doc_from(
        r#"{"version":1,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.1},"gain":0.5}],"sequencer":{"bpm":120.0,"steps":[{"instrument":"x","note":"C4","start_step":0,"duration_steps":1,"velocity":1.0}]}}"#,
    );
    let a = render_samples(&doc, 9);
    let b = render_samples(&doc, 9);
    assert_eq!(a, b);
    assert!(!a.is_empty());
    assert!(a.iter().any(|&s| s != 0.0));
    let energy: f64 = a.iter().map(|&s| (s as f64).powi(2)).sum();
    assert!(energy > 0.0);
}

#[test]
fn estereo_duplica_mono() {
    let doc = doc_from(
        r#"{"version":1,"channels":2,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.2},"gain":0.5}]}"#,
    );
    let wav = render(&doc, Some(1), BitDepth::Sixteen).expect("render stereo");
    assert_eq!(u16_at(&wav, 22), 2);
    assert_eq!(u32_at(&wav, 40) as usize, 48_000 * 2 * 2);
}
