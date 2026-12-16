#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TitleInput {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    pub count: i8,
    pub active: u8,
    pub forward: u8,
    pub init: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Title {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub count: i8,
    pub active: u8,
    pub restore: u8,
    pub save: u8,
    pub done: u8,
    pub draw: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Disk {
    pub base: u32,
    pub total: i32,
    pub flicker: u8,
    pub action: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Exit {
    pub base: u32,
    pub leaving: u8,
    pub done: u8,
}

const ITERATIONS: i8 = 9;
const TITLE_HEIGHT: i32 = 24;
const HD_FLICKER_TIME: i32 = 3000;
const FLICKER_TIME: i32 = 50;
const EXIT_DELAY: i32 = 100;

fn interpolate(start: u16, target: i32, count: i8) -> i32 {
    let step = (target - i32::from(start)) as f32 / f32::from(ITERATIONS);
    let offset = step * f32::from(count);
    let position = f32::from(start) + offset;
    i32::from(position as i32 as i16)
}

pub fn title(state: TitleInput) -> Title {
    let forward = state.forward != 0;
    let (count, active) = if state.init == 0 {
        (state.count, state.active)
    } else if state.active != 0 {
        return Title {
            count: state.count,
            active: state.active,
            ..Title::default()
        };
    } else {
        (if forward { 1 } else { ITERATIONS - 1 }, 1)
    };

    let target_left = i32::from(state.offset_x) + 111;
    let target_top = i32::from(state.offset_y) + 25;
    let target_right = i32::from(state.offset_x) + 610;
    let (left, top, right) = if count == ITERATIONS {
        (target_left, target_top, target_right)
    } else {
        (
            interpolate(state.left, target_left, count),
            interpolate(state.top, target_top, count),
            interpolate(state.right, target_right, count),
        )
    };

    let (restore, save, done, next_count) = if forward {
        (
            count > 1,
            count > 0,
            count == ITERATIONS,
            count.wrapping_add(1),
        )
    } else {
        (
            count < ITERATIONS - 1,
            count < ITERATIONS,
            count == 0,
            count.wrapping_sub(1),
        )
    };

    Title {
        left,
        top,
        right,
        bottom: top + TITLE_HEIGHT,
        count: if done { count } else { next_count },
        active: if done { 0 } else { active },
        restore: u8::from(restore),
        save: u8::from(save),
        done: u8::from(done),
        draw: 1,
    }
}

pub fn disk(mut state: Disk, now: u32, pending: u8) -> Disk {
    state.action = 0;
    if pending == 1 {
        state.flicker = 1;
    }
    if state.flicker == 0 {
        return state;
    }
    if state.base == 0 {
        state.base = now;
    }
    let delta = now.wrapping_sub(state.base) as i32;
    if state.total > HD_FLICKER_TIME && pending == 0 {
        return Disk {
            action: 1,
            ..Disk::default()
        };
    }
    if delta > FLICKER_TIME {
        state.total = if pending == 1 {
            0
        } else {
            state.total.wrapping_add(delta)
        };
        state.action = 2;
    }
    state
}

pub fn exit(mut state: Exit, now: u32) -> Exit {
    state.done = 0;
    if state.leaving == 0 {
        state.base = now;
        state.leaving = 1;
    }
    let delta = now.wrapping_sub(state.base) as i32;
    if delta > EXIT_DELAY {
        return Exit {
            done: 1,
            ..Exit::default()
        };
    }
    state
}

#[cfg(test)]
mod tests {
    use super::{disk, exit, title, Disk, Exit, Title, TitleInput};

    #[test]
    fn title_frames_and_reinitialization() {
        let mut state = TitleInput {
            left: 21,
            top: 115,
            right: 430,
            count: -99,
            ..TitleInput::default()
        };
        for forward in [2, 0, 1] {
            state.forward = forward;
            state.init = 7;
            for frame in 0..9 {
                let count = if forward == 0 { 8 - frame } else { 1 + frame };
                let offset = i32::from(count);
                let done = frame == 8;
                let step = if forward == 0 { -1 } else { 1 };
                let result = title(state);
                assert_eq!(
                    result,
                    Title {
                        left: 21 + 10 * offset,
                        top: 115 - 10 * offset,
                        right: 430 + 20 * offset,
                        bottom: 139 - 10 * offset,
                        count: if done { count } else { count + step },
                        active: u8::from(!done),
                        restore: u8::from(frame != 0),
                        save: 1,
                        done: u8::from(done),
                        draw: 1,
                    }
                );
                state.count = result.count;
                state.active = result.active;
                if !done {
                    assert_eq!(
                        title(TitleInput { init: 7, ..state }),
                        Title {
                            count: state.count,
                            active: state.active,
                            ..Title::default()
                        }
                    );
                }
                state.init = 0;
            }
        }
    }

    #[test]
    fn title_casts_and_out_of_sequence_counts() {
        let mut state = TitleInput {
            left: u16::MAX,
            top: u16::MAX,
            right: u16::MAX,
            offset_x: i16::MAX,
            offset_y: i16::MAX,
            forward: 2,
            active: 3,
            ..TitleInput::default()
        };
        let frame = title(state);
        assert_eq!(
            (frame.left, frame.top, frame.right, frame.bottom),
            (-1, -1, -1, 23)
        );
        assert_eq!((frame.active, frame.restore, frame.save), (3, 0, 0));
        state.count = 9;
        let last = title(state);
        assert_eq!(
            (last.left, last.top, last.right, last.bottom),
            (32878, 32792, 33377, 32816)
        );
        assert_eq!((last.count, last.active, last.done), (9, 0, 1));
        state.forward = 0;
        let reverse = title(state);
        assert_eq!(
            (reverse.count, reverse.restore, reverse.save, reverse.done),
            (8, 0, 0, 0)
        );
        state.count = i8::MIN;
        assert_eq!(title(state).count, i8::MAX);
        state.count = i8::MAX;
        state.forward = 1;
        assert_eq!(title(state).count, i8::MIN);

        let fractional = title(TitleInput {
            offset_x: -113,
            offset_y: -27,
            count: 8,
            forward: 1,
            ..TitleInput::default()
        });
        assert_eq!(
            (fractional.left, fractional.top, fractional.active),
            (-1, -1, 0)
        );
    }

    #[test]
    fn disk_thresholds_and_flags() {
        let state = Disk {
            base: u32::MAX - 24,
            total: 3000,
            flicker: 4,
            action: 9,
        };
        let idle = Disk { action: 0, ..state };
        assert_eq!(disk(state, 25, 0), idle);
        assert_eq!(disk(state, state.base - 1, 0), idle);
        let flickered = disk(state, 26, 0);
        assert_eq!(
            flickered,
            Disk {
                total: 3051,
                action: 2,
                ..state
            }
        );
        assert_eq!(
            disk(flickered, 26, 0),
            Disk {
                action: 1,
                ..Disk::default()
            }
        );
        assert_eq!(
            disk(flickered, 26, 2),
            Disk {
                total: 3102,
                ..flickered
            }
        );
        assert_eq!(
            disk(flickered, 25, 1),
            Disk {
                flicker: 1,
                action: 0,
                ..flickered
            }
        );
        assert_eq!(
            disk(flickered, 26, 1),
            Disk {
                total: 0,
                flicker: 1,
                ..flickered
            }
        );
        assert_eq!(
            disk(
                Disk {
                    total: i32::MAX,
                    ..state
                },
                26,
                2
            )
            .total,
            i32::MIN + 50
        );
        assert_eq!(disk(Disk::default(), 42, 2), Disk::default());
        assert_eq!(
            disk(Disk::default(), 42, 1),
            Disk {
                base: 42,
                flicker: 1,
                ..Disk::default()
            }
        );
    }

    #[test]
    fn exit_thresholds_and_flags() {
        let started = exit(
            Exit {
                base: 77,
                leaving: 0,
                done: 9,
            },
            0,
        );
        assert_eq!(
            started,
            Exit {
                leaving: 1,
                ..Exit::default()
            }
        );
        assert_eq!(exit(started, 100), started);
        let done = Exit {
            done: 1,
            ..Exit::default()
        };
        assert_eq!(exit(started, 101), done);
        let wrapped = Exit {
            base: u32::MAX - 49,
            leaving: 7,
            done: 0,
        };
        assert_eq!(exit(Exit { done: 9, ..wrapped }, 50), wrapped);
        assert_eq!(exit(wrapped, wrapped.base - 1), wrapped);
        assert_eq!(exit(wrapped, 51), done);
    }
}
