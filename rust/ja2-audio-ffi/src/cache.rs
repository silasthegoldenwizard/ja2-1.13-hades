use ja2_core::audio::cache;

#[repr(C)]
pub struct Ja2AudioKey {
    pub bytes: [u8; 64],
}

#[repr(C)]
pub struct Ja2AudioCacheChange {
    pub flags: u32,
    pub hits: u32,
}

#[no_mangle]
pub extern "C" fn ja2_audio_cache_key(input: Ja2AudioKey) -> Ja2AudioKey {
    Ja2AudioKey {
        bytes: cache::key(input.bytes),
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_cache_change(
    operation: u32,
    flags: u32,
    hits: u32,
    value: u32,
) -> Ja2AudioCacheChange {
    use cache::Change;

    let state = cache::SlotState { flags, hits };
    let change = match operation {
        0 => Change::Insert,
        1 => Change::Start { loops: value },
        2 => Change::Lock,
        3 => Change::Unlock,
        4 => Change::Set(value),
        5 => Change::Remove(value),
        6 => Change::RegisterRandom,
        7 => Change::StopRandom,
        _ => return Ja2AudioCacheChange { flags, hits },
    };
    let cache::SlotState { flags, hits } = state.changed(change);
    Ja2AudioCacheChange { flags, hits }
}

// Phase 0 prüft die Anforderung einmal unter der Sperre.
// Nach jedem Verdrängen beginnt die Messung erneut bei Phase 2.
// C++ erfragt für Phase 6 die erste freie Position noch einmal.
#[no_mangle]
pub extern "C" fn ja2_audio_cache_admit(
    phase: u32,
    limit: u32,
    requested: usize,
    used: usize,
) -> u32 {
    use cache::{Admission, AdmitCheck};

    let check = match phase {
        0 => AdmitCheck::Request { requested, limit },
        2 => AdmitCheck::Cache {
            used,
            requested,
            limit,
        },
        4 => AdmitCheck::Total { used, requested },
        5 => AdmitCheck::Vacant { slot: used },
        _ => return 0,
    };
    match cache::admit(check) {
        Admission::TooLarge => 1,
        Admission::CheckCache => 2,
        Admission::Evict => 3,
        Admission::CheckTotal => 4,
        Admission::FindVacant => 5,
        Admission::Admit => 6,
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_cache_rule(operation: u32, value: usize, used: usize) -> u32 {
    let low = value as u32;
    match operation {
        0 => u32::from(cache::valid_memory_limit(low, used)),
        1 => cache::cache_threshold(low),
        2 => u32::from(cache::can_play_cached(low, used)),
        3 => u32::from(cache::can_free(low, used != 0)),
        4 => u32::from(cache::fits_aggregate(used, value)),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn c_layout_linux_x86_64() {
        assert_eq!((size_of::<usize>(), align_of::<usize>()), (8, 8));
        assert_eq!(
            (size_of::<Ja2AudioKey>(), align_of::<Ja2AudioKey>()),
            (64, 1)
        );
        assert_eq!(offset_of!(Ja2AudioKey, bytes), 0);
        assert_eq!(
            (
                size_of::<Ja2AudioCacheChange>(),
                align_of::<Ja2AudioCacheChange>()
            ),
            (8, 4)
        );
        assert_eq!(offset_of!(Ja2AudioCacheChange, flags), 0);
        assert_eq!(offset_of!(Ja2AudioCacheChange, hits), 4);
    }

    #[test]
    fn c_signatures_and_key_by_value() {
        let key: extern "C" fn(Ja2AudioKey) -> Ja2AudioKey = ja2_audio_cache_key;
        let _: extern "C" fn(u32, u32, u32, u32) -> Ja2AudioCacheChange = ja2_audio_cache_change;
        let _: extern "C" fn(u32, u32, usize, usize) -> u32 = ja2_audio_cache_admit;
        let _: extern "C" fn(u32, usize, usize) -> u32 = ja2_audio_cache_rule;

        let mut bytes = [0; 64];
        bytes[..5].copy_from_slice(&[b'A', 0, b'\\', 0xff, b'Z']);
        bytes[63] = b'Q';
        let mut expected = [0; 64];
        expected[..5].copy_from_slice(&[b'a', 0, b'/', 0xff, b'z']);
        expected[63] = b'q';
        assert_eq!(key(Ja2AudioKey { bytes }).bytes, expected);
    }

    #[test]
    fn raw_change_dispatch() {
        for (op, flags, hits, value, expected) in [
            (0, u32::MAX, 7, 99, (1, 7)),
            (1, 1, u32::MAX, 0, (3, 0)),
            (1, 1, 7, 1, (1, 8)),
            (2, 8, 7, 0, (10, 7)),
            (3, 15, 7, 0, (13, 7)),
            (4, 1, 7, 0x8000_0008, (0x8000_0009, 7)),
            (5, 15, 7, 9, (6, 7)),
            (6, 9, 7, 0, (15, 7)),
            (7, 15, 7, 0, (9, 7)),
            (7, 11, 7, 0, (11, 7)),
            (8, 15, 7, u32::MAX, (15, 7)),
            (u32::MAX, u32::MAX, u32::MAX, 0, (u32::MAX, u32::MAX)),
        ] {
            let out = ja2_audio_cache_change(op, flags, hits, value);
            assert_eq!((out.flags, out.hits), expected, "Operation {op}");
        }
    }

    #[test]
    fn admission_sequence_with_restarts() {
        let admit = |phase, used| ja2_audio_cache_admit(phase, 8, 3, used);
        assert_eq!(ja2_audio_cache_admit(0, 8, 9, 0), 1);
        assert_eq!(admit(0, usize::MAX), 2);

        // Je ein Abbruch pro Abfrage, dann Erfolg.
        for (phase, used, expected) in [
            (2, 6, 3),
            (2, 5, 4),
            (4, cache::HARD_MEMORY - 2, 3),
            (2, 4, 4),
            (4, cache::HARD_MEMORY - 3, 5),
            (5, u32::MAX as usize, 3),
            (2, 3, 4),
            (4, cache::HARD_MEMORY - 4, 5),
            (5, 0, 6),
        ] {
            assert_eq!(admit(phase, used), expected, "Phase {phase}");
        }
        assert_eq!(admit(5, 1_usize << 32), 6);
        for phase in [1, 3, 6, 7, u32::MAX] {
            assert_eq!(admit(phase, 0), 0);
        }
    }

    #[test]
    fn rule_width_and_invalid_operations() {
        let rule = ja2_audio_cache_rule;
        let high = 1_usize << 32;
        assert_eq!(rule(0, high | 7, 7), 1);
        assert_eq!(rule(0, high | 7, high | 7), 0);
        assert_eq!(rule(1, high, usize::MAX), 256 * 8024);
        assert_eq!(rule(1, high | 7, 0), 7);
        assert_eq!(rule(2, high | 7, 6), 1);
        assert_eq!(rule(2, high | 7, 7), 0);
        assert_eq!(rule(3, high | u32::MAX as usize, 0), 0);
        assert_eq!(rule(3, high, 0), 1);
        assert_eq!(rule(3, high, high), 0);
        assert_eq!(rule(4, high, 0), 0);
        assert_eq!(rule(4, high, usize::MAX - high + 1), 1);
        assert_eq!(rule(5, 0, 0), 0);
        assert_eq!(rule(u32::MAX, 0, 0), 0);
    }
}
