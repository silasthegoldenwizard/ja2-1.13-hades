use super::layout::Area;
use super::pick::{ALLOW_DISABLED_FASTHELP, ENABLED, MOVE_CALLBACK, NO_CURSOR, SET_CURSOR};
use std::num::NonZeroU16;

const EXISTS: u32 = 0x10;
const BUTTON_CALLBACK: u32 = 0x08;
const PRIORITY_AUTO: i8 = -1;
const PRIORITY_NORMAL: i8 = 31;
const ID_WORDS: usize = 1024;

#[derive(Clone, Copy)]
pub struct Member {
    pub id: u16,
    pub priority: i16,
}

pub struct Registration {
    pub index: usize,
    pub flags: u32,
    pub priority: i8,
    pub id: NonZeroU16,
    pub next_id: NonZeroU16,
}

fn normalize_priority(priority: i8) -> i8 {
    match priority {
        PRIORITY_AUTO => PRIORITY_NORMAL,
        other => other,
    }
}

fn first_free(occupied: &[u64; ID_WORDS], start: NonZeroU16) -> Option<NonZeroU16> {
    let start = usize::from(start.get());
    let first = start / 64;
    for (step, word) in (first..ID_WORDS).chain(0..=first).enumerate() {
        let mut free = !occupied[word];
        if step == 0 {
            free &= u64::MAX << (start % 64);
        }
        if free != 0 {
            return NonZeroU16::new((word * 64 + free.trailing_zeros() as usize) as u16);
        }
    }
    None
}

pub fn register(
    next_id: NonZeroU16,
    priority: i8,
    cursor: u16,
    movement: bool,
    button: bool,
    members: impl ExactSizeIterator<Item = Member>,
) -> Option<Registration> {
    let priority = normalize_priority(priority).max(0);
    let count = members.len();
    let mut index = count;
    let mut occupied = [0u64; ID_WORDS];
    occupied[0] = 1;
    for (row, member) in members.enumerate() {
        let id = usize::from(member.id);
        occupied[id / 64] |= 1u64 << (id % 64);
        if index == count && member.priority <= i16::from(priority) {
            index = row;
        }
    }

    let id = first_free(&occupied, next_id)?;
    let mut flags = ENABLED | EXISTS;
    if movement {
        flags |= MOVE_CALLBACK;
    }
    if button {
        flags |= BUTTON_CALLBACK;
    }
    if cursor != NO_CURSOR {
        flags |= SET_CURSOR;
    }

    Some(Registration {
        index,
        flags,
        priority,
        id,
        next_id: id.checked_add(1).unwrap_or(NonZeroU16::MIN),
    })
}

#[derive(Clone, Copy)]
pub enum MutationOp {
    Enable,
    Disable,
    AllowDisabledHelp(bool),
    SetPriority(i8),
    MoveTo,
    MoveBy,
    NoOp,
}

pub struct Mutation {
    pub area: Area,
    pub flags: u32,
    pub priority: i8,
    pub changed: bool,
    pub reset_help: bool,
}

fn bounds(area: Area) -> [i16; 4] {
    [area.left, area.top, area.right, area.bottom]
}

fn moved(area: Area, left: i32, top: i32) -> Option<Area> {
    let width = i32::from(area.right) - i32::from(area.left);
    let height = i32::from(area.bottom) - i32::from(area.top);
    Some(Area {
        left: i16::try_from(left).ok()?,
        top: i16::try_from(top).ok()?,
        right: i16::try_from(left + width).ok()?,
        bottom: i16::try_from(top + height).ok()?,
        ..area
    })
}

pub fn mutate(area: Area, flags: u32, priority: i8, op: MutationOp, current: bool) -> Mutation {
    use MutationOp::*;

    let mut out = Mutation {
        area,
        flags,
        priority,
        changed: false,
        reset_help: false,
    };
    match op {
        Enable => out.flags |= ENABLED,
        Disable => out.flags &= !ENABLED,
        AllowDisabledHelp(true) => out.flags |= ALLOW_DISABLED_FASTHELP,
        AllowDisabledHelp(false) => out.flags &= !ALLOW_DISABLED_FASTHELP,
        SetPriority(requested) => out.priority = normalize_priority(requested),
        MoveTo => out.area = moved(area, i32::from(area.x), i32::from(area.y)).unwrap_or(area),
        MoveBy => {
            let left = i32::from(area.left) + i32::from(area.x);
            let top = i32::from(area.top) + i32::from(area.y);
            out.area = moved(area, left, top).unwrap_or(area);
        }
        NoOp => {}
    }
    out.changed =
        out.flags != flags || out.priority != priority || bounds(out.area) != bounds(area);
    out.reset_help =
        out.changed && current && matches!(op, Disable | AllowDisabledHelp(_) | MoveTo | MoveBy);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use MutationOp::*;

    #[test]
    fn assignment_wraps_without_sorting_or_counting_aliases() {
        let rows = [
            Member {
                id: u16::MAX,
                priority: 80,
            },
            Member {
                id: 1,
                priority: 31,
            },
            Member {
                id: 1,
                priority: 90,
            },
            Member {
                id: 0,
                priority: -8,
            },
        ];
        let out = register(
            NonZeroU16::MAX,
            -1,
            NO_CURSOR,
            true,
            false,
            rows.into_iter(),
        )
        .unwrap();
        assert_eq!(
            (out.index, out.id.get(), out.next_id.get(), out.priority),
            (1, 2, 3, 31)
        );
        assert_eq!(out.flags, ENABLED | EXISTS | MOVE_CALLBACK);

        let out = register(NonZeroU16::MAX, -8, 0, false, true, std::iter::empty()).unwrap();
        assert_eq!(
            (out.index, out.id.get(), out.next_id.get(), out.priority),
            (0, u16::MAX, 1, 0)
        );
        assert_eq!(out.flags, ENABLED | EXISTS | BUTTON_CALLBACK | SET_CURSOR);
    }

    #[test]
    fn exhaustion_and_wrap_into_starting_word() {
        let mut reads = 0;
        let rows = (1..=u16::MAX).map(|id| {
            reads += 1;
            Member { id, priority: 0 }
        });
        assert!(register(NonZeroU16::MIN, 0, NO_CURSOR, false, false, rows).is_none());
        assert_eq!(reads, usize::from(u16::MAX));

        let rows = (1..=u16::MAX).map(|id| Member {
            id: if id == 5 { 0 } else { id },
            priority: 1,
        });
        let out = register(
            NonZeroU16::new(6).unwrap(),
            0,
            NO_CURSOR,
            false,
            false,
            rows,
        )
        .unwrap();
        assert_eq!((out.id.get(), out.index), (5, usize::from(u16::MAX)));
    }

    #[test]
    fn movement_preserves_signed_extents_and_rejects_overflow_atomically() {
        let area = Area {
            x: i16::MAX,
            y: i16::MIN,
            left: 10,
            top: 20,
            right: 7,
            bottom: 24,
        };
        let out = mutate(area, 0, 0, MoveTo, true);
        assert_eq!(
            bounds(out.area),
            [i16::MAX, i16::MIN, i16::MAX - 3, i16::MIN + 4]
        );
        assert!(out.changed && out.reset_help);

        let area = Area {
            x: 1,
            y: -1,
            left: i16::MAX - 1,
            top: i16::MIN + 1,
            ..area
        };
        let out = mutate(area, 0, 0, MoveBy, false);
        assert_eq!(bounds(out.area), [i16::MAX, i16::MIN, 8, 23]);
        assert!(out.changed && !out.reset_help);

        for area in [
            Area {
                right: i16::MAX,
                ..area
            },
            Area {
                bottom: i16::MIN,
                ..area
            },
            Area {
                left: i16::MAX,
                ..area
            },
            Area {
                top: i16::MIN,
                ..area
            },
        ] {
            let out = mutate(area, 0, 0, MoveBy, true);
            assert_eq!(bounds(out.area), bounds(area));
            assert!(!out.changed && !out.reset_help);
        }
    }

    #[test]
    fn flags_no_ops_and_negative_priorities() {
        let area = Area {
            x: 0,
            y: 0,
            left: 0,
            top: 0,
            right: 2,
            bottom: 2,
        };
        let other = 0x8000_0000;
        let flags = other | ENABLED;
        for op in [
            Enable,
            AllowDisabledHelp(false),
            SetPriority(-7),
            MoveTo,
            MoveBy,
            NoOp,
        ] {
            let out = mutate(area, flags, -7, op, true);
            assert_eq!(
                (out.flags, out.priority, bounds(out.area)),
                (flags, -7, bounds(area))
            );
            assert!(!out.changed && !out.reset_help);
        }
        for (op, before, after, reset) in [
            (Disable, flags, other, true),
            (Enable, other, flags, false),
            (
                AllowDisabledHelp(true),
                flags,
                flags | ALLOW_DISABLED_FASTHELP,
                true,
            ),
            (
                AllowDisabledHelp(false),
                flags | ALLOW_DISABLED_FASTHELP,
                flags,
                true,
            ),
        ] {
            let out = mutate(area, before, -7, op, true);
            assert_eq!(
                (out.flags, out.priority, out.changed, out.reset_help),
                (after, -7, true, reset)
            );
        }
        for (requested, expected) in [(-1, 31), (i8::MIN, i8::MIN)] {
            let out = mutate(area, flags, 0, SetPriority(requested), true);
            assert_eq!(
                (out.priority, out.changed, out.reset_help),
                (expected, true, false)
            );
        }
    }
}
