//! C ABI for button drawing and forced checkbox state.

use super::Ja2InputClip;
use core::ffi::c_void;
use ja2_core::input::buttons::canvas;

/// Inputs passed by value to the draw visitor.
#[repr(C)]
pub struct Ja2DrawRequest {
    pub clip: Ja2InputClip,
    pub frame: u16,
    pub width: u16,
    pub height: u16,
    pub action: u8,
    pub generic: u8,
}

/// Outputs returned by value from the draw visitor.
#[repr(C)]
pub struct Ja2DrawReply {
    pub clip: Ja2InputClip,
    pub frame: i32,
    pub flags: u32,
    pub width: u16,
    pub height: u16,
    pub count: u16,
    pub depth: u8,
    pub result: u8,
}

/// Temporary mouse state for a forced checkbox draw.
#[repr(C)]
pub struct Ja2ForcedState {
    pub flags: u32,
    pub held: u16,
    pub reserved: u16,
}

pub type Ja2DrawVisitor = Option<unsafe extern "C" fn(*mut c_void, Ja2DrawRequest) -> Ja2DrawReply>;

/// Drives a synchronous draw. A missing visitor returns zero.
///
/// The visitor can report cancellation or failure with a zero result. C++
/// visitors must catch exceptions and save them for rethrow after this call.
///
/// # Safety
///
/// A supplied visitor must be valid to call, and `context` must meet its
/// requirements throughout the call, including any reentry. The visitor
/// must not unwind across the ABI. Rust passes `context` through unchanged
/// without dereferencing or retaining it.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_gui_draw(context: *mut c_void, visit: Ja2DrawVisitor) -> u8 {
    let Some(visit) = visit else {
        return 0;
    };

    canvas::draw(|req| {
        let request = Ja2DrawRequest {
            clip: req.clip.into(),
            frame: req.frame,
            width: req.width,
            height: req.height,
            action: req.action as u8,
            generic: u8::from(req.generic),
        };
        // SAFETY: The caller guarantees synchronous callback validity.
        let reply = unsafe { visit(context, request) };
        canvas::Reply {
            clip: reply.clip.into(),
            frame: reply.frame,
            flags: reply.flags,
            width: reply.width,
            height: reply.height,
            count: reply.count,
            depth: reply.depth,
            result: reply.result,
        }
    })
}

/// C++ restores only the original held buttons after a normal return.
#[no_mangle]
pub extern "C" fn ja2_input_gui_forced(flags: u32, held: u16, pressed: u8) -> Ja2ForcedState {
    let (flags, held) = canvas::forced(flags, held, pressed != 0);
    Ja2ForcedState {
        flags,
        held,
        reserved: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{mem::size_of, ptr::null_mut};

    #[test]
    fn abi_sizes() {
        assert_eq!(size_of::<Ja2InputClip>(), 16);
        assert_eq!(size_of::<Ja2DrawRequest>(), 24);
        assert_eq!(size_of::<Ja2DrawReply>(), 32);
        assert_eq!(size_of::<Ja2ForcedState>(), 8);
    }

    #[test]
    fn missing_visitor_and_raw_status() {
        unsafe extern "C" fn visit(context: *mut c_void, req: Ja2DrawRequest) -> Ja2DrawReply {
            let result = if context.is_null() {
                match req.action {
                    0..=7 => 1,
                    8 if req.generic == 0
                        && req.frame == 2
                        && (req.width, req.height) == (8, 9)
                        && (req.clip.left, req.clip.top, req.clip.right, req.clip.bottom)
                            == (0, 4, 8, 9) =>
                    {
                        217
                    }
                    _ => 0,
                }
            } else {
                0
            };
            Ja2DrawReply {
                clip: Ja2InputClip {
                    left: -7,
                    top: 4,
                    right: 20,
                    bottom: 30,
                },
                frame: 2,
                flags: 0,
                width: 8,
                height: 9,
                count: 3,
                depth: 16,
                result,
            }
        }

        // SAFETY: No callback is called, and the test visitor accepts null.
        unsafe {
            assert_eq!(ja2_input_gui_draw(null_mut(), None), 0);
            assert_eq!(ja2_input_gui_draw(null_mut(), Some(visit)), 217);
        }
    }

    #[test]
    fn forced_treats_any_nonzero_press_as_true() {
        for (held, pressed, expected) in [(0x22, 1, 0x23), (0x22, 255, 0x23), (0x23, 0, 0x22)] {
            let state = ja2_input_gui_forced(0x80, held, pressed);
            assert_eq!(
                (state.flags, state.held, state.reserved),
                (0x81, expected, 0)
            );
        }
    }
}
