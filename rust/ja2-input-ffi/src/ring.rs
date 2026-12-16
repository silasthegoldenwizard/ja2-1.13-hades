//! C ABI for a caller-owned input ring.

use super::Ja2InputReleases;
use ja2_core::input::queue::{self, Cursor, Operation};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ja2InputAtom {
    pub time: u32,
    pub state: u16,
    pub event: u16,
    pub param: u32,
    pub point: u32,
}

impl Ja2InputAtom {
    const ZERO: Self = Self {
        time: 0,
        state: 0,
        event: 0,
        param: 0,
        point: 0,
    };
}

#[repr(C)]
pub struct Ja2InputRing {
    pub cells: [Ja2InputAtom; 256],
    pub head: u16,
    pub tail: u16,
    pub count: u16,
}

impl Ja2InputRing {
    fn cursor(&self) -> Cursor {
        Cursor {
            head: self.head,
            tail: self.tail,
            count: self.count,
        }
    }
}

/// Queue result with flags encoded as zero or one.
#[repr(C)]
pub struct Ja2InputQueue {
    pub atom: Ja2InputAtom,
    pub success: u8,
    pub copy: u8,
}

impl Ja2InputQueue {
    const ZERO: Self = Self {
        atom: Ja2InputAtom::ZERO,
        success: 0,
        copy: 0,
    };
}

/// Applies one queue operation. Unknown operations, null pointers and invalid
/// cursors return a zero result without modifying the ring.
///
/// # Safety
///
/// If non-null, `ring` must be properly aligned and point to a live,
/// fully initialized `Ja2InputRing` valid for reads and writes. The caller
/// must grant exclusive access to the entire ring for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_queue(
    ring: *mut Ja2InputRing,
    incoming: Ja2InputAtom,
    mask: u32,
    operation: u8,
) -> Ja2InputQueue {
    let op = match operation {
        0 => Operation::Push,
        1 => Operation::Pop,
        2 => Operation::Filter(mask),
        3 => Operation::Peek(mask),
        4 => Operation::Mouse,
        5 => Operation::Discard,
        6 => Operation::Empty,
        7 => Operation::Available,
        _ => return Ja2InputQueue::ZERO,
    };

    // SAFETY: Null is handled by as_mut; otherwise the caller grants exclusive access.
    let Some(ring) = (unsafe { ring.as_mut() }) else {
        return Ja2InputQueue::ZERO;
    };

    let cursor = ring.cursor();
    let Some(result) = queue::apply(cursor, &mut ring.cells, incoming, op, |atom| atom.event)
    else {
        return Ja2InputQueue::ZERO;
    };

    if result.next != cursor {
        ring.head = result.next.head;
        ring.tail = result.next.tail;
        ring.count = result.next.count;
    }

    Ja2InputQueue {
        atom: result.atom.unwrap_or(Ja2InputAtom::ZERO),
        success: u8::from(result.success),
        copy: u8::from(result.atom.is_some()),
    }
}

/// Snapshots pending event IDs and parameters in FIFO order without discarding
/// them. Null pointers and invalid cursors produce an empty, zeroed snapshot.
///
/// # Safety
///
/// If non-null, `ring` must be properly aligned and point to a live,
/// fully initialized `Ja2InputRing` valid for reads. No part of the ring
/// may be mutated for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_queue_pending(ring: *const Ja2InputRing) -> Ja2InputReleases {
    let mut releases = Ja2InputReleases {
        events: [0; 256],
        params: [0; 256],
        count: 0,
    };

    // SAFETY: Null is handled by as_ref; otherwise the caller grants shared access.
    let Some(ring) = (unsafe { ring.as_ref() }) else {
        return releases;
    };
    let Some(atoms) = queue::pending(ring.cursor(), &ring.cells) else {
        return releases;
    };

    for ((event, param), atom) in releases
        .events
        .iter_mut()
        .zip(releases.params.iter_mut())
        .zip(atoms)
    {
        *event = atom.event;
        *param = atom.param;
        releases.count += 1;
    }
    releases
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ptr;

    fn empty_ring() -> Ja2InputRing {
        Ja2InputRing {
            cells: [Ja2InputAtom::ZERO; 256],
            head: 0,
            tail: 0,
            count: 0,
        }
    }

    fn atom(event: u16, param: u32) -> Ja2InputAtom {
        Ja2InputAtom {
            time: 123,
            state: 7,
            event,
            param,
            point: 0xabcd_1234,
        }
    }

    fn call(ring: &mut Ja2InputRing, incoming: Ja2InputAtom, mask: u32, op: u8) -> Ja2InputQueue {
        // SAFETY: The mutable reference supplies initialized, exclusive storage.
        unsafe { ja2_input_queue(ring, incoming, mask, op) }
    }

    fn snapshot(ring: &Ja2InputRing) -> Ja2InputReleases {
        // SAFETY: The shared reference supplies initialized, read-only storage.
        unsafe { ja2_input_queue_pending(ring) }
    }

    fn assert_result(result: Ja2InputQueue, success: u8, copy: u8, atom: Ja2InputAtom) {
        assert_eq!(
            (result.success, result.copy, result.atom),
            (success, copy, atom)
        );
    }

    fn assert_empty_snapshot(releases: Ja2InputReleases) {
        assert_eq!(releases.count, 0);
        assert_eq!(releases.events, [0; 256]);
        assert_eq!(releases.params, [0; 256]);
    }

    #[test]
    fn null_returns_zero_for_every_opcode() {
        for op in 0_u8..=u8::MAX {
            // SAFETY: Null is accepted by the ABI.
            let result = unsafe { ja2_input_queue(ptr::null_mut(), atom(1, 2), 1, op) };
            assert_result(result, 0, 0, Ja2InputAtom::ZERO);
        }
        // SAFETY: Null is accepted by the ABI.
        assert_empty_snapshot(unsafe { ja2_input_queue_pending(ptr::null()) });
    }

    #[test]
    fn full_ring_rejects_push_and_becomes_available_after_pop() {
        let mut ring = empty_ring();
        let zero = Ja2InputAtom::ZERO;
        let first = atom(1, 0);

        assert_result(call(&mut ring, zero, 0, 6), 1, 0, zero);
        for i in 0..256 {
            assert_result(call(&mut ring, atom(1, i), 0, 0), 1, 0, zero);
        }
        assert_eq!((ring.head, ring.tail, ring.count), (0, 0, 256));

        let before = ring.cells;
        assert_result(call(&mut ring, zero, 0, 6), 0, 0, zero);
        assert_result(call(&mut ring, zero, 0, 7), 0, 0, zero);
        assert_result(call(&mut ring, atom(2, 999), 0, 0), 0, 0, zero);
        assert_eq!((ring.head, ring.tail, ring.count), (0, 0, 256));
        assert_eq!(ring.cells, before);

        assert_result(call(&mut ring, zero, 0, 1), 1, 1, first);
        assert_result(call(&mut ring, zero, 0, 7), 1, 0, zero);
        assert_eq!((ring.head, ring.tail, ring.count), (1, 0, 255));
        assert_eq!(ring.cells, before);
    }

    #[test]
    fn filter_miss_returns_front_but_peek_never_copies() {
        let mut ring = empty_ring();
        let zero = Ja2InputAtom::ZERO;
        let front = atom(2, 33);
        let other = atom(4, 44);
        assert_result(call(&mut ring, front, 0, 0), 1, 0, zero);
        assert_result(call(&mut ring, other, 0, 0), 1, 0, zero);
        let before = ring.cells;

        assert_result(call(&mut ring, other, 4, 2), 0, 1, front);
        assert_result(call(&mut ring, other, 4, 3), 0, 0, zero);
        assert_result(call(&mut ring, other, 2, 3), 1, 0, zero);
        assert_eq!((ring.head, ring.tail, ring.count), (0, 2, 2));

        assert_result(call(&mut ring, other, 2, 2), 1, 1, front);
        assert_eq!((ring.head, ring.tail, ring.count), (1, 2, 1));
        assert_eq!(ring.cells, before);
    }

    #[test]
    fn release_snapshot_wraps_without_discarding() {
        let mut ring = empty_ring();
        ring.head = 255;
        ring.tail = 255;
        let zero = Ja2InputAtom::ZERO;
        let first = atom(0x8000, 0xfeed_beef);
        let second = atom(0x0400, 0x1234_abcd);
        assert_result(call(&mut ring, first, 0, 0), 1, 0, zero);
        assert_result(call(&mut ring, second, 0, 0), 1, 0, zero);
        let before = ring.cells;

        let releases = snapshot(&ring);
        assert_eq!(releases.count, 2);
        assert_eq!(&releases.events[..2], &[first.event, second.event]);
        assert_eq!(&releases.params[..2], &[first.param, second.param]);
        assert_eq!(&releases.events[2..], &[0; 254]);
        assert_eq!(&releases.params[2..], &[0; 254]);
        assert_eq!((ring.head, ring.tail, ring.count), (255, 1, 2));
        assert_eq!(ring.cells, before);

        assert_result(call(&mut ring, zero, 0, 5), 1, 0, zero);
        assert_eq!((ring.head, ring.tail, ring.count), (0, 0, 0));
        assert_eq!(ring.cells, before);
        assert_empty_snapshot(snapshot(&ring));
    }

    #[test]
    fn malformed_cursors_and_unknown_operations_leave_storage_unchanged() {
        let mut ring = empty_ring();
        ring.cells[0] = atom(1, 42);
        let before = ring.cells;

        for (head, tail, count) in [(256, 0, 0), (0, 256, 0), (0, 1, 257), (0, 2, 1)] {
            ring.head = head;
            ring.tail = tail;
            ring.count = count;
            for op in 0..=7 {
                assert_result(
                    call(&mut ring, atom(2, 99), 1, op),
                    0,
                    0,
                    Ja2InputAtom::ZERO,
                );
                assert_eq!((ring.head, ring.tail, ring.count), (head, tail, count));
                assert_eq!(ring.cells, before);
            }
            assert_empty_snapshot(snapshot(&ring));
        }

        ring.head = 0;
        ring.tail = 1;
        ring.count = 1;
        assert_result(call(&mut ring, atom(2, 99), 1, 8), 0, 0, Ja2InputAtom::ZERO);
        assert_eq!((ring.head, ring.tail, ring.count), (0, 1, 1));
        assert_eq!(ring.cells, before);
    }
}
