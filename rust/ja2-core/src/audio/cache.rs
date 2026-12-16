//! Regeln für Schlüsselnamen, Belegung und Speicher des Audio-Caches.

pub const KEY_BYTES: usize = 64;
pub const HARD_MEMORY: usize = 64 * 1024 * 1024;
pub const NO_SAMPLE: u32 = u32::MAX;
pub const DEFAULT_THRESHOLD: u32 = 256 * 8024;

pub const ALLOCATED: u32 = 1;
pub const LOCKED: u32 = 2;
pub const RANDOM: u32 = 4;
pub const RANDOM_MANUAL: u32 = 8;

pub fn key(mut bytes: [u8; KEY_BYTES]) -> [u8; KEY_BYTES] {
    for byte in &mut bytes {
        *byte = match *byte {
            b'A'..=b'Z' => *byte + (b'a' - b'A'),
            b'\\' => b'/',
            other => other,
        };
    }
    bytes
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotState {
    pub flags: u32,
    pub hits: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Insert,
    Start { loops: u32 },
    Lock,
    Unlock,
    Set(u32),
    Remove(u32),
    RegisterRandom,
    StopRandom,
}

impl SlotState {
    pub fn changed(mut self, change: Change) -> Self {
        match change {
            Change::Insert => self.flags = ALLOCATED,
            Change::Start { loops } => {
                self.hits = self.hits.wrapping_add(1);
                if loops == 0 {
                    self.flags |= LOCKED;
                }
            }
            Change::Lock => self.flags |= LOCKED,
            Change::Unlock => self.flags &= !LOCKED,
            Change::Set(bits) => self.flags |= bits,
            Change::Remove(bits) => self.flags &= !bits,
            Change::RegisterRandom => self.flags |= RANDOM | LOCKED,
            Change::StopRandom if self.flags & RANDOM != 0 => {
                self.flags &= !(RANDOM | LOCKED);
            }
            Change::StopRandom => {}
        }
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmitCheck {
    Request {
        requested: usize,
        limit: u32,
    },
    Cache {
        used: usize,
        requested: usize,
        limit: u32,
    },
    Total {
        used: usize,
        requested: usize,
    },
    Vacant {
        slot: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    TooLarge,
    CheckCache,
    Evict,
    CheckTotal,
    FindVacant,
    Admit,
}

pub fn admit(check: AdmitCheck) -> Admission {
    match check {
        AdmitCheck::Request { requested, limit } => {
            if requested > limit as usize {
                Admission::TooLarge
            } else {
                Admission::CheckCache
            }
        }
        AdmitCheck::Cache {
            used,
            requested,
            limit,
        } => {
            if used.wrapping_add(requested) > limit as usize {
                Admission::Evict
            } else {
                Admission::CheckTotal
            }
        }
        AdmitCheck::Total { used, requested } => {
            if fits_aggregate(used, requested) {
                Admission::FindVacant
            } else {
                Admission::Evict
            }
        }
        AdmitCheck::Vacant { slot } => {
            if slot == NO_SAMPLE as usize {
                Admission::Evict
            } else {
                Admission::Admit
            }
        }
    }
}

pub fn valid_memory_limit(limit: u32, cached: usize) -> bool {
    let limit = limit as usize;
    cached <= limit && limit <= HARD_MEMORY
}

pub fn cache_threshold(value: u32) -> u32 {
    if value == 0 {
        DEFAULT_THRESHOLD
    } else {
        value
    }
}

pub fn can_play_cached(threshold: u32, file_size: usize) -> bool {
    file_size < threshold as usize
}

pub fn can_free(sample: u32, in_use: bool) -> bool {
    sample != NO_SAMPLE && !in_use
}

pub fn fits_aggregate(used: usize, requested: usize) -> bool {
    used.wrapping_add(requested) <= HARD_MEMORY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_covers_all_bytes_and_does_not_stop_at_nul() {
        for block in 0..4 {
            let input = std::array::from_fn(|i| (block * KEY_BYTES + i) as u8);
            let expected = input.map(|byte| {
                if byte == b'\\' {
                    b'/'
                } else {
                    byte.to_ascii_lowercase()
                }
            });
            assert_eq!(key(input), expected);
        }
    }

    #[test]
    fn changes_preserve_unrelated_bits_and_hits() {
        let extra = 1 << 31;
        for flags in (0..16).flat_map(|low| [low, low | extra]) {
            let state = SlotState {
                flags,
                hits: u32::MAX,
            };
            let mask = RANDOM_MANUAL | LOCKED | extra;
            for (op, expected_flags, expected_hits) in [
                (Change::Insert, ALLOCATED, u32::MAX),
                (Change::Start { loops: 0 }, flags | LOCKED, 0),
                (Change::Start { loops: 1 }, flags, 0),
                (Change::Lock, flags | LOCKED, u32::MAX),
                (Change::Unlock, flags & !LOCKED, u32::MAX),
                (Change::Set(mask), flags | mask, u32::MAX),
                (Change::Remove(mask), flags & !mask, u32::MAX),
                (Change::RegisterRandom, flags | RANDOM | LOCKED, u32::MAX),
                (
                    Change::StopRandom,
                    if flags & RANDOM == 0 {
                        flags
                    } else {
                        flags & !(RANDOM | LOCKED)
                    },
                    u32::MAX,
                ),
            ] {
                assert_eq!(
                    state.changed(op),
                    SlotState {
                        flags: expected_flags,
                        hits: expected_hits
                    },
                    "{op:?}, {flags:#x}",
                );
            }
        }
        let empty = SlotState { flags: 0, hits: 0 };
        assert_eq!(
            empty
                .changed(Change::Insert)
                .changed(Change::Start { loops: 2 })
                .hits,
            1
        );
    }

    #[test]
    fn admission_boundaries_and_wrap() {
        use Admission::*;
        assert_eq!(
            admit(AdmitCheck::Request {
                requested: 8,
                limit: 7
            }),
            TooLarge
        );
        assert_eq!(
            admit(AdmitCheck::Request {
                requested: 7,
                limit: 7
            }),
            CheckCache
        );

        for (used, expected) in [(7, Evict), (6, CheckTotal), (usize::MAX, CheckTotal)] {
            assert_eq!(
                admit(AdmitCheck::Cache {
                    used,
                    requested: 1,
                    limit: 7
                }),
                expected
            );
        }
        for (used, expected) in [
            (HARD_MEMORY, Evict),
            (HARD_MEMORY - 1, FindVacant),
            (usize::MAX, FindVacant),
        ] {
            assert_eq!(admit(AdmitCheck::Total { used, requested: 1 }), expected);
        }
        for (slot, expected) in [(NO_SAMPLE as usize, Evict), (0, Admit), (usize::MAX, Admit)] {
            assert_eq!(admit(AdmitCheck::Vacant { slot }), expected);
        }
    }

    #[test]
    fn other_rule_boundaries() {
        let hard = HARD_MEMORY as u32;
        assert!(valid_memory_limit(0, 0));
        assert!(valid_memory_limit(hard, HARD_MEMORY));
        assert!(!valid_memory_limit(hard - 1, HARD_MEMORY));
        assert!(!valid_memory_limit(hard + 1, 0));

        assert_eq!(cache_threshold(0), 256 * 8024);
        assert_eq!(cache_threshold(u32::MAX), u32::MAX);
        assert!(can_play_cached(7, 6));
        assert!(!can_play_cached(7, 7));
        assert!(!can_play_cached(0, 0));

        assert!(can_free(0, false));
        assert!(!can_free(0, true));
        assert!(!can_free(NO_SAMPLE, false));

        assert!(fits_aggregate(HARD_MEMORY, 0));
        assert!(!fits_aggregate(HARD_MEMORY, 1));
        assert!(fits_aggregate(usize::MAX, 1));
    }
}
