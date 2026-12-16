use ja2_core::laptop::conference as core_video;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopVideoTitle {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub count: u8,
    pub restore: u8,
    pub save: u8,
    pub done: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopVideoFrame {
    pub last: u32,
    pub count: u8,
    pub frame: u8,
    pub done: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopVideoSpeech {
    pub last: u32,
    pub quote: u16,
    pub delay: u16,
    pub profile: u8,
    pub waiting: u8,
    pub after: u8,
    pub action: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopVideoRequest {
    pub quote: u16,
    pub delay: u16,
    pub profile: u8,
    pub new_quote: u8,
    pub reset: u8,
    pub hang: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_video_title(
    count: u8,
    forward: u8,
    init: u8,
    offset_x: i16,
    offset_y: i16,
) -> Ja2LaptopVideoTitle {
    let out = core_video::title(count, forward != 0, init != 0, offset_x, offset_y);
    Ja2LaptopVideoTitle {
        left: out.left,
        top: out.top,
        right: out.right,
        bottom: out.bottom,
        count: out.count,
        restore: u8::from(out.restore),
        save: u8::from(out.save),
        done: u8::from(out.done),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_video_frame(
    state: Ja2LaptopVideoFrame,
    now: u32,
    snow: u8,
    limit: u8,
) -> Ja2LaptopVideoFrame {
    let out = core_video::frame(
        core_video::Frame {
            last: state.last,
            count: state.count,
            frame: state.frame,
            done: state.done != 0,
        },
        now,
        snow != 0,
        limit,
    );
    Ja2LaptopVideoFrame {
        last: out.last,
        count: out.count,
        frame: out.frame,
        done: u8::from(out.done),
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_video_speech(
    state: Ja2LaptopVideoSpeech,
    now: u32,
    request: Ja2LaptopVideoRequest,
) -> Ja2LaptopVideoSpeech {
    let out = core_video::speech(
        core_video::Speech {
            last: state.last,
            quote: state.quote,
            delay: state.delay,
            profile: state.profile,
            waiting: state.waiting,
            after: state.after,
            action: core_video::Action::Idle,
        },
        now,
        core_video::Request {
            quote: request.quote,
            delay: request.delay,
            profile: request.profile,
            new_quote: request.new_quote != 0,
            reset: request.reset != 0,
            hang: request.hang != 0,
        },
    );
    Ja2LaptopVideoSpeech {
        last: out.last,
        quote: out.quote,
        delay: out.delay,
        profile: out.profile,
        waiting: out.waiting,
        after: out.after,
        action: out.action as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_endpoints() {
        for (count, forward, init, rect, next, restore, save, done) in [
            (0, 2, 3, [318, 386, 408, 407], 2, 0, 0, 0),
            (16, 2, 0, [146, 131, 479, 152], 17, 1, 1, 1),
            (0, 0, 3, [135, 114, 484, 135], 16, 0, 0, 0),
            (1, 0, 0, [318, 386, 408, 407], 0, 1, 1, 1),
        ] {
            let [left, top, right, bottom] = rect;
            assert_eq!(
                ja2_laptop_video_title(count, forward, init, -1, 2),
                Ja2LaptopVideoTitle {
                    left,
                    top,
                    right,
                    bottom,
                    count: next,
                    restore,
                    save,
                    done
                }
            );
        }
    }

    #[test]
    fn frame_steps_and_wrap() {
        let first = Ja2LaptopVideoFrame {
            last: u32::MAX - 19,
            ..Ja2LaptopVideoFrame::default()
        };
        assert_eq!(ja2_laptop_video_frame(first, 10, 2, 0), first);
        assert_eq!(
            ja2_laptop_video_frame(first, 11, 2, 0),
            Ja2LaptopVideoFrame {
                last: 11,
                count: 1,
                ..first
            }
        );
        let end = ja2_laptop_video_frame(
            Ja2LaptopVideoFrame {
                count: 11,
                reserved: 9,
                ..first
            },
            11,
            2,
            0,
        );
        assert_eq!(
            end,
            Ja2LaptopVideoFrame {
                last: 11,
                count: 12,
                frame: 5,
                done: 0,
                reserved: 0
            }
        );
        assert_eq!(
            ja2_laptop_video_frame(end, 12, 2, 0),
            Ja2LaptopVideoFrame {
                last: 11,
                done: 1,
                ..Ja2LaptopVideoFrame::default()
            }
        );
    }

    #[test]
    fn speech_reset_replacement_and_wrap() {
        let queued = ja2_laptop_video_speech(
            Ja2LaptopVideoSpeech::default(),
            u32::MAX,
            Ja2LaptopVideoRequest {
                quote: 9,
                delay: 1,
                profile: 4,
                new_quote: 2,
                reset: 3,
                hang: 4,
            },
        );
        assert_eq!(
            queued,
            Ja2LaptopVideoSpeech {
                last: u32::MAX,
                quote: 9,
                delay: 1,
                profile: 4,
                waiting: 1,
                after: 1,
                action: 1
            }
        );
        assert_eq!(
            ja2_laptop_video_speech(queued, 0, Ja2LaptopVideoRequest::default()),
            Ja2LaptopVideoSpeech {
                action: 0,
                ..queued
            }
        );
        assert_eq!(
            ja2_laptop_video_speech(queued, 1, Ja2LaptopVideoRequest::default()),
            Ja2LaptopVideoSpeech {
                action: 2,
                ..queued
            }
        );
    }
}
