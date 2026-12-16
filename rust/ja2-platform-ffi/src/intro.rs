//! C-ABI für die wertbasierte Start- und Intro-Steuerung.

use ja2_core::platform::intro::{self, BootAction, IntroEvent, IntroFrame, IntroMedia};

#[repr(C)]
pub struct Ja2BootPlan {
    pub action: BootAction,
    pub next: u8,
}

#[no_mangle]
pub extern "C" fn ja2_platform_boot(phase: u8, english: u8, finished: u8) -> Ja2BootPlan {
    let plan = intro::boot_plan(phase, english != 0, finished != 0);
    Ja2BootPlan {
        action: plan.action,
        next: plan.next,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_intro_frame(previous: u8, entry: u8, exit: u8) -> IntroFrame {
    intro::intro_frame(previous, entry != 0, exit != 0)
}

#[no_mangle]
pub extern "C" fn ja2_platform_intro_media(previous: u8, value: i32, mode: i8) -> IntroMedia {
    intro::intro_media(previous, value, mode)
}

#[no_mangle]
pub extern "C" fn ja2_platform_intro_event(event: u16, param: u32, testing: u8) -> IntroEvent {
    intro::intro_event(event, param, testing != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonzero_flags_are_true() {
        let intro = ja2_platform_boot(255, 128, 0);
        assert_eq!((intro.action, intro.next), (BootAction::Intro, 255));
        let header = ja2_platform_boot(255, 128, 2);
        assert_eq!((header.action, header.next), (BootAction::Header, 1));
        assert_eq!(ja2_platform_intro_frame(0, 2, 0), IntroFrame::Enter);
        assert_eq!(ja2_platform_intro_frame(5, 0, 128), IntroFrame::Leave);
        assert_eq!(ja2_platform_intro_event(2, 105, 255), IntroEvent::Redraw);
    }

    #[test]
    fn integer_arguments_keep_their_full_values() {
        assert_eq!(
            ja2_platform_intro_event(2, 0x0001_001b, 1),
            IntroEvent::Ignore
        );
        assert_eq!(ja2_platform_intro_media(0, 0, -1), IntroMedia::Prepare);
        assert_eq!(ja2_platform_intro_media(2, i32::MIN, 0), IntroMedia::Open);
        assert_eq!(ja2_platform_intro_media(255, 0, 1), IntroMedia::Done);
    }
}
