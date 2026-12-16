//! Regeln für die Bedienelemente des Postfachs.

const INIT: i32 = 1;
const MOVE: i32 = 2;
const L_DOWN: i32 = 4;
const L_UP: i32 = 8;
const R_DOWN: i32 = 16;
const R_UP: i32 = 32;
const LOST: i32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortAction {
    pub key: u8,
    /// `None` lässt die Sortierrichtung unverändert.
    pub upward: Option<bool>,
    /// Setzt `initial` vor dem Listenaufbau auf `false`.
    pub early: bool,
}

/// Wertet einen Klick auf eine Sortierspalte aus.
pub fn sort(key: u8, upward: bool, reason: i32) -> SortAction {
    if key > 3 || reason & INIT != 0 || reason & L_UP == 0 {
        return SortAction {
            key: 255,
            upward: None,
            early: false,
        };
    }
    SortAction {
        key,
        upward: (key != 3).then_some(!upward),
        early: matches!(key, 0 | 2),
    }
}

/// Aktion für ein Zeigerereignis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerAction {
    Ignore = 0,
    Open = 1,
    RequestDelete = 2,
    SetHovered = 3,
    ClearHovered = 4,
    Close = 5,
}

/// Wertet ein Zeigerereignis für den angegebenen Bereich aus.
pub fn pointer(kind: u8, reason: i32, display: bool) -> PointerAction {
    use PointerAction::{ClearHovered, Close, Ignore, Open, RequestDelete, SetHovered};

    if reason & INIT != 0 {
        return Ignore;
    }
    let left_up = reason & L_UP != 0;
    let right_up = reason & R_UP != 0;
    match (kind, display) {
        (0, false) if left_up => Open,
        (0, false) if right_up => RequestDelete,
        (1, false) if reason == MOVE => SetHovered,
        (1, false) if reason == LOST => ClearHovered,
        (2, _) if left_up => Close,
        (2, _) if right_up => RequestDelete,
        (3, _) if left_up => RequestDelete,
        _ => Ignore,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MailPress {
    /// `None` lässt den Druckzustand unverändert.
    pub pressed: Option<bool>,
    pub fire: bool,
}

/// Drücken hat bei gleichzeitiger Freigabe Vorrang.
pub fn button(policy: u8, enabled: bool, pressed: bool, reason: i32) -> MailPress {
    if enabled && policy <= 2 {
        let (down, up) = if policy == 1 {
            (L_DOWN | R_DOWN, L_UP | R_UP)
        } else {
            (L_DOWN, L_UP)
        };
        if reason & down != 0 {
            return MailPress {
                pressed: Some(true),
                fire: false,
            };
        }
        if reason & up != 0 {
            return MailPress {
                pressed: Some(false),
                fire: pressed || policy == 2,
            };
        }
    }
    MailPress {
        pressed: None,
        fire: false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MailTurn {
    pub page: i32,
    pub repaint: bool,
}

/// Berechnet den Seitenwechsel nach einer ausgelösten Aktion.
pub fn page(page: i32, total: i32, last: bool, forward: bool) -> MailTurn {
    if !forward {
        return MailTurn {
            page: if page > 0 { page - 1 } else { page },
            repaint: true,
        };
    }
    let end = i64::from(total) - 1;
    let current = i64::from(page);
    if end <= current {
        return MailTurn {
            page,
            repaint: false,
        };
    }
    // Die Schranke stellt sicher, dass auch page + 1 in i32 passt.
    let page = if !last && end > current + 1 {
        page + 1
    } else {
        page
    };
    MailTurn {
        page,
        repaint: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_events() {
        assert_eq!(pointer(0, L_UP | R_UP, false), PointerAction::Open);
        assert_eq!(pointer(2, INIT | L_UP, true), PointerAction::Ignore);
        assert_eq!(pointer(1, MOVE | LOST, false), PointerAction::Ignore);
        assert_eq!(pointer(1, MOVE, false), PointerAction::SetHovered);
        assert_eq!(pointer(1, LOST, false), PointerAction::ClearHovered);
    }

    #[test]
    fn press_and_release() {
        let down = button(1, true, false, INIT | R_DOWN | L_UP);
        assert_eq!(
            down,
            MailPress {
                pressed: Some(true),
                fire: false
            }
        );
        assert_eq!(
            button(1, true, down.pressed == Some(true), R_UP),
            MailPress {
                pressed: Some(false),
                fire: true
            },
        );
        assert_eq!(
            button(0, true, false, L_UP),
            MailPress {
                pressed: Some(false),
                fire: false
            }
        );
        assert_eq!(
            button(2, true, false, L_UP),
            MailPress {
                pressed: Some(false),
                fire: true
            }
        );
    }
}
