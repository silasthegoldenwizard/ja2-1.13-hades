use ja2_core::laptop::reader;

#[repr(C)]
pub struct Ja2ReaderSelection {
    pub row: i32,
    pub page: i32,
    pub redraw: u32,
}

#[repr(C)]
pub struct Ja2ReaderTurn {
    pub page: i32,
    pub clicked: u8,
    pub wait: u8,
    pub dirty: u8,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_reader_select(row: i32, count: u32, page: i32) -> Ja2ReaderSelection {
    let result = reader::select(row, count, page);
    Ja2ReaderSelection {
        row: result.row,
        page: result.page,
        redraw: u32::from(result.redraw),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_reader_turn(
    page: i32,
    clicked: u8,
    wait: u8,
    last: u8,
    enabled: u8,
    action: u8,
    forward: u8,
) -> Ja2ReaderTurn {
    let action = match action & 3 {
        1 | 3 => reader::Action::Down,
        2 => reader::Action::Up,
        _ => reader::Action::None,
    };
    let direction = if forward == 0 {
        reader::Direction::Backward
    } else {
        reader::Direction::Forward
    };
    let result = reader::turn(
        reader::State {
            page,
            clicked,
            wait,
        },
        last,
        enabled != 0,
        action,
        direction,
    );
    Ja2ReaderTurn {
        page: result.state.page,
        clicked: result.state.clicked,
        wait: result.state.wait,
        dirty: u8::from(result.dirty),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_reader_buttons(selected: i32, page: i32, last: u8) -> u8 {
    match reader::buttons(selected, page, last) {
        reader::Buttons::ClearPresses => 4,
        reader::Buttons::Available { previous, next } => u8::from(previous) | (u8::from(next) << 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(result: Ja2ReaderTurn) -> (i32, u8, u8, u8) {
        (result.page, result.clicked, result.wait, result.dirty)
    }

    #[test]
    fn down_wins_and_unknown_bits_are_ignored() {
        assert_eq!(
            fields(ja2_laptop_reader_turn(8, 0, 2, 0, 2, 0x83, 2)),
            (8, 1, 2, 0)
        );
        assert_eq!(
            fields(ja2_laptop_reader_turn(8, 1, 2, 0, 2, 0x82, 2)),
            (9, 0, 1, 1)
        );
    }

    #[test]
    fn ignores_disabled_waiting_and_absent_actions() {
        for (clicked, wait, enabled, action) in [
            (1, 2, 0, 2),
            (1, 1, 2, 2),
            (0, 1, 2, 1),
            (1, 2, 2, 0),
            (1, 2, 2, 0x80),
            (0, 2, 2, 2),
        ] {
            assert_eq!(
                fields(ja2_laptop_reader_turn(
                    8, clicked, wait, 0, enabled, action, 1
                )),
                (8, clicked, wait, 0)
            );
        }
    }

    #[test]
    fn buttons_and_turn_distinguish_noncanonical_last() {
        assert_eq!(ja2_laptop_reader_buttons(-1, i32::MIN, 2), 4);
        assert_eq!(ja2_laptop_reader_buttons(-2, i32::MIN, 2), 3);
        assert_eq!(ja2_laptop_reader_buttons(0, i32::MAX, 1), 1);
        assert_eq!(ja2_laptop_reader_buttons(0, 0, 0), 2);
        assert_eq!(ja2_laptop_reader_buttons(0, 0, 1), 0);
        assert_eq!(
            fields(ja2_laptop_reader_turn(8, 1, 7, 2, 1, 2, 1)),
            (8, 0, 7, 1)
        );
    }
}
