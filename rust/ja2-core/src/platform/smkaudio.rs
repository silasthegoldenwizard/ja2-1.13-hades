//! Ablauf der SMK-Tonspuren und PCM-Köpfe. Die Audiodaten verbleiben beim Decoder und im Adapter.

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SmkAudioAction {
    Begin = 0,
    Info = 1,
    Enable = 2,
    Reserve = 3,
    First = 4,
    Next = 5,
    Size = 6,
    Read = 7,
    Error = 8,
    Finish = 9,
    Clear = 10,
    Write = 11,
    Start = 12,
    Inspect = 13,
    Play = 14,
    End = 15,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SmkAudioStep {
    pub size: u32,
    pub action: SmkAudioAction,
    pub track: u8,
    pub reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SmkWav {
    pub bytes: [u8; 44],
}

const TRACK_COUNT: u8 = 7;
const WAV_HEADER_SIZE: u32 = 44;

fn step(action: SmkAudioAction, track: u8, size: u32) -> SmkAudioStep {
    SmkAudioStep {
        size,
        action,
        track,
        reserved: 0,
    }
}

fn plain(action: SmkAudioAction) -> SmkAudioStep {
    step(action, 0, 0)
}

// Bit 7 gehört zu keiner Spur.
fn active_track(mask: u8, start: u8) -> Option<u8> {
    (start..TRACK_COUNT).find(|&track| mask & (1u8 << track) != 0)
}

fn reserve_from(mask: u8, start: u8) -> SmkAudioStep {
    match active_track(mask, start) {
        Some(track) => step(SmkAudioAction::Reserve, track, WAV_HEADER_SIZE),
        None => plain(SmkAudioAction::First),
    }
}

fn size_from(mask: u8, start: u8) -> SmkAudioStep {
    match active_track(mask, start) {
        Some(track) => step(SmkAudioAction::Size, track, 0),
        None => plain(SmkAudioAction::Next),
    }
}

// Abschluss und Wiedergabe laufen unabhängig von der Maske.
fn next_track(track: u8, action: SmkAudioAction) -> SmkAudioStep {
    let next = track + 1;
    if next < TRACK_COUNT {
        step(action, next, 0)
    } else {
        plain(SmkAudioAction::End)
    }
}

#[must_use]
pub fn audio(previous: u8, track: u8, mask: u8, status: i8, length: u64) -> SmkAudioStep {
    use SmkAudioAction::*;

    const ACTIONS: [SmkAudioAction; 16] = [
        Begin, Info, Enable, Reserve, First, Next, Size, Read, Error, Finish, Clear, Write, Start,
        Inspect, Play, End,
    ];

    let Some(&previous) = ACTIONS.get(usize::from(previous)) else {
        return plain(End);
    };

    if track >= TRACK_COUNT
        && matches!(
            previous,
            Reserve | Size | Read | Finish | Clear | Write | Inspect | Play
        )
    {
        return plain(End);
    }

    match previous {
        Begin => plain(Info),
        Info if status >= 0 && mask != 0 => plain(Enable),
        Enable if status >= 0 => reserve_from(mask, 0),
        Reserve => reserve_from(mask, track + 1),
        First | Next => match status {
            0 => plain(Finish),
            -1 => plain(Error),
            _ => size_from(mask, 0),
        },
        // Die volle Länge für Read verbleibt bei C++.
        Size if length != 0 => step(Read, track, 0),
        Size | Read => size_from(mask, track + 1),
        Error => plain(Finish),
        Finish if length > u64::from(WAV_HEADER_SIZE) => {
            step(Write, track, (length as u32).wrapping_sub(WAV_HEADER_SIZE))
        }
        Finish => step(Clear, track, 0),
        Clear | Write => next_track(track, Finish),
        Start => plain(Inspect),
        Inspect if length != 0 => step(Play, track, length as u32),
        Inspect | Play => next_track(track, Inspect),
        Info | Enable | End => plain(End),
    }
}

#[must_use]
pub fn wav(pcm_size: u32, channels: u8, bit_depth: u8, rate: u32) -> SmkWav {
    let channels = u16::from(channels);
    let block_align = channels * u16::from(bit_depth / 8);
    let byte_rate = rate.wrapping_mul(u32::from(block_align));

    // Fester PCM-Kopf ohne Padding.
    let mut bytes = [0; 44];
    bytes[0..4].copy_from_slice(b"RIFF");
    bytes[4..8].copy_from_slice(&pcm_size.wrapping_add(36).to_le_bytes());
    bytes[8..16].copy_from_slice(b"WAVEfmt ");
    bytes[16..20].copy_from_slice(&16u32.to_le_bytes());
    bytes[20..22].copy_from_slice(&1u16.to_le_bytes());
    bytes[22..24].copy_from_slice(&channels.to_le_bytes());
    bytes[24..28].copy_from_slice(&rate.to_le_bytes());
    bytes[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    bytes[32..34].copy_from_slice(&block_align.to_le_bytes());
    bytes[34..36].copy_from_slice(&u16::from(bit_depth).to_le_bytes());
    bytes[36..40].copy_from_slice(b"data");
    bytes[40..44].copy_from_slice(&pcm_size.to_le_bytes());
    SmkWav { bytes }
}

#[cfg(test)]
mod tests {
    use super::SmkAudioAction::*;
    use super::{audio, wav, SmkAudioAction, SmkAudioStep};

    fn check(actual: SmkAudioStep, action: SmkAudioAction, track: u8, size: u32) {
        assert_eq!(
            actual,
            SmkAudioStep {
                size,
                action,
                track,
                reserved: 0,
            }
        );
    }

    fn advance(previous: SmkAudioStep, mask: u8, status: i8, length: u64) -> SmkAudioStep {
        audio(previous.action as u8, previous.track, mask, status, length)
    }

    #[test]
    fn step_order_for_all_masks() {
        for mask in 0..=u8::MAX {
            let mut current = audio(Begin as u8, u8::MAX, mask, 0, 0);
            check(current, Info, 0, 0);
            current = advance(current, mask, 0, 0);
            if mask == 0 {
                check(current, End, 0, 0);
                continue;
            }

            check(current, Enable, 0, 0);
            current = advance(current, mask, 0, 0);
            for track in 0..7 {
                if (mask >> track) & 1 != 0 {
                    check(current, Reserve, track, 44);
                    current = advance(current, mask, 0, 0);
                }
            }
            check(current, First, 0, 0);

            for status in [1, -2] {
                current = advance(current, mask, status, 0);
                for track in 0..7 {
                    if (mask >> track) & 1 != 0 {
                        check(current, Size, track, 0);
                        current = advance(current, mask, 0, 0);
                    }
                }
                check(current, Next, 0, 0);
            }
            check(advance(current, mask, 0, 0), Finish, 0, 0);
        }
    }

    #[test]
    fn partial_output_after_error() {
        let mask = 0b0000_0101;
        let mut current = audio(Begin as u8, u8::MAX, mask, 0, 0);
        check(current, Info, 0, 0);
        for (status, length, action, track, size) in [
            (0, 0, Enable, 0, 0),
            (0, 0, Reserve, 0, 44),
            (0, 0, Reserve, 2, 44),
            (0, 0, First, 0, 0),
            (1, 0, Size, 0, 0),
            (0, 8, Read, 0, 0),
            (0, 0, Size, 2, 0),
            (0, 0, Next, 0, 0),
            (-1, 0, Error, 0, 0),
            (0, 0, Finish, 0, 0),
            (0, 52, Write, 0, 8),
            (0, 0, Finish, 1, 0),
            (0, 0, Clear, 1, 0),
            (0, 0, Finish, 2, 0),
            (0, 44, Clear, 2, 0),
            (0, 0, Finish, 3, 0),
            (0, 0, Clear, 3, 0),
            (0, 0, Finish, 4, 0),
            (0, 0, Clear, 4, 0),
            (0, 0, Finish, 5, 0),
            (0, 0, Clear, 5, 0),
            (0, 0, Finish, 6, 0),
            (0, 0, Clear, 6, 0),
            (0, 0, End, 0, 0),
        ] {
            current = advance(current, mask, status, length);
            check(current, action, track, size);
        }
    }

    #[test]
    fn status_and_track_validation() {
        for previous in [First, Next] {
            for status in i8::MIN..=i8::MAX {
                let actual = audio(previous as u8, u8::MAX, 8, status, 0);
                match status {
                    0 => check(actual, Finish, 0, 0),
                    -1 => check(actual, Error, 0, 0),
                    _ => check(actual, Size, 3, 0),
                }
            }
        }
        for previous in [Reserve, Size, Read, Finish, Clear, Write, Inspect, Play] {
            check(audio(previous as u8, 7, 255, 1, 99), End, 0, 0);
        }
        for previous in [Info, Enable] {
            check(audio(previous as u8, u8::MAX, 1, -1, 0), End, 0, 0);
        }
        for previous in End as u8..=u8::MAX {
            check(audio(previous, u8::MAX, 255, 1, 99), End, 0, 0);
        }
    }

    #[test]
    fn size_overflow_and_playback() {
        let length = 1u64 << 32;
        check(audio(Size as u8, 3, 8, 0, length), Read, 3, 0);
        check(
            audio(Finish as u8, 6, 0, 0, length),
            Write,
            6,
            u32::MAX - 43,
        );
        check(audio(Write as u8, 6, 0, 0, 0), End, 0, 0);

        let mut current = audio(Start as u8, u8::MAX, 0, 0, 0);
        for track in 0..7 {
            check(current, Inspect, track, 0);
            if track == 3 {
                current = advance(current, 0, 0, length);
                check(current, Play, track, 0);
            }
            current = advance(current, 0, 0, 0);
        }
        check(current, End, 0, 0);
    }

    #[test]
    fn wav_header_and_wrapping() {
        assert_eq!(
            &wav(4, 2, 16, 44_100).bytes,
            b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\
              \x44\xac\0\0\x10\xb1\x02\0\x04\0\x10\0data\x04\0\0\0"
        );

        let bytes = wav(u32::MAX, 255, 255, u32::MAX).bytes;
        assert_eq!(&bytes[4..8], &[35, 0, 0, 0]);
        assert_eq!(
            &bytes[28..36],
            &[0x1f, 0xe1, 0xff, 0xff, 0xe1, 0x1e, 0xff, 0]
        );
        assert_eq!(&bytes[40..44], &[0xff; 4]);
    }
}
