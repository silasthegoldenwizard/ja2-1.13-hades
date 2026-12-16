use ja2_core::platform::screen::{self, FrameFlags, ScreenAction};

#[repr(C)]
pub struct Ja2ScreenStep {
    pub action: ScreenAction,
    pub error: u8,
    pub message: u8,
    pub chat: u8,
}

impl Ja2ScreenStep {
    fn without_writes(action: ScreenAction) -> Self {
        Self {
            action,
            error: 0,
            message: 0,
            chat: 0,
        }
    }
}

/// Entscheidet anhand der übergebenen Werte ohne Zugriff auf globale Zustände.
/// Nach Rückrufen liefert der Aufrufer die für den nächsten Schritt frischen Werte.
#[no_mangle]
pub extern "C" fn ja2_platform_screen(
    phase: u8,
    first: u32,
    second: u32,
    flags: u8,
) -> Ja2ScreenStep {
    let action = match (phase, flags) {
        (0, bits) if bits & !0b111 == 0 => {
            let plan = screen::plan_frame(
                first,
                second,
                FrameFlags {
                    error: bits & 1 != 0,
                    message: bits & 2 != 0,
                    chat: bits & 4 != 0,
                },
            );
            return Ja2ScreenStep {
                action: plan.action,
                error: u8::from(plan.writes.error),
                message: u8::from(plan.writes.message),
                chat: u8::from(plan.writes.chat),
            };
        }
        (1, 0) => screen::pending_notification(first, second),
        (2, 0) => screen::handler_notification(first, second),
        (3, 0) => screen::transition_help(first, second),
        (4, 0) => screen::transition_rain(first, second),
        (5, 0) => screen::transition_steady(first, second),
        _ => ScreenAction::Invalid,
    };
    Ja2ScreenStep::without_writes(action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    fn check(step: Ja2ScreenStep, action: ScreenAction, writes: [u8; 3]) {
        assert_eq!(step.action, action);
        assert_eq!([step.error, step.message, step.chat], writes);
    }

    #[test]
    fn abi_layout_and_action_codes() {
        assert_eq!(size_of::<ScreenAction>(), 1);
        assert_eq!(size_of::<Ja2ScreenStep>(), 4);
        assert_eq!(align_of::<Ja2ScreenStep>(), 1);
        assert_eq!(offset_of!(Ja2ScreenStep, action), 0);
        assert_eq!(offset_of!(Ja2ScreenStep, error), 1);
        assert_eq!(offset_of!(Ja2ScreenStep, message), 2);
        assert_eq!(offset_of!(Ja2ScreenStep, chat), 3);

        for (code, action) in [
            ScreenAction::Invalid,
            ScreenAction::Dispatch,
            ScreenAction::Pending,
            ScreenAction::EndMap,
            ScreenAction::ExitLaptop,
            ScreenAction::Keep,
            ScreenAction::Notify,
            ScreenAction::ResetHelp,
            ScreenAction::StopRain,
            ScreenAction::StartSteady,
            ScreenAction::StopSteadyAndFire,
            ScreenAction::StopFire,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(action as usize, code);
        }
    }

    #[test]
    fn phase_zero_decodes_all_valid_flag_combinations() {
        for flags in 0..=7 {
            let action = match flags {
                0 => ScreenAction::Dispatch,
                2 | 4 | 6 => ScreenAction::ExitLaptop,
                1 => ScreenAction::Dispatch,
                _ => ScreenAction::Pending,
            };
            check(
                ja2_platform_screen(0, 10, 65_535, flags),
                action,
                [flags & 1, (flags >> 1) & 1, (flags >> 2) & 1],
            );
        }

        check(
            ja2_platform_screen(0, 9, 5, 0),
            ScreenAction::EndMap,
            [0; 3],
        );
        check(
            ja2_platform_screen(0, 9, 5, 2),
            ScreenAction::Pending,
            [0, 1, 0],
        );
        check(
            ja2_platform_screen(0, 10, 3, 1),
            ScreenAction::Pending,
            [1, 0, 0],
        );
    }

    #[test]
    fn later_phases_use_fresh_values_and_never_request_flag_writes() {
        for (phase, first, second, expected) in [
            (1, 9, 65_535, ScreenAction::Notify),
            (1, 65_535, 65_535, ScreenAction::Keep),
            (2, u32::MAX, u32::MAX, ScreenAction::Keep),
            (2, 5, 10, ScreenAction::Notify),
            (3, 9, 5, ScreenAction::ResetHelp),
            (3, 28, 5, ScreenAction::Keep),
            (3, 5, 28, ScreenAction::Keep),
            (4, 9, 65_535, ScreenAction::StopRain),
            (4, 9, u32::MAX, ScreenAction::Keep),
            (4, 5, 9, ScreenAction::Keep),
            (5, 5, u32::MAX, ScreenAction::StartSteady),
            (5, 28, 0, ScreenAction::StopSteadyAndFire),
            (5, 28, u32::MAX, ScreenAction::StopFire),
            (5, 14, 0, ScreenAction::Keep),
        ] {
            check(
                ja2_platform_screen(phase, first, second, 0),
                expected,
                [0; 3],
            );
        }
    }

    #[test]
    fn invalid_inputs_never_request_writes() {
        for phase in u8::MIN..=u8::MAX {
            for flags in u8::MIN..=u8::MAX {
                let valid = match phase {
                    0 => flags <= 7,
                    1..=5 => flags == 0,
                    _ => false,
                };
                if !valid {
                    check(
                        ja2_platform_screen(phase, 9, 10, flags),
                        ScreenAction::Invalid,
                        [0; 3],
                    );
                }
            }
        }
    }
}
