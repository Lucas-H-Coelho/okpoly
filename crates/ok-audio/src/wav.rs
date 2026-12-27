//! Encoder WAV PCM (RIFF/fmt/data), little-endian, 16 ou 24 bits.

/// Profundidade de bits do PCM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitDepth {
    Sixteen,
    TwentyFour,
}

impl BitDepth {
    pub fn bits(self) -> u16 {
        match self {
            BitDepth::Sixteen => 16,
            BitDepth::TwentyFour => 24,
        }
    }

    pub fn bytes_per_sample(self) -> u16 {
        match self {
            BitDepth::Sixteen => 2,
            BitDepth::TwentyFour => 3,
        }
    }
}

/// Codifica `samples` (sequência já intercalada por canal, se estéreo) em
/// bytes WAV completos com header de 44 bytes.
pub fn encode_wav(samples: &[f32], channels: u16, sample_rate: u32, bits: BitDepth) -> Vec<u8> {
    let bytes_per_sample = bits.bytes_per_sample() as u32;
    let data_size = (samples.len() as u32).saturating_mul(bytes_per_sample);
    let block_align = channels.saturating_mul(bytes_per_sample as u16) as u32;
    let byte_rate = sample_rate.saturating_mul(block_align);

    let mut out = Vec::with_capacity(44 + data_size as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36u32.saturating_add(data_size)).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&(block_align as u16).to_le_bytes());
    out.extend_from_slice(&bits.bits().to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_size.to_le_bytes());

    for &sample in samples {
        let clamped = sample.clamp(-1.0, 1.0);
        match bits {
            BitDepth::Sixteen => {
                let value = (clamped * 32767.0).round().clamp(-32768.0, 32767.0) as i16;
                out.extend_from_slice(&value.to_le_bytes());
            }
            BitDepth::TwentyFour => {
                let value = (clamped * 8_388_607.0)
                    .round()
                    .clamp(-8_388_608.0, 8_388_607.0) as i32;
                let bytes = value.to_le_bytes();
                out.extend_from_slice(&bytes[..3]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_16bit_campos_e_tamanho() {
        let wav = encode_wav(&[0.0, 0.5, -0.5], 1, 48_000, BitDepth::Sixteen);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 48_000);
        assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()), 16);
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 6);
        assert_eq!(wav.len(), 44 + 6);
    }

    #[test]
    fn payload_24bit_tem_tres_bytes_por_amostra() {
        let wav = encode_wav(&[0.0, 1.0, -1.0], 2, 48_000, BitDepth::TwentyFour);
        assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()), 24);
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 9);
        assert_eq!(wav.len(), 44 + 9);
        // 1.0 -> 8388607 = 0x7FFFFF
        assert_eq!(&wav[47..50], &[0xFF, 0xFF, 0x7F]);
        // -1.0 -> -8388607
        assert_eq!(&wav[50..53], &[0x01, 0x00, 0x80]);
    }

    #[test]
    fn clamp_alem_de_um() {
        let wav = encode_wav(&[2.0, -2.0], 1, 48_000, BitDepth::Sixteen);
        assert_eq!(i16::from_le_bytes(wav[44..46].try_into().unwrap()), 32767);
        assert_eq!(i16::from_le_bytes(wav[46..48].try_into().unwrap()), -32767);
    }

    #[test]
    fn amostras_vazias_somente_header() {
        let wav = encode_wav(&[], 1, 48_000, BitDepth::Sixteen);
        assert_eq!(wav.len(), 44);
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 0);
    }
}
