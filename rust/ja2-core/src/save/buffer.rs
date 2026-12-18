#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub padding: u32,
    pub aligned: u32,
    pub next: u32,
}

/// Returns the bytes left at `current`, including zero at the exact end.
pub fn remaining(start: usize, current: usize, total: i32) -> Option<u32> {
    if start == 0 || current < start {
        return None;
    }
    let end = start.checked_add(usize::try_from(total).ok()?)?;
    u32::try_from(end.checked_sub(current)?).ok()
}

pub fn read(start: usize, current: usize, total: i32, size: i32, has_dst: bool) -> bool {
    let Ok(size) = u32::try_from(size) else {
        return false;
    };
    (size == 0 || has_dst) && remaining(start, current, total).is_some_and(|left| size <= left)
}

pub fn elements(
    start: usize,
    current: usize,
    total: i32,
    count: u32,
    element: u32,
    trailing: u32,
) -> bool {
    remaining(start, current, total)
        .and_then(|left| left.checked_sub(trailing))
        .and_then(|available| available.checked_div(element))
        .is_some_and(|capacity| count <= capacity)
}

/// Rounds up to a multiple of `element`, or to zero if incrementing would wrap first.
/// P710 aligns the counter one byte at a time. If the next multiple
/// exceeds u32::MAX, the first divisible counter it reaches is zero.
pub fn field(count: u32, element: u32, size: u32) -> Option<Field> {
    let remainder = count.checked_rem(element)?;
    let aligned = if remainder == 0 {
        count
    } else {
        count.checked_add(element - remainder).unwrap_or(0)
    };
    Some(Field {
        padding: aligned.wrapping_sub(count),
        aligned,
        next: aligned.wrapping_add(size),
    })
}

/// Kapazität für einen Ladepuffer mit Abschlussbyte und vorzeichenbehafteter Nutzlänge.
pub fn input_capacity(bytes: u32) -> Option<u32> {
    i32::try_from(bytes).ok()?;
    bytes.checked_add(1)
}

pub fn input_length(bytes: u32, actual: u32, read_ok: bool) -> Option<i32> {
    if !read_ok || actual != bytes {
        return None;
    }
    i32::try_from(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds() {
        assert_eq!(remaining(0, 1, 1), None);
        assert_eq!(remaining(1, 0, 1), None);
        assert_eq!(remaining(2, 1, 1), None);
        assert_eq!(remaining(1, 1, -1), None);
        assert_eq!(remaining(1, 3, 1), None);
        assert_eq!(remaining(usize::MAX, usize::MAX, 1), None);
        assert_eq!(remaining(usize::MAX, usize::MAX, 0), Some(0));
        assert_eq!(remaining(usize::MAX - 1, usize::MAX, 1), Some(0));
    }

    #[test]
    fn checks_are_independent() {
        assert!(!read(1, 1, 8, -1, true));
        assert!(!read(1, 1, 8, 1, false));
        assert!(read(1, 1, 8, 8, true));
        assert!(!read(1, 9, 8, 1, true));
        assert!(read(1, 9, 8, 0, false));

        assert!(!elements(1, 1, 8, u32::MAX, 4, 0));
        assert!(!elements(1, 1, 8, 0, 0, 0));
        assert!(!elements(1, 1, 8, 0, 1, 9));
        assert!(elements(1, 1, 8, 2, 3, 2));
        assert!(elements(1, 9, 8, 0, 1, 0));
    }

    fn iterative(count: u32, element: u32, size: u32) -> Field {
        let mut aligned = count;
        while aligned % element != 0 {
            aligned = aligned.wrapping_add(1);
        }
        Field {
            padding: aligned.wrapping_sub(count),
            aligned,
            next: aligned.wrapping_add(size),
        }
    }

    #[test]
    fn field_matches_iteration() {
        for element in 1..=17 {
            for count in (0..=64).chain(u32::MAX - 32..=u32::MAX) {
                for size in [0, 7, u32::MAX] {
                    assert_eq!(
                        field(count, element, size),
                        Some(iterative(count, element, size))
                    );
                }
            }
        }
    }

    #[test]
    fn field_extremes() {
        assert_eq!(field(1, 0, 2), None);
        assert_eq!(
            field(0, u32::MAX, 7),
            Some(Field {
                padding: 0,
                aligned: 0,
                next: 7,
            })
        );
        assert_eq!(
            field(1, u32::MAX, 7),
            Some(Field {
                padding: u32::MAX - 1,
                aligned: u32::MAX,
                next: 6,
            })
        );
    }
}

#[cfg(test)]
mod input_tests {
    use super::{input_capacity, input_length};

    const MAX: u32 = i32::MAX as u32;

    #[test]
    fn capacity_bounds() {
        assert_eq!(input_capacity(0), Some(1));
        assert_eq!(input_capacity(MAX), Some(MAX + 1));
        assert_eq!(input_capacity(MAX + 1), None);
        assert_eq!(input_capacity(u32::MAX), None);
    }

    #[test]
    fn length_requires_exact_success() {
        assert_eq!(input_length(0, 0, true), Some(0));
        assert_eq!(input_length(MAX, MAX, true), Some(i32::MAX));
        assert_eq!(input_length(MAX + 1, MAX + 1, true), None);
        assert_eq!(input_length(4, 3, true), None);
        assert_eq!(input_length(4, 5, true), None);
        assert_eq!(input_length(4, 4, false), None);
        assert_eq!(input_length(0, 0, false), None);
    }
}
