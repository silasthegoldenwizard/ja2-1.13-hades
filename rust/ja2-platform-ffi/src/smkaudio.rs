//! Tonspurentscheidungen und WAV-Köpfe ohne gemeinsame Puffer.

use ja2_core::platform::smkaudio::{self, SmkAudioStep, SmkWav};

#[no_mangle]
pub extern "C" fn ja2_platform_smk_audio(
    previous: u8,
    track: u8,
    mask: u8,
    status: i8,
    length: u64,
) -> SmkAudioStep {
    smkaudio::audio(previous, track, mask, status, length)
}

#[no_mangle]
pub extern "C" fn ja2_platform_smk_wav(
    pcm_size: u32,
    channels: u8,
    bit_depth: u8,
    rate: u32,
) -> SmkWav {
    smkaudio::wav(pcm_size, channels, bit_depth, rate)
}

#[cfg(test)]
mod tests {
    use super::{ja2_platform_smk_audio, ja2_platform_smk_wav, smkaudio, SmkAudioStep};

    #[test]
    fn audio_abi() {
        assert_eq!(
            ja2_platform_smk_audio(9, 6, 0, -1, (1u64 << 32) + 57),
            SmkAudioStep {
                size: 13,
                action: smkaudio::SmkAudioAction::Write,
                track: 6,
                reserved: 0,
            }
        );
    }

    #[test]
    fn wav_abi() {
        assert_eq!(
            &ja2_platform_smk_wav(3, 1, 8, 8_000).bytes,
            b"RIFF\x27\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\
              \x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x03\0\0\0"
        );
    }
}
