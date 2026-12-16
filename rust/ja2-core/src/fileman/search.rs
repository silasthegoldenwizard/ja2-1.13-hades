use super::paths;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundProbe {
    Mp3,
    Ogg,
    Wav,
}

impl SoundProbe {
    fn attempt(self) -> u32 {
        match self {
            Self::Mp3 => 0,
            Self::Ogg => 1,
            Self::Wav => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundState {
    Start,
    Hit(SoundProbe),
    Miss(SoundProbe),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundPlan {
    Stop,
    Probe {
        probe: SoundProbe,
        extension: [u8; 4],
    },
    CopyHit,
    CopyMiss {
        extension: [u8; 4],
    },
}

pub fn sound(stem_len: usize, capacity: usize, state: SoundState) -> SoundPlan {
    use SoundProbe::{Mp3, Ogg, Wav};

    let probe = match state {
        SoundState::Start => Mp3,
        SoundState::Hit(probe) => probe,
        SoundState::Miss(Mp3) => Ogg,
        SoundState::Miss(Ogg | Wav) => Wav,
    };

    let Some((extension, _)) = paths::extension(stem_len, capacity, probe.attempt()) else {
        return SoundPlan::Stop;
    };

    match state {
        SoundState::Hit(_) => SoundPlan::CopyHit,
        SoundState::Miss(Wav) => SoundPlan::CopyMiss { extension },
        _ => SoundPlan::Probe { probe, extension },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindOp {
    First,
    Next,
    Entry {
        size: u64,
        length: usize,
        capacity: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindPlan {
    Keep,
    ResetOpen,
    Advance,
    Copy { size: u32 },
    Reset,
}

pub fn find(op: FindOp, ready: bool) -> FindPlan {
    if !ready {
        return FindPlan::Keep;
    }

    match op {
        FindOp::First => FindPlan::ResetOpen,
        FindOp::Next => FindPlan::Advance,
        FindOp::Entry {
            size,
            length,
            capacity,
        } if paths::entry(size, length, capacity) => FindPlan::Copy { size: size as u32 },
        FindOp::Entry { .. } => FindPlan::Reset,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_transitions() {
        use SoundProbe::{Mp3, Ogg, Wav};

        for (state, probe, extension) in [
            (SoundState::Start, Mp3, *b".mp3"),
            (SoundState::Miss(Mp3), Ogg, *b".ogg"),
            (SoundState::Miss(Ogg), Wav, *b".wav"),
        ] {
            assert_eq!(sound(1, 6, state), SoundPlan::Probe { probe, extension });
        }

        for probe in [Mp3, Ogg, Wav] {
            assert_eq!(sound(1, 6, SoundState::Hit(probe)), SoundPlan::CopyHit);
        }

        assert_eq!(
            sound(1, 6, SoundState::Miss(Wav)),
            SoundPlan::CopyMiss {
                extension: *b".wav"
            }
        );
    }

    #[test]
    fn sound_bounds() {
        use SoundProbe::{Mp3, Ogg, Wav};

        for state in [
            SoundState::Start,
            SoundState::Hit(Mp3),
            SoundState::Hit(Ogg),
            SoundState::Hit(Wav),
            SoundState::Miss(Mp3),
            SoundState::Miss(Ogg),
            SoundState::Miss(Wav),
        ] {
            for (stem_len, capacity) in [
                (0, 6),
                (1, 0),
                (1, 5),
                (usize::MAX - 4, usize::MAX),
                (usize::MAX, usize::MAX),
            ] {
                assert_eq!(sound(stem_len, capacity, state), SoundPlan::Stop);
            }
        }

        assert_eq!(
            sound(usize::MAX - 5, usize::MAX, SoundState::Start),
            SoundPlan::Probe {
                probe: Mp3,
                extension: *b".mp3",
            }
        );
    }

    #[test]
    fn find_transitions_and_bounds() {
        assert_eq!(find(FindOp::First, false), FindPlan::Keep);
        assert_eq!(find(FindOp::Next, false), FindPlan::Keep);
        assert_eq!(find(FindOp::First, true), FindPlan::ResetOpen);
        assert_eq!(find(FindOp::Next, true), FindPlan::Advance);

        let max = u64::from(u32::MAX);
        for (size, length, capacity, expected) in [
            (0, 0, 1, FindPlan::Copy { size: 0 }),
            (max, 0, 1, FindPlan::Copy { size: u32::MAX }),
            (max + 1, 0, 1, FindPlan::Reset),
            (0, 0, 0, FindPlan::Reset),
            (0, 1, 1, FindPlan::Reset),
            (0, 2, 1, FindPlan::Reset),
            (0, usize::MAX - 1, usize::MAX, FindPlan::Copy { size: 0 }),
            (0, usize::MAX, usize::MAX, FindPlan::Reset),
        ] {
            let op = FindOp::Entry {
                size,
                length,
                capacity,
            };
            assert_eq!(find(op, false), FindPlan::Keep);
            assert_eq!(find(op, true), expected);
        }
    }
}
