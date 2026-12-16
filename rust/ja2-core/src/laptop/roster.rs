use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub struct Selection {
    pub sort: u8,
    pub old_sort: u8,
    pub order: u8,
    pub old_order: u8,
}

pub struct Change {
    pub on: u8,
    pub off: u8,
}

impl Selection {
    pub const INITIAL: Self = Self {
        sort: 12,
        old_sort: 12,
        order: 14,
        old_order: 14,
    };

    pub fn select(mut self, choice: u8, reason: i32) -> (Self, Option<Change>) {
        if reason & 1 != 0 || reason & 8 == 0 {
            return (self, None);
        }
        let (current, old) = match choice {
            0..=12 => (&mut self.sort, &mut self.old_sort),
            13..=14 => (&mut self.order, &mut self.old_order),
            _ => return (self, None),
        };
        if *current == choice {
            return (self, None);
        }
        let off = *old;
        *current = choice;
        *old = choice;
        (self, Some(Change { on: choice, off }))
    }
}

fn compare_names(left: &[i32; 10], right: &[i32; 10]) -> Ordering {
    for (&a, &b) in left.iter().zip(right) {
        match a.cmp(&b) {
            Ordering::Equal if a != 0 => {}
            result => return result,
        }
    }
    Ordering::Equal
}

pub fn sort<'a>(
    ids: [u8; 255],
    count: u8,
    sort: u8,
    order: u8,
    key: impl Fn(usize) -> &'a [i32; 10],
) -> [u8; 255] {
    let descending = match order {
        13 => false,
        14 => true,
        _ => return ids,
    };
    if sort > 12 || count < 2 {
        return ids;
    }

    let mut positions: [u8; 255] = core::array::from_fn(|i| i as u8);
    let active = &mut positions[..usize::from(count)];
    active.sort_unstable_by(|&a, &b| {
        let left = key(usize::from(a));
        let right = key(usize::from(b));
        let result = if sort == 12 {
            compare_names(left, right)
        } else {
            left[0].cmp(&right[0])
        };
        let result = if descending { result.reverse() } else { result };
        result.then_with(|| a.cmp(&b))
    });

    let mut output = ids;
    for (id, &position) in output.iter_mut().zip(active.iter()) {
        *id = ids[usize::from(position)];
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_roster_keeps_slot_ties_descending() {
        let mut ids = core::array::from_fn(|i| i as u8);
        ids[2] = ids[0];
        let mut keys = [[0; 10]; 255];
        keys[0][0] = i32::MIN;
        for i in [1, 2, 254] {
            keys[i][0] = i32::MAX;
        }
        let sorted = sort(ids, 255, 11, 14, |i| &keys[i]);
        assert_eq!(sorted[..3], [1, 0, 254]);
        assert_eq!(sorted[3..254], ids[3..254]);
        assert_eq!(sorted[254], 0);
    }

    #[test]
    fn names_are_signed_and_stop_at_equal_nul() {
        let ids = core::array::from_fn(|i| i as u8);
        let mut keys = [[0; 10]; 6];
        keys[0][..3].copy_from_slice(&[i32::MIN, 0, i32::MAX]);
        keys[1][..3].copy_from_slice(&[i32::MIN, 0, i32::MIN]);
        keys[2] = [1; 10];
        keys[4] = [1; 10];
        keys[4][9] = 2;
        keys[5] = [1; 10];
        keys[5][9] = -1;
        let sorted = sort(ids, 6, 12, 13, |i| &keys[i]);
        assert_eq!(sorted[..6], [0, 1, 3, 5, 2, 4]);
        assert_eq!(sorted[6..], ids[6..]);
    }

    #[test]
    fn order_change_uses_old_order() {
        let state = Selection {
            old_order: 42,
            ..Selection::INITIAL
        };
        let (next, effect) = state.select(13, 10);
        assert_eq!(
            (next.sort, next.old_sort, next.order, next.old_order),
            (12, 12, 13, 13)
        );
        assert_eq!(effect.map(|e| (e.on, e.off)), Some((13, 42)));
    }
}
