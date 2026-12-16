#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Notice {
    None = 0,
    Alert = 1,
    Initial = 2,
    Half = 3,
    Final = 4,
    Major = 5,
    Minor = 6,
    Recovery = 7,
    Inactive = 8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Complaint {
    pub idle: u8,
    pub eligible: bool,
    pub number: u8,
}

pub fn select(current: u8, highest: u8, flags: u16, alert: bool, day: u32, last: u16) -> Notice {
    let drop = i16::from(highest) - i16::from(current);
    if alert && flags & 32 == 0 {
        Notice::Alert
    } else if current >= 20 && flags & 1 == 0 {
        Notice::Initial
    } else if current >= 55 && flags & 2 == 0 {
        Notice::Half
    } else if current >= 80 && flags & 4 == 0 {
        Notice::Final
    } else if (drop >= 15 || (drop >= 5 && flags & 64 != 0)) && flags & 16 == 0 {
        Notice::Major
    } else if drop >= 5 && flags & (8 | 16) == 0 {
        Notice::Minor
    } else if drop == 0 && flags & 8 != 0 {
        Notice::Recovery
    } else if day > u32::from(last) {
        Notice::Inactive
    } else {
        Notice::None
    }
}

pub fn complaint(idle: u8, tolerance: u8, flags: u16) -> Complaint {
    let idle = idle.wrapping_add(1);
    let days = u16::from(idle);
    let tolerance = u16::from(tolerance);
    let first = if days == tolerance {
        1
    } else if days == 2 * tolerance {
        2
    } else if days == 3 * tolerance {
        3
    } else {
        4
    };
    let number = (first..=3)
        .find(|&number| flags & (128_u16 << (number - 1)) == 0)
        .unwrap_or(0);
    Complaint {
        idle,
        eligible: days >= tolerance,
        number,
    }
}

#[cfg(test)]
mod tests {
    use super::{complaint, select, Complaint, Notice};
    use Notice::*;

    #[test]
    fn notice_boundaries() {
        for (current, flags, expected) in [
            (19, 0, None),
            (20, 0, Initial),
            (54, 1, None),
            (55, 1, Half),
            (79, 3, None),
            (80, 3, Final),
            (255, 3, Final),
            (255, 7, None),
        ] {
            assert_eq!(select(current, current, flags, false, 0, 0), expected);
        }

        for (current, highest, flags, expected) in [
            (255, 0, 7 | 64, None),
            (0, 255, 7, Major),
            (250, 254, 7 | 64, None),
            (250, 255, 7, Minor),
            (250, 255, 7 | 64, Major),
            (241, 255, 7, Minor),
            (240, 255, 7, Major),
            (250, 255, 7 | 8, None),
            (250, 255, 7 | 8 | 64, Major),
            (240, 255, 7 | 16 | 64, None),
            (255, 255, 7 | 8 | 16 | 64, Recovery),
        ] {
            assert_eq!(select(current, highest, flags, false, 0, 0), expected);
        }
    }

    #[test]
    fn notice_priority() {
        for (flags, expected) in [
            (0, Alert),
            (32, Initial),
            (33, Half),
            (35, Final),
            (39, Major),
            (55, Inactive),
        ] {
            assert_eq!(select(80, 95, flags | 0xff00, true, 1, 0), expected);
        }
        assert_eq!(select(80, 85, 7, false, 1, 0), Minor);
        assert_eq!(select(80, 80, 7 | 8 | 64, false, 1, 0), Recovery);
    }

    #[test]
    fn inactivity_compares_full_day() {
        for (day, expected) in [
            (65_534, None),
            (65_535, None),
            (65_536, Inactive),
            (u32::MAX, Inactive),
        ] {
            assert_eq!(select(0, 0, 0, false, day, u16::MAX), expected);
        }
    }

    #[test]
    fn complaint_priority_and_eligibility() {
        for (idle, flags, eligible, number) in [
            (8, 0, false, 0),
            (9, 0, true, 1),
            (9, 128, true, 2),
            (9, 128 | 256, true, 3),
            (9, 128 | 256 | 512, true, 0),
            (9, 512, true, 1),
            (18, 0, true, 0),
            (19, 0, true, 2),
            (19, 256, true, 3),
            (19, 256 | 512, true, 0),
            (29, 0, true, 3),
            (29, 512, true, 0),
            (30, 0, true, 0),
        ] {
            assert_eq!(
                complaint(idle, 10, flags),
                Complaint {
                    idle: idle + 1,
                    eligible,
                    number,
                }
            );
        }
    }

    #[test]
    fn complaint_idle_wrap_and_zero_tolerance() {
        let wrapped = complaint(255, 1, 0);
        assert_eq!(wrapped.idle, 0);
        assert!(!wrapped.eligible);
        assert_eq!(wrapped.number, 0);
        for (flags, number) in [(0, 1), (128, 2), (384, 3), (896, 0)] {
            assert_eq!(
                complaint(255, 0, flags),
                Complaint {
                    idle: 0,
                    eligible: true,
                    number,
                }
            );
        }
        assert_eq!(complaint(0, 0, 0).number, 0);
    }

    #[test]
    fn complaint_multiples_are_wide() {
        assert_eq!(complaint(253, 127, 0).number, 2);
        assert_eq!(complaint(254, 85, 0).number, 3);

        let doubled = complaint(143, 200, 0);
        assert!(!doubled.eligible);
        assert_eq!(doubled.number, 0);

        let tripled = complaint(133, 130, 0);
        assert!(tripled.eligible);
        assert_eq!(tripled.number, 0);
    }
}
