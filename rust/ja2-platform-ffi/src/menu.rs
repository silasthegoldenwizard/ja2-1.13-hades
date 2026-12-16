//! Der Adapter führt die übergebenen Menübefehle aus.

use ja2_core::platform::menu::{self, MenuChoice, MenuFrame, MenuKey, MenuService};

#[repr(C)]
pub struct Ja2MenuButton {
    pub choice: i8,
    pub release: u8,
    pub press: u8,
    pub redraws: u8,
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_frame(
    previous: u8,
    now: u32,
    started: u32,
    fade: u32,
    flags: u8,
) -> MenuFrame {
    menu::frame(previous, now, started, fade, flags)
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_key(event: u16, param: u32) -> MenuKey {
    menu::key(event, param)
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_button(id: u32, flags: u32, reason: i32) -> Ja2MenuButton {
    let button = menu::button(id, flags, reason);
    Ja2MenuButton {
        choice: button.choice,
        release: u8::from(button.release),
        press: u8::from(button.press),
        redraws: button.redraws,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_choice(
    previous: u8,
    choice: i8,
    network: u8,
    alt: u8,
) -> MenuChoice {
    menu::choice(previous, choice, network != 0, alt != 0)
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_style(previous: u8, expansion: u8) -> MenuService {
    menu::style(previous, expansion != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_uses_signed_choice_and_byte_signals() {
        let button = ja2_platform_menu_button(0x1ff, 1, -1);
        assert_eq!(
            (button.choice, button.release, button.press, button.redraws),
            (-1, 1, 1, 2)
        );
    }

    #[test]
    fn nonzero_bytes_enable_options() {
        assert_eq!(
            ja2_platform_menu_choice(3, -1, 128, 2),
            MenuChoice::ResetLoad
        );
        assert_eq!(ja2_platform_menu_choice(6, -1, 0, 2), MenuChoice::AltLoad);
        assert_eq!(ja2_platform_menu_style(16, 128), MenuService::Expansion);
    }
}
