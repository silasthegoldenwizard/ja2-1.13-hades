//! Draw sequencing and forced checkbox state.

use super::pictures::{GENERIC, HOT_SPOT};
use crate::input::layout::Clip;

const ZERO_CLIP: Clip = Clip {
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
};

/// Stable draw protocol actions, in visit order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Action {
    Open = 0,
    Validate = 1,
    Frame = 2,
    Surface = 3,
    Clip = 4,
    Base = 5,
    Icon = 6,
    Text = 7,
    Overlay = 8,
    Paint = 9,
}

/// Inputs available to the current action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request {
    pub clip: Clip,
    pub frame: u16,
    pub width: u16,
    pub height: u16,
    pub action: Action,
    pub generic: bool,
}

impl Request {
    const fn open() -> Self {
        Self {
            clip: ZERO_CLIP,
            frame: 0,
            width: 0,
            height: 0,
            action: Action::Open,
            generic: false,
        }
    }
}

/// Action-specific outputs. A zero result stops drawing before paint.
#[derive(Clone, Copy, Debug)]
pub struct Reply {
    pub clip: Clip,
    pub frame: i32,
    pub flags: u32,
    pub width: u16,
    pub height: u16,
    pub count: u16,
    pub depth: u8,
    pub result: u8,
}

impl Reply {
    /// Returns a failed reply with no outputs.
    pub const fn failed() -> Self {
        Self {
            clip: ZERO_CLIP,
            frame: 0,
            flags: 0,
            width: 0,
            height: 0,
            count: 0,
            depth: 0,
            result: 0,
        }
    }
}

fn clamp_clip(clip: Clip, width: u16, height: u16) -> Option<Clip> {
    if clip.right < clip.left || clip.bottom < clip.top {
        return None;
    }

    let (width, height) = (i32::from(width), i32::from(height));
    let left = clip.left.clamp(0, width);
    let top = clip.top.clamp(0, height);
    Some(Clip {
        left,
        top,
        right: clip.right.clamp(left, width),
        bottom: clip.bottom.clamp(top, height),
    })
}

/// Runs a draw, returning zero on cancellation or failure and the raw
/// overlay result on success. A visible hot spot returns one without drawing.
pub fn draw(mut visit: impl FnMut(Request) -> Reply) -> u8 {
    let mut req = Request::open();
    let opened = visit(req);
    if opened.result == 0 {
        return 0;
    }
    if opened.flags & HOT_SPOT != 0 {
        return 1;
    }

    req.generic = opened.flags & GENERIC != 0;
    req.action = Action::Validate;
    if visit(req).result == 0 {
        return 0;
    }

    if !req.generic {
        req.action = Action::Frame;
        let reply = visit(req);
        if reply.result == 0 {
            return 0;
        }
        let Ok(frame) = u16::try_from(reply.frame) else {
            return 0;
        };
        if frame >= reply.count {
            return 0;
        }
        req.frame = frame;
    }

    req.action = Action::Surface;
    let surface = visit(req);
    if surface.result == 0 || surface.depth != 16 {
        return 0;
    }
    req.width = surface.width;
    req.height = surface.height;

    req.action = Action::Clip;
    let reply = visit(req);
    if reply.result == 0 {
        return 0;
    }
    let Some(clip) = clamp_clip(reply.clip, req.width, req.height) else {
        return 0;
    };
    req.clip = clip;

    for action in [Action::Base, Action::Icon, Action::Text] {
        req.action = action;
        if visit(req).result == 0 {
            return 0;
        }
    }

    req.action = Action::Overlay;
    let result = visit(req).result;
    if result != 0 {
        req.action = Action::Paint;
        visit(req);
    }
    result
}

/// Sets the mouse-in-area flag and replaces only the held left-button bit.
pub fn forced(flags: u32, held: u16, pressed: bool) -> (u32, u16) {
    const MOUSE_IN_AREA: u32 = 1;
    const LEFT_BUTTON: u16 = 1;
    let left = if pressed { LEFT_BUTTON } else { 0 };
    (flags | MOUSE_IN_AREA, (held & !LEFT_BUTTON) | left)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: Reply = Reply {
        result: 3,
        ..Reply::failed()
    };
    const FULL: Clip = Clip {
        left: 0,
        top: 0,
        right: 10,
        bottom: 20,
    };
    const REPLIES: [Reply; 10] = [
        OK,
        OK,
        Reply {
            frame: 65_534,
            count: 65_535,
            ..OK
        },
        Reply {
            width: 10,
            height: 20,
            depth: 16,
            ..OK
        },
        Reply {
            clip: Clip {
                left: i32::MIN,
                top: -1,
                right: i32::MAX,
                bottom: i32::MAX,
            },
            ..OK
        },
        OK,
        OK,
        OK,
        Reply { result: 203, ..OK },
        Reply::failed(),
    ];

    const OPEN: Request = Request::open();
    const SURFACE: Request = Request {
        action: Action::Surface,
        frame: 65_534,
        ..OPEN
    };
    const CLIP: Request = Request {
        action: Action::Clip,
        width: 10,
        height: 20,
        ..SURFACE
    };
    const BASE: Request = Request {
        action: Action::Base,
        clip: FULL,
        ..CLIP
    };
    const TRACE: [Request; 10] = [
        OPEN,
        Request {
            action: Action::Validate,
            ..OPEN
        },
        Request {
            action: Action::Frame,
            ..OPEN
        },
        SURFACE,
        CLIP,
        BASE,
        Request {
            action: Action::Icon,
            ..BASE
        },
        Request {
            action: Action::Text,
            ..BASE
        },
        Request {
            action: Action::Overlay,
            ..BASE
        },
        Request {
            action: Action::Paint,
            ..BASE
        },
    ];

    fn trace(expected: impl IntoIterator<Item = Request>, replies: &[Reply; 10], status: u8) {
        let mut expected = expected.into_iter();
        assert_eq!(
            draw(|req| {
                assert_eq!(expected.next(), Some(req));
                replies[req.action as usize]
            }),
            status
        );
        assert_eq!(expected.next(), None);
    }

    #[test]
    fn exact_image_trace_and_all_failed_visits() {
        trace(TRACE, &REPLIES, 203);
        for phase in 0..9 {
            let mut replies = REPLIES;
            replies[phase].result = 0;
            trace(TRACE[..=phase].iter().copied(), &replies, 0);
        }
    }

    #[test]
    fn open_precedes_flags_and_generic_skips_frame() {
        let mut replies = REPLIES;
        replies[0].flags = HOT_SPOT | GENERIC;
        trace([OPEN], &replies, 1);
        replies[0].result = 0;
        trace([OPEN], &replies, 0);

        replies[0] = Reply {
            flags: GENERIC,
            ..OK
        };
        replies[2] = Reply::failed();
        let generic_trace = TRACE
            .into_iter()
            .filter(|req| req.action != Action::Frame)
            .map(|req| Request {
                generic: req.action != Action::Open,
                frame: 0,
                ..req
            });
        trace(generic_trace, &replies, 203);
    }

    #[test]
    fn invalid_frame_and_depth_stop_before_the_next_action() {
        for (frame, count) in [(-1, 2), (2, 2), (0, 0), (65_536, u16::MAX)] {
            let mut replies = REPLIES;
            replies[2] = Reply { frame, count, ..OK };
            trace(TRACE[..3].iter().copied(), &replies, 0);
        }

        let mut replies = REPLIES;
        replies[3].depth = 32;
        trace(TRACE[..4].iter().copied(), &replies, 0);
    }

    #[test]
    fn inverted_clip_fails_before_clamping_but_empty_clips_draw() {
        let mut replies = REPLIES;
        for clip in [
            Clip {
                left: -1,
                right: -2,
                ..FULL
            },
            Clip {
                top: 22,
                bottom: 21,
                ..FULL
            },
        ] {
            replies[4].clip = clip;
            trace(TRACE[..5].iter().copied(), &replies, 0);
        }

        replies[4].clip = Clip {
            left: 11,
            top: -3,
            right: i32::MAX,
            bottom: -1,
        };
        let mut expected = TRACE;
        for req in &mut expected[5..] {
            req.clip = Clip {
                left: 10,
                top: 0,
                right: 10,
                bottom: 0,
            };
        }
        trace(expected, &replies, 203);

        replies[3].width = 0;
        replies[3].height = 0;
        replies[4].clip = FULL;
        for req in &mut expected[4..] {
            req.width = 0;
            req.height = 0;
            req.clip = ZERO_CLIP;
        }
        trace(expected, &replies, 203);
    }

    #[test]
    fn forced_state_preserves_unrelated_bits() {
        assert_eq!(forced(0, 0, false), (1, 0));
        assert_eq!(forced(0x80, 0x8002, true), (0x81, 0x8003));
        assert_eq!(forced(0x81, 0x8003, true), (0x81, 0x8003));
        assert_eq!(forced(0x81, 0x8003, false), (0x81, 0x8002));
    }
}
