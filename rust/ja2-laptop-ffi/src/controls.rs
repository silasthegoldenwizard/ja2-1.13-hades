//! C-ABI für die zustandsfreien Mail-Regeln.

use ja2_core::laptop::controls;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2SortAction {
    pub key: u8,
    pub upward: u8,
    pub early: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2MailPress {
    pub pressed: u8,
    pub fire: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2MailTurn {
    pub page: i32,
    pub repaint: u8,
}

/// Liefert die Sortieraktion.
#[no_mangle]
pub extern "C" fn ja2_laptop_controls_sort(key: u8, upward: u8, reason: i32) -> Ja2SortAction {
    let action = controls::sort(key, upward != 0, reason);
    Ja2SortAction {
        key: action.key,
        upward: action.upward.map_or(upward, u8::from),
        early: u8::from(action.early),
    }
}

/// Liefert den numerischen Code der Zeigeraktion.
#[no_mangle]
pub extern "C" fn ja2_laptop_controls_pointer(kind: u8, reason: i32, display: u8) -> u8 {
    controls::pointer(kind, reason, display != 0) as u8
}

/// Liefert den neuen Druckzustand und das Auslösesignal.
#[no_mangle]
pub extern "C" fn ja2_laptop_controls_button(
    policy: u8,
    enabled: u8,
    pressed: u8,
    reason: i32,
) -> Ja2MailPress {
    let action = controls::button(policy, enabled != 0, pressed != 0, reason);
    Ja2MailPress {
        pressed: action.pressed.map_or(pressed, u8::from),
        fire: u8::from(action.fire),
    }
}

/// Liefert die Seite und das Signal zum Neuzeichnen.
#[no_mangle]
pub extern "C" fn ja2_laptop_controls_page(
    page: i32,
    total: i32,
    last: u8,
    forward: u8,
) -> Ja2MailTurn {
    let turn = controls::page(page, total, last != 0, forward != 0);
    Ja2MailTurn {
        page: turn.page,
        repaint: u8::from(turn.repaint),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_actions() {
        let sort: extern "C" fn(u8, u8, i32) -> Ja2SortAction = ja2_laptop_controls_sort;
        assert_eq!(
            sort(2, 7, 8),
            Ja2SortAction {
                key: 2,
                upward: 0,
                early: 1
            }
        );
        assert_eq!(
            sort(2, 7, 9),
            Ja2SortAction {
                key: 255,
                upward: 7,
                early: 0
            }
        );
        assert_eq!(
            sort(3, 7, 8),
            Ja2SortAction {
                key: 3,
                upward: 7,
                early: 0
            }
        );
        assert_eq!(ja2_laptop_controls_pointer(2, 40, 2), 5);
        assert_eq!(
            ja2_laptop_controls_button(1, 2, 7, 32),
            Ja2MailPress {
                pressed: 0,
                fire: 1
            }
        );
        assert_eq!(
            ja2_laptop_controls_button(3, 2, 7, 8),
            Ja2MailPress {
                pressed: 7,
                fire: 0
            }
        );
    }

    #[test]
    fn abi_page_limits() {
        let page = ja2_laptop_controls_page;
        let (min, max) = (i32::MIN, i32::MAX);
        assert_eq!(
            page(min, min, 0, 2),
            Ja2MailTurn {
                page: min,
                repaint: 0
            }
        );
        assert_eq!(
            page(min, max, 0, 0),
            Ja2MailTurn {
                page: min,
                repaint: 1
            }
        );
        assert_eq!(
            page(max, max, 0, 1),
            Ja2MailTurn {
                page: max,
                repaint: 0
            }
        );
        assert_eq!(
            page(max - 3, max, 0, 1),
            Ja2MailTurn {
                page: max - 2,
                repaint: 1
            }
        );
        assert_eq!(
            page(max - 2, max, 0, 1),
            Ja2MailTurn {
                page: max - 2,
                repaint: 1
            }
        );
        assert_eq!(
            page(max - 3, max, 2, 1),
            Ja2MailTurn {
                page: max - 3,
                repaint: 1
            }
        );
        assert_eq!(
            page(max, min, 0, 0),
            Ja2MailTurn {
                page: max - 1,
                repaint: 1
            }
        );
    }
}
