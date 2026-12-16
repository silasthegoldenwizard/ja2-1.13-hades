#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clip {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy)]
pub enum Kind {
    Set,
    Restore,
    Free,
    Query,
}

pub struct Request {
    pub kind: Kind,
    pub active: bool,
    pub terminal: bool,
    pub bound: bool,
    pub requested: bool,
    pub supplied: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Info,
    Compute(Clip),
    Owner,
    Read,
    Apply,
    Rollback,
    Clear,
}

#[derive(Clone, Copy)]
pub struct InputInfo {
    pub clip: Clip,
    pub width: i32,
    pub height: i32,
    pub window_width: i32,
    pub window_height: i32,
}

#[derive(Clone, Copy)]
pub enum Reply {
    Info(InputInfo),
    Ok,
    Failed,
}

impl Reply {
    fn ok(self) -> bool {
        matches!(self, Self::Ok)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Unchanged,
    Commit,
    ClearRequested,
    Restricted,
}

impl InputInfo {
    fn clamped(self) -> Option<Clip> {
        if self.width < 0 || self.height < 0 || self.window_width <= 0 || self.window_height <= 0 {
            return None;
        }

        let clip = Clip {
            left: self.clip.left.clamp(0, self.width),
            top: self.clip.top.clamp(0, self.height),
            right: self.clip.right.clamp(0, self.width),
            bottom: self.clip.bottom.clamp(0, self.height),
        };
        (clip.left < clip.right && clip.top < clip.bottom).then_some(clip)
    }
}

/// Drives the host synchronously. The host stages geometry and retains the rollback snapshot.
pub fn confine(request: Request, mut visit: impl FnMut(Action) -> Reply) -> Outcome {
    let usable = request.active && !request.terminal;
    match request.kind {
        Kind::Free => {
            if !request.bound || !visit(Action::Owner).ok() || visit(Action::Clear).ok() {
                Outcome::ClearRequested
            } else {
                Outcome::Unchanged
            }
        }
        Kind::Query => {
            if !usable || !request.bound {
                return Outcome::Unchanged;
            }
            let owner = visit(Action::Owner).ok();
            if request.requested && owner && visit(Action::Read).ok() {
                Outcome::Restricted
            } else {
                Outcome::Unchanged
            }
        }
        Kind::Set if usable && request.supplied => apply(&mut visit),
        Kind::Restore if usable && request.requested => apply(&mut visit),
        Kind::Set | Kind::Restore => Outcome::Unchanged,
    }
}

fn apply(visit: &mut impl FnMut(Action) -> Reply) -> Outcome {
    let Reply::Info(info) = visit(Action::Info) else {
        return Outcome::Unchanged;
    };
    let Some(clip) = info.clamped() else {
        return Outcome::Unchanged;
    };
    if !visit(Action::Compute(clip)).ok() {
        return Outcome::Unchanged;
    }

    // Both calls are required; the host records whether it has a snapshot.
    visit(Action::Owner);
    visit(Action::Read);
    if visit(Action::Apply).ok() {
        Outcome::Commit
    } else if visit(Action::Rollback).ok() {
        Outcome::Unchanged
    } else {
        Outcome::ClearRequested
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;
    use Outcome::*;
    use Reply::{Failed, Ok};

    const CLAMPED: Clip = Clip {
        left: 0,
        top: 0,
        right: 10,
        bottom: 1,
    };

    const INPUT: InputInfo = InputInfo {
        clip: Clip {
            left: i32::MIN,
            top: -1,
            right: i32::MAX,
            bottom: i32::MAX,
        },
        width: 10,
        height: 1,
        window_width: 1,
        window_height: 1,
    };

    fn set() -> Request {
        Request {
            kind: Kind::Set,
            active: true,
            terminal: false,
            bound: false,
            requested: false,
            supplied: true,
        }
    }

    fn run(request: Request, steps: &[(Action, Reply)]) -> Outcome {
        let mut steps = steps.iter();
        let outcome = confine(request, |action| {
            let &(expected, reply) = steps.next().expect("unexpected callback");
            assert_eq!(action, expected);
            reply
        });
        assert!(steps.next().is_none(), "missing callback");
        outcome
    }

    #[test]
    fn apply_and_rollback_order() {
        for (apply, rollback, count, expected) in [
            (Ok, Failed, 5, Commit),
            (Failed, Ok, 6, Unchanged),
            (Failed, Failed, 6, ClearRequested),
        ] {
            let steps = [
                (Info, Reply::Info(INPUT)),
                (Compute(CLAMPED), Ok),
                (Owner, Failed),
                (Read, Failed),
                (Apply, apply),
                (Rollback, rollback),
            ];
            assert_eq!(run(set(), &steps[..count]), expected);
        }

        assert_eq!(
            run(
                Request {
                    kind: Kind::Restore,
                    requested: true,
                    supplied: false,
                    ..set()
                },
                &[
                    (Info, Reply::Info(INPUT)),
                    (Compute(CLAMPED), Ok),
                    (Owner, Ok),
                    (Read, Ok),
                    (Apply, Ok),
                ],
            ),
            Commit,
        );
    }

    #[test]
    fn validation_stops_before_apply() {
        for request in [
            Request {
                active: false,
                ..set()
            },
            Request {
                terminal: true,
                ..set()
            },
            Request {
                supplied: false,
                ..set()
            },
            Request {
                kind: Kind::Restore,
                ..set()
            },
        ] {
            assert_eq!(run(request, &[]), Unchanged);
        }
        assert_eq!(run(set(), &[(Info, Failed)]), Unchanged);

        for input in [
            InputInfo { width: -1, ..INPUT },
            InputInfo { height: 0, ..INPUT },
            InputInfo {
                window_width: 0,
                ..INPUT
            },
            InputInfo {
                window_height: -1,
                ..INPUT
            },
            InputInfo {
                clip: Clip {
                    left: 2,
                    right: 1,
                    ..CLAMPED
                },
                ..INPUT
            },
        ] {
            assert_eq!(run(set(), &[(Info, Reply::Info(input))]), Unchanged);
        }
        assert_eq!(
            run(
                set(),
                &[(Info, Reply::Info(INPUT)), (Compute(CLAMPED), Failed)]
            ),
            Unchanged,
        );
    }

    #[test]
    fn free_and_query_short_circuit_in_order() {
        let free = |bound| Request {
            kind: Kind::Free,
            active: false,
            terminal: true,
            bound,
            ..set()
        };
        assert_eq!(run(free(false), &[]), ClearRequested);
        assert_eq!(run(free(true), &[(Owner, Failed)]), ClearRequested);
        assert_eq!(run(free(true), &[(Owner, Ok), (Clear, Ok)]), ClearRequested);
        assert_eq!(run(free(true), &[(Owner, Ok), (Clear, Failed)]), Unchanged);

        let query = |bound, requested| Request {
            kind: Kind::Query,
            bound,
            requested,
            ..set()
        };
        assert_eq!(run(query(false, true), &[]), Unchanged);
        assert_eq!(run(query(true, false), &[(Owner, Ok)]), Unchanged);
        assert_eq!(run(query(true, true), &[(Owner, Failed)]), Unchanged);
        assert_eq!(
            run(query(true, true), &[(Owner, Ok), (Read, Failed)]),
            Unchanged
        );
        assert_eq!(
            run(query(true, true), &[(Owner, Ok), (Read, Ok)]),
            Restricted
        );
    }
}
