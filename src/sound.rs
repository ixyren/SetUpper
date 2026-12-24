use std::f32::consts::TAU;
use std::sync::LazyLock;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY};
use windows::core::PCWSTR;

const SAMPLE_RATE: u32 = 44_100;

static POP_WAV: LazyLock<Vec<u8>> = LazyLock::new(build_pop_wav);
static CHIME_WAV: LazyLock<Vec<u8>> = LazyLock::new(build_chime_wav);

/// Reproduce un sonidito suave tipo *pop* al pulsar instalar.
pub fn play_pop(enabled: bool) {
    if !enabled {
        return;
    }
    play_memory_wav(&POP_WAV);
}

/// Reproduce una campanita sutil cuando finaliza la cola de instalación.
pub fn play_chime(enabled: bool) {
    if !enabled {
        return;
    }
    play_memory_wav(&CHIME_WAV);
}

fn play_memory_wav(wav: &'static [u8]) {
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(wav.as_ptr() as *const u16),
            None,
            SND_MEMORY | SND_ASYNC,
        );
    }
}

fn build_pop_wav() -> Vec<u8> {
    let duration_s = 0.068f32;
    let total_samples = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total_samples);
    let mut phase = 0.0f32;

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE as f32;
        let progress = i as f32 / total_samples as f32;
        // Barrido senoidal limpio 480 Hz → 860 Hz
        let freq = 480.0 + (860.0 - 480.0) * progress.powf(0.75);
        phase += TAU * freq / SAMPLE_RATE as f32;

        // Ataque muy rápido y decaimiento exponencial suave
        let attack = (t / 0.004).min(1.0);
        let decay = (-progress * 5.2).exp();
        let amp = 0.22 * attack * decay;
        let s = (phase.sin() * amp).clamp(-1.0, 1.0);
        samples.push((s * i16::MAX as f32) as i16);
    }

    encode_pcm_wav(&samples)
}

fn build_chime_wav() -> Vec<u8> {
    let duration_s = 0.56f32;
    let total_samples = (SAMPLE_RATE as f32 * duration_s) as usize;
    let mut samples = Vec::with_capacity(total_samples);

    for i in 0..total_samples {
        let t = i as f32 / SAMPLE_RATE as f32;

        // Primera nota: C6 (1046.5 Hz)
        let a1 = (t / 0.006).min(1.0) * (-t * 6.5).exp();
        let n1 = (TAU * 1046.5 * t).sin() * a1 * 0.14
            + (TAU * 2093.0 * t).sin() * a1 * 0.03;

        // Segunda nota entrando a los 90 ms: G6 (1568 Hz)
        let n2 = if t >= 0.09 {
            let t2 = t - 0.09;
            let a2 = (t2 / 0.006).min(1.0) * (-t2 * 5.2).exp();
            (TAU * 1568.0 * t2).sin() * a2 * 0.14
                + (TAU * 3136.0 * t2).sin() * a2 * 0.025
        } else {
            0.0
        };

        let s = (n1 + n2).clamp(-1.0, 1.0);
        samples.push((s * i16::MAX as f32) as i16);
    }

    encode_pcm_wav(&samples)
}

fn encode_pcm_wav(samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    buf.extend_from_slice(&1u16.to_le_bytes()); // Mono
    buf.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    buf.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // Byte rate
    buf.extend_from_slice(&2u16.to_le_bytes()); // Block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &sample in samples {
        buf.extend_from_slice(&sample.to_le_bytes());
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_wavs_have_valid_riff_headers() {
        for wav in [&*POP_WAV, &*CHIME_WAV] {
            assert!(wav.len() > 44);
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(&wav[12..16], b"fmt ");
            assert_eq!(&wav[36..40], b"data");
        }
        assert!(CHIME_WAV.len() > POP_WAV.len());
    }
}
