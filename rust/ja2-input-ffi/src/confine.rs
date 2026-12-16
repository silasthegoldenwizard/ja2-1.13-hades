use super::Ja2InputClip;
use ja2_core::input::confine::{self, Action, Clip, InputInfo, Kind, Outcome, Reply, Request};
use std::ffi::c_void;

#[repr(C)]
pub struct Ja2ConfineRequest {
    pub kind: u8,
    pub active: u8,
    pub terminal: u8,
    pub bound: u8,
    pub requested: u8,
    pub supplied: u8,
}

#[repr(C)]
pub struct Ja2ConfineReply {
    pub clip: Ja2InputClip,
    pub width: i32,
    pub height: i32,
    pub window_width: i32,
    pub window_height: i32,
    pub ok: u32,
}

/// Synchronous host callback. Only action 1 receives a non-placeholder clip;
/// only a successful action 0 returns data other than `ok`.
pub type Ja2ConfineVisitor =
    Option<unsafe extern "C" fn(*mut c_void, u8, Ja2InputClip) -> Ja2ConfineReply>;

const ZERO_CLIP: Ja2InputClip = Ja2InputClip {
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
};

/// Returns 0 for unchanged/false, 1 to commit, 2 to clear the requested flag,
/// or 3 for a true query. Neither the callback nor the context is retained.
///
/// # Safety
/// If present, `visit` must be callable with `context` for every action in the
/// synchronous sequence and return a valid, initialized reply. `context` may
/// be null if the callback accepts it. The host owns all pointees and must
/// enforce their lifetime and aliasing requirements, including on reentry.
/// The callback must not unwind across this ABI. A C++ host must catch
/// exceptions, return failure, suppress subsequent callback work, and defer
/// any rethrow until after this function returns.
#[no_mangle]
pub unsafe extern "C" fn ja2_input_confine(
    request: Ja2ConfineRequest,
    context: *mut c_void,
    visit: Ja2ConfineVisitor,
) -> u32 {
    let Some(visit) = visit else {
        return 0;
    };
    let kind = match request.kind {
        0 => Kind::Set,
        1 => Kind::Restore,
        2 => Kind::Free,
        3 => Kind::Query,
        _ => return 0,
    };
    let request = Request {
        kind,
        active: request.active != 0,
        terminal: request.terminal != 0,
        bound: request.bound != 0,
        requested: request.requested != 0,
        supplied: request.supplied != 0,
    };

    let outcome = confine::confine(request, |action| {
        let (code, clip) = match action {
            Action::Info => (0, ZERO_CLIP),
            Action::Compute(Clip {
                left,
                top,
                right,
                bottom,
            }) => (
                1,
                Ja2InputClip {
                    left,
                    top,
                    right,
                    bottom,
                },
            ),
            Action::Owner => (2, ZERO_CLIP),
            Action::Read => (3, ZERO_CLIP),
            Action::Apply => (4, ZERO_CLIP),
            Action::Rollback => (5, ZERO_CLIP),
            Action::Clear => (6, ZERO_CLIP),
        };
        // SAFETY: The caller guarantees the callback and context satisfy the
        // contract. The context is forwarded unchanged and never dereferenced here.
        let reply = unsafe { visit(context, code, clip) };
        if reply.ok == 0 {
            Reply::Failed
        } else if matches!(action, Action::Info) {
            let Ja2InputClip {
                left,
                top,
                right,
                bottom,
            } = reply.clip;
            Reply::Info(InputInfo {
                clip: Clip {
                    left,
                    top,
                    right,
                    bottom,
                },
                width: reply.width,
                height: reply.height,
                window_width: reply.window_width,
                window_height: reply.window_height,
            })
        } else {
            Reply::Ok
        }
    });

    match outcome {
        Outcome::Unchanged => 0,
        Outcome::Commit => 1,
        Outcome::ClearRequested => 2,
        Outcome::Restricted => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};
    use std::ptr::null_mut;

    fn request(kind: u8) -> Ja2ConfineRequest {
        Ja2ConfineRequest {
            kind,
            active: 2,
            terminal: 0,
            bound: 0,
            requested: 0,
            supplied: u8::MAX,
        }
    }

    extern "C" fn host(context: *mut c_void, action: u8, clip: Ja2InputClip) -> Ja2ConfineReply {
        let edges = (clip.left, clip.top, clip.right, clip.bottom);
        let expected = match action {
            0 | 4 => edges == (0, 0, 0, 0),
            1 => edges == (0, 0, 7, 5),
            _ => false,
        };
        Ja2ConfineReply {
            clip: Ja2InputClip {
                left: -1,
                top: -2,
                right: 9,
                bottom: 5,
            },
            width: 7,
            height: 5,
            window_width: 1,
            window_height: 1,
            ok: if context.is_null() && expected { 2 } else { 0 },
        }
    }

    #[test]
    fn null_context_and_applied_result() {
        // SAFETY: `host` accepts null, returns initialized data, and cannot unwind.
        let result = unsafe { ja2_input_confine(request(0), null_mut(), Some(host)) };
        assert_eq!(result, 1);
    }

    #[test]
    fn missing_visitor_and_unknown_kind() {
        // SAFETY: No callback is supplied.
        let missing = unsafe { ja2_input_confine(request(0), null_mut(), None) };
        assert_eq!(missing, 0);
        // SAFETY: `host` accepts null even if called.
        let unknown = unsafe { ja2_input_confine(request(u8::MAX), null_mut(), Some(host)) };
        assert_eq!(unknown, 0);
    }

    #[test]
    fn abi_layout() {
        assert_eq!(
            (
                size_of::<Ja2ConfineRequest>(),
                align_of::<Ja2ConfineRequest>()
            ),
            (6, 1)
        );
        assert_eq!(
            [
                offset_of!(Ja2ConfineRequest, kind),
                offset_of!(Ja2ConfineRequest, active),
                offset_of!(Ja2ConfineRequest, terminal),
                offset_of!(Ja2ConfineRequest, bound),
                offset_of!(Ja2ConfineRequest, requested),
                offset_of!(Ja2ConfineRequest, supplied),
            ],
            [0, 1, 2, 3, 4, 5],
        );
        assert_eq!(
            (size_of::<Ja2InputClip>(), align_of::<Ja2InputClip>()),
            (16, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2InputClip, left),
                offset_of!(Ja2InputClip, top),
                offset_of!(Ja2InputClip, right),
                offset_of!(Ja2InputClip, bottom),
            ],
            [0, 4, 8, 12],
        );
        assert_eq!(
            (size_of::<Ja2ConfineReply>(), align_of::<Ja2ConfineReply>()),
            (36, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2ConfineReply, clip),
                offset_of!(Ja2ConfineReply, width),
                offset_of!(Ja2ConfineReply, height),
                offset_of!(Ja2ConfineReply, window_width),
                offset_of!(Ja2ConfineReply, window_height),
                offset_of!(Ja2ConfineReply, ok),
            ],
            [0, 16, 20, 24, 28, 32],
        );
    }
}
