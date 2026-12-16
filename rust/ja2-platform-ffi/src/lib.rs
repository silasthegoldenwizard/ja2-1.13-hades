//! Wertübergabe ohne Rückrufe. Für Prädikate steht 0 für falsch und 1 für wahr.
//! Für den Einstieg und alle Aktionen ohne Abfrage gilt 2.
#![deny(unsafe_op_in_unsafe_fn)]

#[path = "bink.rs"]
mod bink;
#[path = "fade.rs"]
mod fade;
#[path = "intro.rs"]
mod intro;
#[path = "loading.rs"]
mod loading;
#[path = "menu.rs"]
mod menu;
#[path = "panel.rs"]
mod panel;
#[path = "player.rs"]
mod player;
#[path = "progress.rs"]
mod progress;
#[path = "runtime.rs"]
mod runtime;
#[path = "screen.rs"]
mod screen;
#[path = "smkaudio.rs"]
mod smkaudio;
#[path = "smkplay.rs"]
mod smkplay;
#[path = "splash.rs"]
mod splash;
#[path = "widgets.rs"]
mod widgets;

use ja2_core::platform::{next, PlatformAction};

#[no_mangle]
pub extern "C" fn ja2_platform_step(previous: u8, answer: u8) -> PlatformAction {
    let Some(previous) = PlatformAction::from_id(previous) else {
        return PlatformAction::Invalid;
    };

    let answer = match answer {
        0 => Some(false),
        1 => Some(true),
        2 => None,
        _ => return PlatformAction::Invalid,
    };

    next(previous, answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use PlatformAction::*;

    #[test]
    fn abi_inputs() {
        for (previous, answer, expected) in [
            (Boot, 2, CheckArguments),
            (CheckArguments, 0, Validate),
            (CheckArguments, 1, FailArguments),
            (CheckArguments, 2, Invalid),
            (Boot, 0, Invalid),
            (Boot, 1, Invalid),
            (FailArguments, 2, Invalid),
            (Done, 2, Invalid),
        ] {
            assert_eq!(ja2_platform_step(previous as u8, answer), expected);
        }

        for answer in 3..=u8::MAX {
            assert_eq!(ja2_platform_step(CheckArguments as u8, answer), Invalid);
        }

        for previous in (CreateFrame as u8 + 1)..=u8::MAX {
            for answer in [0, 1, 2] {
                assert_eq!(ja2_platform_step(previous, answer), Invalid);
            }
        }
    }
}
