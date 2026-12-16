//! Value-based refill decisions for interleaved stereo audio.
#![forbid(unsafe_code)]

/// Returns the new capacity in samples, or zero if no growth is needed.
///
/// `used` and `capacity` count `f32` samples; `budget` counts bytes.
/// `None` rejects the request. The caller must validate the actual allocation.
pub fn reserve(used: usize, capacity: usize, frames: u32, budget: usize) -> Option<usize> {
    let limit = budget / 4;
    let added = usize::try_from(frames).ok()?.checked_mul(2)?;
    let required = used.checked_add(added)?;
    if used > capacity || required > limit {
        return None;
    }
    if required <= capacity {
        return Some(0);
    }
    Some(required.max(capacity.saturating_mul(2).min(limit)))
}

/// Returns how many frames may be decoded in the next chunk.
pub fn available(count: u32, remaining: u32, capacity: u32, chunk: u32) -> u32 {
    capacity.saturating_sub(count).min(remaining).min(chunk)
}

/// Frame counters after a successful append.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Append {
    pub count: u32,
    pub remaining: u32,
}

/// Appends the decoded stereo prefix using the current `head` and `count`.
///
/// Both slice lengths count samples. All counters count frames. On rejection,
/// returns `None` without modifying the ring.
pub fn append(
    ring: &mut [f32],
    src: &[f32],
    head: u32,
    count: u32,
    remaining: u32,
) -> Option<Append> {
    if ring.len() & 1 != 0 || src.len() & 1 != 0 {
        return None;
    }
    let capacity = u32::try_from(ring.len() / 2).ok()?;
    let frames = u32::try_from(src.len() / 2).ok()?;
    if frames == 0 || frames > remaining || remaining > capacity || head >= capacity {
        return None;
    }
    if count > capacity - frames {
        return None;
    }

    // Compute (head + count) modulo capacity without overflowing u32.
    let to_end = capacity - head;
    let start_frame = if count >= to_end {
        count - to_end
    } else {
        head + count
    };
    let start = usize::try_from(start_frame).ok()? * 2;
    let first_len = src.len().min(ring.len() - start);
    let (first, second) = src.split_at(first_len);
    ring[start..start + first_len].copy_from_slice(first);
    ring[..second.len()].copy_from_slice(second);

    Some(Append {
        count: count + frames,
        remaining: remaining - frames,
    })
}

/// What the decoder should do after this pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Action {
    Continue = 0,
    Finish = 1,
    Rewind = 2,
    Empty = 3,
    Stall = 4,
}

/// Returns the next action and loop count.
///
/// `produced` covers the entire current pass, including frames just appended.
/// A loop count of zero means repeat indefinitely.
pub fn pass(produced: bool, loops: u32, frames: u32, eof: bool) -> (Action, u32) {
    if !eof {
        return if frames == 0 {
            (Action::Stall, loops)
        } else {
            (Action::Continue, loops)
        };
    }
    if !produced {
        return (Action::Empty, loops);
    }
    match loops {
        1 => (Action::Finish, loops),
        _ => (Action::Rewind, loops.saturating_sub(1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_checks_budget_and_growth() {
        assert_eq!(reserve(4, 8, 2, 32), Some(0));
        assert_eq!(reserve(8, 8, 1, 64), Some(16));
        assert_eq!(reserve(8, 8, 1, 47), Some(11));
        assert_eq!(reserve(2, 2, 4, 64), Some(10));
        assert_eq!(reserve(4, 8, 2, 31), None);
        assert_eq!(reserve(9, 8, 0, 64), None);
        assert_eq!(reserve(usize::MAX, usize::MAX, 1, usize::MAX), None);
    }

    #[test]
    fn available_is_limited_by_space_remaining_and_chunk() {
        assert_eq!(available(7, 9, 10, 9), 3);
        assert_eq!(available(2, 3, 10, 9), 3);
        assert_eq!(available(2, 9, 10, 3), 3);
        assert_eq!(available(11, 9, 10, 9), 0);
    }

    #[test]
    fn append_wraps_and_preserves_sample_bits() {
        let mut ring = [10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0];
        let nan = f32::from_bits(0x7fc0_1234);
        let src = [-0.0, nan, 20.0, 21.0];
        assert_eq!(
            append(&mut ring, &src, 2, 1, 3),
            Some(Append {
                count: 3,
                remaining: 1
            })
        );
        assert_eq!(
            ring.map(f32::to_bits),
            [20.0, 21.0, 12.0, 13.0, 14.0, 15.0, -0.0, nan].map(f32::to_bits)
        );
    }

    #[test]
    fn append_fills_ring_and_rejects_writing_to_full_ring() {
        let mut ring = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(
            append(&mut ring, &[5.0, 6.0], 1, 1, 1),
            Some(Append {
                count: 2,
                remaining: 0
            })
        );
        let full = [5.0, 6.0, 3.0, 4.0];
        assert_eq!(ring, full);
        assert_eq!(append(&mut ring, &[7.0, 8.0], 1, 2, 1), None);
        assert_eq!(ring, full);
    }

    #[test]
    fn append_rejects_oversize_and_invalid_stereo_lengths_without_writing() {
        let original = [1.0, 2.0, 3.0, 4.0];
        let mut ring = original;
        assert_eq!(append(&mut ring, &[0.0; 6], 0, 0, 2), None);
        assert_eq!(append(&mut ring, &[0.0; 4], 0, 0, 1), None);
        assert_eq!(append(&mut ring, &[0.0; 2], 0, 0, 3), None);
        assert_eq!(append(&mut ring, &[0.0; 3], 0, 0, 2), None);
        assert_eq!(append(&mut ring[..3], &[0.0; 2], 0, 0, 1), None);
        assert_eq!(append(&mut ring, &[0.0; 2], 2, 0, 1), None);
        assert_eq!(ring, original);
    }

    #[test]
    fn pass_distinguishes_stall_empty_and_loop_modes() {
        assert_eq!(pass(false, 3, 1, false), (Action::Continue, 3));
        assert_eq!(pass(true, 3, 0, false), (Action::Stall, 3));
        assert_eq!(pass(false, 3, 0, true), (Action::Empty, 3));
        assert_eq!(pass(true, 1, 1, true), (Action::Finish, 1));
        assert_eq!(pass(true, 0, 0, true), (Action::Rewind, 0));
        assert_eq!(pass(true, 3, 0, true), (Action::Rewind, 2));
    }
}
