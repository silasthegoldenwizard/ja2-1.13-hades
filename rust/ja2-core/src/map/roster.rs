#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Name,
    Assignment,
    Asleep,
    Location,
    Destination,
    Expiry,
    Id,
    Unsupported(i32),
}

impl From<i32> for Mode {
    fn from(raw: i32) -> Self {
        match raw {
            0 => Self::Name,
            1 => Self::Assignment,
            2 => Self::Asleep,
            3 => Self::Location,
            4 => Self::Destination,
            5 => Self::Expiry,
            6 => Self::Id,
            _ => Self::Unsupported(raw),
        }
    }
}

impl From<Mode> for i32 {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Name => 0,
            Mode::Assignment => 1,
            Mode::Asleep => 2,
            Mode::Location => 3,
            Mode::Destination => 4,
            Mode::Expiry => 5,
            Mode::Id => 6,
            Mode::Unsupported(raw) => raw,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key {
    pub value: i32,
    pub detail: i32,
}

pub fn sort_mode(requested: Mode, alternate: u8, previous: Mode, reverse: u8) -> (Mode, u8) {
    let method = if requested == Mode::Name && alternate != 0 {
        Mode::Id
    } else {
        requested
    };
    let reverse = if method == previous && reverse <= 1 {
        1 - reverse
    } else {
        reverse
    };
    (method, reverse)
}

pub fn sort_pair(mode: Mode, reverse: bool, vehicle: i8, left: Key, right: Key) -> bool {
    match mode {
        Mode::Unsupported(_) => false,
        Mode::Asleep => {
            let pair = (left.value, right.value);
            if reverse {
                pair == (0, 1)
            } else {
                pair == (1, 0)
            }
        }
        Mode::Assignment
            if left.value == i32::from(vehicle) && right.value == i32::from(vehicle) =>
        {
            left.detail > right.detail
        }
        Mode::Name
        | Mode::Assignment
        | Mode::Location
        | Mode::Destination
        | Mode::Expiry
        | Mode::Id => {
            if reverse {
                left.value < right.value
            } else {
                left.value > right.value
            }
        }
    }
}

pub fn sort_location(sector: u8, depth: i8) -> i16 {
    (i32::from(sector) + 1_000 * i32::from(depth)) as i16
}

pub fn sort_expiry(eligible: u8, end: i32) -> i32 {
    if eligible == 0 {
        999_999
    } else {
        end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(value: i32, detail: i32) -> Key {
        Key { value, detail }
    }

    #[test]
    fn mode_selection_preserves_raw_methods_and_toggles_only_canonical_reverse() {
        for raw in [i32::MIN, -1, 0, 1, 2, 3, 4, 5, 6, 7, i32::MAX] {
            let requested = Mode::from(raw);
            assert_eq!(i32::from(requested), raw);
            let alternate = u8::from(raw != 0) * u8::MAX;
            assert_eq!(
                sort_mode(requested, alternate, requested, 0),
                (requested, 1)
            );
            assert_eq!(
                sort_mode(requested, alternate, requested, 1),
                (requested, 0)
            );
            for reverse in [2, u8::MAX] {
                assert_eq!(
                    sort_mode(requested, alternate, requested, reverse),
                    (requested, reverse)
                );
            }
        }

        assert_eq!(sort_mode(Mode::Name, 1, Mode::Id, 0), (Mode::Id, 1));
        assert_eq!(sort_mode(Mode::Name, 2, Mode::Id, 1), (Mode::Id, 0));
        assert_eq!(sort_mode(Mode::Name, 255, Mode::Name, 1), (Mode::Id, 1));
        assert_eq!(sort_mode(Mode::Name, 255, Mode::Name, 0), (Mode::Id, 0));
        assert_eq!(sort_mode(Mode::Name, 255, Mode::Id, 2), (Mode::Id, 2));
    }

    #[test]
    fn name_uses_the_signed_comparison_result() {
        let zero = key(0, i32::MIN);
        let high = key(i32::MAX, i32::MIN);
        let low = key(i32::MIN, i32::MAX);
        assert!(sort_pair(Mode::Name, false, 0, high, zero));
        assert!(!sort_pair(Mode::Name, true, 0, high, zero));
        assert!(sort_pair(Mode::Name, true, 0, low, zero));
        assert!(!sort_pair(Mode::Name, false, 0, low, zero));
        for reverse in [false, true] {
            assert!(!sort_pair(Mode::Name, reverse, 0, zero, key(0, i32::MAX)));
        }
    }

    #[test]
    fn assignment_uses_signed_values_and_ascending_vehicle_ids() {
        let vehicle = i8::MIN;
        let low = key(i32::from(vehicle), i32::MIN);
        let high = key(i32::from(vehicle), i32::MAX);
        let other = key(i32::from(i8::MAX), i32::MIN);
        for reverse in [false, true] {
            assert!(sort_pair(Mode::Assignment, reverse, vehicle, high, low));
            assert!(!sort_pair(Mode::Assignment, reverse, vehicle, low, high));
            assert!(!sort_pair(Mode::Assignment, reverse, vehicle, high, high));
            assert!(!sort_pair(
                Mode::Assignment,
                reverse,
                vehicle,
                key(other.value, i32::MAX),
                other
            ));
        }
        assert!(sort_pair(Mode::Assignment, false, vehicle, other, high));
        assert!(!sort_pair(Mode::Assignment, true, vehicle, other, high));
        assert!(sort_pair(Mode::Assignment, true, vehicle, high, other));
        assert!(!sort_pair(Mode::Assignment, false, vehicle, high, other));
    }

    #[test]
    fn asleep_swaps_only_exact_flag_pairs() {
        for left in [i32::MIN, -1, 0, 1, 2, 255, i32::MAX] {
            for right in [i32::MIN, -1, 0, 1, 2, 255, i32::MAX] {
                let a = key(left, i32::MAX);
                let b = key(right, i32::MIN);
                assert_eq!(
                    sort_pair(Mode::Asleep, false, 0, a, b),
                    (left, right) == (1, 0)
                );
                assert_eq!(
                    sort_pair(Mode::Asleep, true, 0, a, b),
                    (left, right) == (0, 1)
                );
            }
        }
    }

    #[test]
    fn numeric_modes_compare_signed_values_without_subtraction() {
        let low = key(i32::MIN, i32::MAX);
        let high = key(i32::MAX, i32::MIN);
        for mode in [Mode::Location, Mode::Destination, Mode::Expiry, Mode::Id] {
            assert!(sort_pair(mode, false, 0, high, low));
            assert!(!sort_pair(mode, false, 0, low, high));
            assert!(sort_pair(mode, true, 0, low, high));
            assert!(!sort_pair(mode, true, 0, high, low));
            for reverse in [false, true] {
                assert!(!sort_pair(mode, reverse, 0, low, key(low.value, 0)));
            }
        }
        for raw in [i32::MIN, -1, 7, i32::MAX] {
            assert!(!sort_pair(Mode::from(raw), false, 0, high, low));
            assert!(!sort_pair(Mode::from(raw), true, 0, low, high));
        }
    }

    #[test]
    fn location_narrows_after_addition() {
        assert_eq!(sort_location(0, 0), 0);
        assert_eq!(sort_location(255, 0), 255);
        assert_eq!(sort_location(255, -1), -745);
        assert_eq!(sort_location(0, 32), 32_000);
        assert_eq!(sort_location(0, 33), -32_536);
        assert_eq!(sort_location(255, -33), -32_745);
        assert_eq!(sort_location(0, -33), 32_536);
        assert_eq!(sort_location(255, i8::MIN), 3_327);
        assert_eq!(sort_location(255, i8::MAX), -3_817);
    }

    #[test]
    fn expiry_accepts_every_nonzero_eligibility_byte() {
        for end in [i32::MIN, 0, 999_999, i32::MAX] {
            assert_eq!(sort_expiry(0, end), 999_999);
            for eligible in 1..=u8::MAX {
                assert_eq!(sort_expiry(eligible, end), end);
            }
        }
    }
}
