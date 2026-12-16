pub const IN_AREA: u32 = 1;
pub const SET_CURSOR: u32 = 2;
pub const MOVE_CALLBACK: u32 = 4;
pub const ENABLED: u32 = 0x40;
pub const ALLOW_DISABLED_FASTHELP: u32 = 0x800;
pub const NO_CURSOR: u16 = 65534;

pub struct Candidate {
    pub flags: u32,
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub cursor: u16,
}

impl Candidate {
    fn hits(&self, x: i16, y: i16) -> bool {
        self.left <= x && x <= self.right && self.top <= y && y <= self.bottom
    }
}

pub enum Mode {
    Target,
    Cursor,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Selection {
    NotFound,
    Target(usize),
    Stop(usize),
    Apply { index: usize, cursor: u16 },
}

pub fn pick(
    start: usize,
    count: usize,
    x: i16,
    y: i16,
    mode: Mode,
    mut read: impl FnMut(usize) -> Candidate,
) -> Selection {
    for index in start..count {
        let row = read(index);
        match mode {
            Mode::Target => {
                if row.flags & (ENABLED | ALLOW_DISABLED_FASTHELP) != 0 && row.hits(x, y) {
                    return Selection::Target(index);
                }
            }
            Mode::Cursor => {
                if row.flags & (ENABLED | SET_CURSOR) != (ENABLED | SET_CURSOR)
                    || (index != start && !row.hits(x, y))
                {
                    continue;
                }
                if row.cursor != NO_CURSOR {
                    return Selection::Apply {
                        index,
                        cursor: row.cursor,
                    };
                }
                if index != start {
                    return Selection::Stop(index);
                }
            }
        }
    }
    Selection::NotFound
}

pub enum Phase {
    Lost,
    Gain,
    Move,
}

pub enum Reason {
    Lost = 64,
    Gain = 128,
    Move = 2,
}

pub fn notice(flags: u32, phase: Phase, triggered: bool) -> Option<Reason> {
    if !triggered || flags & (ENABLED | MOVE_CALLBACK) != (ENABLED | MOVE_CALLBACK) {
        return None;
    }
    Some(match phase {
        Phase::Lost => Reason::Lost,
        Phase::Gain => Reason::Gain,
        Phase::Move => Reason::Move,
    })
}

pub struct CursorUpdate {
    pub flags: u32,
    pub changed: bool,
    pub apply: bool,
    pub cursor: u16,
}

pub fn cursor(flags: u32, previous: u16, requested: u16) -> CursorUpdate {
    let has_cursor = requested != NO_CURSOR;
    let new_flags = if has_cursor {
        flags | SET_CURSOR
    } else {
        flags & !SET_CURSOR
    };
    let changed = new_flags != flags || previous != requested;
    CursorUpdate {
        flags: new_flags,
        changed,
        apply: changed && has_cursor && new_flags & IN_AREA != 0,
        cursor: requested,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(flags: u32, cursor: u16) -> Candidate {
        Candidate {
            flags,
            left: -3,
            top: -2,
            right: -1,
            bottom: 0,
            cursor,
        }
    }

    #[test]
    fn target_geometry_and_max_count() {
        let last = usize::MAX - 1;
        let read = |i| {
            assert_eq!(i, last);
            row(ALLOW_DISABLED_FASTHELP, NO_CURSOR)
        };
        assert_eq!(
            pick(last, usize::MAX, -3, 0, Mode::Target, read),
            Selection::Target(last)
        );
        assert_eq!(
            pick(last, usize::MAX, -4, 0, Mode::Target, read),
            Selection::NotFound
        );
        assert_eq!(
            pick(last, usize::MAX, -2, -1, Mode::Target, |_| Candidate {
                top: 0,
                bottom: -2,
                ..row(ENABLED, 0)
            }),
            Selection::NotFound
        );
    }

    #[test]
    fn cursor_start_is_special_and_inherited_stop_is_final() {
        let flags = ENABLED | SET_CURSOR;
        let read = |i| match i {
            0 | 2 => Candidate {
                left: 1,
                right: 2,
                ..row(flags, NO_CURSOR)
            },
            1 => row(ALLOW_DISABLED_FASTHELP | SET_CURSOR, NO_CURSOR),
            3 => row(flags, NO_CURSOR),
            _ => panic!("read past decision"),
        };
        assert_eq!(pick(0, 5, -2, -1, Mode::Cursor, read), Selection::Stop(3));
        assert_eq!(
            pick(2, 5, 9, 9, Mode::Cursor, |i| {
                assert_eq!(i, 2);
                row(flags, 7)
            }),
            Selection::Apply {
                index: 2,
                cursor: 7
            }
        );
    }
}
