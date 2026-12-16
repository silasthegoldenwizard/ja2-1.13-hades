use ja2_core::events::standing;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2Activity {
    pub last: u16,
    pub idle: u8,
}

#[no_mangle]
pub extern "C" fn ja2_event_loss_rate(losses: u8, days: u32) -> u8 {
    standing::loss_rate(losses, days)
}

#[no_mangle]
pub extern "C" fn ja2_event_reputation(previous: u8, delta: i8) -> u8 {
    standing::reputation(previous, delta)
}

#[no_mangle]
pub extern "C" fn ja2_event_exceeds(value: u8, tolerance: i8) -> u8 {
    u8::from(standing::exceeds(value, tolerance))
}

#[no_mangle]
pub extern "C" fn ja2_event_low_morale(morale: i8, tolerance: i8) -> u8 {
    u8::from(standing::low_morale(morale, tolerance))
}

#[no_mangle]
pub extern "C" fn ja2_event_debt(salary: i16, balance: i32, days: i8) -> u8 {
    u8::from(standing::debt(salary, balance, days))
}

#[no_mangle]
pub extern "C" fn ja2_event_inactive(
    trait_id: i8,
    base: i8,
    peace: i8,
    aggressive: i8,
    elapsed: u8,
) -> u8 {
    u8::from(standing::inactive(
        trait_id, base, peace, aggressive, elapsed,
    ))
}

#[no_mangle]
pub extern "C" fn ja2_event_activity(previous: u16, idle: u8, day: u16) -> Ja2Activity {
    let (last, idle) = standing::activity(previous, idle, day);
    Ja2Activity { last, idle }
}

#[no_mangle]
pub extern "C" fn ja2_event_patience(difficulty: u8, progress: u8) -> u8 {
    standing::patience(difficulty, progress)
}

#[no_mangle]
pub extern "C" fn ja2_event_carry_visits(visits: u8) -> u8 {
    standing::carry_visits(visits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_and_reputation() {
        assert_eq!(ja2_event_loss_rate(255, 0), 0);
        assert_eq!(ja2_event_loss_rate(255, 2), 206);
        assert_eq!(ja2_event_loss_rate(2, 3), 66);
        assert_eq!(ja2_event_reputation(255, -128), 100);
        assert_eq!(ja2_event_reputation(1, 127), 0);
        assert_eq!(ja2_event_reputation(60, 7), 53);
    }

    #[test]
    fn comparisons() {
        assert_eq!(ja2_event_exceeds(255, 101), 0);
        assert_eq!(ja2_event_exceeds(0, -1), 1);
        assert_eq!(ja2_event_low_morale(-128, 101), 0);
        assert_eq!(ja2_event_low_morale(113, -128), 1);
        assert_eq!(ja2_event_low_morale(-1, 103), 0);
        assert_eq!(ja2_event_low_morale(-2, 103), 1);
        assert_eq!(ja2_event_debt(i16::MAX, -4_194_176, -128), 1);
        assert_eq!(ja2_event_debt(i16::MAX, -4_194_177, -128), 0);
        assert_eq!(ja2_event_debt(i16::MIN, i32::MAX, -128), 0);
    }

    #[test]
    fn inactivity() {
        assert_eq!(ja2_event_inactive(13, -1, 1, 0, 255), 0);
        assert_eq!(ja2_event_inactive(10, -1, 2, 0, 1), 1);
        assert_eq!(ja2_event_inactive(7, 1, 127, -2, 255), 0);
        assert_eq!(ja2_event_inactive(7, -1, 0, 127, 126), 1);
        assert_eq!(ja2_event_inactive(0, -1, 127, 127, 255), 1);
    }

    #[test]
    fn activity_and_counters() {
        let updated = ja2_event_activity(65_534, 255, 65_535);
        assert_eq!((updated.last, updated.idle), (65_535, 0));
        let equal = ja2_event_activity(65_535, 255, 65_535);
        assert_eq!((equal.last, equal.idle), (65_535, 255));
        let older = ja2_event_activity(65_535, 255, 0);
        assert_eq!((older.last, older.idle), (65_535, 255));
        assert_eq!(ja2_event_patience(2, 255), 10);
        assert_eq!(ja2_event_patience(255, 41), 5);
        assert_eq!(ja2_event_carry_visits(2), 0);
        assert_eq!(ja2_event_carry_visits(3), 1);
        assert_eq!(ja2_event_carry_visits(255), 1);
    }
}
