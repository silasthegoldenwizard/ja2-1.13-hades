use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pair {
    Text(i32),
    Dates(u32, u32),
    ReadFlags(u32, u32),
}

pub fn swap(pair: Pair, upwards: bool) -> bool {
    match pair {
        Pair::Text(order) => {
            if upwards {
                order < 0
            } else {
                order > 0
            }
        }
        Pair::Dates(left, right) => {
            left.cmp(&right)
                == if upwards {
                    Ordering::Greater
                } else {
                    Ordering::Less
                }
        }
        Pair::ReadFlags(left, right) => left != 0 && right == 0,
    }
}

pub fn unread(found: u8, read: u8) -> bool {
    found != 0 || read == 0
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Notice {
    Unchanged,
    Announce,
    Clear,
}

pub fn notice(previous: u8, found: u8) -> Notice {
    let found = found != 0;
    // Nur der neue Wert wird normalisiert.
    if previous == u8::from(found) {
        Notice::Unchanged
    } else if found {
        Notice::Announce
    } else {
        Notice::Clear
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct First {
    pub lowest: u32,
    pub chosen: i32,
}

pub const fn begin() -> First {
    First {
        lowest: 9_999_999,
        chosen: -1,
    }
}

pub fn first(current: First, date: u32, id: i32, read: u8) -> First {
    if date < current.lowest && read == 0 {
        First {
            lowest: date,
            chosen: id,
        }
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_and_date_order() {
        for (order, up, down) in [
            (i32::MIN, true, false),
            (-17, true, false),
            (0, false, false),
            (23, false, true),
            (i32::MAX, false, true),
        ] {
            assert_eq!(swap(Pair::Text(order), true), up);
            assert_eq!(swap(Pair::Text(order), false), down);
        }

        let dates = [0, 1, 0x7fff_ffff, 0x8000_0000, u32::MAX];
        for (i, &left) in dates.iter().enumerate() {
            for (j, &right) in dates.iter().enumerate() {
                assert_eq!(swap(Pair::Dates(left, right), true), i > j);
                assert_eq!(swap(Pair::Dates(left, right), false), i < j);
            }
        }
    }

    #[test]
    fn read_sort_all_byte_pairs() {
        for left in 0..=255 {
            for right in 0..=255 {
                let expected = matches!((left, right), (1..=255, 0));
                for upwards in [false, true] {
                    assert_eq!(swap(Pair::ReadFlags(left, right), upwards), expected);
                }
            }
        }
    }

    #[test]
    fn unread_and_notice_all_byte_pairs() {
        for a in 0..=u8::MAX {
            for b in 0..=u8::MAX {
                assert_eq!(unread(a, b), !matches!((a, b), (0, 1..=255)));
                let expected = match (a, b) {
                    (0, 0) | (1, 1..=255) => Notice::Unchanged,
                    (_, 0) => Notice::Clear,
                    _ => Notice::Announce,
                };
                assert_eq!(notice(a, b), expected);
            }
        }
    }

    #[test]
    fn first_boundaries() {
        let initial = begin();
        assert_eq!(
            initial,
            First {
                lowest: 9_999_999,
                chosen: -1,
            }
        );
        for (lowest, date, earlier) in [
            (0, 0, false),
            (0, u32::MAX, false),
            (1, 0, true),
            (initial.lowest, initial.lowest - 1, true),
            (initial.lowest, initial.lowest, false),
            (initial.lowest, initial.lowest + 1, false),
            (0x8000_0000, 0x7fff_ffff, true),
            (u32::MAX, u32::MAX - 1, true),
            (u32::MAX, u32::MAX, false),
        ] {
            let current = First { lowest, chosen: 7 };
            for id in [i32::MIN, -1, 0, i32::MAX] {
                for read in 0..=u8::MAX {
                    let expected = if earlier && read == 0 {
                        First {
                            lowest: date,
                            chosen: id,
                        }
                    } else {
                        current
                    };
                    assert_eq!(first(current, date, id, read), expected);
                }
            }
        }

        let selected = first(initial, 42, -1, 0);
        assert_eq!(
            selected,
            First {
                lowest: 42,
                chosen: -1,
            }
        );
        assert_eq!(first(selected, 42, i32::MIN, 0), selected);
    }
}
