#[derive(Debug, PartialEq, Eq)]
pub struct Selection {
    pub row: i32,
    pub page: i32,
    pub redraw: bool,
}

pub fn select(row: i32, count: u32, page: i32) -> Selection {
    let valid = u32::try_from(row).is_ok_and(|index| index < count);
    Selection {
        row: if valid { row } else { -1 },
        page: if valid { 0 } else { page },
        redraw: row != -1,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct State {
    pub page: i32,
    pub clicked: u8,
    pub wait: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Turn {
    pub state: State,
    pub dirty: bool,
}

pub enum Action {
    None,
    Down,
    Up,
}

pub enum Direction {
    Forward,
    Backward,
}

pub fn turn(
    mut state: State,
    last: u8,
    enabled: bool,
    action: Action,
    direction: Direction,
) -> Turn {
    let mut dirty = false;
    if enabled && state.wait != 1 {
        match action {
            Action::Down => state.clicked = 1,
            Action::Up if state.clicked != 0 => {
                state.clicked = 0;
                dirty = true;
                let next = match direction {
                    Direction::Forward if last == 0 => state.page.checked_add(1),
                    Direction::Backward if state.page > 0 => Some(state.page - 1),
                    _ => None,
                };
                if let Some(page) = next {
                    state.page = page;
                    state.wait = 1;
                }
            }
            _ => {}
        }
    }
    Turn { state, dirty }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Buttons {
    ClearPresses,
    Available { previous: bool, next: bool },
}

pub fn buttons(selected: i32, page: i32, last: u8) -> Buttons {
    if selected == -1 {
        Buttons::ClearPresses
    } else {
        Buttons::Available {
            previous: page != 0,
            next: last != 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_resets_and_preserves_page_on_miss() {
        for (row, count, expected) in [
            (-1, 5, (-1, i32::MIN, false)),
            (-2, 5, (-1, i32::MIN, true)),
            (5, 5, (-1, i32::MIN, true)),
            (0, 0, (-1, i32::MIN, true)),
            (i32::MAX, u32::MAX, (i32::MAX, 0, true)),
        ] {
            let result = select(row, count, i32::MIN);
            assert_eq!((result.row, result.page, result.redraw), expected);
        }
    }

    #[test]
    fn release_handles_extreme_pages() {
        for (page, last, direction, expected_page, expected_wait) in [
            (i32::MAX, 0, Direction::Forward, i32::MAX, 7),
            (i32::MAX - 1, 0, Direction::Forward, i32::MAX, 1),
            (i32::MIN, 0, Direction::Forward, i32::MIN + 1, 1),
            (i32::MIN, 0, Direction::Backward, i32::MIN, 7),
            (i32::MAX, 2, Direction::Backward, i32::MAX - 1, 1),
            (0, 0, Direction::Backward, 0, 7),
        ] {
            let result = turn(
                State {
                    page,
                    clicked: 1,
                    wait: 7,
                },
                last,
                true,
                Action::Up,
                direction,
            );
            assert_eq!(
                result,
                Turn {
                    state: State {
                        page: expected_page,
                        clicked: 0,
                        wait: expected_wait
                    },
                    dirty: true,
                }
            );
        }
    }
}
