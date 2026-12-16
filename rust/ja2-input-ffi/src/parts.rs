use core::ffi::c_void;
use ja2_core::input::buttons::parts::{self, BindOp, ResourceOp};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Ja2PartInput {
    pub occupied: u64,
    pub index: i16,
    pub names: u8,
    pub kind: u8,
    pub initialized: u8,
    pub closing: u8,
    pub valid: u8,
    pub referenced: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Ja2PartReply {
    pub step_x: i32,
    pub step_y: i32,
    pub ok: u32,
}

pub type Ja2PartVisitor = Option<unsafe extern "C" fn(*mut c_void, u8, u16) -> Ja2PartReply>;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2GuiIconPlan {
    pub flags: u32,
    pub icon: i32,
    pub frame: i16,
    pub x: i8,
    pub y: i8,
    pub source: u8,
    pub attach: u8,
    pub shift: u8,
    pub reserved: u8,
}

/// Runs the resource transaction without retaining the visitor or context.
///
/// # Safety
///
/// A non-null visitor must be a valid function with the declared C ABI and be
/// callable with `context` and every action/argument issued for this operation.
/// Rust forwards `context` unchanged, including null; the caller must keep any
/// state the visitor accesses valid and respect its aliasing requirements for
/// the entire call. Nested calls must use their own valid context. The visitor
/// must not unwind across the ABI. Catch C++ exceptions in the host, report
/// failure, and rethrow only after this function returns.
/// The host validates real handles and owns all resource changes.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_gui_resource(
    input: Ja2PartInput,
    context: *mut c_void,
    visit: Ja2PartVisitor,
) -> i32 {
    let Some(op) = ResourceOp::from_raw(input.kind) else {
        return -1;
    };
    let Some(visit) = visit else {
        return op.failure();
    };
    let input = parts::ResourceInput {
        occupied: input.occupied,
        index: input.index,
        names: input.names,
        initialized: input.initialized != 0,
        closing: input.closing != 0,
        valid: input.valid != 0,
        referenced: input.referenced != 0,
    };
    parts::resource(op, input, |action, argument| {
        // SAFETY: The caller guarantees this visitor/context pair for each request.
        let reply = unsafe { visit(context, action as u8, argument) };
        parts::Reply {
            step_x: reply.step_x,
            step_y: reply.step_y,
            ok: reply.ok != 0,
        }
    })
}

/// Returns a plan only; the host performs lookup and validates before attaching.
#[no_mangle]
pub extern "C" fn ja2_input_gui_bind_icon(
    kind: u8,
    flags: u32,
    icon: i32,
    frame: i32,
    x: i8,
    y: i8,
) -> Ja2GuiIconPlan {
    let plan = parts::bind_icon(BindOp::from_raw(kind), flags, icon, frame, x, y);
    Ja2GuiIconPlan {
        flags: plan.flags,
        icon: plan.icon,
        frame: plan.frame,
        x: plan.x,
        y: plan.y,
        source: plan.source as u8,
        attach: u8::from(plan.attach),
        shift: u8::from(plan.shift),
        reserved: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        mem::{align_of, size_of},
        ptr::null_mut,
        sync::atomic::{AtomicU32, Ordering},
    };

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2PartInput>(), align_of::<Ja2PartInput>()),
            (16, 8)
        );
        assert_eq!(
            (size_of::<Ja2PartReply>(), align_of::<Ja2PartReply>()),
            (12, 4)
        );
        assert_eq!(
            (size_of::<Ja2GuiIconPlan>(), align_of::<Ja2GuiIconPlan>()),
            (16, 4)
        );
        assert_eq!(size_of::<Ja2PartVisitor>(), 8);
    }

    #[test]
    fn null_visitor_and_unknown_kind() {
        for (kind, expected) in [(0, -1), (1, -1), (2, 0), (3, 0), (u8::MAX, -1)] {
            let input = Ja2PartInput {
                kind,
                names: 0xff,
                initialized: 0x80,
                valid: 0x80,
                ..Ja2PartInput::default()
            };
            // SAFETY: No visitor is provided, so the context is unused.
            assert_eq!(
                unsafe { ja2_input_gui_resource(input, null_mut(), None) },
                expected
            );
        }
    }

    static CALLS: AtomicU32 = AtomicU32::new(0);

    unsafe extern "C" fn icon_visitor(
        context: *mut c_void,
        action: u8,
        frame: u16,
    ) -> Ja2PartReply {
        CALLS.fetch_add(1, Ordering::Relaxed);
        Ja2PartReply {
            ok: if context.is_null() && action == 7 && frame == 0 {
                u32::MAX
            } else {
                0
            },
            ..Ja2PartReply::default()
        }
    }

    #[test]
    fn null_context_and_noncanonical_flags() {
        let input = Ja2PartInput {
            kind: 1,
            occupied: !(1 << 39),
            initialized: 0x80,
            index: i16::MIN,
            ..Ja2PartInput::default()
        };
        // SAFETY: The visitor accepts null, touches no context, and cannot unwind.
        unsafe {
            assert_eq!(
                ja2_input_gui_resource(input, null_mut(), Some(icon_visitor)),
                39
            );
            for rejected in [
                Ja2PartInput {
                    kind: u8::MAX,
                    ..input
                },
                Ja2PartInput {
                    closing: 0x80,
                    ..input
                },
            ] {
                assert_eq!(
                    ja2_input_gui_resource(rejected, null_mut(), Some(icon_visitor)),
                    -1
                );
            }
        }
        assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    }

    fn rejected(flags: u32) -> Ja2GuiIconPlan {
        Ja2GuiIconPlan {
            flags,
            icon: 0,
            frame: 0,
            x: 0,
            y: 0,
            source: 0,
            attach: 0,
            shift: 0,
            reserved: 0,
        }
    }

    #[test]
    fn create_icon_uses_only_a_generic_slot_and_signed_frame() {
        let flags = 0x8000_0000;
        for (icon, frame) in [(0, 0), (39, 32_767)] {
            assert_eq!(
                ja2_input_gui_bind_icon(0, flags, icon, frame, i8::MIN, i8::MAX),
                Ja2GuiIconPlan {
                    icon,
                    frame: frame as i16,
                    source: 2,
                    attach: 1,
                    ..rejected(flags)
                }
            );
        }
        for (icon, frame) in [
            (-1, 0),
            (40, 0),
            (i32::MAX, 0),
            (0, i32::MIN),
            (0, -1),
            (0, 32_768),
            (0, i32::MAX),
        ] {
            assert_eq!(
                ja2_input_gui_bind_icon(0, flags, icon, frame, 1, -1),
                rejected(flags)
            );
        }
        assert_eq!(
            ja2_input_gui_bind_icon(u8::MAX, flags, 0, 0, 1, -1),
            rejected(flags)
        );
    }

    #[test]
    fn specify_icon_distinguishes_detach_lookup_and_attach() {
        for (flags, icon, source) in [(0x8000_0020, 39, 2), (0x8000_0000, i32::MAX, 3)] {
            let reject = rejected(flags);
            for frame in [i32::MIN, i32::MAX] {
                assert_eq!(
                    ja2_input_gui_bind_icon(1, flags, -1, frame, i8::MIN, i8::MAX),
                    Ja2GuiIconPlan {
                        flags: flags | 1024,
                        icon: -1,
                        frame: -1,
                        source: 1,
                        ..reject
                    }
                );
            }
            for frame in [0, 32_767] {
                assert_eq!(
                    ja2_input_gui_bind_icon(1, flags, icon, frame, i8::MIN, i8::MAX),
                    Ja2GuiIconPlan {
                        flags: flags | 1024,
                        icon,
                        frame: frame as i16,
                        x: i8::MIN,
                        y: i8::MAX,
                        source,
                        attach: 1,
                        shift: 1,
                        ..reject
                    }
                );
            }
            for frame in [32_768, 65_535] {
                assert_eq!(
                    ja2_input_gui_bind_icon(1, flags, icon, frame, i8::MIN, i8::MAX),
                    Ja2GuiIconPlan {
                        icon,
                        source,
                        ..reject
                    }
                );
            }
            for frame in [i32::MIN, -1, 65_536, i32::MAX] {
                assert_eq!(
                    ja2_input_gui_bind_icon(1, flags, icon, frame, 1, -1),
                    reject
                );
            }
            for icon in [i32::MIN, -2] {
                assert_eq!(ja2_input_gui_bind_icon(1, flags, icon, 0, 1, -1), reject);
            }
        }
        for frame in [0, 32_768] {
            assert_eq!(
                ja2_input_gui_bind_icon(1, 32, 40, frame, 1, -1),
                rejected(32)
            );
        }
    }
}
