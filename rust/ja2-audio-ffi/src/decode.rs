use ja2_core::decode;

#[repr(C)]
pub struct Ja2AudioDecodeStep {
    pub action: u32,
    pub work: u32,
}

#[repr(C)]
pub struct Ja2AudioReadStep {
    pub action: u32,
    pub count: u32,
}

#[no_mangle]
pub extern "C" fn ja2_audio_decode_frame(
    samples: i32,
    rate: i32,
    channels: i32,
    format: i32,
    flags: u32,
    input_rate: i32,
    input_format: i32,
) -> u32 {
    if flags > 3 {
        return decode::FrameAction::Invalid as u32;
    }
    decode::frame(decode::FrameInput {
        samples,
        channels,
        current: decode::InputFormat { rate, format },
        decode_error: flags & 1 != 0,
        resampler_input: (flags & 2 != 0).then_some(decode::InputFormat {
            rate: input_rate,
            format: input_format,
        }),
    }) as u32
}

#[no_mangle]
pub extern "C" fn ja2_audio_decode_limit(required: i32, drain: u32) -> u32 {
    let mode = match drain {
        0 => decode::OutputMode::Normal,
        1 => decode::OutputMode::Drain,
        _ => return 0,
    };
    decode::limit(required, mode).unwrap_or(0)
}

/// # Safety
/// Bestehen Zeiger und Größen die Vorprüfung und ist `frames > 0`, muss `pcm`
/// auf den Anfang eines lebenden, zusammenhängenden Puffers mit `samples`
/// Elementen vom Typ `f32` in einer einzelnen Allokation zeigen. Die ersten `2 * frames` Elemente müssen
/// initialisiert und bis zur Rückkehr lesbar sein und dürfen in dieser Zeit
/// nicht verändert werden. Der Rest wird nicht gelesen oder ausgeliehen.
/// Bei abgelehnter Vorprüfung oder `frames == 0` wird nichts dereferenziert.
#[no_mangle]
pub unsafe extern "C" fn ja2_audio_decode_pcm(
    pcm: *const f32,
    samples: usize,
    frames: usize,
) -> u32 {
    let Some(active) = decode::pcm_prefix_len(samples, frames) else {
        return decode::PcmAction::Invalid as u32;
    };
    if crate::span(pcm, samples).is_none() {
        return decode::PcmAction::Invalid as u32;
    }
    if active == 0 {
        return decode::PcmAction::Empty as u32;
    }
    // SAFETY: span prüft Ausrichtung und Adressgrenzen. Der Aufrufer garantiert
    // für genau dieses Präfix gültige, unveränderte und initialisierte Werte.
    let prefix = unsafe { std::slice::from_raw_parts(pcm, active) };
    decode::pcm(prefix) as u32
}

fn phase(code: u32) -> Option<decode::Phase> {
    use decode::Phase as P;

    Some(match code {
        0 => P::Begin,
        1 => P::Receive,
        2 => P::Convert,
        3 => P::EndCodec,
        4 => P::Send,
        5 => P::DropSent,
        6 => P::Flush,
        7 => P::DidFlush,
        8 => P::Read,
        9 => P::EndInput,
        10 => P::Skip,
        11 => P::Hold,
        _ => return None,
    })
}

fn decode_status(code: u32) -> Option<decode::Status> {
    use decode::Status as S;

    Some(match code {
        0 => S::Ok,
        1 => S::Eof,
        2 => S::Again,
        3 => S::Error,
        _ => return None,
    })
}

#[no_mangle]
pub extern "C" fn ja2_audio_decode_step(
    previous: u32,
    status: u32,
    flags: u32,
    work: u32,
    packet_bytes: i32,
    packet_stream: i32,
    stream: i32,
) -> Ja2AudioDecodeStep {
    let invalid = Ja2AudioDecodeStep {
        action: decode::StepAction::InvalidInput as u32,
        work,
    };
    let (Some(previous), Some(status)) = (phase(previous), decode_status(status)) else {
        return invalid;
    };
    if flags > 127 {
        return invalid;
    }

    let result = decode::step(decode::StepInput {
        previous,
        status,
        work,
        flags: decode::StepFlags {
            packet_pending: flags & 1 != 0,
            input_eof: flags & 2 != 0,
            flush_sent: flags & 4 != 0,
            codec_eof: flags & 8 != 0,
            has_resampler: flags & 16 != 0,
            has_stage_frames: flags & 32 != 0,
            corrupt_packet: flags & 64 != 0,
        },
        packet: decode::Packet {
            bytes: packet_bytes,
            packet_stream,
            stream,
        },
    });
    Ja2AudioDecodeStep {
        action: result.action as u32,
        work: result.work,
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_decode_read(
    capacity: u32,
    written: u32,
    position: usize,
    frames: usize,
    flags: u32,
) -> Ja2AudioReadStep {
    if flags > 15 {
        return Ja2AudioReadStep {
            action: decode::ReadAction::InvalidInput as u32,
            count: 0,
        };
    }
    let result = decode::read(decode::ReadInput {
        capacity,
        written,
        position,
        frames,
        flags: decode::ReadFlags {
            error: flags & 1 != 0,
            has_destination: flags & 2 != 0,
            finished: flags & 4 != 0,
            stage_failed: flags & 8 != 0,
        },
    });
    Ja2AudioReadStep {
        action: result.action as u32,
        count: result.count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::align_of;
    use std::ptr;

    #[test]
    fn frame_and_limit_codes_at_bounds() {
        assert_eq!(ja2_audio_decode_frame(1, 8_000, 1, -1, 0, 0, 0), 1);
        assert_eq!(
            ja2_audio_decode_frame(32_768, 192_000, 8, -1, 2, 192_000, -1),
            2
        );
        assert_eq!(ja2_audio_decode_frame(1, 8_000, 1, 0, 2, 8_001, 0), 3);
        assert_eq!(ja2_audio_decode_frame(1, 8_000, 1, 0, 2, 8_000, 1), 3);

        for (samples, rate, channels, flags) in [
            (0, 8_000, 1, 0),
            (32_769, 8_000, 1, 0),
            (1, 7_999, 1, 0),
            (1, 192_001, 1, 0),
            (1, 8_000, 0, 0),
            (1, 8_000, 9, 0),
            (1, 8_000, 1, 3),
            (1, 8_000, 1, 4),
        ] {
            assert_eq!(
                ja2_audio_decode_frame(samples, rate, channels, 0, flags, 0, 0),
                0
            );
        }

        for (required, drain, expected) in [
            (i32::MIN, 0, 0),
            (i32::MIN, 1, 128),
            (0, 0, 0),
            (1, 0, 1),
            (127, 1, 128),
            (65_536, 0, 65_536),
            (65_536, 1, 65_536),
            (65_537, 0, 0),
            (65_537, 1, 0),
            (128, 2, 0),
        ] {
            assert_eq!(ja2_audio_decode_limit(required, drain), expected);
        }
    }

    #[test]
    fn pcm_preflight_rejects_without_access() {
        let aligned_data = [0.0_f32; 2];
        let aligned = aligned_data.as_ptr();
        let unaligned = aligned.cast::<u8>().wrapping_add(1).cast::<f32>();
        let overflowing = ptr::without_provenance::<f32>(usize::MAX & !(align_of::<f32>() - 1));

        for (pointer, samples, frames) in [
            (ptr::null(), 2, 1),
            (ptr::null(), 2, 0),
            (unaligned, 2, 1),
            (unaligned, 2, 0),
            (overflowing, 2, 1),
            (overflowing, 2, 0),
            (aligned, 0, 0),
            (aligned, 1, 0),
            (aligned, 3, 1),
            (aligned, 131_074, 0),
            (aligned, usize::MAX, 0),
            (aligned, 2, 2),
            (aligned, 2, usize::MAX),
        ] {
            // SAFETY: Jede Kombination scheitert vor dem Speicherzugriff.
            assert_eq!(unsafe { ja2_audio_decode_pcm(pointer, samples, frames) }, 0);
        }
    }

    #[test]
    fn pcm_ffi_path_only_inspects_active_prefix() {
        let data = [0.0, 1.0, f32::NAN, f32::INFINITY];
        // SAFETY: Die Slice-Länge entspricht der Allokation und bleibt gültig.
        let run = |values: &[f32], frames| unsafe {
            ja2_audio_decode_pcm(values.as_ptr(), values.len(), frames)
        };
        assert_eq!(run(&data, 0), 2);
        assert_eq!(run(&data, 1), 1);
        assert_eq!(run(&data, 2), 0);
        let max = vec![0.0_f32; 131_072];
        assert_eq!(run(&max, 65_536), 1);
    }

    #[test]
    fn step_rejects_invalid_codes_and_preserves_work() {
        for (previous, status, flags) in [
            (12, 0, 0),
            (23, 0, 0),
            (u32::MAX, 0, 0),
            (0, 4, 0),
            (0, 0, 128),
        ] {
            let result = ja2_audio_decode_step(previous, status, flags, u32::MAX, 0, 0, 0);
            assert_eq!((result.action, result.work), (23, u32::MAX));
        }
    }

    #[test]
    fn step_action_codes_and_boundaries() {
        for (previous, status, flags, work, action, next_work) in [
            (0, 0, 0, 65_535, 1, 65_536),
            (0, 0, 24, 65_536, 22, 65_536),
            (3, 0, 24, 1, 15, 2),
            (3, 0, 8, 1, 14, 2),
            (1, 0, 0, 1, 2, 1),
            (1, 1, 0, 1, 3, 1),
            (1, 2, 7, 1, 4, 1),
            (1, 2, 6, 1, 18, 1),
            (1, 2, 2, 1, 6, 1),
            (1, 2, 0, 1, 8, 1),
            (1, 3, 0, 1, 16, 1),
            (2, 0, 32, 65_536, 12, 65_536),
            (2, 3, 32, 1, 13, 1),
            (4, 0, 1, 1, 5, 1),
            (4, 2, 1, 1, 17, 1),
            (6, 1, 2, 1, 7, 1),
            (6, 2, 2, 1, 19, 1),
            (8, 1, 0, 1, 9, 1),
            (8, 2, 0, 1, 20, 1),
            (11, 0, 1, 1, 1, 2),
        ] {
            let result = ja2_audio_decode_step(previous, status, flags, work, 0, 0, 0);
            assert_eq!((result.action, result.work), (action, next_work));
        }
    }

    #[test]
    fn packet_bounds_precede_stream_selection() {
        const AUDIO: i32 = 2 * 1024 * 1024;
        const FOREIGN: i32 = 32 * 1024 * 1024;

        for (bytes, packet_stream, flags, action) in [
            (0, 0, 0, 11),
            (AUDIO, 0, 0, 11),
            (AUDIO + 1, 0, 0, 21),
            (FOREIGN, 1, 0, 10),
            (FOREIGN + 1, 1, 0, 21),
            (0, 1, 64, 21),
            (i32::MIN, 1, 0, 21),
        ] {
            let result = ja2_audio_decode_step(8, 0, flags, 17, bytes, packet_stream, 0);
            assert_eq!((result.action, result.work), (action, 17));
        }
    }

    #[test]
    fn read_codes_and_boundaries() {
        for (capacity, written, position, frames, flags, action, count) in [
            (0, 0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 2, 1, 0),
            (16_385, 0, 0, 0, 2, 1, 0),
            (16_384, 0, 0, 0, 2, 2, 0),
            (16_384, 0, 0, 65_536, 2, 3, 16_384),
            (16_384, 0, 65_535, 65_536, 2, 3, 1),
            (1, 1, 0, 1, 2, 4, 0),
            (1, 1, 1, 1, 6, 5, 0),
            (0, 0, 0, 1, 9, 6, 0),
            (0, 0, 0, 0, 13, 7, 0),
            (1, 2, 0, 0, 15, 8, 0),
            (1, 0, usize::MAX, 0, 15, 8, 0),
            (1, 0, 0, 65_537, 15, 8, 0),
            (1, 0, 0, 0, 16, 8, 0),
        ] {
            let result = ja2_audio_decode_read(capacity, written, position, frames, flags);
            assert_eq!((result.action, result.count), (action, count));
        }
    }
}
