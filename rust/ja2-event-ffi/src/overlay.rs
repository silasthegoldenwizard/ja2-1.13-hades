use ja2_core::events::overlay;

#[repr(C)]
pub struct Ja2EventPlayerPause {
    pub mode: i32,
    pub action: u8,
    pub redraw: u8,
    pub reserved: u16,
}

#[repr(C)]
pub struct Ja2EventClockRect {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
}

#[repr(C)]
pub struct Ja2EventPauseBox {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub draw: u8,
    pub reserved: u8,
}

// Seiteneffekte führt der Host aus.
#[no_mangle]
pub extern "C" fn ja2_event_player_pause(
    engaged: u8,
    paused: u8,
    player: u8,
    tactical: u8,
    mode: i32,
) -> Ja2EventPlayerPause {
    let decision = overlay::player_pause(engaged, paused, player, tactical, mode);
    Ja2EventPlayerPause {
        mode: decision.mode,
        action: match decision.action {
            overlay::PauseAction::Ignore => 0,
            overlay::PauseAction::Pause => 1,
            overlay::PauseAction::Resume => 2,
        },
        redraw: u8::from(decision.redraw),
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_pause_mask(region: u8, paused: u8, player: u8, created: u8) -> u8 {
    match overlay::pause_mask(region, paused, player, created) {
        overlay::MaskAction::Idle => 0,
        overlay::MaskAction::Create => 1,
        overlay::MaskAction::Remove => 2,
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_clock_rect(x: i16, y: i16) -> Ja2EventClockRect {
    let overlay::Rect {
        left,
        top,
        right,
        bottom,
    } = overlay::clock_rect(x, y);
    Ja2EventClockRect {
        left,
        top,
        right,
        bottom,
    }
}

#[no_mangle]
pub extern "C" fn ja2_event_pause_box(
    player: u8,
    paused: u8,
    id: i32,
    width: u16,
    height: u16,
    box_width: u16,
    box_height: u16,
) -> Ja2EventPauseBox {
    match overlay::pause_box(player, paused, id, width, height, box_width, box_height) {
        Some(overlay::Rect {
            left,
            top,
            right,
            bottom,
        }) => Ja2EventPauseBox {
            left,
            top,
            right,
            bottom,
            draw: 1,
            reserved: 0,
        },
        None => Ja2EventPauseBox {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
            draw: 0,
            reserved: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    #[test]
    fn abi_layout() {
        type P = Ja2EventPlayerPause;
        type R = Ja2EventClockRect;
        type B = Ja2EventPauseBox;

        assert_eq!((size_of::<P>(), align_of::<P>()), (8, 4));
        assert_eq!(
            [
                offset_of!(P, mode),
                offset_of!(P, action),
                offset_of!(P, redraw),
                offset_of!(P, reserved)
            ],
            [0, 4, 5, 6],
        );
        assert_eq!((size_of::<R>(), align_of::<R>()), (8, 2));
        assert_eq!(
            [
                offset_of!(R, left),
                offset_of!(R, top),
                offset_of!(R, right),
                offset_of!(R, bottom)
            ],
            [0, 2, 4, 6],
        );
        assert_eq!((size_of::<B>(), align_of::<B>()), (10, 2));
        assert_eq!(
            [
                offset_of!(B, left),
                offset_of!(B, top),
                offset_of!(B, right),
                offset_of!(B, bottom),
                offset_of!(B, draw),
                offset_of!(B, reserved),
            ],
            [0, 2, 4, 6, 8, 9],
        );
    }

    #[test]
    fn abi_values() {
        let p = ja2_event_player_pause(0, 2, 255, 2, 0);
        assert_eq!((p.mode, p.action, p.redraw, p.reserved), (1, 2, 1, 0));
        assert_eq!(ja2_event_pause_mask(0, 0, 1, 0), 1);
        assert_eq!(ja2_event_pause_mask(0, 0, 1, 1), 2);

        let b = ja2_event_pause_box(1, 255, -2, 2, 0, 5, 1);
        assert_eq!(
            (b.left, b.top, b.right, b.bottom, b.draw, b.reserved),
            (0, 0, 0, 0, 0, 0)
        );
        let b = ja2_event_pause_box(1, 1, -2, 2, 0, 5, 1);
        assert_eq!(
            (b.left, b.top, b.right, b.bottom, b.draw, b.reserved),
            (-1, 0, 4, 1, 1, 0)
        );
    }
}
