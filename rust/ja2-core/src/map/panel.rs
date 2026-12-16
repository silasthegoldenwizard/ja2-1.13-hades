const PASSENGER: i8 = 43;
const TRAIN_TEAMMATE: i8 = 50;
const TRAIN_BY_OTHER: i8 = 51;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Pass,
    Toggle,
    Range,
    SelectGroup,
    RemoveGroup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupAction {
    Select,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub vehicle: i32,
    pub x: i16,
    pub y: i16,
    pub level: u16,
    pub assignment: i8,
    pub stat: i8,
    pub vehicle_id: i8,
    pub is_vehicle: bool,
}

pub fn rows(resolution: i32, slots: u16) -> u16 {
    match resolution {
        4 => slots.min(57),
        5.. => slots.min(51),
        2..=3 => 34,
        _ => 22,
    }
}

pub fn scroll(row: i16, first: u16, visible: u16) -> u16 {
    let Ok(row) = u16::try_from(row) else {
        return first;
    };
    if row < first {
        return row;
    }

    let last = i32::from(first) + (i32::from(visible) - 1);
    if i32::from(row) > last {
        visible.checked_sub(1).map_or(0, |offset| row - offset)
    } else {
        first
    }
}

pub fn modifier(assignments: bool, ctrl: bool, shift: bool, marked: bool) -> Modifier {
    if !ctrl && !shift {
        Modifier::Pass
    } else if assignments {
        if marked {
            Modifier::RemoveGroup
        } else {
            Modifier::SelectGroup
        }
    } else if ctrl {
        Modifier::Toggle
    } else {
        Modifier::Range
    }
}

pub fn group(action: GroupAction, anchor: Member, row: Member) -> bool {
    if row.assignment == PASSENGER {
        return ((action == GroupAction::Remove || anchor.assignment == PASSENGER)
            && row.vehicle == anchor.vehicle)
            || (anchor.is_vehicle && row.vehicle == i32::from(anchor.vehicle_id))
            || (row.is_vehicle && anchor.vehicle == i32::from(row.vehicle_id));
    }

    row.assignment == anchor.assignment
        && (row.x, row.y, row.level) == (anchor.x, anchor.y, anchor.level)
        && (!matches!(row.assignment, TRAIN_TEAMMATE | TRAIN_BY_OTHER) || row.stat == anchor.stat)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIDER: Member = Member {
        vehicle: i32::MIN,
        x: i16::MIN,
        y: i16::MAX,
        level: u16::MAX,
        assignment: PASSENGER,
        stat: i8::MIN,
        vehicle_id: 0,
        is_vehicle: false,
    };

    #[test]
    fn row_limits() {
        for (resolution, slots, expected) in [
            (i32::MIN, u16::MAX, 22),
            (1, 0, 22),
            (2, 0, 34),
            (3, 1, 34),
            (4, 0, 0),
            (4, u16::MAX, 57),
            (5, 50, 50),
            (5, 52, 51),
            (i32::MAX, u16::MAX, 51),
        ] {
            assert_eq!(rows(resolution, slots), expected);
        }
    }

    #[test]
    fn scroll_boundaries() {
        for (row, first, visible, expected) in [
            (i16::MIN, u16::MAX, 0, u16::MAX),
            (9, 10, 0, 9),
            (10, 10, 0, 0),
            (11, 10, 0, 0),
            (11, 10, 1, 11),
            (12, 10, 3, 10),
            (13, 10, 3, 11),
            (i16::MAX, u16::MAX, u16::MAX, 32767),
            (i16::MAX, 32766, u16::MAX, 32766),
            (i16::MAX, 0, u16::MAX, 0),
        ] {
            assert_eq!(scroll(row, first, visible), expected);
        }
    }

    #[test]
    fn modifier_precedence() {
        for (assignments, ctrl, shift, marked, expected) in [
            (true, false, false, true, Modifier::Pass),
            (false, true, true, true, Modifier::Toggle),
            (false, false, true, false, Modifier::Range),
            (true, false, true, false, Modifier::SelectGroup),
            (true, true, true, false, Modifier::SelectGroup),
            (true, true, true, true, Modifier::RemoveGroup),
        ] {
            assert_eq!(modifier(assignments, ctrl, shift, marked), expected);
        }
    }

    #[test]
    fn passenger_vehicle_and_action() {
        use GroupAction::{Remove, Select};

        let row = Member {
            x: i16::MAX,
            level: 0,
            ..RIDER
        };
        let other = Member {
            assignment: i8::MAX,
            ..RIDER
        };
        assert!(group(Select, RIDER, row));
        assert!(!group(Select, other, row));
        assert!(group(Remove, other, row));
        assert!(!group(Remove, row, other));
        assert!(!group(
            Remove,
            other,
            Member {
                vehicle: i32::MAX,
                ..row
            }
        ));
    }

    #[test]
    fn signed_vehicle_ids_in_both_directions() {
        let anchor = Member {
            assignment: 0,
            vehicle: -1,
            vehicle_id: i8::MIN,
            ..RIDER
        };
        let row = Member {
            vehicle: -128,
            ..RIDER
        };

        assert!(!group(GroupAction::Select, anchor, row));
        let vehicle = Member {
            is_vehicle: true,
            ..anchor
        };
        assert!(group(GroupAction::Select, vehicle, row));
        assert!(!group(
            GroupAction::Select,
            vehicle,
            Member {
                vehicle: 128,
                ..row
            }
        ));

        let row = Member {
            vehicle_id: -1,
            is_vehicle: true,
            ..row
        };
        assert!(group(GroupAction::Select, anchor, row));
        assert!(!group(
            GroupAction::Select,
            Member {
                vehicle: 255,
                ..anchor
            },
            row
        ));
    }

    #[test]
    fn ordinary_and_training_groups() {
        let anchor = Member {
            assignment: 0,
            ..RIDER
        };
        let row = Member {
            vehicle: i32::MAX,
            stat: i8::MAX,
            ..anchor
        };
        assert!(group(GroupAction::Select, anchor, row));
        for row in [
            Member {
                assignment: 1,
                ..row
            },
            Member { x: 0, ..row },
            Member { y: 0, ..row },
            Member { level: 0, ..row },
        ] {
            assert!(!group(GroupAction::Remove, anchor, row));
        }

        for assignment in [TRAIN_TEAMMATE, TRAIN_BY_OTHER] {
            let trainer = Member {
                assignment,
                ..anchor
            };
            assert!(group(GroupAction::Select, trainer, trainer));
            assert!(!group(
                GroupAction::Select,
                trainer,
                Member {
                    stat: i8::MAX,
                    ..trainer
                }
            ));
        }
    }
}
