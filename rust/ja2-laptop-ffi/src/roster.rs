use ja2_core::laptop::roster as core_roster;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LaptopSelection {
    pub sort: u8,
    pub old_sort: u8,
    pub order: u8,
    pub old_order: u8,
    pub draw: u8,
    pub on: u8,
    pub off: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LaptopKey {
    pub value: [i32; 10],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LaptopKeys {
    pub rows: [Ja2LaptopKey; 255],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LaptopRoster {
    pub ids: [u8; 255],
    pub count: u8,
}

fn selection(
    state: core_roster::Selection,
    effect: Option<core_roster::Change>,
) -> Ja2LaptopSelection {
    let (draw, on, off) = effect.map_or((0, 0, 0), |e| (1, e.on, e.off));
    Ja2LaptopSelection {
        sort: state.sort,
        old_sort: state.old_sort,
        order: state.order,
        old_order: state.old_order,
        draw,
        on,
        off,
        reserved: 0,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_sort_init() -> Ja2LaptopSelection {
    selection(core_roster::Selection::INITIAL, None)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_select(
    state: Ja2LaptopSelection,
    choice: u8,
    reason: i32,
) -> Ja2LaptopSelection {
    let native = core_roster::Selection {
        sort: state.sort,
        old_sort: state.old_sort,
        order: state.order,
        old_order: state.old_order,
    };
    let (next, effect) = native.select(choice, reason);
    selection(next, effect)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_sort(
    input: Ja2LaptopRoster,
    keys: Ja2LaptopKeys,
    sort: u8,
    order: u8,
) -> Ja2LaptopRoster {
    let count = input.count;
    let ids = core_roster::sort(input.ids, count, sort, order, |i| &keys.rows[i].value);
    Ja2LaptopRoster { ids, count }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(s: Ja2LaptopSelection) -> [u8; 8] {
        [
            s.sort,
            s.old_sort,
            s.order,
            s.old_order,
            s.draw,
            s.on,
            s.off,
            s.reserved,
        ]
    }

    #[test]
    fn selection_clears_effects_and_respects_event_priority() {
        let initial = ja2_laptop_sort_init();
        assert_eq!(fields(initial), [12, 12, 14, 14, 0, 0, 0, 0]);
        let state = Ja2LaptopSelection {
            old_sort: 7,
            draw: 9,
            on: 9,
            off: 9,
            reserved: 9,
            ..initial
        };
        for (choice, reason) in [(2, 9), (2, 2), (15, 8), (12, 8)] {
            assert_eq!(
                fields(ja2_laptop_select(state, choice, reason)),
                [12, 7, 14, 14, 0, 0, 0, 0]
            );
        }
        assert_eq!(
            fields(ja2_laptop_select(state, 2, 10)),
            [2, 2, 14, 14, 1, 2, 7, 0]
        );
    }

    #[test]
    fn sort_uses_slots_and_leaves_inactive_bytes_untouched() {
        let mut input = Ja2LaptopRoster {
            ids: [99; 255],
            count: 3,
        };
        input.ids[..3].copy_from_slice(&[200, 199, 200]);
        let mut keys = Ja2LaptopKeys {
            rows: [Ja2LaptopKey { value: [0; 10] }; 255],
        };
        keys.rows[0].value[0] = i32::MAX;
        keys.rows[1].value[0] = i32::MIN;
        keys.rows[2].value[0] = i32::MIN;
        keys.rows[1].value[1] = i32::MAX;
        let sorted = ja2_laptop_sort(input, keys, 0, 13);
        assert_eq!(sorted.count, 3);
        assert_eq!(sorted.ids[..3], [199, 200, 200]);
        assert_eq!(sorted.ids[3..], input.ids[3..]);
        for (count, sort, order) in [(3, 0, 12), (3, 0, 15), (3, 13, 13), (0, 0, 13), (1, 0, 13)] {
            let roster = Ja2LaptopRoster { count, ..input };
            let output = ja2_laptop_sort(roster, keys, sort, order);
            assert_eq!(output.count, count);
            assert_eq!(output.ids, input.ids);
        }
    }
}
