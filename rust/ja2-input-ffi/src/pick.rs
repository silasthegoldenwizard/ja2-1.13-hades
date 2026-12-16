use ja2_core::input::pick;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2InputCandidate {
    pub flags: u32,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub cursor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2InputPick {
    pub index: usize,
    pub cursor: u32,
    pub action: u32,
}

pub type Ja2InputReader = Option<extern "C" fn(usize) -> Ja2InputCandidate>;

#[no_mangle]
pub extern "C" fn ja2_input_pick(
    start: usize,
    count: usize,
    x: i16,
    y: i16,
    mode: u8,
    read: Ja2InputReader,
) -> Ja2InputPick {
    let mode = match mode {
        0 => Some(pick::Mode::Target),
        1 => Some(pick::Mode::Cursor),
        _ => None,
    };
    let selected = match (mode, read) {
        (Some(mode), Some(read)) => pick::pick(start, count, x, y, mode, |index| {
            let row = read(index);
            pick::Candidate {
                flags: row.flags,
                left: row.left,
                top: row.top,
                right: row.right,
                bottom: row.bottom,
                cursor: row.cursor as u16,
            }
        }),
        _ => pick::Selection::NotFound,
    };
    match selected {
        pick::Selection::NotFound => Ja2InputPick {
            index: count,
            cursor: 0,
            action: 0,
        },
        pick::Selection::Target(index) => Ja2InputPick {
            index,
            cursor: 0,
            action: 1,
        },
        pick::Selection::Stop(index) => Ja2InputPick {
            index,
            cursor: 0,
            action: 2,
        },
        pick::Selection::Apply { index, cursor } => Ja2InputPick {
            index,
            cursor: u32::from(cursor),
            action: 3,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_notice(flags: u32, phase: u8, trigger: u8) -> i32 {
    let phase = match phase {
        0 => pick::Phase::Lost,
        1 => pick::Phase::Gain,
        2 => pick::Phase::Move,
        _ => return 0,
    };
    pick::notice(flags, phase, trigger != 0).map_or(0, |reason| reason as i32)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2InputCursor {
    pub flags: u32,
    pub changed: u8,
    pub apply: u8,
    pub cursor: u16,
}

#[no_mangle]
pub extern "C" fn ja2_input_cursor(flags: u32, previous: u16, requested: u16) -> Ja2InputCursor {
    let update = pick::cursor(flags, previous, requested);
    Ja2InputCursor {
        flags: update.flags,
        changed: u8::from(update.changed),
        apply: u8::from(update.apply),
        cursor: update.cursor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    std::thread_local! {
        static CALLS: Cell<usize> = const { Cell::new(0) };
    }

    extern "C" fn read(index: usize) -> Ja2InputCandidate {
        CALLS.with(|calls| calls.set(calls.get().saturating_add(1)));
        Ja2InputCandidate {
            flags: pick::ENABLED | pick::SET_CURSOR,
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
            cursor: if index == 0 { 0x1234_fffe } else { 0xabcd_002a },
        }
    }

    #[test]
    fn reader_guards_and_early_return() {
        CALLS.with(|calls| calls.set(0));
        for (start, mode, reader) in [
            (0, 0, None),
            (
                0,
                2,
                Some(read as extern "C" fn(usize) -> Ja2InputCandidate),
            ),
            (usize::MAX, 1, Some(read)),
        ] {
            let p = ja2_input_pick(start, usize::MAX, 0, 0, mode, reader);
            assert_eq!((p.index, p.cursor, p.action), (usize::MAX, 0, 0));
        }
        CALLS.with(|calls| assert_eq!(calls.get(), 0));
        let p = ja2_input_pick(0, 3, 0, 0, 1, Some(read));
        assert_eq!((p.index, p.cursor, p.action), (1, 42, 3));
        CALLS.with(|calls| assert_eq!(calls.get(), 2));
        let last = usize::MAX - 1;
        let p = ja2_input_pick(last, usize::MAX, 1, 1, 1, Some(read));
        assert_eq!((p.index, p.cursor, p.action), (last, 42, 3));
        CALLS.with(|calls| assert_eq!(calls.get(), 3));
    }

    #[test]
    fn notice_and_owner_cursor() {
        let flags = pick::ENABLED | pick::MOVE_CALLBACK;
        for (phase, reason) in [(0, 64), (1, 128), (2, 2), (3, 0)] {
            assert_eq!(ja2_input_notice(flags, phase, 9), reason);
        }
        assert_eq!(ja2_input_notice(flags, 0, 0), 0);
        assert_eq!(ja2_input_notice(pick::MOVE_CALLBACK, 2, 1), 0);
        assert_eq!(ja2_input_notice(pick::ENABLED, 2, 1), 0);
        let base = flags | pick::IN_AREA | (1 << 31);
        let set = base | pick::SET_CURSOR;
        for (flags, old, new, expected) in [
            (base, 7, 7, (set, 1, 1)),
            (set, 7, 7, (set, 0, 0)),
            (set, 7, 8, (set, 1, 1)),
            (set, 7, pick::NO_CURSOR, (base, 1, 0)),
            (0, 7, 8, (pick::SET_CURSOR, 1, 0)),
        ] {
            let c = ja2_input_cursor(flags, old, new);
            assert_eq!((c.flags, c.changed, c.apply), expected);
            assert_eq!(c.cursor, new);
        }
    }

    #[cfg(all(target_arch = "x86_64", target_pointer_width = "64"))]
    #[test]
    fn abi_layout() {
        use std::mem::{align_of, offset_of, size_of};
        macro_rules! layout {
            ($ty:ty, $size:expr, $align:expr, $($field:ident: $offset:expr),+) => {
                assert_eq!((size_of::<$ty>(), align_of::<$ty>()), ($size, $align));
                $(assert_eq!(offset_of!($ty, $field), $offset);)+
            };
        }
        layout!(Ja2InputCandidate, 16, 4, flags: 0, left: 4, top: 6, right: 8, bottom: 10, cursor: 12);
        layout!(Ja2InputPick, 16, 8, index: 0, cursor: 8, action: 12);
        layout!(Ja2InputCursor, 8, 4, flags: 0, changed: 4, apply: 5, cursor: 6);
    }
}
