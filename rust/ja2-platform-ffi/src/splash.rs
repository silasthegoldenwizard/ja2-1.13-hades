//! ABI für die Startbilder ohne Grafikzeiger und Dateinamen.

use ja2_core::platform::splash::{logo, splash, LogoAction, SplashAction};

#[repr(C)]
pub struct Ja2SplashPlan {
    pub action: SplashAction,
    pub repeats: u16,
}

#[repr(C)]
pub struct Ja2LogoPlan {
    pub action: LogoAction,
    pub x: i32,
    pub y: i32,
}

#[no_mangle]
pub extern "C" fn ja2_platform_splash(
    previous: u16,
    english: u8,
    testing: u8,
    loaded: u8,
) -> Ja2SplashPlan {
    let (action, repeats) = splash(previous.into(), english != 0, testing != 0, loaded != 0);
    Ja2SplashPlan { action, repeats }
}

#[no_mangle]
pub extern "C" fn ja2_platform_logo(
    previous: u32,
    loaded: u8,
    width: u16,
    height: u16,
) -> Ja2LogoPlan {
    let (action, x, y) = logo(previous.into(), loaded != 0, (width, height));
    Ja2LogoPlan { action, x, y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_inputs() {
        let clear = ja2_platform_splash(0, 2, 255, 0);
        assert_eq!((clear.action, clear.repeats), (SplashAction::Clear, 0));

        let wait = ja2_platform_splash(2, 0, 0, 255);
        assert_eq!((wait.action, wait.repeats), (SplashAction::Wait, 900));

        let draw = ja2_platform_logo(2, 128, 0, u16::MAX);
        assert_eq!(
            (draw.action, draw.x, draw.y),
            (LogoAction::Draw, -320, 32_527)
        );

        let done = ja2_platform_logo(u32::MAX, 255, u16::MAX, u16::MAX);
        assert_eq!((done.action, done.x, done.y), (LogoAction::Done, 0, 0));
    }
}
