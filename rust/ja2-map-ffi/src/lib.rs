mod display;
mod geometry;
mod highlight;
mod messages;
mod panel;
mod roster;
mod selection;
mod time;

use ja2_core::map;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapFilters {
    pub town: u8,
    pub mine: u8,
    pub teams: u8,
    pub militia: u8,
    pub items: u8,
}

#[repr(C)]
pub struct Ja2MapChange {
    pub after: Ja2MapFilters,
    pub order: [u8; 5],
    pub count: u8,
    pub follow: u8,
}

impl From<[u8; 5]> for Ja2MapFilters {
    fn from([town, mine, teams, militia, items]: [u8; 5]) -> Self {
        Self {
            town,
            mine,
            teams,
            militia,
            items,
        }
    }
}

impl From<Ja2MapFilters> for [u8; 5] {
    fn from(f: Ja2MapFilters) -> Self {
        [f.town, f.mine, f.teams, f.militia, f.items]
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_filters(command: u8, before: Ja2MapFilters) -> Ja2MapChange {
    let before = map::Filters::from_bytes(before.into());
    let change = match map::Command::from_byte(command) {
        Some(command) => map::apply(command, before),
        None => map::Change::unchanged(before),
    };
    let mut order = [0; 5];
    let mut count = 0;
    for (slot, field) in order.iter_mut().zip(change.order()) {
        *slot = field as u8;
        count += 1;
    }
    Ja2MapChange {
        after: change.after.into_bytes().into(),
        order,
        count,
        follow: change.follow as u8,
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_items(selected: i32, helicopter: u8, militia: u8, arrival: u8) -> u8 {
    map::items(selected != -1, helicopter != 0, militia != 0, arrival != 0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};

    fn check(command: u8, before: [u8; 5], after: [u8; 5], order: &[u8], follow: u8) {
        let got = ja2_map_filters(command, before.into());
        assert_eq!(<[u8; 5]>::from(got.after), after);
        assert_eq!(usize::from(got.count), order.len());
        assert_eq!(got.order.get(..order.len()), Some(order));
        assert!(got.order.iter().skip(order.len()).all(|&field| field == 0));
        assert_eq!(got.follow, follow);
    }

    #[test]
    fn legacy_toggle_values() {
        for raw in [0, 2, 255] {
            check(0, [raw, 0, 0, 0, 0], [1, 0, 0, 0, 0], &[0], 0);
            check(1, [0, raw, 0, 0, 0], [0, 1, 0, 0, 0], &[1], 0);
            check(3, [0, 0, 0, raw, 0], [0, 0, 0, 1, 0], &[3], 1);
        }
        for command in 0..=4 {
            let mut after = [1; 5];
            after[usize::from(command)] = 0;
            check(command, [1; 5], after, &[command], 0);
        }
    }

    #[test]
    fn force_on_requires_exact_zero() {
        for raw in [1, 2, 255] {
            let before = [1, 1, raw, 1, raw];
            for command in [5, 6] {
                check(command, before, before, &[], 0);
            }
            if raw != 1 {
                for command in [2, 4] {
                    check(command, before, before, &[], 0);
                }
            }
        }
        for command in [2, 5] {
            check(command, [1, 1, 0, 1, 1], [1, 1, 1, 0, 0], &[2, 3, 4], 0);
        }
    }

    #[test]
    fn maximal_order() {
        for command in [4, 6] {
            check(
                command,
                [1, 1, 1, 1, 0],
                [0, 0, 0, 0, 1],
                &[4, 0, 1, 2, 3],
                2,
            );
        }
    }

    #[test]
    fn dirty_fields_in_update_order() {
        check(0, [0, 1, 1, 1, 1], [1, 0, 1, 1, 0], &[0, 1, 4], 0);
        check(1, [1, 0, 1, 1, 1], [0, 1, 1, 1, 0], &[1, 0, 4], 0);
        check(3, [1, 1, 1, 0, 1], [1, 1, 0, 1, 0], &[3, 2, 4], 1);
    }

    #[test]
    fn follow_ups_only_on_enable() {
        check(3, [0; 5], [0, 0, 0, 1, 0], &[3], 1);
        check(3, [0, 0, 0, 1, 0], [0; 5], &[3], 0);
        check(4, [0; 5], [0, 0, 0, 0, 1], &[4], 2);
        check(4, [0, 0, 0, 0, 1], [0; 5], &[4], 0);
    }

    #[test]
    fn mixed_noncanonical_flags() {
        check(4, [2, 1, 255, 1, 0], [2, 0, 255, 0, 1], &[4, 1, 3], 2);
        check(0, [255, 2, 1, 255, 1], [1, 2, 1, 255, 0], &[0, 4], 0);
        check(3, [1, 0, 255, 2, 2], [1, 0, 255, 1, 2], &[3], 1);
    }

    #[test]
    fn items_routing_truth_table() {
        let expected = [0, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        for selected in [-1, i32::MIN, -2, 0, 1, i32::MAX] {
            for helicopter in [0, 1, 2, 255] {
                for militia in [0, 1, 2, 255] {
                    for arrival in [0, 1, 2, 255] {
                        let index = (usize::from(selected != -1) << 3)
                            | (usize::from(helicopter != 0) << 2)
                            | (usize::from(militia != 0) << 1)
                            | usize::from(arrival != 0);
                        assert_eq!(
                            ja2_map_items(selected, helicopter, militia, arrival),
                            expected[index]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn abi_layout() {
        assert_eq!(
            (size_of::<Ja2MapFilters>(), align_of::<Ja2MapFilters>()),
            (5, 1)
        );
        assert_eq!(
            [
                offset_of!(Ja2MapFilters, town),
                offset_of!(Ja2MapFilters, mine),
                offset_of!(Ja2MapFilters, teams),
                offset_of!(Ja2MapFilters, militia),
                offset_of!(Ja2MapFilters, items),
            ],
            [0, 1, 2, 3, 4]
        );
        assert_eq!(
            (size_of::<Ja2MapChange>(), align_of::<Ja2MapChange>()),
            (12, 1)
        );
        assert_eq!(
            [
                offset_of!(Ja2MapChange, after),
                offset_of!(Ja2MapChange, order),
                offset_of!(Ja2MapChange, count),
                offset_of!(Ja2MapChange, follow),
            ],
            [0, 5, 10, 11]
        );
    }

    #[test]
    fn invalid_commands_are_no_ops() {
        let before = [255, 1, 2, 0, 1];
        for command in 7..=u8::MAX {
            check(command, before, before, &[], 0);
        }
    }
}
