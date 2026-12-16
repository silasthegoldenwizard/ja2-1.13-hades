use super::Ja2InputArea;
use ja2_core::input::registry;
use std::num::NonZeroU16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2InputMember {
    pub id: u16,
    pub priority: i16,
}

pub type Ja2MemberReader = Option<extern "C" fn(usize) -> Ja2InputMember>;

#[repr(C)]
pub struct Ja2InputRegistration {
    pub index: usize,
    pub flags: u32,
    pub priority: i32,
    pub id: u16,
    pub next_id: u16,
    pub rect: i32,
}

#[no_mangle]
pub extern "C" fn ja2_input_register(
    next_id: u16,
    priority: i8,
    cursor: u16,
    movement: u8,
    button: u8,
    count: usize,
    read: Ja2MemberReader,
) -> Ja2InputRegistration {
    let movement = movement != 0;
    let button = button != 0;
    let out = match (NonZeroU16::new(next_id), read) {
        (Some(start), Some(read)) => {
            let members = (0..count).map(|i| {
                let Ja2InputMember { id, priority } = read(i);
                registry::Member { id, priority }
            });
            registry::register(start, priority, cursor, movement, button, members)
        }
        (Some(start), None) if count == 0 => registry::register(
            start,
            priority,
            cursor,
            movement,
            button,
            std::iter::empty(),
        ),
        _ => None,
    };

    match out {
        Some(out) => Ja2InputRegistration {
            index: out.index,
            flags: out.flags,
            priority: i32::from(out.priority),
            id: out.id.get(),
            next_id: out.next_id.get(),
            rect: -1,
        },
        None => Ja2InputRegistration {
            index: count,
            flags: 0,
            priority: 0,
            id: 0,
            next_id,
            rect: -1,
        },
    }
}

#[repr(C)]
pub struct Ja2InputMutation {
    pub flags: u32,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub priority: i8,
    pub changed: u8,
    pub reset: u16,
}

#[no_mangle]
pub extern "C" fn ja2_input_mutate(
    area: Ja2InputArea,
    flags: u32,
    priority: i8,
    op: u8,
    requested: i8,
    current: u8,
) -> Ja2InputMutation {
    use registry::MutationOp::*;

    let op = match op {
        0 => Enable,
        1 => Disable,
        2 => AllowDisabledHelp(requested != 0),
        3 => SetPriority(requested),
        4 => MoveTo,
        5 => MoveBy,
        _ => NoOp,
    };
    let out = registry::mutate(area.into(), flags, priority, op, current != 0);
    Ja2InputMutation {
        flags: out.flags,
        left: out.area.left,
        top: out.area.top,
        right: out.area.right,
        bottom: out.area.bottom,
        priority: out.priority,
        changed: u8::from(out.changed),
        reset: u16::from(out.reset_help),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn c_layouts() {
        macro_rules! layout {
            ($ty:ty, $size:expr, $align:expr; $($field:ident = $offset:expr),+ $(,)?) => {
                assert_eq!((size_of::<$ty>(), align_of::<$ty>()), ($size, $align));
                $(assert_eq!(offset_of!($ty, $field), $offset);)+
            };
        }
        layout!(Ja2InputArea, 12, 2; x = 0, y = 2, left = 4, top = 6, right = 8, bottom = 10);
        layout!(Ja2InputMember, 4, 2; id = 0, priority = 2);
        layout!(Ja2InputRegistration, 24, 8;
            index = 0, flags = 8, priority = 12, id = 16, next_id = 18, rect = 20);
        layout!(Ja2InputMutation, 16, 4;
            flags = 0, left = 4, top = 6, right = 8, bottom = 10, priority = 12, changed = 13, reset = 14);
        assert_eq!(
            (size_of::<Ja2MemberReader>(), align_of::<Ja2MemberReader>()),
            (8, 8)
        );
    }

    thread_local! {
        static READS: Cell<(usize, bool)> = const { Cell::new((0, true)) };
    }

    extern "C" fn read(index: usize) -> Ja2InputMember {
        READS.with(|reads| {
            let (count, ordered) = reads.get();
            reads.set((count.saturating_add(1), ordered && index == count));
        });
        Ja2InputMember {
            id: if index == 0 { 7 } else { 0 },
            priority: 0,
        }
    }

    #[test]
    fn invalid_inputs_do_not_read_and_valid_input_reads_in_order() {
        READS.with(|reads| reads.set((0, true)));
        for (next, reader) in [
            (0, Some(read as extern "C" fn(usize) -> Ja2InputMember)),
            (7, None),
        ] {
            let r = ja2_input_register(next, -1, 0, 2, 3, 3, reader);
            assert_eq!(
                (r.index, r.flags, r.priority, r.id, r.next_id, r.rect),
                (3, 0, 0, 0, next, -1)
            );
        }
        READS.with(|reads| assert_eq!(reads.get(), (0, true)));
        let r = ja2_input_register(7, -1, 0, 2, 3, 3, Some(read));
        assert_eq!(
            (r.index, r.flags, r.priority, r.id, r.next_id, r.rect),
            (0, 0x5e, 31, 8, 9, -1)
        );
        READS.with(|reads| assert_eq!(reads.get(), (3, true)));
        let r = ja2_input_register(7, 0, 65534, 0, 0, 0, None);
        assert_eq!((r.index, r.id, r.next_id), (0, 7, 8));
    }

    #[test]
    fn mutation_decodes_and_canonicalizes_booleans() {
        let area = || Ja2InputArea {
            x: 0,
            y: 0,
            left: 1,
            top: 2,
            right: 3,
            bottom: 4,
        };
        let m = ja2_input_mutate(area(), 0x40, -7, 2, -128, 255);
        assert_eq!((m.flags, m.priority, m.changed, m.reset), (0x840, -7, 1, 1));
        let m = ja2_input_mutate(area(), m.flags, m.priority, 255, 1, 255);
        assert_eq!((m.flags, m.changed, m.reset), (0x840, 0, 0));
    }
}
