//! Channel and sample policies. The caller retains stream and callback ownership.

pub const CHANNEL_COUNT: usize = 128;
pub const NO_SAMPLE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub slot: usize,
    pub id: u32,
    pub next_id: u32,
}

pub fn allocate(ids: &[u32; CHANNEL_COUNT], mut next_id: u32) -> Option<Allocation> {
    let slot = ids.iter().position(|&id| id == NO_SAMPLE)?;
    loop {
        let id = next_id;
        next_id = next_id.wrapping_add(1);
        if id != NO_SAMPLE && !ids.contains(&id) {
            return Some(Allocation { slot, id, next_id });
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub volume: u32,
    pub pan: u32,
    pub loops: u32,
    pub priority: u32,
}

/// Omitted volume uses the unscaled default. Explicit volume uses the doubled legacy scale.
pub fn settings(volume: u32, pan: u32, loops: u32, priority: u32, default_volume: u32) -> Settings {
    Settings {
        volume: if volume == u32::MAX {
            default_volume
        } else {
            volume.min(127) * 2
        },
        pan: if pan == u32::MAX { 128 } else { pan.min(255) },
        loops: if loops == u32::MAX { 1 } else { loops },
        priority: if priority == u32::MAX {
            u32::MAX - 1
        } else {
            priority
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Active,
    Finished,
    Retired,
    Failed,
}

pub fn outcome(failed: bool, done: bool, eof: bool, count: u32, retired: bool) -> Outcome {
    if failed {
        Outcome::Failed
    } else if done && eof && count == 0 {
        Outcome::Finished
    } else if retired {
        Outcome::Retired
    } else {
        Outcome::Active
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CacheEntry {
    pub hits: u32,
    pub present: bool,
    pub locked: bool,
    pub used: bool,
}

pub fn evict(entries: impl IntoIterator<Item = CacheEntry>) -> Option<usize> {
    entries
        .into_iter()
        .enumerate()
        .filter(|(_, entry)| entry.present && !entry.locked && !entry.used)
        .min_by_key(|(_, entry)| entry.hits)
        .map(|(slot, _)| slot)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANDIDATE: CacheEntry = CacheEntry {
        hits: 5,
        present: true,
        locked: false,
        used: false,
    };

    #[test]
    fn allocation_uses_first_free_slot() {
        let mut ids = [NO_SAMPLE; CHANNEL_COUNT];
        ids[0] = 9;
        ids[2] = 11;
        assert_eq!(
            allocate(&ids, 20),
            Some(Allocation {
                slot: 1,
                id: 20,
                next_id: 21,
            })
        );
    }

    #[test]
    fn full_table_cannot_allocate() {
        let mut ids = [0; CHANNEL_COUNT];
        for (slot, id) in ids.iter_mut().enumerate() {
            *id = slot as u32;
        }
        assert_eq!(allocate(&ids, 200), None);
    }

    #[test]
    fn allocation_skips_collisions_and_sentinel_across_wrap() {
        let mut ids = [NO_SAMPLE; CHANNEL_COUNT];
        ids[0] = 0;
        ids[CHANNEL_COUNT - 1] = NO_SAMPLE - 1;
        assert_eq!(
            allocate(&ids, NO_SAMPLE - 1),
            Some(Allocation {
                slot: 1,
                id: 1,
                next_id: 2,
            })
        );
    }

    #[test]
    fn allocation_returns_the_raw_incremented_cursor() {
        assert_eq!(
            allocate(&[NO_SAMPLE; CHANNEL_COUNT], NO_SAMPLE - 1),
            Some(Allocation {
                slot: 0,
                id: NO_SAMPLE - 1,
                next_id: NO_SAMPLE,
            })
        );
    }

    #[test]
    fn omitted_settings_use_unscaled_defaults() {
        assert_eq!(
            settings(u32::MAX, u32::MAX, u32::MAX, u32::MAX, 63),
            Settings {
                volume: 63,
                pan: 128,
                loops: 1,
                priority: u32::MAX - 1,
            }
        );
    }

    #[test]
    fn explicit_settings_only_bound_volume_and_pan() {
        assert_eq!(
            settings(128, 256, u32::MAX - 1, 0, 63),
            Settings {
                volume: 254,
                pan: 255,
                loops: u32::MAX - 1,
                priority: 0,
            }
        );
        assert_eq!(
            settings(63, 0, 0, u32::MAX - 2, 12),
            Settings {
                volume: 126,
                pan: 0,
                loops: 0,
                priority: u32::MAX - 2,
            }
        );
    }

    #[test]
    fn failure_precedes_completion_and_retirement() {
        assert_eq!(outcome(true, true, true, 0, true), Outcome::Failed);
    }

    #[test]
    fn completion_requires_done_eof_and_zero_count() {
        assert_eq!(outcome(false, true, true, 0, true), Outcome::Finished);
        assert_eq!(outcome(false, false, true, 0, false), Outcome::Active);
        assert_eq!(outcome(false, true, false, 0, false), Outcome::Active);
        assert_eq!(outcome(false, true, true, 1, false), Outcome::Active);
        assert_eq!(outcome(false, true, true, 1, true), Outcome::Retired);
    }

    #[test]
    fn eviction_uses_first_eligible_minimum() {
        assert_eq!(
            evict([
                CacheEntry {
                    hits: 9,
                    ..CANDIDATE
                },
                CacheEntry {
                    hits: 0,
                    locked: true,
                    ..CANDIDATE
                },
                CANDIDATE,
                CANDIDATE,
            ]),
            Some(2)
        );
    }

    #[test]
    fn eviction_accepts_maximum_hits() {
        assert_eq!(
            evict([CacheEntry {
                hits: u32::MAX,
                ..CANDIDATE
            }]),
            Some(0)
        );
    }

    #[test]
    fn eviction_returns_none_without_an_eligible_entry() {
        assert_eq!(
            evict([
                CacheEntry {
                    present: false,
                    ..CANDIDATE
                },
                CacheEntry {
                    locked: true,
                    ..CANDIDATE
                },
                CacheEntry {
                    used: true,
                    ..CANDIDATE
                },
            ]),
            None
        );
    }
}
