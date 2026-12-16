//! Window focus, input routing and release order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub active: bool,
    pub focused: bool,
    pub terminal: bool,
    pub bound: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Normal,
    Detach,
    Close,
    Lost,
    Gained,
    InitVisible,
    InitHidden,
    Shutdown,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Release {
    None = 0,
    KeepQueue = 1,
    ClearQueue = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub next: State,
    pub release: Release,
    pub unbind: bool,
    pub forward: bool,
}

impl Plan {
    pub fn binding(self) -> bool {
        self.forward && self.next.bound
    }
}

/// Plan releases and the state to publish after they have completed.
pub fn plan(mut next: State, op: Op) -> Plan {
    let mut release = Release::None;
    let mut unbind = false;
    let mut forward = false;
    match op {
        Op::InitVisible | Op::InitHidden => {
            next.focused &= op == Op::InitVisible;
            next.terminal = false;
        }
        Op::Shutdown => {
            next.active = false;
            next.focused = false;
            next.terminal = false;
            next.bound = false;
            release = Release::ClearQueue;
            unbind = true;
        }
        _ if !next.active => {}
        Op::Normal => forward = next.focused && !next.terminal,
        Op::Detach => {
            release = Release::ClearQueue;
            next.focused = false;
            next.terminal = true;
            next.bound = false;
            unbind = true;
        }
        Op::Close => {
            release = Release::KeepQueue;
            next.focused = false;
            next.terminal = true;
        }
        Op::Lost => {
            if next.focused {
                release = Release::ClearQueue;
            }
            next.focused = false;
        }
        Op::Gained => next.focused |= !next.terminal,
    }
    Plan {
        next,
        release,
        unbind,
        forward,
    }
}

/// Return the next reset counter, saturating at its maximum.
pub fn generation(previous: u64) -> u64 {
    previous.saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::{generation, plan, Op::*, Release::*, State};

    #[test]
    fn all_states_and_ops() {
        for bits in 0u8..16 {
            let (a, f, t, b) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0);
            let state = State {
                active: a,
                focused: f,
                terminal: t,
                bound: b,
            };
            for op in [
                Normal,
                Detach,
                Close,
                Lost,
                Gained,
                InitVisible,
                InitHidden,
                Shutdown,
            ] {
                let (focus, terminal, bound, release, unbind, forward) = match op {
                    InitVisible => (f, false, b, None, false, false),
                    InitHidden => (false, false, b, None, false, false),
                    Shutdown => (false, false, false, ClearQueue, true, false),
                    _ if !a => (f, t, b, None, false, false),
                    Normal => (f, t, b, None, false, f && !t),
                    Detach => (false, true, false, ClearQueue, true, false),
                    Close => (false, true, b, KeepQueue, false, false),
                    Lost => (false, t, b, if f { ClearQueue } else { None }, false, false),
                    Gained => (f || !t, t, b, None, false, false),
                };
                let p = plan(state, op);
                assert_eq!(
                    p.next,
                    State {
                        active: a && op != Shutdown,
                        focused: focus,
                        terminal,
                        bound
                    }
                );
                assert_eq!(
                    (p.release, p.unbind, p.forward, p.binding()),
                    (release, unbind, forward, forward && bound),
                );
            }
        }
    }

    #[test]
    fn event_sequence() {
        let mut state = State {
            active: true,
            focused: true,
            terminal: true,
            bound: true,
        };
        let mut counter = u64::MAX - 2;
        for (op, release, focus, terminal, bound) in [
            (InitVisible, None, true, false, true),
            (Lost, ClearQueue, false, false, true),
            (Lost, None, false, false, true),
            (Gained, None, true, false, true),
            (Close, KeepQueue, false, true, true),
            (Close, KeepQueue, false, true, true),
            (Gained, None, false, true, true),
            (Detach, ClearQueue, false, true, false),
            (Gained, None, false, true, false),
        ] {
            let p = plan(state, op);
            assert_eq!(p.release, release);
            assert_eq!(
                (p.next.focused, p.next.terminal, p.next.bound),
                (focus, terminal, bound)
            );
            if p.release != None {
                counter = generation(counter);
            }
            state = p.next;
        }
        assert_eq!(counter, u64::MAX);
        assert_eq!(generation(u64::MAX), u64::MAX);
        assert_eq!(generation(0), 1);
    }
}
