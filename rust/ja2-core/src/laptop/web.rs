#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Visit {
    pub action: u8,
    pub visited: u8,
    pub fast: u8,
    pub pending: u8,
    pub down: u8,
    pub first: u8,
    pub history: u8,
    pub encyclopedia: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Subpage {
    pub pending: u8,
    pub done: u8,
    pub connecting: u8,
    pub fast: u8,
    pub visited: u8,
    pub pair: u8,
    pub bookmarks: u8,
    pub reserved: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Hint {
    pub base: u32,
    pub shown: u8,
    pub held: u8,
    pub redraw: u8,
    pub maximizing: u8,
    pub minimizing: u8,
    pub bookmarks: u8,
    pub reserved: [u8; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Load {
    pub base: u32,
    pub total: i32,
    pub unit: i32,
    pub pending: u8,
    pub done: u8,
    pub fast: u8,
    pub connecting: u8,
    pub disabled: u8,
    pub down: u8,
    pub mail: u8,
    pub redraw: u8,
    pub instant: u8,
    pub broken: u8,
    pub action: u8,
    pub segments: u8,
}

use super::WWW;
const MEMBERS: u32 = 12;
const INDEX: u32 = 13;
const MERC: u32 = 20;

pub fn visit(id: i32, mut state: Visit) -> Visit {
    if !(0..=17).contains(&id) || id == 7 || (id == 8 && state.encyclopedia == 0) {
        state.action = 0;
        return state;
    }
    if id == 10 && state.history == 0 {
        state.action = 2;
        return state;
    }

    state.action = if id == 3 && state.down == 1 && state.first == 0 {
        2
    } else {
        1
    };
    state.pending = 1;
    if state.visited == 0 {
        state.visited = 1;
    } else {
        state.fast = 1;
    }
    state
}

pub fn subpage(mode: u32, previous: u32, mut state: Subpage) -> Subpage {
    state.pair = 0;
    state.reserved = 0;
    if mode == previous || mode < WWW || previous < WWW || state.pending == 1 || state.done == 1 {
        return state;
    }

    state.pending = 1;
    state.connecting = 1;
    if state.visited == 1 {
        state.fast = 1;
    }
    state.visited = 1;

    if matches!((mode, previous), (MEMBERS, INDEX) | (INDEX, MEMBERS)) {
        state.pair = 1;
        state.fast = 0;
        state.pending = 0;
    }
    state
}

pub fn show(mode: u32, pending: u8, bookmarks: u8) -> u8 {
    if pending == 1 || mode < WWW {
        0
    } else {
        bookmarks
    }
}

pub fn hint(mode: u32, now: u32, mut state: Hint) -> Hint {
    if state.maximizing == 1 || state.minimizing == 1 {
        state.held |= state.shown;
        state.shown = 0;
        return state;
    }

    state.shown |= state.held;
    state.held = 0;
    if mode < WWW || state.bookmarks == 1 {
        state.shown = 0;
    }
    if state.shown == 0 {
        state.base = 0;
    } else if state.base == 0 {
        state.base = now;
    } else {
        state.redraw = 1;
        if (now.wrapping_sub(state.base) as i32) > 2000 {
            state.base = 0;
            state.shown = 0;
        }
    }
    state
}

pub fn load(mode: u32, now: u32, mut state: Load) -> Load {
    state.segments = 0;
    state.action = 0;
    if state.instant != 0 {
        state.disabled = 1;
    }
    let (unit, delay) = if state.disabled != 0 || state.broken != 0 {
        (1, 1)
    } else {
        let unit = match (state.fast == 1, state.connecting == 1) {
            (true, true) => 2,
            (true, false) => 3,
            (false, true) => 25,
            (false, false) if mode == MERC && state.down == 0 => 120,
            (false, false) => 40,
        };
        (unit, unit * 30)
    };
    state.unit = unit;

    if state.pending == 0 {
        state.done = 0;
        state.fast = 0;
        state.connecting = 0;
        state.base = 0;
        state.total = 0;
        return state;
    }
    if state.base == 0 {
        state.base = now;
    }
    if state.total >= delay {
        state.action = 1;
        state.pending = 0;
        state.fast = 0;
        state.connecting = 0;
        state.done = 1;
        state.redraw = 1;
        state.total = 0;
        state.base = 0;
        return state;
    }

    let delta = now.wrapping_sub(state.base) as i32;
    if delta > unit {
        state.base = now;
        state.total = state.total.wrapping_add(delta);
    }
    if state.mail != 1 {
        state.action = 2;
        if state.total > 0 {
            state.segments = (1 + (state.total - 1) / unit).min(31) as u8;
        }
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visit_gates_and_marks() {
        let state = Visit {
            action: 99,
            fast: 8,
            down: 1,
            ..Visit::default()
        };
        assert_eq!(visit(7, state), Visit { action: 0, ..state });
        assert_eq!(visit(8, state), Visit { action: 0, ..state });
        assert_eq!(
            visit(
                8,
                Visit {
                    encyclopedia: 1,
                    ..state
                }
            )
            .action,
            1
        );
        assert_eq!(
            visit(
                7,
                Visit {
                    encyclopedia: 1,
                    ..state
                }
            )
            .action,
            0
        );
        assert_eq!(visit(9, state).action, 1);
        assert_eq!(visit(10, state), Visit { action: 2, ..state });
        assert_eq!(visit(18, state), Visit { action: 0, ..state });
        let first = visit(3, state);
        assert_eq!(
            first,
            Visit {
                action: 2,
                visited: 1,
                pending: 1,
                ..state
            }
        );
        assert_eq!(
            visit(17, first),
            Visit {
                action: 1,
                fast: 1,
                ..first
            }
        );
    }

    #[test]
    fn subpage_preserves_bytes() {
        let state = Subpage {
            pending: 2,
            done: 3,
            fast: 4,
            visited: 5,
            pair: 6,
            bookmarks: 7,
            reserved: 8,
            ..Subpage::default()
        };
        let cleared = Subpage {
            pair: 0,
            reserved: 0,
            ..state
        };
        assert_eq!(subpage(WWW, WWW, state), cleared);
        assert_eq!(
            subpage(MERC, WWW, state),
            Subpage {
                pending: 1,
                connecting: 1,
                visited: 1,
                ..cleared
            }
        );
        for (mode, previous) in [(MEMBERS, INDEX), (INDEX, MEMBERS)] {
            assert_eq!(
                subpage(mode, previous, state),
                Subpage {
                    pending: 0,
                    connecting: 1,
                    fast: 0,
                    visited: 1,
                    pair: 1,
                    ..cleared
                }
            );
        }
        assert_eq!(show(WWW, 2, 7), 7);
        assert_eq!(show(WWW, 1, 7), 0);
        assert_eq!(show(WWW - 1, 0, 7), 0);
    }

    #[test]
    fn hint_holds_and_expires_after_boundary() {
        let state = Hint {
            base: u32::MAX - 9,
            shown: 2,
            held: 4,
            maximizing: 1,
            bookmarks: 2,
            reserved: [5, 6],
            ..Hint::default()
        };
        let held = hint(0, 1990, state);
        assert_eq!(
            held,
            Hint {
                shown: 0,
                held: 6,
                ..state
            }
        );
        let released = Hint {
            maximizing: 2,
            ..held
        };
        let shown = hint(WWW, 1990, released);
        assert_eq!(
            shown,
            Hint {
                shown: 6,
                held: 0,
                redraw: 1,
                ..released
            }
        );
        assert_eq!(
            hint(WWW, 1991, shown),
            Hint {
                base: 0,
                shown: 0,
                ..shown
            }
        );
        assert_eq!(hint(WWW, shown.base.wrapping_sub(1), shown), shown);
    }

    #[test]
    fn load_draws_at_exact_delay_then_finishes() {
        let state = Load {
            base: 10,
            total: 1159,
            pending: 2,
            done: 7,
            fast: 2,
            connecting: 2,
            mail: 2,
            ..Load::default()
        };
        let exact = load(WWW, 51, state);
        assert_eq!(
            exact,
            Load {
                base: 51,
                total: 1200,
                unit: 40,
                action: 2,
                segments: 30,
                ..state
            }
        );
        let over = load(
            WWW,
            51,
            Load {
                total: 1199,
                mail: 0,
                ..state
            },
        );
        assert_eq!((over.total, over.action, over.segments), (1240, 2, 31));
        let mail = load(WWW, 51, Load { mail: 1, ..state });
        assert_eq!(
            mail,
            Load {
                mail: 1,
                action: 0,
                segments: 0,
                ..exact
            }
        );
        assert_eq!(
            load(WWW, 51, exact),
            Load {
                base: 0,
                total: 0,
                pending: 0,
                done: 1,
                fast: 0,
                connecting: 0,
                redraw: 1,
                action: 1,
                segments: 0,
                ..exact
            }
        );
    }

    #[test]
    fn load_wrap_and_strict_unit() {
        let state = Load {
            base: u32::MAX - 19,
            pending: 1,
            ..Load::default()
        };
        assert_eq!(load(WWW, 20, state).total, 0);
        assert_eq!(load(WWW, 21, state).total, 41);
        assert_eq!(load(WWW, state.base.wrapping_add(1 << 31), state).total, 0);

        let extreme = Load {
            base: 1,
            total: 2,
            ..state
        };
        let wrapped = load(WWW, 1 << 31, extreme);
        assert_eq!((wrapped.total, wrapped.segments), (i32::MIN + 1, 0));

        let idle = load(
            MERC,
            21,
            Load {
                instant: 9,
                pending: 0,
                done: 4,
                ..state
            },
        );
        assert_eq!(
            idle,
            Load {
                unit: 1,
                disabled: 1,
                instant: 9,
                ..Load::default()
            }
        );
        assert_eq!(load(MERC, 21, Load { instant: 0, ..idle }).unit, 1);
    }
}
