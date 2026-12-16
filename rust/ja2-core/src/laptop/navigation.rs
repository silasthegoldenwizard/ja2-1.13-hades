#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Home = 11,
    Members = 12,
    Faces = 13,
    Sort = 14,
    Archives = 16,
    Policies = 17,
    History = 18,
    Links = 19,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Consume,
    Assign(Mode),
    Redraw,
    Forward,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Route {
    pub action: Action,
    pub start: u8,
}

const HOME: u8 = Mode::Home as u8;
const SORT: u8 = Mode::Sort as u8;
const FACES: u8 = Mode::Faces as u8;
const PAGE_SIZE: u8 = 40;
const THIRD_PAGE: u8 = 2 * PAGE_SIZE;
const ENTER: u32 = 13;
const BACKSPACE: u32 = 8;
const LEFT: u32 = 250;
const RIGHT: u32 = 251;
const A: u32 = b'a' as u32;
const D: u32 = b'd' as u32;
const E: u32 = b'e' as u32;
const F: u32 = b'f' as u32;
const H: u32 = b'h' as u32;
const L: u32 = b'l' as u32;
const M: u32 = b'm' as u32;
const P: u32 = b'p' as u32;
const Q: u32 = b'q' as u32;

pub fn aim_key(page: u8, key: u32, first: u8, count: u8, start: u8) -> Route {
    use Action::{Assign, Consume, Forward, Redraw};

    let (action, start) = match (page, key) {
        (HOME, H) => (Assign(Mode::History), start),
        (HOME, L) => (Assign(Mode::Links), start),
        (HOME, P) => (Assign(Mode::Policies), start),
        (HOME, ENTER | E | M) if first == 0 => (Assign(Mode::Sort), start),
        (HOME, ENTER | E | M) => (Consume, start),
        (SORT, BACKSPACE | Q) => (Assign(Mode::Home), start),
        (SORT, A) => (Assign(Mode::Archives), start),
        (SORT, F) | (FACES, ENTER | E) => (Assign(Mode::Members), start),
        (SORT, ENTER | E | M) => (Assign(Mode::Faces), start),
        (FACES, BACKSPACE | Q) => (Assign(Mode::Sort), start),
        (FACES, LEFT | A) if count > PAGE_SIZE => (Redraw, previous(count, start)),
        (FACES, RIGHT | D) if count > PAGE_SIZE => (Redraw, next(count, start)),
        (FACES, LEFT | A | RIGHT | D) => (Consume, start),
        _ => (Forward, start),
    };
    Route { action, start }
}

pub fn next(count: u8, start: u8) -> u8 {
    match start {
        0 => PAGE_SIZE,
        PAGE_SIZE if count > THIRD_PAGE => THIRD_PAGE,
        _ => 0,
    }
}

fn previous(count: u8, start: u8) -> u8 {
    match start {
        PAGE_SIZE => 0,
        0 if count > THIRD_PAGE => THIRD_PAGE,
        _ => PAGE_SIZE,
    }
}

pub fn page_label(count: u8, start: u8) -> u8 {
    if (count <= PAGE_SIZE && start >= PAGE_SIZE) || (count <= THIRD_PAGE && start >= THIRD_PAGE) {
        return u8::MAX;
    }
    let base = if count > THIRD_PAGE {
        2
    } else if count > PAGE_SIZE {
        0
    } else {
        5
    };
    let index = base + start / PAGE_SIZE;
    if index < 6 {
        index
    } else {
        u8::MAX
    }
}

pub fn face(reason: i32, has_face: bool, start: u8, slot: u8) -> Route {
    let (action, start) = if reason & 1 != 0 {
        (Action::Consume, start)
    } else if has_face && reason & 8 != 0 {
        (Action::Assign(Mode::Members), start.wrapping_add(slot))
    } else if reason & 32 != 0 {
        (Action::Assign(Mode::Sort), start)
    } else {
        (Action::Consume, start)
    };
    Route { action, start }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_aliases_and_full_width() {
        for key in [ENTER, E, M] {
            assert_eq!(
                aim_key(HOME, key, 0, 0, 9).action,
                Action::Assign(Mode::Sort)
            );
            assert_eq!(aim_key(HOME, key, 1, 0, 9).action, Action::Consume);
            assert_eq!(
                aim_key(SORT, key, 1, 0, 9).action,
                Action::Assign(Mode::Faces)
            );
        }
        assert_eq!(
            aim_key(HOME, H | (1 << 24), 0, 0, 9).action,
            Action::Forward
        );
        assert_eq!(aim_key(255, ENTER, 0, 0, 9).action, Action::Forward);
    }

    #[test]
    fn page_boundaries() {
        assert_eq!(next(40, 0), 40);
        assert_eq!(next(41, 40), 0);
        assert_eq!(next(80, 40), 0);
        assert_eq!(next(81, 40), 80);
        assert_eq!(next(255, 80), 0);
        for key in [LEFT, A] {
            assert_eq!(aim_key(FACES, key, 0, 40, 0).action, Action::Consume);
            assert_eq!(aim_key(FACES, key, 0, 41, 0).start, 40);
            assert_eq!(aim_key(FACES, key, 0, 80, 0).start, 40);
            assert_eq!(aim_key(FACES, key, 0, 81, 0).start, 80);
        }
        for key in [RIGHT, D] {
            assert_eq!(
                aim_key(FACES, key, 0, 255, 80),
                Route {
                    action: Action::Redraw,
                    start: 0
                }
            );
        }
        for (count, start, label) in [
            (40, 39, 5),
            (40, 40, 255),
            (41, 79, 1),
            (80, 80, 255),
            (81, 80, 4),
            (255, 159, 5),
            (255, 160, 255),
        ] {
            assert_eq!(page_label(count, start), label);
        }
    }

    #[test]
    fn mouse_priority_and_wrap() {
        assert_eq!(
            face(41, true, 250, 10),
            Route {
                action: Action::Consume,
                start: 250
            }
        );
        assert_eq!(
            face(40, true, 250, 10),
            Route {
                action: Action::Assign(Mode::Members),
                start: 4
            }
        );
        assert_eq!(
            face(40, false, 250, 10),
            Route {
                action: Action::Assign(Mode::Sort),
                start: 250
            }
        );
        assert_eq!(
            face(8, false, 250, 10),
            Route {
                action: Action::Consume,
                start: 250
            }
        );
    }
}
