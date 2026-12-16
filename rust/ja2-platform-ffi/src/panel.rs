//! C++ hält Zeichenflächen und Texte. Die ABI übergibt ausschließlich Zahlen.
use ja2_core::platform::panel::{self, PanelAction};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PanelShades {
    pub normal: u32,
    pub light: u32,
    pub dark: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PanelInput {
    pub end: i32,
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub panel_left: u16,
    pub panel_top: u16,
    pub panel_right: u16,
    pub panel_bottom: u16,
    pub hint: u16,
    pub previous: u8,
    pub panel: u8,
    pub title: u8,
    pub display: u8,
    pub message: u8,
    pub restore: u8,
    pub hints: u8,
    pub border: u8,
    pub offset: u8,
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub spare: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2PanelCommand {
    pub action: PanelAction,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub rgb: u32,
}

const _: [(); 12] = [(); core::mem::size_of::<Ja2PanelShades>()];
const _: [(); 36] = [(); core::mem::size_of::<Ja2PanelInput>()];
const _: [(); 24] = [(); core::mem::size_of::<Ja2PanelCommand>()];

/// C++ ruft diese Funktion nur bei FE_TONEAREST auf.
#[no_mangle]
pub extern "C" fn ja2_platform_panel_shades(red: u8, green: u8, blue: u8) -> Ja2PanelShades {
    let shades = panel::shades(panel::Color { red, green, blue });
    Ja2PanelShades {
        normal: shades.normal,
        light: shades.light,
        dark: shades.dark,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_panel_paint(state: Ja2PanelInput) -> Ja2PanelCommand {
    let command = panel::paint(panel::Input {
        end: state.end,
        bar: panel::Rect {
            left: state.left,
            top: state.top,
            right: state.right,
            bottom: state.bottom,
        },
        panel: panel::Rect {
            left: state.panel_left,
            top: state.panel_top,
            right: state.panel_right,
            bottom: state.panel_bottom,
        },
        hint: state.hint,
        previous: state.previous.into(),
        flags: panel::Flags {
            panel: state.panel != 0,
            title: state.title != 0,
            display: state.display != 0,
            message: state.message != 0,
            restore: state.restore != 0,
            hints: state.hints != 0,
            border: state.border != 0,
        },
        offset: state.offset,
        color: panel::Color {
            red: state.red,
            green: state.green,
            blue: state.blue,
        },
    });
    Ja2PanelCommand {
        action: command.action,
        left: command.rect.left,
        top: command.rect.top,
        right: command.rect.right,
        bottom: command.rect.bottom,
        rgb: command.rgb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noncanonical_flags_and_zero_stop() {
        let state = Ja2PanelInput {
            end: i32::MAX,
            left: 9,
            top: 8,
            right: 7,
            bottom: 6,
            panel_left: 5,
            panel_top: 4,
            panel_right: 3,
            panel_bottom: 2,
            hint: u16::MAX,
            previous: 0,
            panel: 0,
            title: 255,
            display: 255,
            message: 128,
            restore: 0,
            hints: 255,
            border: 255,
            offset: 255,
            red: 255,
            green: 255,
            blue: 255,
            spare: u16::MAX,
        };
        let fields =
            |c: Ja2PanelCommand| (c.action as u32, c.left, c.top, c.right, c.bottom, c.rgb);
        assert_eq!(
            fields(ja2_platform_panel_paint(state)),
            (7, 9, 261, 0, 0, 0)
        );
        assert_eq!(
            fields(ja2_platform_panel_paint(Ja2PanelInput {
                previous: 255,
                ..state
            })),
            (0, 0, 0, 0, 0, 0),
        );
    }
}
