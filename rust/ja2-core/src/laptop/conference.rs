#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Title {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub count: u8,
    pub restore: bool,
    pub save: bool,
    pub done: bool,
}

fn position(value: f32, offset: i16) -> i32 {
    i32::from(value as i32 as u16) + i32::from(offset)
}

pub fn title(count: u8, forward: bool, init: bool, offset_x: i16, offset_y: i16) -> Title {
    let n = if init {
        if forward {
            1
        } else {
            17
        }
    } else {
        count
    };
    let step = f32::from(n);
    let top = position(401.0 - ((382.0 + 19.0 - 96.0) / 18.0) * step, offset_y);
    let (count, restore, save, end) = if forward {
        (n.wrapping_add(1), n > 2, n > 1, 17)
    } else {
        (n.wrapping_sub(1), n < 16, n < 17, 0)
    };
    Title {
        left: position(331.0 - (206.0 / 18.0) * step, offset_x),
        top,
        right: position(405.0 + (85.0 / 18.0) * step, offset_x),
        bottom: top + 21,
        count,
        restore,
        save,
        done: count == end,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Frame {
    pub last: u32,
    pub count: u8,
    pub frame: u8,
    pub done: bool,
}

pub fn frame(mut state: Frame, now: u32, snow: bool, limit: u8) -> Frame {
    let end = if snow { 12 } else { limit };
    if state.count >= end {
        return Frame {
            last: state.last,
            done: true,
            ..Frame::default()
        };
    }
    state.frame = if snow { state.count % 6 } else { 0 };
    if now.wrapping_sub(state.last) > 30 {
        state.count += 1;
        state.last = now;
    }
    state.done = false;
    state
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Action {
    #[default]
    Idle = 0,
    ClearHang = 1,
    Play = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Speech {
    pub last: u32,
    pub quote: u16,
    pub delay: u16,
    pub profile: u8,
    pub waiting: u8,
    pub after: u8,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Request {
    pub quote: u16,
    pub delay: u16,
    pub profile: u8,
    pub new_quote: bool,
    pub reset: bool,
    pub hang: bool,
}

pub fn speech(mut state: Speech, now: u32, request: Request) -> Speech {
    state.action = Action::Idle;
    if request.reset {
        state.waiting = 0;
    }
    if request.new_quote {
        state.last = now;
        state.quote = request.quote;
        state.delay = request.delay;
        state.profile = request.profile;
        state.waiting = 1;
        if request.hang {
            state.after = 1;
            state.action = Action::ClearHang;
        }
    }
    if state.waiting != 0 && now.wrapping_sub(state.last) > u32::from(state.delay) {
        state.action = Action::Play;
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_endpoints() {
        for (count, forward, init, rect, next, restore, save, done) in [
            (99, true, true, [319, 384, 409, 405], 2, false, false, false),
            (16, true, false, [147, 129, 480, 150], 17, true, true, true),
            (
                99,
                false,
                true,
                [136, 112, 485, 133],
                16,
                false,
                false,
                false,
            ),
            (1, false, false, [319, 384, 409, 405], 0, true, true, true),
        ] {
            let [left, top, right, bottom] = rect;
            assert_eq!(
                title(count, forward, init, 0, 0),
                Title {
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
        let last = u32::MAX - 19;
        let first = Frame {
            last,
            ..Frame::default()
        };
        assert_eq!(frame(first, 10, true, 0), first);
        assert_eq!(
            frame(first, 11, true, 0),
            Frame {
                last: 11,
                count: 1,
                ..Frame::default()
            }
        );
        let final_step = frame(Frame { count: 11, ..first }, 11, true, 0);
        assert_eq!(
            final_step,
            Frame {
                last: 11,
                count: 12,
                frame: 5,
                ..Frame::default()
            }
        );
        assert_eq!(
            frame(final_step, 12, true, 0),
            Frame {
                last: 11,
                done: true,
                ..Frame::default()
            }
        );
    }

    #[test]
    fn speech_reset_replacement_and_wrap() {
        let last = u32::MAX - 19;
        let queued = speech(
            Speech {
                after: 7,
                ..Speech::default()
            },
            last,
            Request {
                quote: 42,
                delay: 30,
                profile: 3,
                new_quote: true,
                reset: true,
                hang: false,
            },
        );
        assert_eq!(
            queued,
            Speech {
                last,
                quote: 42,
                delay: 30,
                profile: 3,
                waiting: 1,
                after: 7,
                action: Action::Idle
            }
        );
        assert_eq!(speech(queued, 10, Request::default()), queued);
        let playing = speech(queued, 11, Request::default());
        assert_eq!(
            playing,
            Speech {
                action: Action::Play,
                ..queued
            }
        );
        assert_eq!(
            speech(
                playing,
                12,
                Request {
                    reset: true,
                    ..Request::default()
                }
            ),
            Speech {
                waiting: 0,
                ..queued
            }
        );
    }
}
