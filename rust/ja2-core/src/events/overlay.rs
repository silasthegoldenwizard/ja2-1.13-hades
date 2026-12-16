//! Entscheidungen für die Spielerpause und Geometrie der Spieluhr.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseAction {
    Ignore,
    Pause,
    Resume,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PauseDecision {
    pub mode: i32,
    pub action: PauseAction,
    pub redraw: bool,
}

pub fn player_pause(engaged: u8, paused: u8, player: u8, tactical: u8, mode: i32) -> PauseDecision {
    let action = if engaged != 0 {
        PauseAction::Ignore
    } else if paused != 0 && player != 0 {
        PauseAction::Resume
    } else {
        PauseAction::Pause
    };
    let redraw = action == PauseAction::Resume && tactical != 0;
    PauseDecision {
        mode: if redraw && mode == 0 { 1 } else { mode },
        action,
        redraw,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskAction {
    Idle,
    Create,
    Remove,
}

pub fn pause_mask(region: u8, paused: u8, player: u8, created: u8) -> MaskAction {
    // Rohwerte nicht als bool normalisieren.
    if (region == 0 || paused == 0 || player == 0) && created == 1 {
        MaskAction::Remove
    } else if player == 1 && created == 0 {
        MaskAction::Create
    } else {
        MaskAction::Idle
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect<T> {
    pub left: T,
    pub top: T,
    pub right: T,
    pub bottom: T,
}

pub fn clock_rect(x: i16, y: i16) -> Rect<u16> {
    let (x, y) = (i32::from(x), i32::from(y));
    Rect {
        left: (x - 1) as u16,
        top: (y - 1) as u16,
        right: (x + 67) as u16,
        bottom: (y + 15) as u16,
    }
}

pub fn pause_box(
    player: u8,
    paused: u8,
    id: i32,
    width: u16,
    height: u16,
    box_width: u16,
    box_height: u16,
) -> Option<Rect<i16>> {
    if player != 1 || paused != 1 || id == -1 {
        return None;
    }

    fn axis(size: u16, box_size: u16) -> (i16, i16) {
        let box_size = i32::from(box_size);
        let center = (i32::from(size) - box_size) / 2;
        // Erst nach der Rechnung auf 16 Bit kürzen.
        (center as i16, (center + box_size) as i16)
    }

    let (left, right) = axis(width, box_width);
    let (top, bottom) = axis(height, box_height);
    Some(Rect {
        left,
        top,
        right,
        bottom,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_decisions() {
        use PauseAction::*;

        for (engaged, paused, player, tactical, mode, action, redraw, next_mode) in [
            (255, 2, 255, 2, 0, Ignore, false, 0),
            (2, 0, 0, 255, -7, Ignore, false, -7),
            (0, 2, 255, 255, 0, Resume, true, 1),
            (0, 255, 2, 2, -7, Resume, true, -7),
            (0, 255, 2, 0, 0, Resume, false, 0),
            (0, 0, 255, 2, 0, Pause, false, 0),
            (0, 2, 0, 255, -7, Pause, false, -7),
        ] {
            assert_eq!(
                player_pause(engaged, paused, player, tactical, mode),
                PauseDecision {
                    mode: next_mode,
                    action,
                    redraw
                },
            );
        }
    }

    #[test]
    fn mask_decisions() {
        use MaskAction::*;

        assert_eq!(pause_mask(0, 0, 1, 0), Create);
        assert_eq!(pause_mask(0, 0, 1, 1), Remove);
        assert_eq!(pause_mask(255, 0, 2, 1), Remove);
        assert_eq!(pause_mask(2, 255, 0, 1), Remove);
        assert_eq!(pause_mask(2, 255, 2, 1), Idle);
        assert_eq!(pause_mask(0, 0, 255, 0), Idle);
        assert_eq!(pause_mask(0, 0, 1, 2), Idle);
        assert_eq!(pause_mask(0, 0, 1, 255), Idle);
    }

    #[test]
    fn clock_extremes() {
        assert_eq!(
            clock_rect(i16::MIN, i16::MAX),
            Rect {
                left: 32767,
                top: 32766,
                right: 32835,
                bottom: 32782
            },
        );
        assert_eq!(
            clock_rect(i16::MAX, i16::MIN),
            Rect {
                left: 32766,
                top: 32767,
                right: 32834,
                bottom: 32783
            },
        );
    }

    #[test]
    fn box_visibility_and_coordinates() {
        for (player, paused, id) in [(2, 1, 0), (1, 255, 0), (1, 1, -1)] {
            assert_eq!(pause_box(player, paused, id, 2, 0, 5, 1), None);
        }
        assert_eq!(
            pause_box(1, 1, -2, 2, 0, 5, 1),
            Some(Rect {
                left: -1,
                top: 0,
                right: 4,
                bottom: 1
            }),
        );
        assert_eq!(
            pause_box(1, 1, i32::MIN, u16::MAX, 0, u16::MAX - 1, u16::MAX),
            Some(Rect {
                left: 0,
                top: -32767,
                right: -2,
                bottom: i16::MIN
            }),
        );
    }
}
