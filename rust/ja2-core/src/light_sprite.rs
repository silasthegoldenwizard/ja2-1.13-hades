pub(crate) const ACTIVE: u32 = 0x0001;
pub(crate) const ON: u32 = 0x0002;
pub(crate) const ERASE: u32 = 0x0008;
pub(crate) const ON_ROOF: u32 = 0x0020;
pub(crate) const MERC_LIGHT: u32 = 0x0040;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Snapshot {
    pub flags: u32,
    pub cols: i32,
    pub rows: i32,
    pub position: Position,
}

impl Snapshot {
    pub(crate) fn contains(self, position: Position) -> bool {
        // Das Original prüft nur die Obergrenzen.
        i32::from(position.x) < self.cols && i32::from(position.y) < self.rows
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Fake,
    Destroy,
    Position(Position),
    RoofStatus(bool),
    Power(bool),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Start,
    AfterEraseDirty,
    AfterDraw,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Write {
    None,
    TargetPosition,
    OldXFromCols,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Done(bool),
    EraseDirty,
    Draw,
    DirtyDone,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Step {
    pub flags: u32,
    pub write: Write,
    pub action: Action,
}

fn finish(flags: u32, answer: bool) -> Step {
    Step {
        flags,
        write: Write::None,
        action: Action::Done(answer),
    }
}

fn continue_after_erase(world: Snapshot, op: Operation, write: Write) -> Option<Step> {
    let (flags, position, write) = match op {
        Operation::Fake => return None,
        Operation::Destroy => return Some(finish(world.flags & !(ERASE | ACTIVE), true)),
        Operation::Position(target) => (world.flags, target, Write::TargetPosition),
        Operation::RoofStatus(on_roof) => {
            let flags = if on_roof {
                world.flags | ON_ROOF
            } else {
                world.flags & !ON_ROOF
            };
            (flags, world.position, write)
        }
        Operation::Power(_) => (world.flags, world.position, write),
    };
    let action = if flags & ON != 0 && world.contains(position) {
        Action::Draw
    } else {
        Action::Done(true)
    };
    Some(Step {
        flags,
        write,
        action,
    })
}

/// Nach einem Effekt nur mit den frischen Werten desselben Slotindex fortsetzen.
pub fn step(mut world: Snapshot, op: Operation, phase: Phase) -> Option<Step> {
    match phase {
        Phase::AfterEraseDirty => {
            return continue_after_erase(world, op, Write::None);
        }
        Phase::AfterDraw => {
            return match op {
                Operation::Fake | Operation::Destroy => None,
                _ => Some(Step {
                    flags: world.flags | ERASE,
                    write: Write::None,
                    action: Action::DirtyDone,
                }),
            };
        }
        Phase::Start => {}
    }

    let active = world.flags & ACTIVE != 0;
    let write = match op {
        Operation::Fake => {
            let flags = if active {
                world.flags | MERC_LIGHT
            } else {
                world.flags
            };
            return Some(finish(flags, active));
        }
        Operation::Power(enabled) => {
            // Power schreibt vor der ACTIVE-Prüfung, auch bei inaktiven Slots.
            let write = if enabled {
                world.flags |= ON;
                Write::OldXFromCols
            } else {
                world.flags = (world.flags & !ON) | ERASE;
                Write::None
            };
            if !active {
                return Some(Step {
                    flags: world.flags,
                    write,
                    action: Action::Done(true),
                });
            }
            write
        }
        _ if !active => return Some(finish(world.flags, false)),
        Operation::Position(target) if world.position == target => {
            return Some(finish(world.flags, true));
        }
        Operation::RoofStatus(on_roof) if (world.flags & ON_ROOF != 0) == on_roof => {
            return Some(finish(world.flags, false));
        }
        _ => Write::None,
    };

    if world.flags & ERASE != 0 && world.contains(world.position) {
        Some(Step {
            flags: world.flags,
            write,
            action: Action::EraseDirty,
        })
    } else {
        continue_after_erase(world, op, write)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OTHER: u32 = 1 << 31;

    fn snapshot(flags: u32, x: i16, y: i16, cols: i32, rows: i32) -> Snapshot {
        Snapshot {
            flags,
            cols,
            rows,
            position: Position { x, y },
        }
    }

    #[test]
    fn fake_changes_only_active_slots() {
        for flags in [OTHER, OTHER | ACTIVE, u32::MAX] {
            let world = snapshot(flags, 7, 0, 3, 5);
            let active = flags & ACTIVE != 0;
            let expected = if active { flags | MERC_LIGHT } else { flags };
            assert_eq!(
                step(world, Operation::Fake, Phase::Start),
                Some(finish(expected, active))
            );
            assert_eq!(step(world, Operation::Fake, Phase::AfterEraseDirty), None);
        }
    }

    #[test]
    fn destroy_clears_erase_even_at_excluded_coordinates() {
        let flags = ACTIVE | ERASE | ON | OTHER;
        let op = Operation::Destroy;
        assert_eq!(
            step(snapshot(flags, 2, 0, 2, 2), op, Phase::Start),
            Some(finish(ON | OTHER, true)),
        );
        let old = snapshot(flags, i16::MIN, -1, 0, 0);
        assert_eq!(
            step(old, op, Phase::Start).unwrap().action,
            Action::EraseDirty
        );
        let fresh = snapshot(ERASE | ON_ROOF | OTHER, 5, 5, -1, -1);
        assert_eq!(
            step(fresh, op, Phase::AfterEraseDirty),
            Some(finish(ON_ROOF | OTHER, true)),
        );
    }

    #[test]
    fn position_uses_target_and_fresh_dimensions_then_only_fresh_flags() {
        let target = Position { x: i16::MAX, y: -1 };
        let op = Operation::Position(target);
        let old = snapshot(ACTIVE | ERASE, -1, -1, 0, 0);
        assert_eq!(
            step(old, op, Phase::Start),
            Some(Step {
                flags: old.flags,
                write: Write::None,
                action: Action::EraseDirty
            }),
        );
        let mut fresh = snapshot(ON | OTHER, target.x, target.y, i32::from(target.x), 0);
        let blocked = Step {
            flags: fresh.flags,
            write: Write::TargetPosition,
            action: Action::Done(true),
        };
        assert_eq!(step(fresh, op, Phase::AfterEraseDirty), Some(blocked));
        fresh.cols += 1;
        assert_eq!(
            step(fresh, op, Phase::AfterEraseDirty),
            Some(Step {
                action: Action::Draw,
                ..blocked
            }),
        );
        let drawn = snapshot(ON_ROOF, 0, 0, i32::MIN, i32::MIN);
        assert_eq!(
            step(drawn, op, Phase::AfterDraw),
            Some(Step {
                flags: ON_ROOF | ERASE,
                write: Write::None,
                action: Action::DirtyDone
            }),
        );
    }

    #[test]
    fn power_off_erases_even_if_already_off_and_does_not_repeat_writes() {
        let op = Operation::Power(false);
        let old = snapshot(ACTIVE | OTHER, 0, 0, 1, 1);
        assert_eq!(
            step(old, op, Phase::Start),
            Some(Step {
                flags: old.flags | ERASE,
                write: Write::None,
                action: Action::EraseDirty
            }),
        );
        let mut fresh = snapshot(ON | OTHER, 1, 0, 1, 1);
        assert_eq!(
            step(fresh, op, Phase::AfterEraseDirty),
            Some(finish(fresh.flags, true))
        );
        fresh.cols = 2;
        assert_eq!(
            step(fresh, op, Phase::AfterEraseDirty),
            Some(Step {
                flags: fresh.flags,
                write: Write::None,
                action: Action::Draw
            }),
        );
        let inactive = snapshot(OTHER, 0, 0, 1, 1);
        assert_eq!(
            step(inactive, op, Phase::Start),
            Some(finish(OTHER | ERASE, true))
        );
        assert_eq!(
            step(inactive, Operation::Power(true), Phase::Start),
            Some(Step {
                flags: OTHER | ON,
                write: Write::OldXFromCols,
                action: Action::Done(true)
            }),
        );
    }

    #[test]
    fn equality_is_only_checked_at_start() {
        let old = snapshot(ACTIVE | ON_ROOF | ON | ERASE, 0, 0, 1, 1);
        let roof = Operation::RoofStatus(true);
        assert_eq!(
            step(old, roof, Phase::Start),
            Some(finish(old.flags, false))
        );
        assert_eq!(
            step(old, Operation::Position(old.position), Phase::Start),
            Some(finish(old.flags, true)),
        );
        let fresh = snapshot(ON_ROOF | ON | ERASE, 0, 0, 1, 1);
        assert_eq!(
            step(fresh, roof, Phase::AfterEraseDirty),
            Some(Step {
                flags: fresh.flags,
                write: Write::None,
                action: Action::Draw
            }),
        );
    }
}
