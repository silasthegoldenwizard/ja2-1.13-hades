//! FIFO transitions with caller-owned event storage.

use super::mouse::{self, CAPACITY};

/// A queue operation. Filter and Peek match any bit in their mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Push,
    Pop,
    Filter(u32),
    Peek(u32),
    Mouse,
    Discard,
    Empty,
    Available,
}

/// Ring indices and the number of occupied slots.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cursor {
    pub head: u16,
    pub tail: u16,
    pub count: u16,
}

/// The next cursor and whether the caller should copy the front atom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub next: Cursor,
    pub success: bool,
    pub copy: bool,
}

fn valid(cursor: Cursor) -> bool {
    let head = usize::from(cursor.head);
    let tail = usize::from(cursor.tail);
    let count = usize::from(cursor.count);
    head < CAPACITY && tail < CAPACITY && count <= CAPACITY && tail == (head + count) % CAPACITY
}

fn advance(index: u16) -> u16 {
    let next = index + 1;
    if usize::from(next) == CAPACITY {
        0
    } else {
        next
    }
}

/// Applies one operation without accessing storage. Returns `None` for an invalid cursor.
pub fn step(cursor: Cursor, front: u16, op: Operation) -> Option<Step> {
    if !valid(cursor) {
        return None;
    }
    Some(step_valid(cursor, front, op))
}

fn step_valid(cursor: Cursor, front: u16, op: Operation) -> Step {
    let mut result = Step {
        next: cursor,
        success: false,
        copy: false,
    };

    let (success, copy) = match op {
        Operation::Push => {
            if usize::from(cursor.count) < CAPACITY {
                result.next.tail = advance(cursor.tail);
                result.next.count += 1;
                result.success = true;
            }
            return result;
        }
        Operation::Discard => {
            result.next = Cursor::default();
            (true, false)
        }
        Operation::Empty => (cursor.count == 0, false),
        Operation::Available => (usize::from(cursor.count) < CAPACITY, false),
        _ if cursor.count == 0 => return result,
        Operation::Pop => (true, true),
        Operation::Filter(mask) => (u32::from(front) & mask != 0, true),
        Operation::Peek(mask) => (u32::from(front) & mask != 0, false),
        Operation::Mouse => {
            let matched = mouse::is_mouse(front);
            (matched, matched)
        }
    };

    result.success = success;
    result.copy = copy;
    if success && copy {
        result.next.head = advance(cursor.head);
        result.next.count -= 1;
    }
    result
}

/// The next cursor and the atom to return, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RingResult<T> {
    pub next: Cursor,
    pub success: bool,
    pub atom: Option<T>,
}

/// Applies an operation and returns the cursor the caller should retain.
///
/// Only a successful push writes a slot. An invalid cursor returns `None`
/// without accessing any slot or calling `get_event`.
pub fn apply<T: Copy>(
    cursor: Cursor,
    cells: &mut [T; CAPACITY],
    incoming: T,
    op: Operation,
    get_event: impl FnOnce(T) -> u16,
) -> Option<RingResult<T>> {
    if !valid(cursor) {
        return None;
    }

    let head = usize::from(cursor.head);
    let front = match op {
        Operation::Filter(_) | Operation::Peek(_) | Operation::Mouse if cursor.count > 0 => {
            get_event(cells[head])
        }
        _ => 0,
    };
    let transition = step_valid(cursor, front, op);
    if op == Operation::Push && transition.success {
        cells[usize::from(cursor.tail)] = incoming;
    }
    Some(RingResult {
        next: transition.next,
        success: transition.success,
        atom: transition.copy.then(|| cells[head]),
    })
}

/// Iterates over occupied slots in FIFO order without modifying the ring.
pub fn pending<T: Copy>(
    cursor: Cursor,
    cells: &[T; CAPACITY],
) -> Option<impl ExactSizeIterator<Item = T> + '_> {
    if !valid(cursor) {
        return None;
    }

    let head = usize::from(cursor.head);
    let count = usize::from(cursor.count);
    Some((0..count).map(move |offset| cells[(head + offset) % CAPACITY]))
}

/// Tests unsigned packed coordinates against inclusive bounds.
pub fn inside(packed: u32, left: u32, top: u32, right: u32, bottom: u32) -> bool {
    let x = packed & 0xffff;
    let y = packed >> 16;
    (left..=right).contains(&x) && (top..=bottom).contains(&y)
}

#[cfg(test)]
mod ring_tests {
    use super::*;

    #[test]
    fn wrapped_filter_miss_copies_without_advancing() {
        let mut cells = [0_u16; CAPACITY];
        let cursor = Cursor {
            head: (CAPACITY - 1) as u16,
            tail: (CAPACITY - 1) as u16,
            count: 0,
        };
        let first = apply(cursor, &mut cells, 2, Operation::Push, |x| x).unwrap();
        let second = apply(first.next, &mut cells, 4, Operation::Push, |x| x).unwrap();
        let miss = apply(second.next, &mut cells, 0, Operation::Filter(4), |x| x).unwrap();

        assert_eq!(miss.next, second.next);
        assert!(!miss.success);
        assert_eq!(miss.atom, Some(2));
        assert!(pending(miss.next, &cells).unwrap().eq([2, 4]));

        let hit = apply(miss.next, &mut cells, 0, Operation::Filter(2), |x| x).unwrap();
        assert!(hit.success);
        assert_eq!(hit.atom, Some(2));
        assert!(pending(hit.next, &cells).unwrap().eq([4]));
    }

    #[test]
    fn invalid_cursor_is_rejected_before_storage_access() {
        let mut cells = [7_u16; CAPACITY];
        let cursor = Cursor {
            head: 0,
            tail: 2,
            count: 1,
        };
        assert_eq!(
            apply(
                cursor,
                &mut cells,
                0,
                Operation::Peek(7),
                |_| unreachable!(),
            ),
            None
        );
        assert!(pending(cursor, &cells).is_none());
        assert_eq!(cells, [7; CAPACITY]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor(head: u16, tail: u16, count: u16) -> Cursor {
        Cursor { head, tail, count }
    }

    fn outcome(next: Cursor, success: bool, copy: bool) -> Option<Step> {
        Some(Step {
            next,
            success,
            copy,
        })
    }

    #[test]
    fn push_and_pop_wrap() {
        let empty = cursor(255, 255, 0);
        let one = cursor(255, 0, 1);
        assert_eq!(step(empty, 0, Operation::Push), outcome(one, true, false));
        assert_eq!(
            step(one, 0, Operation::Pop),
            outcome(cursor(0, 0, 0), true, true)
        );
    }

    #[test]
    fn rejects_invalid_cursor_extremes() {
        for invalid in [
            cursor(u16::MAX, 0, 0),
            cursor(0, u16::MAX, 0),
            cursor(0, 0, u16::MAX),
            cursor(256, 0, 0),
            cursor(0, 256, 0),
            cursor(0, 1, 257),
            cursor(0, 2, 1),
        ] {
            assert_eq!(step(invalid, 0, Operation::Push), None);
        }
    }

    #[test]
    fn full_push_and_empty_reads_do_nothing() {
        let full = cursor(7, 7, 256);
        assert_eq!(step(full, 8, Operation::Push), outcome(full, false, false));

        let empty = cursor(7, 7, 0);
        for op in [
            Operation::Pop,
            Operation::Filter(8),
            Operation::Peek(8),
            Operation::Mouse,
        ] {
            assert_eq!(step(empty, 8, op), outcome(empty, false, false));
        }
    }

    #[test]
    fn filter_mismatch_copies_but_peek_never_does() {
        let one = cursor(0, 1, 1);
        assert_eq!(
            step(one, 8, Operation::Filter(0x1_0000)),
            outcome(one, false, true)
        );
        assert_eq!(
            step(one, 8, Operation::Filter(8)),
            outcome(cursor(1, 1, 0), true, true)
        );
        assert_eq!(step(one, 8, Operation::Peek(8)), outcome(one, true, false));
        assert_eq!(step(one, 8, Operation::Peek(1)), outcome(one, false, false));
    }

    #[test]
    fn mouse_uses_exact_membership() {
        let one = cursor(0, 1, 1);
        let consumed = outcome(cursor(1, 1, 0), true, true);
        assert_eq!(step(one, 0x8010, Operation::Mouse), consumed);
        assert_eq!(step(one, 8, Operation::Mouse), consumed);
        assert_eq!(
            step(one, 0x8011, Operation::Mouse),
            outcome(one, false, false)
        );
        assert_eq!(step(one, 0x8011, Operation::Filter(0x8010)), consumed);
    }

    #[test]
    fn signed_looking_coordinates_are_unsigned() {
        let packed = 0xfffe_8001;
        assert!(inside(packed, 0x8001, 0xfffe, 0x8001, 0xfffe));
        assert!(!inside(packed, 0, 0, 0x8000, 0xffff));
        assert!(!inside(packed, 0, 0, 0xffff, 0xfffd));
    }
}
