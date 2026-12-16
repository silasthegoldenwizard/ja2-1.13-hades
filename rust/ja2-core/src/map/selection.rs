pub const CAPACITY: usize = 260;
pub type Entries = [u8; CAPACITY];

pub enum Selection {
    Set(i16),
    Clear(i16),
    Toggle(i16),
    Range(i16, i16),
    Only(i16),
}

pub enum Walk {
    Next(i16),
    First,
    Last,
    Previous(i16),
}

pub struct Counts {
    pub total: u16,
    pub multiple: bool,
}

pub struct Candidates {
    pub order: [u16; CAPACITY],
    pub count: u16,
}

impl Candidates {
    fn push(&mut self, index: u16) {
        if let Some(entry) = self.order.get_mut(usize::from(self.count)) {
            *entry = index;
            self.count += 1;
        }
    }
}

fn entry(entries: &mut Entries, index: i16) -> Option<&mut u8> {
    entries.get_mut(usize::try_from(index).ok()?)
}

pub fn select(mut entries: Entries, command: Selection) -> Entries {
    match command {
        Selection::Set(first) | Selection::Clear(first) | Selection::Only(first) => {
            if matches!(command, Selection::Only(_)) {
                entries.fill(0);
            }
            if let Some(value) = entry(&mut entries, first) {
                *value = u8::from(!matches!(command, Selection::Clear(_)));
            }
        }
        Selection::Toggle(first) => {
            if let Some(value) = entry(&mut entries, first) {
                *value = u8::from(*value == 0);
            }
        }
        Selection::Range(first, last) => {
            if let (Ok(a), Ok(b)) = (usize::try_from(first), usize::try_from(last)) {
                if let Some(range) = entries.get_mut(a.min(b)..=a.max(b)) {
                    range.fill(1);
                }
            }
        }
    }
    entries
}

pub fn counts(entries: &Entries, slots: u16) -> Counts {
    let total = entries
        .get(..usize::from(slots))
        .unwrap_or_default()
        .iter()
        .fold(0_u16, |sum, &value| sum + u16::from(value == 1));
    Counts {
        total,
        multiple: (total as u8) > 1,
    }
}

fn cursor(current: i16, slots: u16) -> Option<u16> {
    if current == -1 {
        Some(slots)
    } else {
        u16::try_from(current).ok().filter(|&index| index <= slots)
    }
}

pub fn walk(command: Walk, slots: u16) -> Candidates {
    let mut out = Candidates {
        order: [0; CAPACITY],
        count: 0,
    };
    if usize::from(slots) > CAPACITY {
        return out;
    }
    match command {
        Walk::Next(current) => {
            let Some(start) = cursor(current, slots) else {
                return out;
            };
            let mut index = if start == slots { 0 } else { start + 1 };
            for _ in 0..slots {
                if index < slots {
                    out.push(index);
                }
                index += 1;
                if index >= slots {
                    index = 0;
                }
            }
        }
        Walk::First => {
            for index in 0..slots {
                out.push(index);
            }
        }
        Walk::Last => {
            for index in (1..slots).rev() {
                out.push(index);
            }
        }
        Walk::Previous(current) => {
            let Some(start) = cursor(current, slots) else {
                return out;
            };
            let mut index = if current == -1 {
                slots
            } else {
                start.checked_sub(1).unwrap_or(slots)
            };
            for _ in 0..slots {
                if index < slots {
                    out.push(index);
                }
                index = index.checked_sub(1).unwrap_or(slots);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{counts, select, walk, Selection::*, Walk::*, CAPACITY};

    #[test]
    fn selection_commands() {
        let before = core::array::from_fn(|i| if i == 0 { 0 } else { 7 });
        let set = core::array::from_fn(|i| if i == 0 { 1 } else { 7 });
        let cleared = core::array::from_fn(|i| if i == 0 || i == 259 { 0 } else { 7 });
        let range = core::array::from_fn(|i| {
            if i == 0 {
                0
            } else if i >= 257 {
                1
            } else {
                7
            }
        });
        let only = core::array::from_fn(|i| u8::from(i == 259));
        assert!(select(before, Set(0)) == set, "set zero");
        assert!(select(before, Clear(259)) == cleared, "clear noncanonical");
        assert!(select(before, Toggle(0)) == set, "toggle zero");
        assert!(
            select(before, Toggle(259)) == cleared,
            "toggle noncanonical"
        );
        assert!(select(set, Toggle(0)) == before, "toggle one");
        assert!(select(before, Range(257, 259)) == range, "ascending range");
        assert!(select(before, Range(259, 257)) == range, "descending range");
        assert!(select(before, Range(0, 259)) == [1; CAPACITY], "full range");
        assert!(select(before, Range(0, 0)) == set, "singleton range");
        assert!(select(before, Only(259)) == only, "exclusive selection")
    }

    #[test]
    fn invalid_selection_indices() {
        let before = [7; CAPACITY];
        for i in [i16::MIN, -1, 260, i16::MAX] {
            for command in [Set(i), Clear(i), Toggle(i), Range(i, 0), Range(259, i)] {
                assert!(
                    select(before, command) == before,
                    "invalid index mutated entries"
                );
            }
            assert!(
                select(before, Only(i)) == [0; CAPACITY],
                "invalid exclusive index"
            );
        }
    }

    #[test]
    fn count_boundaries_and_noncanonical_flags() {
        for (slots, total, multiple) in [
            (0, 0, false),
            (1, 1, false),
            (2, 2, true),
            (255, 255, true),
            (256, 256, false),
            (257, 257, false),
            (258, 258, true),
            (259, 259, true),
            (260, 260, true),
            (261, 0, false),
            (u16::MAX, 0, false),
        ] {
            let got = counts(&[1; CAPACITY], slots);
            assert!(
                (got.total, got.multiple) == (total, multiple),
                "count boundary"
            );
        }
        let flags = core::array::from_fn(|i| match i {
            0 | 4 => 1,
            1 => 2,
            2 => 255,
            _ => 0,
        });
        let got = counts(&flags, 4);
        assert!(
            (got.total, got.multiple) == (1, false),
            "exact flags and active prefix"
        )
    }

    #[test]
    fn walk_order_and_attempt_budgets() {
        let ascending = core::array::from_fn::<_, CAPACITY, _>(|i| i as u16);
        let descending = core::array::from_fn::<_, { CAPACITY - 1 }, _>(|i| 259 - i as u16);
        let cases: &[(_, u16, &[u16])] = &[
            (Next(-1), 4, &[0, 1, 2, 3]),
            (Next(4), 4, &[0, 1, 2, 3]),
            (Next(0), 4, &[1, 2, 3, 0]),
            (Next(2), 4, &[3, 0, 1, 2]),
            (Next(3), 4, &[0, 1, 2]),
            (First, 4, &[0, 1, 2, 3]),
            (Last, 4, &[3, 2, 1]),
            (Previous(-1), 4, &[3, 2, 1]),
            (Previous(0), 4, &[3, 2, 1]),
            (Previous(1), 4, &[0, 3, 2]),
            (Previous(2), 4, &[1, 0, 3]),
            (Previous(3), 4, &[2, 1, 0]),
            (Previous(4), 4, &[3, 2, 1, 0]),
            (Next(0), 1, &[]),
            (Next(1), 1, &[0]),
            (First, 1, &[0]),
            (Last, 1, &[]),
            (Previous(-1), 1, &[]),
            (Previous(0), 1, &[]),
            (Previous(1), 1, &[0]),
            (Next(-1), 0, &[]),
            (Next(0), 0, &[]),
            (First, 0, &[]),
            (Last, 0, &[]),
            (Previous(-1), 0, &[]),
            (Previous(0), 0, &[]),
            (Next(-2), 4, &[]),
            (Next(5), 4, &[]),
            (Next(i16::MIN), 260, &[]),
            (Previous(-2), 4, &[]),
            (Previous(5), 4, &[]),
            (Previous(i16::MAX), 260, &[]),
            (First, 261, &[]),
            (Last, u16::MAX, &[]),
            (Next(-1), 261, &[]),
            (Previous(-1), 261, &[]),
            (First, 260, &ascending),
            (Last, 260, &descending),
            (Next(260), 260, &ascending),
            (Previous(0), 260, &descending),
        ];
        for &(ref command, slots, expected) in cases {
            let got = walk(
                match *command {
                    Next(i) => Next(i),
                    First => First,
                    Last => Last,
                    Previous(i) => Previous(i),
                },
                slots,
            );
            assert!(usize::from(got.count) == expected.len(), "candidate count");
            assert!(
                got.order.get(..expected.len()) == Some(expected),
                "candidate order"
            );
            assert!(
                got.order
                    .get(expected.len()..)
                    .is_some_and(|tail| tail.iter().all(|&i| i == 0)),
                "zero tail",
            );
        }
    }
}
