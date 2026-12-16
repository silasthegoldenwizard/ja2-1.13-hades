use ja2_core::fileman::search::{self, FindOp, FindPlan, SoundPlan, SoundProbe, SoundState};

pub const JA2_FILE_SOUND_STOP: u32 = 0;
pub const JA2_FILE_SOUND_PROBE: u32 = 1;
pub const JA2_FILE_SOUND_HIT: u32 = 2;
pub const JA2_FILE_SOUND_MISS: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2FileSoundPlan {
    pub action: u32,
    pub step: u32,
    pub extension: [u8; 4],
}

impl Ja2FileSoundPlan {
    fn from_plan(plan: SoundPlan) -> Self {
        let (action, step, extension) = match plan {
            SoundPlan::Stop => (JA2_FILE_SOUND_STOP, 0, [0; 4]),
            SoundPlan::Probe { probe, extension } => {
                let step = match probe {
                    SoundProbe::Mp3 => 1,
                    SoundProbe::Ogg => 2,
                    SoundProbe::Wav => 3,
                };
                (JA2_FILE_SOUND_PROBE, step, extension)
            }
            SoundPlan::CopyHit => (JA2_FILE_SOUND_HIT, 0, [0; 4]),
            SoundPlan::CopyMiss { extension } => (JA2_FILE_SOUND_MISS, 0, extension),
        };
        Self {
            action,
            step,
            extension,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_file_sound_search(
    stem_len: usize,
    capacity: usize,
    step: u32,
    found: u8,
) -> Ja2FileSoundPlan {
    let probe = match step {
        0 if found == 0 => {
            return Ja2FileSoundPlan::from_plan(search::sound(
                stem_len,
                capacity,
                SoundState::Start,
            ));
        }
        1 => SoundProbe::Mp3,
        2 => SoundProbe::Ogg,
        3 => SoundProbe::Wav,
        _ => return Ja2FileSoundPlan::from_plan(SoundPlan::Stop),
    };

    let state = match found {
        0 => SoundState::Miss(probe),
        1 => SoundState::Hit(probe),
        _ => return Ja2FileSoundPlan::from_plan(SoundPlan::Stop),
    };
    Ja2FileSoundPlan::from_plan(search::sound(stem_len, capacity, state))
}

pub const JA2_FILE_FIND_KEEP: u32 = 0;
pub const JA2_FILE_FIND_RESET_OPEN: u32 = 1;
pub const JA2_FILE_FIND_ADVANCE: u32 = 2;
pub const JA2_FILE_FIND_COPY: u32 = 3;
pub const JA2_FILE_FIND_RESET: u32 = 4;

pub const JA2_FILE_FIND_FIRST: u32 = 1;
pub const JA2_FILE_FIND_NEXT: u32 = 2;
pub const JA2_FILE_FIND_ENTRY: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2FileFindPlan {
    pub action: u32,
    pub size: u32,
}

impl Ja2FileFindPlan {
    fn from_plan(plan: FindPlan) -> Self {
        let (action, size) = match plan {
            FindPlan::Keep => (JA2_FILE_FIND_KEEP, 0),
            FindPlan::ResetOpen => (JA2_FILE_FIND_RESET_OPEN, 0),
            FindPlan::Advance => (JA2_FILE_FIND_ADVANCE, 0),
            FindPlan::Copy { size } => (JA2_FILE_FIND_COPY, size),
            FindPlan::Reset => (JA2_FILE_FIND_RESET, 0),
        };
        Self { action, size }
    }
}

#[no_mangle]
pub extern "C" fn ja2_file_find(
    op: u32,
    ready: u8,
    size: u64,
    length: usize,
    capacity: usize,
) -> Ja2FileFindPlan {
    let op = match op {
        JA2_FILE_FIND_FIRST => FindOp::First,
        JA2_FILE_FIND_NEXT => FindOp::Next,
        JA2_FILE_FIND_ENTRY => FindOp::Entry {
            size,
            length,
            capacity,
        },
        _ => return Ja2FileFindPlan::from_plan(FindPlan::Keep),
    };
    Ja2FileFindPlan::from_plan(search::find(op, ready == 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sound_tags_and_neutral_fields() {
        let stop = Ja2FileSoundPlan {
            action: JA2_FILE_SOUND_STOP,
            step: 0,
            extension: [0; 4],
        };
        for (step, found) in [(0, 1), (0, 2), (1, 2), (3, u8::MAX), (4, 0), (u32::MAX, 1)] {
            assert_eq!(ja2_file_sound_search(1, 6, step, found), stop);
        }
        assert_eq!(ja2_file_sound_search(1, 5, 1, 1), stop);

        for (step, extension) in [(1, *b".mp3"), (2, *b".ogg"), (3, *b".wav")] {
            assert_eq!(
                ja2_file_sound_search(1, 6, step - 1, 0),
                Ja2FileSoundPlan {
                    action: JA2_FILE_SOUND_PROBE,
                    step,
                    extension,
                }
            );
            assert_eq!(
                ja2_file_sound_search(1, 6, step, 1),
                Ja2FileSoundPlan {
                    action: JA2_FILE_SOUND_HIT,
                    step: 0,
                    extension: [0; 4],
                }
            );
        }

        assert_eq!(
            ja2_file_sound_search(1, 6, 3, 0),
            Ja2FileSoundPlan {
                action: JA2_FILE_SOUND_MISS,
                step: 0,
                extension: *b".wav",
            }
        );
    }

    #[test]
    fn find_tags_and_neutral_size() {
        for (op, ready, action) in [
            (0, 1, JA2_FILE_FIND_KEEP),
            (u32::MAX, 1, JA2_FILE_FIND_KEEP),
            (JA2_FILE_FIND_FIRST, 2, JA2_FILE_FIND_KEEP),
            (JA2_FILE_FIND_NEXT, u8::MAX, JA2_FILE_FIND_KEEP),
            (JA2_FILE_FIND_ENTRY, 2, JA2_FILE_FIND_KEEP),
            (JA2_FILE_FIND_ENTRY, 0, JA2_FILE_FIND_KEEP),
            (JA2_FILE_FIND_FIRST, 1, JA2_FILE_FIND_RESET_OPEN),
            (JA2_FILE_FIND_NEXT, 1, JA2_FILE_FIND_ADVANCE),
            (JA2_FILE_FIND_ENTRY, 1, JA2_FILE_FIND_RESET),
        ] {
            assert_eq!(
                ja2_file_find(op, ready, u64::MAX, usize::MAX, 0),
                Ja2FileFindPlan { action, size: 0 }
            );
        }

        assert_eq!(
            ja2_file_find(JA2_FILE_FIND_ENTRY, 1, u64::from(u32::MAX), 0, 1),
            Ja2FileFindPlan {
                action: JA2_FILE_FIND_COPY,
                size: u32::MAX,
            }
        );
    }
}
