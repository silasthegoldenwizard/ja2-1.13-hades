use ja2_core::audio::voice::{self, Command, History, Selection};
use std::mem::size_of;

#[repr(C)]
pub struct Ja2AudioControl {
    pub volume: u32,
    pub pan: u32,
    pub result: u32,
}

#[repr(C)]
pub struct Ja2AudioFlags {
    pub slots: [u8; 128],
}

#[repr(C)]
pub struct Ja2AudioSelection {
    pub low: u64,
    pub high: u64,
    pub count: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ja2AudioHistory {
    pub ids: [u32; 256],
    pub results: [u32; 256],
    pub next: u32,
}

#[no_mangle]
pub extern "C" fn ja2_audio_control(
    operation: u32,
    flags: u32,
    volume: u32,
    pan: u32,
    value: u32,
) -> Ja2AudioControl {
    let command = match operation {
        0 => Command::Playing,
        1 => Command::Stop,
        2 => Command::SetVolume(value),
        3 => Command::SetPan(value),
        4 => Command::GetVolume,
        5 => Command::DefaultVolume(value),
        _ => {
            return Ja2AudioControl {
                volume,
                pan,
                result: 0,
            }
        }
    };
    let state = voice::control(command, flags == 1, volume, pan);
    Ja2AudioControl {
        volume: state.volume,
        pan: state.pan,
        result: state.result,
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_select(operation: u32, flags: Ja2AudioFlags) -> Ja2AudioSelection {
    let (low, high, count) = match operation {
        0 => voice::select(&flags.slots, Selection::All),
        1 => voice::select(&flags.slots, Selection::Done),
        2 => voice::select(&flags.slots, Selection::Random),
        3 => voice::select(&flags.slots, Selection::Active),
        _ => (0, 0, 0),
    };
    Ja2AudioSelection {
        low,
        high,
        count,
        reserved: 0,
    }
}

/// Lookup (0), remove all matching entries before ID reuse (1), or remember a terminal result (2).
/// Returns the outcome, removal count or slot. Invalid requests return u32::MAX without a write.
///
/// # Safety
/// If the address passes the null, alignment and range checks, the caller must provide
/// one initialized, live Ja2AudioHistory with exclusive read/write access for the entire call.
/// The caller serializes even lookups. The pointer is never retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_audio_history(
    state: *mut Ja2AudioHistory,
    operation: u32,
    id: u32,
    outcome: u32,
) -> u32 {
    if state.is_null()
        || !state.is_aligned()
        || state
            .addr()
            .checked_add(size_of::<Ja2AudioHistory>())
            .is_none()
    {
        return u32::MAX;
    }
    // SAFETY: the checks establish a representable aligned range. The caller guarantees
    // exclusive access to exactly one initialized object for this borrow.
    let state = unsafe { &mut *state };
    let mut history = History {
        ids: &mut state.ids,
        results: &mut state.results,
        next: &mut state.next,
    };
    match (operation, outcome) {
        (0, 0) => history.lookup(id),
        (1, 0) if id != u32::MAX => history.forget(id),
        (2, 2..=4) if id != u32::MAX => history.save(id, outcome),
        _ => u32::MAX,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        mem::{align_of, offset_of},
        ptr,
    };

    #[test]
    fn exact_layout() {
        assert_eq!(size_of::<Ja2AudioControl>(), 12);
        assert_eq!(size_of::<Ja2AudioFlags>(), 128);
        assert_eq!(size_of::<Ja2AudioSelection>(), 24);
        assert_eq!(offset_of!(Ja2AudioSelection, count), 16);
        assert_eq!(size_of::<Ja2AudioHistory>(), 2052);
        assert_eq!(align_of::<Ja2AudioHistory>(), 4);
        assert_eq!(offset_of!(Ja2AudioHistory, results), 1024);
        assert_eq!(offset_of!(Ja2AudioHistory, next), 2048);
    }

    #[test]
    fn invalid_history_requests_do_not_modify_the_object() {
        let mut h = Ja2AudioHistory {
            ids: [2; 256],
            results: [3; 256],
            next: u32::MAX,
        };
        let baseline = h.clone();
        let bad = ptr::from_mut(&mut h).cast::<u8>().wrapping_add(1).cast();
        // SAFETY: invalid addresses fail validation before dereference.
        unsafe {
            for ptr in [
                ptr::null_mut(),
                bad,
                ptr::without_provenance_mut(usize::MAX - 3),
            ] {
                assert_eq!(ja2_audio_history(ptr, 2, 7, 3), u32::MAX);
            }
        }
        for (op, key, result) in [
            (0, 2, 1),
            (1, 2, 1),
            (2, 2, 1),
            (2, 2, 5),
            (3, 2, 0),
            (1, u32::MAX, 0),
            (2, u32::MAX, 2),
        ] {
            // SAFETY: h is initialized and exclusively borrowed.
            assert_eq!(
                unsafe { ja2_audio_history(&mut h, op, key, result) },
                u32::MAX
            );
            assert_eq!(h, baseline);
        }
    }

    #[test]
    fn commands_and_selection_are_checked_at_the_boundary() {
        for (op, flags, result) in [
            (0, 1, 1),
            (1, 3, 0),
            (4, 1, 46),
            (4, 3, u32::MAX),
            (5, 0, 127),
            (6, 1, 0),
        ] {
            let r = ja2_audio_control(op, flags, 93, 26, 300);
            assert_eq!((r.volume, r.pan, r.result), (93, 26, result));
        }
        for (op, count) in [(0, 128), (1, 128), (2, 128), (3, 0), (4, 0)] {
            let selected = ja2_audio_select(op, Ja2AudioFlags { slots: [7; 128] });
            assert_eq!((selected.count, selected.reserved), (count, 0));
        }
    }
}
