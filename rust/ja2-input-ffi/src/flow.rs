use ja2_core::input::buttons::flow::{self, Area, Inputs, Phase};

const END: u8 = 255;

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Ja2GuiFlow {
    pub flags: u32,
    pub reason: u32,
    pub action: u8,
    pub next: u8,
    pub sound: u8,
    pub clear: u8,
}

#[repr(C)]
pub struct Ja2AnchorArea {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
pub struct Ja2GuiRelease {
    pub flags: u32,
    pub previous: u8,
    pub restore: u8,
    pub reserved: [u8; 2],
}

#[allow(clippy::too_many_arguments)]
#[no_mangle]
pub extern "C" fn ja2_input_gui_flow(
    phase: u8,
    flags: u32,
    reason: u32,
    sound: u8,
    anchored: u8,
    click: u8,
    moving: u8,
    stop: u8,
    invoke: u8,
) -> Ja2GuiFlow {
    let phase = match phase {
        0 => Phase::BeginMove,
        1 => Phase::AfterHoverSound,
        2 => Phase::AfterLeave,
        3 => Phase::BeginButton,
        4 => Phase::AfterPress,
        5 => Phase::DisabledClick,
        6 => Phase::AfterClick,
        7 => Phase::FinishButton,
        _ => {
            return Ja2GuiFlow {
                flags,
                reason,
                action: 8,
                next: END,
                sound: 0,
                clear: 0,
            }
        }
    };
    let out = flow::flow(
        phase,
        flags,
        reason,
        Inputs {
            sound: sound != 0,
            anchored: anchored != 0,
            click: click != 0,
            moving: moving != 0,
            stop: stop != 0,
            invoke: invoke != 0,
        },
    );
    Ja2GuiFlow {
        flags: out.flags,
        reason: out.reason,
        action: out.action as u8,
        next: out.next.map_or(END, |phase| phase as u8),
        sound: out.sound,
        clear: u8::from(out.clear),
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_gui_release(
    flags: u32,
    live: u8,
    anchored: u8,
    area: Ja2AnchorArea,
    x: i16,
    y: i16,
) -> Ja2GuiRelease {
    let Ja2AnchorArea {
        left,
        top,
        right,
        bottom,
    } = area;
    let out = flow::release(
        flags,
        (live != 0).then_some(anchored != 0),
        Area {
            left,
            top,
            right,
            bottom,
        },
        x,
        y,
    );
    Ja2GuiRelease {
        flags: out.flags,
        previous: u8::from(out.previous),
        restore: u8::from(out.restore),
        reserved: [0; 2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    type FlowFn = extern "C" fn(u8, u32, u32, u8, u8, u8, u8, u8, u8) -> Ja2GuiFlow;
    type ReleaseFn = extern "C" fn(u32, u8, u8, Ja2AnchorArea, i16, i16) -> Ja2GuiRelease;

    #[test]
    fn abi() {
        let _: FlowFn = ja2_input_gui_flow;
        let _: ReleaseFn = ja2_input_gui_release;
        assert_eq!(
            (size_of::<Ja2GuiFlow>(), align_of::<Ja2GuiFlow>()),
            (12, align_of::<u32>())
        );
        assert_eq!(
            [
                offset_of!(Ja2GuiFlow, flags),
                offset_of!(Ja2GuiFlow, reason),
                offset_of!(Ja2GuiFlow, action),
                offset_of!(Ja2GuiFlow, next),
                offset_of!(Ja2GuiFlow, sound),
                offset_of!(Ja2GuiFlow, clear)
            ],
            [0, 4, 8, 9, 10, 11]
        );
        assert_eq!(
            (size_of::<Ja2AnchorArea>(), align_of::<Ja2AnchorArea>()),
            (8, align_of::<i16>())
        );
        assert_eq!(
            [
                offset_of!(Ja2AnchorArea, left),
                offset_of!(Ja2AnchorArea, top),
                offset_of!(Ja2AnchorArea, right),
                offset_of!(Ja2AnchorArea, bottom)
            ],
            [0, 2, 4, 6]
        );
        assert_eq!(
            (size_of::<Ja2GuiRelease>(), align_of::<Ja2GuiRelease>()),
            (8, align_of::<u32>())
        );
        assert_eq!(
            [
                offset_of!(Ja2GuiRelease, flags),
                offset_of!(Ja2GuiRelease, previous),
                offset_of!(Ja2GuiRelease, restore),
                offset_of!(Ja2GuiRelease, reserved)
            ],
            [0, 4, 5, 6]
        );
    }

    #[test]
    fn invalid_phases_and_nonzero_inputs() {
        for phase in 8..=255 {
            assert_eq!(
                ja2_input_gui_flow(phase, 0x4001, 8, 2, 3, 4, 5, 6, 7),
                Ja2GuiFlow {
                    flags: 0x4001,
                    reason: 8,
                    action: 8,
                    next: 255,
                    sound: 0,
                    clear: 0
                }
            );
        }
        let out = ja2_input_gui_flow(0, 1, 64 | 128, 2, 0, 0, 0, 0, 0);
        assert_eq!((out.action, out.next, out.sound), (1, 1, 4));
        let out = ja2_input_gui_flow(7, 0x4000, 4 | 8, 0, 0, 0, 0, 0, 0);
        assert_eq!(
            (out.flags, out.action, out.next, out.clear),
            (0x4400, 7, 255, 1)
        );
    }

    #[test]
    fn release_marshalling() {
        let area = || Ja2AnchorArea {
            left: 0,
            top: 0,
            right: i16::MAX,
            bottom: i16::MAX,
        };
        assert_eq!(
            ja2_input_gui_release(0x4000, 2, 3, area(), i16::MIN, i16::MAX),
            Ja2GuiRelease {
                flags: 0x4402,
                previous: 1,
                restore: 1,
                reserved: [0; 2]
            }
        );
        assert_eq!(
            ja2_input_gui_release(0x4000, 2, 3, area(), i16::MAX, i16::MAX),
            Ja2GuiRelease {
                flags: 0x4000,
                previous: 1,
                restore: 0,
                reserved: [0; 2]
            }
        );
        assert_eq!(
            ja2_input_gui_release(0x4000, 0, 3, area(), i16::MIN, i16::MAX),
            Ja2GuiRelease {
                flags: 0x4000,
                previous: 0,
                restore: 0,
                reserved: [0; 2]
            }
        );
    }
}
