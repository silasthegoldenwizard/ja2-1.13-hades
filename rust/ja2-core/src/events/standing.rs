pub fn loss_rate(losses: u8, days: u32) -> u8 {
    if days == 0 {
        0
    } else {
        (f32::from(losses) * 100.0 / days as f32) as u32 as u8
    }
}

pub fn reputation(previous: u8, delta: i8) -> u8 {
    (i16::from(previous) - i16::from(delta)).clamp(0, 100) as u8
}

pub fn exceeds(value: u8, tolerance: i8) -> bool {
    tolerance != 101 && i16::from(value) > i16::from(tolerance)
}

pub fn low_morale(morale: i8, tolerance: i8) -> bool {
    tolerance != 101 && i16::from(morale) < (100 - i16::from(tolerance)) / 2
}

pub fn debt(salary: i16, balance: i32, days: i8) -> bool {
    salary > 0 && balance >= i32::from(salary) * i32::from(days)
}

pub fn inactive(trait_id: i8, base: i8, peace: i8, aggressive: i8, elapsed: u8) -> bool {
    let adjustment = match trait_id {
        10 | 13 => peace,
        7 => aggressive,
        _ => 0,
    };
    let tolerance = (i16::from(base as u8) + i16::from(adjustment)).max(0) as u8;
    tolerance != 0 && elapsed >= tolerance
}

pub fn activity(previous: u16, idle: u8, day: u16) -> (u16, u8) {
    if day > previous {
        (day, 0)
    } else {
        (previous, idle)
    }
}

pub fn patience(difficulty: u8, progress: u8) -> u8 {
    progress / 42 + if difficulty == 2 { 4 } else { 5 }
}

pub fn carry_visits(visits: u8) -> u8 {
    visits.min(4) / 3
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_and_reputation() {
        assert_eq!(loss_rate(255, 0), 0);
        assert_eq!(loss_rate(255, 1), 156);
        assert_eq!(loss_rate(1, 6), 16);
        assert_eq!(reputation(255, -128), 100);
        assert_eq!(reputation(0, 127), 0);
        assert_eq!(reputation(50, -3), 53);
    }

    #[test]
    fn comparisons() {
        assert!(!exceeds(255, 101));
        assert!(exceeds(0, -128));
        assert!(!exceeds(127, 127));
        assert!(!low_morale(-128, 101));
        assert!(low_morale(113, -128));
        assert!(!low_morale(114, -128));
        assert!(!low_morale(-1, 103));
        assert!(low_morale(-2, 103));
        assert!(!low_morale(-2, 104));
        assert!(debt(i16::MAX, 4_161_409, 127));
        assert!(!debt(i16::MAX, 4_161_408, 127));
        assert!(debt(i16::MAX, -4_194_176, -128));
        assert!(!debt(i16::MIN, i32::MAX, -128));
        assert!(!debt(0, i32::MAX, 0));
    }

    #[test]
    fn inactivity() {
        assert!(!inactive(10, -1, 1, 0, 255));
        assert!(inactive(13, -1, 2, 0, 1));
        assert!(!inactive(13, -1, 2, 0, 0));
        assert!(!inactive(7, 1, 127, -2, 255));
        assert!(inactive(7, -128, 0, 127, 255));
        assert!(!inactive(0, -1, 127, 127, 254));
        assert!(inactive(0, -1, 127, 127, 255));
    }

    #[test]
    fn activity_and_counters() {
        assert_eq!(activity(65_534, 255, 65_535), (65_535, 0));
        assert_eq!(activity(65_535, 255, 65_535), (65_535, 255));
        assert_eq!(activity(65_535, 255, 0), (65_535, 255));
        assert_eq!(patience(2, 41), 4);
        assert_eq!(patience(2, 42), 5);
        assert_eq!(patience(255, 255), 11);
        assert_eq!(carry_visits(2), 0);
        assert_eq!(carry_visits(3), 1);
        assert_eq!(carry_visits(255), 1);
    }
}
