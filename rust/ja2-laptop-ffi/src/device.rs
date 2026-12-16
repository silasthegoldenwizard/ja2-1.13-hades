use ja2_core::laptop::device as core_device;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopTitleInput {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    pub count: i8,
    pub active: u8,
    pub forward: u8,
    pub init: u8,
    pub reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopTitle {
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
    pub reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopDisk {
    pub base: u32,
    pub total: i32,
    pub flicker: u8,
    pub action: u8,
    pub reserved: u16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Ja2LaptopExit {
    pub base: u32,
    pub leaving: u8,
    pub done: u8,
    pub reserved: u16,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_title(state: Ja2LaptopTitleInput) -> Ja2LaptopTitle {
    let result = core_device::title(core_device::TitleInput {
        left: state.left,
        top: state.top,
        right: state.right,
        offset_x: state.offset_x,
        offset_y: state.offset_y,
        count: state.count,
        active: state.active,
        forward: state.forward,
        init: state.init,
    });
    Ja2LaptopTitle {
        left: result.left,
        top: result.top,
        right: result.right,
        bottom: result.bottom,
        count: result.count,
        active: result.active,
        restore: result.restore,
        save: result.save,
        done: result.done,
        draw: result.draw,
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_disk(state: Ja2LaptopDisk, now: u32, pending: u8) -> Ja2LaptopDisk {
    let result = core_device::disk(
        core_device::Disk {
            base: state.base,
            total: state.total,
            flicker: state.flicker,
            action: state.action,
        },
        now,
        pending,
    );
    Ja2LaptopDisk {
        base: result.base,
        total: result.total,
        flicker: result.flicker,
        action: result.action,
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_exit(state: Ja2LaptopExit, now: u32) -> Ja2LaptopExit {
    let result = core_device::exit(
        core_device::Exit {
            base: state.base,
            leaving: state.leaving,
            done: state.done,
        },
        now,
    );
    Ja2LaptopExit {
        base: result.base,
        leaving: result.leaving,
        done: result.done,
        reserved: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ja2_laptop_disk, ja2_laptop_exit, ja2_laptop_title, Ja2LaptopDisk, Ja2LaptopExit,
        Ja2LaptopTitle, Ja2LaptopTitleInput,
    };
    use std::mem::size_of;

    #[test]
    fn title_layout_frames_and_reinitialization() {
        assert_eq!(size_of::<Ja2LaptopTitleInput>(), 16);
        assert_eq!(size_of::<Ja2LaptopTitle>(), 24);
        let mut state = Ja2LaptopTitleInput {
            left: 101,
            top: 50,
            right: 500,
            offset_x: -19,
            offset_y: 7,
            reserved: u16::MAX,
            ..Ja2LaptopTitleInput::default()
        };
        for forward in [7, 0, 1] {
            state.forward = forward;
            state.init = 2;
            for frame in 0..9 {
                let count = if forward == 0 { 8 - frame } else { frame + 1 };
                let done = frame == 8;
                let step = if forward == 0 { -1 } else { 1 };
                let position = i32::from(count);
                let result = ja2_laptop_title(state);
                assert_eq!(
                    result,
                    Ja2LaptopTitle {
                        left: 101 - position,
                        top: 50 - 2 * position,
                        right: 500 + (91 * position) / 9,
                        bottom: 74 - 2 * position,
                        count: if done { count } else { count + step },
                        active: u8::from(!done),
                        restore: u8::from(frame != 0),
                        save: 1,
                        done: u8::from(done),
                        draw: 1,
                        reserved: 0,
                    }
                );
                state.count = result.count;
                state.active = result.active;
                state.init = 0;
            }
        }
        state.active = 9;
        state.count = i8::MAX;
        state.init = 2;
        assert_eq!(
            ja2_laptop_title(state),
            Ja2LaptopTitle {
                count: i8::MAX,
                active: 9,
                ..Ja2LaptopTitle::default()
            }
        );
        state.init = 0;
        let continued = ja2_laptop_title(state);
        assert_eq!((continued.count, continued.active), (i8::MIN, 9));
    }

    #[test]
    fn disk_layout_and_boundaries() {
        assert_eq!(size_of::<Ja2LaptopDisk>(), 12);
        let state = Ja2LaptopDisk {
            base: u32::MAX - 24,
            total: 3000,
            flicker: 8,
            action: 9,
            reserved: u16::MAX,
        };
        let idle = Ja2LaptopDisk {
            action: 0,
            reserved: 0,
            ..state
        };
        assert_eq!(ja2_laptop_disk(state, 25, 0), idle);
        assert_eq!(ja2_laptop_disk(state, state.base - 1, 0), idle);
        let flickered = Ja2LaptopDisk {
            total: 3051,
            action: 2,
            ..idle
        };
        assert_eq!(ja2_laptop_disk(state, 26, 0), flickered);
        assert_eq!(
            ja2_laptop_disk(flickered, 26, 0),
            Ja2LaptopDisk {
                action: 1,
                ..Ja2LaptopDisk::default()
            }
        );
        assert_eq!(
            ja2_laptop_disk(flickered, 26, 1),
            Ja2LaptopDisk {
                total: 0,
                flicker: 1,
                ..flickered
            }
        );
        assert_eq!(
            ja2_laptop_disk(
                Ja2LaptopDisk {
                    total: i32::MAX,
                    ..state
                },
                26,
                2
            ),
            Ja2LaptopDisk {
                total: i32::MIN + 50,
                ..flickered
            }
        );
    }

    #[test]
    fn exit_layout_and_boundaries() {
        assert_eq!(size_of::<Ja2LaptopExit>(), 8);
        let started = ja2_laptop_exit(
            Ja2LaptopExit {
                base: 55,
                leaving: 0,
                done: 9,
                reserved: u16::MAX,
            },
            0,
        );
        assert_eq!(
            started,
            Ja2LaptopExit {
                leaving: 1,
                ..Ja2LaptopExit::default()
            }
        );
        assert_eq!(ja2_laptop_exit(started, 100), started);
        let done = Ja2LaptopExit {
            done: 1,
            ..Ja2LaptopExit::default()
        };
        assert_eq!(ja2_laptop_exit(started, 101), done);
        let wrapped = Ja2LaptopExit {
            base: u32::MAX - 49,
            leaving: 7,
            done: 0,
            reserved: 0,
        };
        assert_eq!(
            ja2_laptop_exit(
                Ja2LaptopExit {
                    done: 9,
                    reserved: u16::MAX,
                    ..wrapped
                },
                50
            ),
            wrapped
        );
        assert_eq!(ja2_laptop_exit(wrapped, wrapped.base - 1), wrapped);
        assert_eq!(ja2_laptop_exit(wrapped, 51), done);
    }
}
