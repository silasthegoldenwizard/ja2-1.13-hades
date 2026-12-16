//! C ABI for stereo refill decisions.
#![deny(unsafe_op_in_unsafe_fn)]

use ja2_core::audio::refill;

/// Reserve decision. A nonzero `reserve` is a target capacity in samples.
#[repr(C)]
pub struct Ja2AudioReserve {
    pub ok: u32,
    pub reserve: usize,
}

/// Append status and updated frame counters. Failure zeros all fields.
#[derive(Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2AudioAppend {
    pub ok: u32,
    pub count: u32,
    pub remaining: u32,
}

/// Next action code and updated loop count.
#[repr(C)]
pub struct Ja2AudioPass {
    pub action: u32,
    pub loops: u32,
}

/// Plans growth without allocating. The caller validates the actual allocation.
#[no_mangle]
pub extern "C" fn ja2_audio_reserve(
    used: usize,
    capacity: usize,
    frames: u32,
    budget: usize,
) -> Ja2AudioReserve {
    match refill::reserve(used, capacity, frames, budget) {
        Some(reserve) => Ja2AudioReserve { ok: 1, reserve },
        None => Ja2AudioReserve { ok: 0, reserve: 0 },
    }
}

/// Returns the number of frames available for the next decode chunk.
#[no_mangle]
pub extern "C" fn ja2_audio_available(
    count: u32,
    remaining: u32,
    capacity: u32,
    chunk: u32,
) -> u32 {
    refill::available(count, remaining, capacity, chunk)
}

/// Copies the decoded stereo prefix into the ring using current frame counters.
/// Lengths count `f32` samples, not bytes or frames.
///
/// # Safety
///
/// Null or misaligned pointers, odd lengths, spans exceeding the frame or byte
/// bounds, address overflow, empty input, and overlapping nonempty spans are
/// rejected before borrowing. If those checks pass, each nonempty span must
/// cover initialized `f32` values within a single live allocation and be valid
/// for reads throughout the call. The ring must also be valid for writes, and
/// no other access to its span is allowed during the call. The source must not
/// be mutated during the call. An empty ring needs only a nonnull, aligned
/// pointer. These requirements apply even if the frame counters are rejected.
#[no_mangle]
pub unsafe extern "C" fn ja2_audio_append(
    ring: *mut f32,
    ring_samples: usize,
    src: *const f32,
    src_samples: usize,
    head: u32,
    count: u32,
    remaining: u32,
) -> Ja2AudioAppend {
    // SAFETY: the caller guarantees allocation validity, initialization, and
    // access permissions for spans that pass mix's checks. Borrows stay in mix.
    let result = unsafe {
        super::mix(ring, ring_samples, src, src_samples, |dst, input| {
            refill::append(dst, input, head, count, remaining)
        })
    };
    match result {
        Some(updated) => Ja2AudioAppend {
            ok: 1,
            count: updated.count,
            remaining: updated.remaining,
        },
        None => Ja2AudioAppend {
            ok: 0,
            count: 0,
            remaining: 0,
        },
    }
}

/// Returns the pass action: 0 continue, 1 finish, 2 rewind, 3 empty, 4 stall.
/// Both flags interpret any nonzero value as true.
#[no_mangle]
pub extern "C" fn ja2_audio_pass(produced: u8, loops: u32, frames: u32, eof: u8) -> Ja2AudioPass {
    let (action, loops) = refill::pass(produced != 0, loops, frames, eof != 0);
    Ja2AudioPass {
        action: action as u32,
        loops,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_rejected(result: Ja2AudioAppend) {
        assert_eq!(
            result,
            Ja2AudioAppend {
                ok: 0,
                count: 0,
                remaining: 0
            }
        );
    }

    #[test]
    fn rejects_null_and_empty_input() {
        let mut ring = [1.0, 2.0];
        let src = [3.0, 4.0];
        // SAFETY: the null source is rejected before any borrow.
        let null = unsafe { ja2_audio_append(ring.as_mut_ptr(), 2, std::ptr::null(), 2, 0, 0, 1) };
        // SAFETY: the empty source is rejected before any borrow.
        let empty = unsafe { ja2_audio_append(ring.as_mut_ptr(), 2, src.as_ptr(), 0, 0, 0, 1) };
        assert_rejected(null);
        assert_rejected(empty);
        assert_eq!(ring, [1.0, 2.0]);
    }

    #[test]
    fn rejects_partial_overlap() {
        let mut ring = [1.0, 2.0, 3.0, 4.0];
        let ptr = ring.as_mut_ptr();
        // SAFETY: both spans are in bounds and overlap, so no slices are formed.
        let result = unsafe { ja2_audio_append(ptr, 4, ptr.add(2), 2, 0, 0, 1) };
        assert_rejected(result);
        assert_eq!(ring, [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn rejects_odd_length_and_invalid_counters() {
        let mut ring = [1.0, 2.0, 3.0, 4.0];
        let src = [5.0, 6.0];
        // SAFETY: both spans are valid and disjoint; the odd length is rejected.
        let odd = unsafe { ja2_audio_append(ring.as_mut_ptr(), 3, src.as_ptr(), 2, 0, 0, 1) };
        // SAFETY: both spans are valid and disjoint, even though head is invalid.
        let bad_head = unsafe { ja2_audio_append(ring.as_mut_ptr(), 4, src.as_ptr(), 2, 2, 0, 1) };
        assert_rejected(odd);
        assert_rejected(bad_head);
        assert_eq!(ring, [1.0, 2.0, 3.0, 4.0]);
    }
}
