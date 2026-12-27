//! Motor DSP determinístico: render 48 kHz mono, osciladores, ADSR,
//! filtros biquad RBJ e sequencer. Determinismo via SplitMix64.

use crate::schema::{Adsr, Aok, Filter, FilterType, Instrument, OscillatorType};
use crate::wav::{BitDepth, encode_wav};

const SAMPLE_RATE: f64 = 48_000.0;

/// PRNG SplitMix64: estado `u64` inicializado com a seed efetiva.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniforme em `[-1.0, 1.0)`.
    fn next_noise(&mut self) -> f32 {
        ((self.next_u64() >> 11) as f64 / 9_007_199_254_740_992.0 * 2.0 - 1.0) as f32
    }
}

/// Renderiza o documento para bytes WAV completos.
///
/// Seed efetiva: `seed_override.unwrap_or(doc.seed.unwrap_or(DEFAULT_SEED))`.
pub fn render(doc: &Aok, seed_override: Option<u64>, bits: BitDepth) -> ok_core::Result<Vec<u8>> {
    let seed = seed_override.unwrap_or(doc.seed.unwrap_or(ok_core::DEFAULT_SEED));
    let mono = render_samples(doc, seed);
    let channels = doc.channels as u16;
    let expanded: Vec<f32> = if channels == 2 {
        let mut out = Vec::with_capacity(mono.len() * 2);
        for &sample in &mono {
            out.push(sample);
            out.push(sample);
        }
        out
    } else {
        mono
    };
    Ok(encode_wav(&expanded, channels, doc.sample_rate, bits))
}

/// Renderiza amostras mono `f32` em `[-1.0, 1.0]`.
pub fn render_samples(doc: &Aok, seed: u64) -> Vec<f32> {
    let mut rng = SplitMix64::new(seed);
    let mut buffer = match &doc.sequencer {
        Some(sequencer) if !sequencer.steps.is_empty() => {
            render_sequencer(doc, sequencer, &mut rng)
        }
        Some(_) => Vec::new(),
        None => render_no_sequencer(doc, &mut rng),
    };
    apply_master(doc, &mut buffer);
    buffer.iter_mut().for_each(|s| *s = s.clamp(-1.0, 1.0));
    buffer
}

fn render_sequencer(
    doc: &Aok,
    sequencer: &crate::schema::Sequencer,
    rng: &mut SplitMix64,
) -> Vec<f32> {
    let bpm = sequencer.bpm.unwrap_or(120.0);
    let step_sec = 60.0 / bpm / 4.0;
    let step_samples =
        |steps: i64| -> usize { (steps as f64 * step_sec * SAMPLE_RATE).round() as usize };
    let release_samples = |instrument: &Instrument| -> usize {
        (instrument.adsr.release * SAMPLE_RATE).round() as usize
    };

    let mut total: usize = 0;
    for step in &sequencer.steps {
        if let Some(instrument) = find_instrument(doc, &step.instrument) {
            total = total.max(
                step_samples(step.start_step)
                    + step_samples(step.duration_steps)
                    + release_samples(instrument),
            );
        }
    }
    let mut buffer = vec![0.0f32; total];

    for step in &sequencer.steps {
        let Some(instrument) = find_instrument(doc, &step.instrument) else {
            continue;
        };
        let start = step_samples(step.start_step);
        let note_len = step_samples(step.duration_steps);
        let voice_len = note_len + release_samples(instrument);
        let freq = note_frequency(&step.note, instrument);
        let mut filter = instrument
            .filter
            .as_ref()
            .and_then(|f| Biquad::new(f, SAMPLE_RATE as u32));
        let mut phase: f64 = 0.0;
        for i in 0..voice_len {
            let idx = start + i;
            if idx >= buffer.len() {
                break;
            }
            let osc = oscillator_sample(instrument.oscillator.type_, freq, &mut phase, rng);
            let env = adsr_value(
                i as f64 / SAMPLE_RATE,
                note_len as f64 / SAMPLE_RATE,
                &instrument.adsr,
            );
            let mut sample = osc * env;
            if let Some(f) = &mut filter {
                sample = f.process(sample);
            }
            buffer[idx] += sample * instrument.gain as f32 * step.velocity as f32;
        }
    }
    buffer
}

fn render_no_sequencer(doc: &Aok, rng: &mut SplitMix64) -> Vec<f32> {
    let mut buffer = vec![0.0f32; SAMPLE_RATE as usize];
    for instrument in &doc.instruments {
        let freq = instrument.oscillator.frequency.unwrap_or(0.0)
            * detune_factor(instrument.oscillator.detune_cents);
        let mut filter = instrument
            .filter
            .as_ref()
            .and_then(|f| Biquad::new(f, SAMPLE_RATE as u32));
        let mut phase: f64 = 0.0;
        // ADSR completo dentro de 1.0 s: release ocupa o fim.
        let note_duration = (1.0 - instrument.adsr.release).max(0.0);
        for (i, slot) in buffer.iter_mut().enumerate() {
            let osc = oscillator_sample(instrument.oscillator.type_, freq, &mut phase, rng);
            let env = adsr_value(i as f64 / SAMPLE_RATE, note_duration, &instrument.adsr);
            let mut sample = osc * env;
            if let Some(f) = &mut filter {
                sample = f.process(sample);
            }
            *slot += sample * instrument.gain as f32;
        }
    }
    buffer
}

fn apply_master(doc: &Aok, buffer: &mut [f32]) {
    if buffer.is_empty() {
        return;
    }
    if let Some(master) = &doc.master {
        if let Some(filter) = &master.filter
            && let Some(mut biquad) = Biquad::new(filter, SAMPLE_RATE as u32)
        {
            for sample in buffer.iter_mut() {
                *sample = biquad.process(*sample);
            }
        }
        for sample in buffer.iter_mut() {
            *sample *= master.gain as f32;
        }
    }
}

fn find_instrument<'a>(doc: &'a Aok, name: &str) -> Option<&'a Instrument> {
    doc.instruments.iter().find(|i| i.name == name)
}

fn detune_factor(detune_cents: f64) -> f64 {
    2f64.powf(detune_cents / 1200.0)
}

fn note_to_midi(note: &str) -> Option<i64> {
    let bytes = note.as_bytes();
    if bytes.len() < 2 || bytes.len() > 3 {
        return None;
    }
    let base: i64 = match bytes[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let (accidental, octave_byte) = match bytes.len() {
        2 => (0i64, bytes[1]),
        _ => match bytes[1] {
            b'#' => (1i64, bytes[2]),
            b'b' => (-1i64, bytes[2]),
            _ => return None,
        },
    };
    if !octave_byte.is_ascii_digit() {
        return None;
    }
    let octave = (octave_byte - b'0') as i64;
    Some((octave + 1) * 12 + base + accidental)
}

fn note_frequency(note: &str, instrument: &Instrument) -> f64 {
    let Some(midi) = note_to_midi(note) else {
        return instrument.oscillator.frequency.unwrap_or(0.0)
            * detune_factor(instrument.oscillator.detune_cents);
    };
    440.0 * 2f64.powf((midi - 69) as f64 / 12.0) * detune_factor(instrument.oscillator.detune_cents)
}

fn oscillator_sample(
    kind: OscillatorType,
    freq: f64,
    phase: &mut f64,
    rng: &mut SplitMix64,
) -> f32 {
    if kind == OscillatorType::Noise {
        // Phase não avança para ruído (valor vem do PRNG).
        return rng.next_noise();
    }
    let frac = phase.fract();
    let value = match kind {
        OscillatorType::Sine => (2.0 * std::f64::consts::PI * *phase).sin(),
        OscillatorType::Square => {
            if frac < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        OscillatorType::Sawtooth => 2.0 * frac - 1.0,
        OscillatorType::Triangle => 4.0 * (frac - 0.5).abs() - 1.0,
        OscillatorType::Noise => unreachable!(),
    };
    *phase += freq / SAMPLE_RATE;
    value as f32
}

/// Nível do envelope em `t` (segundos desde o início da nota).
/// `note_duration` é a duração da nota sem release; release vai de
/// `note_duration` até `note_duration + release`, decaindo do nível
/// atingido no fim da nota até 0.
fn adsr_value(t: f64, note_duration: f64, adsr: &Adsr) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    if t < adsr.attack {
        if adsr.attack == 0.0 {
            return 1.0;
        }
        return (t / adsr.attack) as f32;
    }
    if t < adsr.attack + adsr.decay {
        if adsr.decay == 0.0 {
            return adsr.sustain as f32;
        }
        return (1.0 - (1.0 - adsr.sustain) * (t - adsr.attack) / adsr.decay) as f32;
    }
    if t < note_duration {
        return adsr.sustain as f32;
    }
    if t < note_duration + adsr.release {
        if adsr.release == 0.0 {
            return 0.0;
        }
        let start = level_at(note_duration, adsr);
        return (start * (1.0 - (t - note_duration) / adsr.release)) as f32;
    }
    0.0
}

fn level_at(t: f64, adsr: &Adsr) -> f64 {
    if t < adsr.attack {
        if adsr.attack == 0.0 {
            1.0
        } else {
            t / adsr.attack
        }
    } else if t < adsr.attack + adsr.decay {
        if adsr.decay == 0.0 {
            adsr.sustain
        } else {
            1.0 - (1.0 - adsr.sustain) * (t - adsr.attack) / adsr.decay
        }
    } else {
        adsr.sustain
    }
}

/// Biquad RBJ. `None` quando `filter.type_` é `None` (bypass).
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    fn new(filter: &Filter, sample_rate: u32) -> Option<Self> {
        if filter.type_ == FilterType::None {
            return None;
        }
        let q = 1.0 + filter.resonance * 10.0;
        let w0 = 2.0 * std::f64::consts::PI * filter.cutoff_hz / sample_rate as f64;
        let alpha = w0.sin() / (2.0 * q);
        let cos = w0.cos();
        let (mut b0, mut b1, mut b2, a0, mut a1, mut a2) = match filter.type_ {
            FilterType::Lowpass => (
                (1.0 - cos) / 2.0,
                1.0 - cos,
                (1.0 - cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            FilterType::Highpass => (
                (1.0 + cos) / 2.0,
                -(1.0 + cos),
                (1.0 + cos) / 2.0,
                1.0 + alpha,
                -2.0 * cos,
                1.0 - alpha,
            ),
            FilterType::Bandpass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
            FilterType::None => unreachable!(),
        };
        b0 /= a0;
        b1 /= a0;
        b2 /= a0;
        a1 /= a0;
        a2 /= a0;
        Some(Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        })
    }

    fn process(&mut self, x: f32) -> f32 {
        let x = x as f64;
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::parse;

    fn doc(text: &str) -> Aok {
        parse(text).expect("doc válido")
    }

    #[test]
    fn nota_c4_e_a4_frequencias() {
        assert_eq!(note_to_midi("C4"), Some(60));
        assert_eq!(note_to_midi("A4"), Some(69));
        assert_eq!(note_to_midi("Bb2"), Some(46));
        assert_eq!(note_to_midi("A#3"), Some(58));
        let inst = doc(r#"{"version":1,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.0,"decay":0.0,"sustain":1.0,"release":0.0},"gain":1.0}]}"#)
            .instruments
            .into_iter()
            .next()
            .unwrap();
        assert!((note_frequency("A4", &inst) - 440.0).abs() < 1e-9);
        assert!((note_frequency("C4", &inst) - 261.625565).abs() < 1e-4);
    }

    #[test]
    fn adsr_fases() {
        let adsr = Adsr {
            attack: 0.1,
            decay: 0.1,
            sustain: 0.5,
            release: 0.1,
        };
        assert!((adsr_value(0.05, 1.0, &adsr) - 0.5).abs() < 1e-6);
        assert!((adsr_value(0.15, 1.0, &adsr) - 0.75).abs() < 1e-6);
        assert!((adsr_value(0.5, 1.0, &adsr) - 0.5).abs() < 1e-6);
        assert!((adsr_value(1.05, 1.0, &adsr) - 0.25).abs() < 1e-6);
        assert_eq!(adsr_value(1.2, 1.0, &adsr), 0.0);
    }

    #[test]
    fn prng_deterministico_e_intervalo() {
        let mut a = SplitMix64::new(42);
        let mut b = SplitMix64::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
        let mut c = SplitMix64::new(7);
        for _ in 0..1000 {
            let v = c.next_noise();
            assert!((-1.0..1.0).contains(&v));
        }
    }

    #[test]
    fn sem_sequencer_48000_amostras_nao_zero() {
        let d = doc(
            r#"{"version":1,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.2},"gain":0.5}]}"#,
        );
        let samples = render_samples(&d, 1);
        assert_eq!(samples.len(), 48_000);
        assert!(samples.iter().any(|&s| s != 0.0));
        assert!(samples.iter().all(|&s| (-1.0..=1.0).contains(&s)));
    }

    #[test]
    fn sequencer_vazio_zero_amostras() {
        let d = doc(
            r#"{"version":1,"instruments":[{"name":"x","oscillator":{"type":"sine","frequency":440.0},"adsr":{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.2},"gain":0.5}],"sequencer":{"steps":[]}}"#,
        );
        assert!(render_samples(&d, 1).is_empty());
        let wav = render(&d, Some(1), BitDepth::Sixteen).unwrap();
        assert_eq!(wav.len(), 44);
    }

    #[test]
    fn osciladores_saw_e_triangle_fronteiras() {
        let mut rng = SplitMix64::new(0);
        let mut phase = 0.0;
        assert!(
            (oscillator_sample(OscillatorType::Sawtooth, 48000.0, &mut phase, &mut rng) - (-1.0))
                .abs()
                < 1e-6
        );
        let mut phase = 0.25;
        assert!(
            (oscillator_sample(OscillatorType::Triangle, 48000.0, &mut phase, &mut rng) - 0.0)
                .abs()
                < 1e-6
        );
    }
}
