use super::mouse::{Action, Pointer};

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    Unchanged,
    Set,
    Release,
}

pub struct Target {
    pub left: i16,
    pub top: i16,
    pub id: u16,
    pub clicked_id: u16,
    pub clicked: bool,
    pub fast_help: bool,
}

pub struct Plan {
    pub reason: i32,
    pub relative_x: i16,
    pub relative_y: i16,
    pub buttons: u16,
    pub wheel: i16,
    pub allowed: bool,
    pub reset_help: bool,
    pub release_if_enabled: bool,
    pub effect: Effect,
}

pub struct ButtonGates {
    pub allowed: bool,
    pub enabled: bool,
    pub button_flag: bool,
    pub callback: bool,
}

pub struct ButtonDecision {
    pub reason: i32,
    pub effect: Effect,
}

const CLICK_BUTTONS: u16 = 0b11;

pub fn plan(pointer: Pointer, target: Target, action: Action) -> Plan {
    let allowed = !target.clicked || target.clicked_id == target.id;
    let click = action.mask & CLICK_BUTTONS != 0;
    let release = click && action.direction < 0;
    let effect = if allowed && click && action.direction > 0 {
        Effect::Set
    } else if allowed && release {
        Effect::Release
    } else {
        Effect::Unchanged
    };
    let (buttons, wheel) = if allowed {
        (pointer.buttons, pointer.wheel)
    } else {
        (0, 0)
    };

    Plan {
        reason: action.reason,
        relative_x: pointer.x.wrapping_sub(target.left),
        relative_y: pointer.y.wrapping_sub(target.top),
        buttons,
        wheel,
        allowed,
        reset_help: action.mask != 0 && target.fast_help,
        release_if_enabled: !allowed && release,
        effect,
    }
}

pub fn button(gates: ButtonGates, reason: i32, effect: Effect) -> ButtonDecision {
    if gates.allowed && gates.enabled && gates.button_flag && gates.callback {
        ButtonDecision { reason, effect }
    } else {
        ButtonDecision {
            reason: 0,
            effect: Effect::Unchanged,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POINTER: Pointer = Pointer {
        x: i16::MAX,
        y: i16::MIN,
        buttons: 0xa502,
        wheel: -120,
    };

    fn target(clicked: bool, clicked_id: u16, fast_help: bool) -> Target {
        Target {
            left: -1,
            top: 1,
            id: 7,
            clicked_id,
            clicked,
            fast_help,
        }
    }

    fn action(mask: u16, direction: i16) -> Action {
        Action {
            mask,
            direction,
            reason: -37,
            extended: false,
        }
    }

    #[test]
    fn capture_controls_payload_but_not_coordinates_or_help() {
        for (clicked, clicked_id, allowed) in [(false, 8, true), (true, 7, true), (true, 8, false)]
        {
            let result = plan(
                POINTER,
                target(clicked, clicked_id, true),
                action(2, i16::MIN),
            );
            assert_eq!(result.allowed, allowed);
            assert_eq!((result.relative_x, result.relative_y), (i16::MIN, i16::MAX));
            assert_eq!(
                (result.buttons, result.wheel),
                if allowed {
                    (POINTER.buttons, POINTER.wheel)
                } else {
                    (0, 0)
                },
            );
            assert_eq!(result.reason, -37);
            assert!(result.reset_help);
            assert_eq!(result.release_if_enabled, !allowed);
            assert_eq!(
                result.effect,
                if allowed {
                    Effect::Release
                } else {
                    Effect::Unchanged
                },
            );
        }
    }

    #[test]
    fn only_left_and_right_change_capture_and_repeat_does_not() {
        for (mask, is_click) in [
            (0, false),
            (1, true),
            (2, true),
            (4, false),
            (8, false),
            (16, false),
            (17, true),
        ] {
            for direction in [-1, 0, 1] {
                let result = plan(POINTER, target(false, 8, true), action(mask, direction));
                assert_eq!(result.reset_help, mask != 0);
                assert!(!result.release_if_enabled);
                assert_eq!(
                    result.effect,
                    match (is_click, direction) {
                        (true, -1) => Effect::Release,
                        (true, 1) => Effect::Set,
                        _ => Effect::Unchanged,
                    },
                );

                let blocked = plan(POINTER, target(true, 8, false), action(mask, direction));
                assert!(!blocked.reset_help);
                assert_eq!(blocked.release_if_enabled, is_click && direction < 0);
                assert_eq!(blocked.effect, Effect::Unchanged);
            }
        }
    }

    #[test]
    fn button_uses_all_gates_and_does_not_gate_on_reason() {
        for bits in 0u8..16 {
            for reason in [0, -37] {
                let result = button(
                    ButtonGates {
                        allowed: bits & 1 != 0,
                        enabled: bits & 2 != 0,
                        button_flag: bits & 4 != 0,
                        callback: bits & 8 != 0,
                    },
                    reason,
                    Effect::Set,
                );
                if bits == 15 {
                    assert_eq!((result.reason, result.effect), (reason, Effect::Set));
                } else {
                    assert_eq!((result.reason, result.effect), (0, Effect::Unchanged));
                }
            }
        }
    }
}
