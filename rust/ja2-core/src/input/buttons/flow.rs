use super::{
    set_on, ALLOW_DISABLED_CALLBACK, CLICK_CALLBACK, DIRTY, ENABLED, GAIN, LBUTTON_DWN, LBUTTON_UP,
    LOST,
};

const MOVE_CALLBACK: u32 = 16;
const DISABLED_CALLBACK: u32 = 0x8000_0000;
const RBUTTON_DWN: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    BeginMove = 0,
    AfterHoverSound = 1,
    AfterLeave = 2,
    BeginButton = 3,
    AfterPress = 4,
    DisabledClick = 5,
    AfterClick = 6,
    FinishButton = 7,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Action {
    None = 0,
    PlaySound = 1,
    Leave = 2,
    MoveCallback = 3,
    Press = 4,
    ClickCallback = 5,
    ButtonSound = 6,
    FinalWrite = 7,
}

#[derive(Default)]
pub struct Inputs {
    pub sound: bool,
    pub anchored: bool,
    pub click: bool,
    pub moving: bool,
    pub stop: bool,
    pub invoke: bool,
}

pub struct Flow {
    pub flags: u32,
    pub reason: u32,
    pub action: Action,
    pub next: Option<Phase>,
    pub sound: u8,
    pub clear: bool,
}

pub fn flow(phase: Phase, flags: u32, reason: u32, input: Inputs) -> Flow {
    use Action as A;
    use Phase as P;

    let enabled = flags & ENABLED != 0;
    let mut out = Flow {
        flags,
        reason,
        action: A::None,
        next: None,
        sound: 0,
        clear: false,
    };
    (out.action, out.next) = match phase {
        P::BeginMove => {
            let hover = reason & (LOST | GAIN) != 0;
            if enabled && hover {
                out.flags |= DIRTY;
            }
            if hover && input.sound && !input.anchored {
                out.sound = match (enabled, reason & GAIN != 0) {
                    (true, true) => 4,
                    (true, false) => 8,
                    (false, true) => 32,
                    (false, false) => 64,
                };
                (A::PlaySound, Some(P::AfterHoverSound))
            } else {
                (A::Leave, Some(P::AfterLeave))
            }
        }
        P::AfterHoverSound => (A::Leave, Some(P::AfterLeave)),
        P::AfterLeave if enabled && flags & MOVE_CALLBACK != 0 && input.moving => {
            (A::MoveCallback, None)
        }
        P::AfterLeave => (A::None, None),
        P::BeginButton if enabled => (A::Press, Some(P::AfterPress)),
        P::BeginButton if input.sound && reason & (LBUTTON_DWN | RBUTTON_DWN) != 0 => {
            out.sound = 16;
            (A::PlaySound, Some(P::DisabledClick))
        }
        P::BeginButton | P::DisabledClick => {
            let required = ALLOW_DISABLED_CALLBACK | CLICK_CALLBACK;
            if input.click && flags & required == required {
                out.reason |= DISABLED_CALLBACK;
                (A::ClickCallback, None)
            } else {
                (A::None, None)
            }
        }
        P::AfterPress if input.stop => (A::None, None),
        P::AfterPress if input.invoke && input.click => (A::ClickCallback, Some(P::AfterClick)),
        P::AfterPress | P::AfterClick if input.sound => (A::ButtonSound, Some(P::FinishButton)),
        P::AfterPress | P::AfterClick | P::FinishButton => {
            out.flags |= DIRTY;
            out.clear = reason & LBUTTON_UP != 0;
            (A::FinalWrite, None)
        }
    };
    out
}

pub struct Area {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Release {
    pub flags: u32,
    pub previous: bool,
    pub restore: bool,
}

pub fn release(flags: u32, anchor: Option<bool>, area: Area, x: i16, y: i16) -> Release {
    let mut out = Release {
        flags,
        previous: anchor.is_some(),
        restore: false,
    };
    if let Some(on) = anchor {
        if x < area.left || x > area.right || y < area.top || y > area.bottom {
            out.flags = set_on(flags, on);
            out.restore = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Action::*, Phase::*, *};
    use crate::input::buttons::CLICKED_ON;

    fn step(out: Flow, action: Action, next: Option<Phase>) -> Flow {
        assert_eq!((out.action, out.next), (action, next));
        out
    }

    #[test]
    fn move_order_and_refreshed_flags() {
        let reason = LOST | GAIN;
        let flags = ENABLED | 0x4000;
        let out = step(
            flow(
                BeginMove,
                flags,
                reason,
                Inputs {
                    sound: true,
                    ..Inputs::default()
                },
            ),
            PlaySound,
            Some(AfterHoverSound),
        );
        assert_eq!(
            (out.flags, out.reason, out.sound),
            (flags | DIRTY, reason, 4)
        );
        step(
            flow(AfterHoverSound, 0, reason, Inputs::default()),
            Leave,
            Some(AfterLeave),
        );
        for (flags, action) in [
            (MOVE_CALLBACK, Action::None),
            (ENABLED | MOVE_CALLBACK, MoveCallback),
        ] {
            step(
                flow(
                    AfterLeave,
                    flags,
                    reason,
                    Inputs {
                        moving: true,
                        ..Inputs::default()
                    },
                ),
                action,
                Option::None,
            );
        }
    }

    #[test]
    fn press_order_and_stop_priority() {
        let reason = LBUTTON_DWN | LBUTTON_UP;
        let input = || Inputs {
            sound: true,
            click: true,
            invoke: true,
            ..Inputs::default()
        };
        step(
            flow(BeginButton, ENABLED, reason, input()),
            Press,
            Some(AfterPress),
        );
        step(
            flow(
                AfterPress,
                0,
                reason,
                Inputs {
                    stop: true,
                    ..input()
                },
            ),
            Action::None,
            Option::None,
        );
        step(
            flow(AfterPress, 0, reason, input()),
            ClickCallback,
            Some(AfterClick),
        );
        step(
            flow(AfterClick, CLICKED_ON, reason, input()),
            ButtonSound,
            Some(FinishButton),
        );
        let out = step(
            flow(FinishButton, 0x4000, reason, input()),
            FinalWrite,
            Option::None,
        );
        assert_eq!(
            (out.flags, out.reason, out.sound, out.clear),
            (0x4000 | DIRTY, reason, 0, true)
        );
    }

    #[test]
    fn disabled_sound_then_callback_uses_current_flags() {
        let reason = RBUTTON_DWN | LBUTTON_UP;
        let out = step(
            flow(
                BeginButton,
                0,
                reason,
                Inputs {
                    sound: true,
                    ..Inputs::default()
                },
            ),
            PlaySound,
            Some(DisabledClick),
        );
        assert_eq!((out.sound, out.clear), (16, false));
        let flags = ENABLED | ALLOW_DISABLED_CALLBACK | CLICK_CALLBACK;
        let out = step(
            flow(
                DisabledClick,
                flags,
                reason,
                Inputs {
                    click: true,
                    ..Inputs::default()
                },
            ),
            ClickCallback,
            Option::None,
        );
        assert_eq!(
            (out.flags, out.reason, out.sound, out.clear),
            (flags, reason | DISABLED_CALLBACK, 0, false)
        );
    }

    #[test]
    fn release_bounds_and_flag_preservation() {
        let area = || Area {
            left: i16::MIN,
            top: i16::MIN,
            right: i16::MAX,
            bottom: i16::MAX,
        };
        let flags = ENABLED | CLICKED_ON | 0x4000;
        for p in [i16::MIN, i16::MAX] {
            assert_eq!(
                release(flags, Some(false), area(), p, p),
                Release {
                    flags,
                    previous: true,
                    restore: false
                }
            );
        }
        let inverted = || Area {
            left: i16::MAX,
            right: i16::MIN,
            ..area()
        };
        assert_eq!(
            release(flags, Option::None, inverted(), 0, 0),
            Release {
                flags,
                previous: false,
                restore: false
            }
        );
        assert_eq!(
            release(flags, Some(false), inverted(), 0, 0),
            Release {
                flags: (flags & !CLICKED_ON) | DIRTY,
                previous: true,
                restore: true
            }
        );
        assert_eq!(
            release(flags & !CLICKED_ON, Some(true), inverted(), 0, 0),
            Release {
                flags: flags | DIRTY,
                previous: true,
                restore: true
            }
        );
    }
}
