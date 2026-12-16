/// Berechnet die Fälligkeitsstunde des Vertrags.
pub fn due_hour(arrival: u32, network: bool, start: u32, delay: u32) -> u32 {
    if network {
        start.wrapping_add(delay).wrapping_sub(86_400) / 3_600
    } else {
        (arrival % 1_440) / 60
    }
}

/// Prüft, ob der Endtag erreicht ist.
pub fn due_day(end: i32, day: u32) -> bool {
    end / 1_440 <= day as i32
}

/// Prüft die Fälligkeit mit oder ohne Vorlauf.
pub fn due_check(hour: u32, current: u32, soon: bool) -> bool {
    if soon {
        current >= hour.saturating_sub(2)
    } else {
        current == hour
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrival_minute_boundaries() {
        assert_eq!(due_hour(59, false, 0, 0), 0);
        assert_eq!(due_hour(60, false, 0, 0), 1);
        assert_eq!(due_hour(1_439, false, 0, 0), 23);
        assert_eq!(due_hour(1_440, false, 0, 0), 0);
    }

    #[test]
    fn network_seconds_wrap_without_masking_hours() {
        assert_eq!(due_hour(0, true, 86_399, 0), u32::MAX / 3_600);
        assert_eq!(due_hour(0, true, u32::MAX, 176_401), 25);
    }

    #[test]
    fn days_use_signed_comparison_and_truncate_toward_zero() {
        assert!(!due_day(-1_439, u32::MAX));
        assert!(due_day(-1_440, u32::MAX));
        assert!(!due_day(1_440, 0));
        assert!(due_day(1_440, 1));
    }

    #[test]
    fn check_handles_thresholds_and_late_hours() {
        assert!(due_check(1, 0, true));
        assert!(!due_check(26, 23, true));
        assert!(due_check(26, 24, true));
        assert!(due_check(26, 27, true));
        assert!(due_check(26, 26, false));
        assert!(!due_check(26, 27, false));
    }
}
