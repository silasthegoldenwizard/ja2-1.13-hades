//! Native sound manager. Channel decisions use values, mixer calls borrow the stereo bus.

#![deny(unsafe_op_in_unsafe_fn)]

mod ambient;
mod button;
mod cache;
mod channels;
mod decode;
mod levels;
mod media;
mod movie;
mod music;
mod playlist;
mod position;
mod refill;
mod schedule;
mod voice;

use core::{mem::size_of, ops::Range, slice};
use ja2_core::audio::{self, Levels, Pcm, Stream};

#[repr(C)]
pub struct Ja2AudioVoice {
    pub cursor: f64,
    pub step: f64,
    pub loops: u32,
    pub volume: u32,
    pub pan: u32,
}

#[derive(Default)]
#[repr(C)]
pub struct Ja2AudioPcmResult {
    pub cursor: f64,
    pub loops: u32,
    pub done: u32,
    pub ok: u32,
}

#[repr(C)]
pub struct Ja2AudioStream {
    pub head: u32,
    pub count: u32,
    pub terminal: u32,
    pub volume: u32,
    pub pan: u32,
}

#[derive(Default)]
#[repr(C)]
pub struct Ja2AudioStreamResult {
    pub head: u32,
    pub count: u32,
    pub done: u32,
    pub underrun: u32,
    pub ok: u32,
}

fn span(ptr: *const f32, samples: usize) -> Option<Range<usize>> {
    if ptr.is_null() || !ptr.is_aligned() || samples & 1 != 0 || samples / 2 > u32::MAX as usize {
        return None;
    }
    let bytes = samples.checked_mul(size_of::<f32>())?;
    if bytes > isize::MAX as usize {
        return None;
    }
    Some(ptr.addr()..ptr.addr().checked_add(bytes)?)
}

// The caller ensures allocation validity and exclusive access to the output.
// Check byte ranges before borrowing and keep both borrows inside the call.
unsafe fn mix<T>(
    dst: *mut f32,
    dst_samples: usize,
    src: *const f32,
    src_samples: usize,
    apply: impl FnOnce(&mut [f32], &[f32]) -> Option<T>,
) -> Option<T> {
    let output = span(dst, dst_samples)?;
    let input = span(src, src_samples)?;
    if input.is_empty()
        || (!output.is_empty() && input.start < output.end && output.start < input.end)
    {
        return None;
    }
    // SAFETY: the two caller-owned spans are disjoint, aligned and length-checked.
    unsafe {
        apply(
            slice::from_raw_parts_mut(dst, dst_samples),
            slice::from_raw_parts(src, src_samples),
        )
    }
}

/// Adds one cached voice. All lengths count individual floats, including both channels.
///
/// # Safety
/// For the duration of this call each nonempty, structurally valid span must belong
/// to one live allocation of initialized floats. The source must stay readable and
/// unchanged, and the destination must be exclusively writable. Overlap is rejected.
#[no_mangle]
pub unsafe extern "C" fn ja2_audio_pcm(
    dst: *mut f32,
    dst_samples: usize,
    src: *const f32,
    src_samples: usize,
    voice: Ja2AudioVoice,
) -> Ja2AudioPcmResult {
    let levels = Levels {
        volume: voice.volume,
        pan: voice.pan,
    };
    let state = Pcm {
        cursor: voice.cursor,
        step: voice.step,
        loops: voice.loops,
    };
    // SAFETY: the caller supplies the initialized, live mixer buffers.
    let mixed = unsafe {
        mix(dst, dst_samples, src, src_samples, |out, input| {
            audio::pcm(out, input, levels, state)
        })
    };
    match mixed {
        Some(next) => Ja2AudioPcmResult {
            cursor: next.cursor,
            loops: next.loops,
            done: u32::from(next.done),
            ok: 1,
        },
        None => Ja2AudioPcmResult::default(),
    }
}

/// Adds one voice from a circular stereo buffer. Head and count are in frames.
///
/// # Safety
/// Both lengths count floats. The same allocation and access requirements as
/// `ja2_audio_pcm` apply. Keep the entire initialized ring stable throughout the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_audio_stream(
    dst: *mut f32,
    dst_samples: usize,
    ring: *const f32,
    ring_samples: usize,
    voice: Ja2AudioStream,
) -> Ja2AudioStreamResult {
    let levels = Levels {
        volume: voice.volume,
        pan: voice.pan,
    };
    let state = Stream {
        head: voice.head,
        count: voice.count,
        terminal: voice.terminal != 0,
    };
    // SAFETY: the caller holds the ring stable and supplies the output exclusively.
    let mixed = unsafe {
        mix(dst, dst_samples, ring, ring_samples, |out, input| {
            audio::stream(out, input, levels, state)
        })
    };
    match mixed {
        Some(next) => Ja2AudioStreamResult {
            head: next.head,
            count: next.count,
            done: u32::from(next.done),
            underrun: u32::from(next.underrun),
            ok: 1,
        },
        None => Ja2AudioStreamResult::default(),
    }
}

/// Clips the completed output bus once.
///
/// # Safety
/// The caller supplies exclusive access to one live allocation containing
/// `samples` initialized floats for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_audio_limit(dst: *mut f32, samples: usize) -> u32 {
    if span(dst, samples).is_none() {
        return 0;
    }
    // SAFETY: the caller supplies exclusive storage. The span check verified alignment and length.
    u32::from(audio::limit(unsafe {
        slice::from_raw_parts_mut(dst, samples)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice() -> Ja2AudioVoice {
        Ja2AudioVoice {
            cursor: 0.0,
            step: 1.0,
            loops: 1,
            volume: 255,
            pan: 128,
        }
    }

    #[test]
    fn rejects_invalid_spans() {
        let v = [0.0; 8];
        let ptr = v.as_ptr();
        assert!(span(core::ptr::null(), 2).is_none());
        assert!(span(ptr.cast::<u8>().wrapping_add(1).cast(), 2).is_none());
        assert!(span(ptr, 3).is_none());
        assert!(span(ptr, usize::MAX - 1).is_none());
        assert!(span(core::ptr::without_provenance(usize::MAX - 3), 2).is_none());
    }

    #[test]
    fn rejects_overlapping_spans_before_writing() {
        let mut bus = [0.25, 0.5, 0.75, -1.0, 0.0, 0.0];
        let original = bus;
        let p = bus.as_mut_ptr();
        let q = p.wrapping_add(2);
        for (out, input) in [(p, p), (p, q), (q, p)] {
            // SAFETY: all spans are within bus. Overlap is rejected before borrowing.
            assert_eq!(unsafe { ja2_audio_pcm(out, 4, input, 4, voice()) }.ok, 0);
        }
        assert_eq!(bus, original);
        // SAFETY: adjacent, disjoint pairs belong to the initialized bus.
        assert_eq!(unsafe { ja2_audio_pcm(q, 2, p, 2, voice()) }.ok, 1);
        assert_eq!(&bus[2..4], &[1.0, -0.5]);
    }
}
