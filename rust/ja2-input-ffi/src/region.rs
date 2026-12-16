use super::{Ja2InputAction, Ja2InputPointer};
use ja2_core::input::{mouse, region};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2RegionTarget {
    pub left: i16,
    pub top: i16,
    pub id: u16,
    pub clicked_id: u16,
    pub clicked: u8,
    pub fast_help: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2RegionPlan {
    pub reason: i32,
    pub relative_x: i16,
    pub relative_y: i16,
    pub buttons: u16,
    pub wheel: i16,
    pub allowed: u8,
    pub reset_help: u8,
    pub release_if_enabled: u8,
    pub effect: u8,
}

#[repr(C)]
pub struct Ja2RegionButton {
    pub reason: i32,
    pub effect: u32,
}

fn encode_effect(effect: region::Effect) -> u8 {
    match effect {
        region::Effect::Unchanged => 0,
        region::Effect::Set => 1,
        region::Effect::Release => 2,
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_region(
    pointer: Ja2InputPointer,
    target: Ja2RegionTarget,
    action: Ja2InputAction,
) -> Ja2RegionPlan {
    let plan = region::plan(
        mouse::Pointer {
            x: pointer.x,
            y: pointer.y,
            buttons: pointer.buttons,
            wheel: pointer.wheel,
        },
        region::Target {
            left: target.left,
            top: target.top,
            id: target.id,
            clicked_id: target.clicked_id,
            clicked: target.clicked != 0,
            fast_help: target.fast_help != 0,
        },
        mouse::Action {
            mask: action.mask,
            direction: action.direction,
            reason: action.reason,
            extended: action.extended != 0,
        },
    );

    Ja2RegionPlan {
        reason: plan.reason,
        relative_x: plan.relative_x,
        relative_y: plan.relative_y,
        buttons: plan.buttons,
        wheel: plan.wheel,
        allowed: u8::from(plan.allowed),
        reset_help: u8::from(plan.reset_help),
        release_if_enabled: u8::from(plan.release_if_enabled),
        effect: encode_effect(plan.effect),
    }
}

#[no_mangle]
pub extern "C" fn ja2_input_region_button(
    plan: Ja2RegionPlan,
    enabled: u8,
    button_flag: u8,
    callback: u8,
) -> Ja2RegionButton {
    let effect = match plan.effect {
        1 => region::Effect::Set,
        2 => region::Effect::Release,
        _ => region::Effect::Unchanged,
    };
    let decision = region::button(
        region::ButtonGates {
            allowed: plan.allowed != 0,
            enabled: enabled != 0,
            button_flag: button_flag != 0,
            callback: callback != 0,
        },
        plan.reason,
        effect,
    );
    Ja2RegionButton {
        reason: decision.reason,
        effect: u32::from(encode_effect(decision.effect)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2RegionTarget>(), align_of::<Ja2RegionTarget>()),
            (10, 2)
        );
        assert_eq!(
            [
                offset_of!(Ja2RegionTarget, left),
                offset_of!(Ja2RegionTarget, top),
                offset_of!(Ja2RegionTarget, id),
                offset_of!(Ja2RegionTarget, clicked_id),
                offset_of!(Ja2RegionTarget, clicked),
                offset_of!(Ja2RegionTarget, fast_help),
            ],
            [0, 2, 4, 6, 8, 9],
        );

        assert_eq!(
            (size_of::<Ja2RegionPlan>(), align_of::<Ja2RegionPlan>()),
            (16, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2RegionPlan, reason),
                offset_of!(Ja2RegionPlan, relative_x),
                offset_of!(Ja2RegionPlan, relative_y),
                offset_of!(Ja2RegionPlan, buttons),
                offset_of!(Ja2RegionPlan, wheel),
                offset_of!(Ja2RegionPlan, allowed),
                offset_of!(Ja2RegionPlan, reset_help),
                offset_of!(Ja2RegionPlan, release_if_enabled),
                offset_of!(Ja2RegionPlan, effect),
            ],
            [0, 4, 6, 8, 10, 12, 13, 14, 15],
        );

        assert_eq!(
            (size_of::<Ja2RegionButton>(), align_of::<Ja2RegionButton>()),
            (8, 4)
        );
        assert_eq!(
            [
                offset_of!(Ja2RegionButton, reason),
                offset_of!(Ja2RegionButton, effect)
            ],
            [0, 4],
        );
    }

    #[test]
    fn supplied_action_reaches_both_phases() {
        for clicked_id in [8, 9] {
            let plan = ja2_input_region(
                Ja2InputPointer {
                    x: i16::MIN,
                    y: i16::MAX,
                    buttons: 0x8004,
                    wheel: -17,
                },
                Ja2RegionTarget {
                    left: 1,
                    top: -1,
                    id: 8,
                    clicked_id,
                    clicked: 255,
                    fast_help: 2,
                },
                Ja2InputAction {
                    mask: 2,
                    direction: -7,
                    reason: -123,
                    extended: u32::MAX,
                },
            );
            assert_eq!((plan.relative_x, plan.relative_y), (i16::MAX, i16::MIN));
            assert_eq!((plan.reason, plan.reset_help), (-123, 1));

            let button = ja2_input_region_button(plan, 2, 128, 255);
            if clicked_id == 8 {
                assert_eq!((plan.allowed, plan.buttons, plan.wheel), (1, 0x8004, -17));
                assert_eq!((plan.release_if_enabled, plan.effect), (0, 2));
                assert_eq!((button.reason, button.effect), (-123, 2));
            } else {
                assert_eq!((plan.allowed, plan.buttons, plan.wheel), (0, 0, 0));
                assert_eq!((plan.release_if_enabled, plan.effect), (1, 0));
                assert_eq!((button.reason, button.effect), (0, 0));
            }
        }
    }

    #[test]
    fn button_accepts_nonzero_gates_and_handles_every_effect_byte() {
        let mut plan = Ja2RegionPlan {
            reason: i32::MIN,
            relative_x: 0,
            relative_y: 0,
            buttons: 0,
            wheel: 0,
            allowed: 255,
            reset_help: 0,
            release_if_enabled: 0,
            effect: 0,
        };

        for effect in 0..=u8::MAX {
            plan.effect = effect;
            let result = ja2_input_region_button(plan, 2, 128, 255);
            let expected = if effect == 1 || effect == 2 {
                u32::from(effect)
            } else {
                0
            };
            assert_eq!((result.reason, result.effect), (i32::MIN, expected));
        }

        plan.effect = 1;
        for (enabled, button_flag, callback) in [(0, 128, 255), (2, 0, 255), (2, 128, 0)] {
            let result = ja2_input_region_button(plan, enabled, button_flag, callback);
            assert_eq!((result.reason, result.effect), (0, 0));
        }

        plan.reason = 0;
        let result = ja2_input_region_button(plan, 2, 128, 255);
        assert_eq!((result.reason, result.effect), (0, 1));
    }
}
