//! Wertbasierte Regeln für die vier Bink-Videoplätze und den Wiedergabeablauf.

const PLAYING: u32 = 0x02;
const LOOP: u32 = 0x04;
const AUTOCLOSE: u32 = 0x08;
const CENTER_VERTICAL: u32 = 0x10;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinkRead {
    Ready = 0,
    DecoderError = 1,
    Stalled = 2,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinkStart {
    pub top: u32,
    pub add_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinkState {
    pub elapsed_ms: u64,
    pub end_ms: u64,
    pub time_ms: u64,
    pub duration_ms: u64,
    pub now: u32,
    pub previous: u32,
    pub frame: u32,
    pub flags: u32,
    pub anchored: u8,
    pub has_frame: u8,
    pub eof: u8,
    pub has_sound: u8,
    pub reserved: [u8; 4],
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinkAction {
    Begin = 0,
    Idle,
    Active,
    Inspect,
    Forget,
    AudioError,
    Tick,
    Wait,
    Close,
    Stop,
    Rewind,
    RewindError,
    Reset,
    ReadLoop,
    StartSound,
    Draw,
    Advance,
    ReadNext,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinkStep {
    pub value: u64,
    pub frame: u32,
    pub action: BinkAction,
    pub reserved: [u8; 3],
}

impl BinkStep {
    const fn new(action: BinkAction) -> Self {
        Self {
            value: 0,
            frame: 0,
            action,
            reserved: [0; 3],
        }
    }
}

/// Liefert den ersten freien Platz oder 4, wenn alle vier belegt sind.
#[must_use]
pub fn slot(open: u8) -> u8 {
    (open & 0x0f).trailing_ones() as u8
}

/// Bewertet das Leseergebnis mit Vorrang für Decoderfehler.
#[must_use]
pub fn read(has_frame: u8, eof: u8, error: u8) -> BinkRead {
    if error != 0 {
        BinkRead::DecoderError
    } else if has_frame == 0 && eof == 0 {
        BinkRead::Stalled
    } else {
        BinkRead::Ready
    }
}

/// Berechnet die obere Position und die zusätzlich zu setzenden Bits.
#[must_use]
pub fn start(flags: u32, top: u32, screen_height: u32, video_height: u32) -> BinkStart {
    BinkStart {
        top: if flags & CENTER_VERTICAL != 0 {
            screen_height.saturating_sub(video_height) / 2
        } else {
            top
        },
        add_flags: PLAYING
            | if flags & AUTOCLOSE != 0 {
                AUTOCLOSE
            } else {
                LOOP
            },
    }
}

fn tick(state: &BinkState) -> BinkStep {
    let delta = if state.anchored == 0 {
        0
    } else {
        u64::from(state.now.wrapping_sub(state.previous))
    };
    BinkStep {
        value: state.elapsed_ms.wrapping_add(delta),
        ..BinkStep::new(BinkAction::Tick)
    }
}

fn draw_or_wait(state: &BinkState) -> BinkAction {
    if state.has_frame != 0 && state.elapsed_ms >= state.time_ms {
        BinkAction::Draw
    } else {
        BinkAction::Wait
    }
}

/// Bestimmt die nächste Aktion aus der abgeschlossenen Aktion und dem aktualisierten Zustand.
#[must_use]
pub fn poll(previous: u8, result: u8, state: BinkState) -> BinkStep {
    use BinkAction::*;

    let action = match previous {
        tag if tag == Begin as u8 => {
            if state.flags & PLAYING != 0 {
                Active
            } else {
                Idle
            }
        }
        tag if tag == Active as u8 => {
            if state.has_sound != 0 {
                Inspect
            } else {
                return tick(&state);
            }
        }
        tag if tag == Inspect as u8 => match result {
            0 | 4 => AudioError,
            2 | 3 => Forget,
            _ => return tick(&state),
        },
        tag if tag == Forget as u8 => return tick(&state),
        tag if tag == AudioError as u8 || tag == RewindError as u8 => Close,
        tag if tag == Tick as u8 => {
            if state.eof != 0 && state.elapsed_ms >= state.end_ms {
                if state.flags & LOOP == 0 {
                    Close
                } else if state.has_sound != 0 {
                    Stop
                } else {
                    Rewind
                }
            } else {
                draw_or_wait(&state)
            }
        }
        tag if tag == Stop as u8 => Rewind,
        tag if tag == Rewind as u8 => {
            if result != 0 {
                Reset
            } else {
                RewindError
            }
        }
        tag if tag == Reset as u8 => ReadLoop,
        tag if tag == ReadLoop as u8 => {
            if result != 0 && state.has_frame != 0 {
                StartSound
            } else {
                Close
            }
        }
        tag if tag == StartSound as u8 => {
            if result != 0 {
                draw_or_wait(&state)
            } else {
                Close
            }
        }
        tag if tag == Draw as u8 => {
            if result == 0 {
                Close
            } else {
                return BinkStep {
                    value: state.time_ms.wrapping_add(state.duration_ms),
                    frame: state.frame.wrapping_add(1),
                    ..BinkStep::new(Advance)
                };
            }
        }
        tag if tag == Advance as u8 => ReadNext,
        tag if tag == ReadNext as u8 => {
            if result != 0 {
                Wait
            } else {
                Close
            }
        }
        _ => Idle,
    };
    BinkStep::new(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATE: BinkState = BinkState {
        elapsed_ms: 10,
        end_ms: 10,
        time_ms: 10,
        duration_ms: 3,
        now: 2,
        previous: 7,
        frame: 4,
        flags: 0x02,
        anchored: 0,
        has_frame: 9,
        eof: 0,
        has_sound: 0,
        reserved: [0xff; 4],
    };

    fn expect(previous: u8, result: u8, state: BinkState, action: BinkAction) {
        assert_eq!(
            poll(previous, result, state),
            BinkStep {
                value: 0,
                frame: 0,
                action,
                reserved: [0; 3],
            }
        );
    }

    #[test]
    fn slot_masks_and_read_priority() {
        let expected = [0, 1, 0, 2, 0, 1, 0, 3, 0, 1, 0, 2, 0, 1, 0, 4];
        for open in 0..=u8::MAX {
            assert_eq!(slot(open), expected[usize::from(open % 16)]);
        }

        assert_eq!(read(0, 0, 0) as u8, 2);
        assert_eq!(read(0, 8, 0) as u8, 0);
        assert_eq!(read(2, 0, 0) as u8, 0);
        assert_eq!(read(2, 8, 255) as u8, 1);
        assert_eq!(read(0, 0, 1) as u8, 1);
    }

    #[test]
    fn start_masks_and_centering() {
        for (flags, screen, video, top, add_flags) in [
            (0x8000_0007, 101, 60, 77, 0x06),
            (0x14, 101, 60, 20, 0x06),
            (0x1c, 60, 60, 0, 0x0a),
            (0x18, 0, u32::MAX, 0, 0x0a),
            (0x08, 0, 0, 77, 0x0a),
        ] {
            assert_eq!(
                start(flags, 77, screen, video),
                BinkStart { top, add_flags }
            );
        }
    }

    #[test]
    fn playback_entry_audio_and_clock_wrap() {
        use BinkAction::*;

        expect(
            0,
            255,
            BinkState {
                flags: 0x1d,
                ..STATE
            },
            Idle,
        );
        expect(0, 0, STATE, Active);
        expect(
            2,
            0,
            BinkState {
                has_sound: 128,
                ..STATE
            },
            Inspect,
        );

        for (result, action) in [(0, AudioError), (4, AudioError), (2, Forget), (3, Forget)] {
            expect(3, result, STATE, action);
        }
        expect(5, 255, STATE, Close);

        let unanchored = BinkStep {
            value: 10,
            frame: 0,
            action: Tick,
            reserved: [0; 3],
        };
        assert_eq!(poll(2, 0, STATE), unanchored);
        assert_eq!(poll(3, 1, STATE), unanchored);
        assert_eq!(poll(3, 255, STATE), unanchored);
        assert_eq!(
            poll(
                4,
                0,
                BinkState {
                    elapsed_ms: u64::MAX - 1,
                    anchored: 255,
                    previous: u32::MAX - 2,
                    ..STATE
                },
            ),
            BinkStep {
                value: 3,
                ..unanchored
            }
        );
        assert_eq!(
            poll(
                2,
                0,
                BinkState {
                    anchored: 1,
                    ..STATE
                }
            )
            .value,
            4_294_967_301
        );
    }

    #[test]
    fn eof_and_loop_transitions() {
        use BinkAction::*;

        let eof = BinkState { eof: 2, ..STATE };
        let looping = BinkState { flags: 0x06, ..eof };
        expect(6, 0, BinkState { end_ms: 11, ..eof }, Draw);
        expect(6, 0, eof, Close);
        expect(6, 0, looping, Rewind);
        expect(
            6,
            0,
            BinkState {
                has_sound: 3,
                ..looping
            },
            Stop,
        );
        expect(9, 0, looping, Rewind);
        expect(10, 0, looping, RewindError);
        expect(11, 1, looping, Close);
        expect(10, 255, looping, Reset);
        expect(12, 0, looping, ReadLoop);
        expect(13, 0, looping, Close);
        let empty = BinkState {
            has_frame: 0,
            ..looping
        };
        expect(13, 9, empty, Close);
        expect(13, 9, looping, StartSound);
        expect(14, 0, looping, Close);
        expect(14, 9, looping, Draw);
        expect(14, 9, empty, Wait);
        expect(
            14,
            9,
            BinkState {
                time_ms: 11,
                ..looping
            },
            Wait,
        );
    }

    #[test]
    fn draw_read_and_terminal_tags() {
        use BinkAction::*;

        expect(
            6,
            0,
            BinkState {
                time_ms: 11,
                ..STATE
            },
            Wait,
        );
        expect(15, 0, STATE, Close);
        let advance = BinkStep {
            value: 13,
            frame: 5,
            action: Advance,
            reserved: [0; 3],
        };
        assert_eq!(poll(15, 255, STATE), advance);
        assert_eq!(
            poll(
                15,
                1,
                BinkState {
                    time_ms: u64::MAX - 1,
                    duration_ms: 4,
                    frame: u32::MAX,
                    ..STATE
                },
            ),
            BinkStep {
                value: 2,
                frame: 0,
                ..advance
            }
        );
        expect(16, 0, STATE, ReadNext);
        expect(17, 0, STATE, Close);
        expect(17, 2, STATE, Wait);

        for previous in [1, 7, 8].into_iter().chain(18..=u8::MAX) {
            expect(previous, 255, STATE, Idle);
        }
    }

    #[test]
    fn action_discriminants() {
        use BinkAction::*;

        assert_eq!(
            [
                Begin,
                Idle,
                Active,
                Inspect,
                Forget,
                AudioError,
                Tick,
                Wait,
                Close,
                Stop,
                Rewind,
                RewindError,
                Reset,
                ReadLoop,
                StartSound,
                Draw,
                Advance,
                ReadNext,
            ]
            .map(|action| action as u8),
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17]
        );
    }
}
