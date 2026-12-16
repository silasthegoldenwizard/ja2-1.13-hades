const MAX_AGE: u32 = 10_000;
const QUEUE_STEP: u32 = 1_000;
const WIDTH_BETWEEN_NEW_STRINGS: i16 = 5;

pub struct LineAge {
    pub last_update: u32,
    pub remove: bool,
}

pub fn age_line(queue: i32, timer: u32, last_update: u32, index: u32, lines: u8) -> LineAge {
    // Die letzte belegte Position erhält einen absoluten Zeitstempel, keinen Löschzwang.
    let last_update = if queue > 0 && u32::from(lines).checked_sub(1) == Some(index) {
        MAX_AGE
    } else {
        last_update
    };
    let queued = queue.clamp(0, (MAX_AGE / QUEUE_STEP) as i32) as u32;
    let limit = MAX_AGE - queued * QUEUE_STEP;

    LineAge {
        last_update,
        remove: timer.wrapping_sub(last_update) > limit,
    }
}

pub fn start_y(screen_height: u16, new_inventory: bool) -> i16 {
    (screen_height as i16).wrapping_sub(if new_inventory { 210 } else { 150 })
}

pub fn count_begin(count: u8, begin: u8) -> u8 {
    count.saturating_add(u8::from(begin == 1))
}

pub fn line_y(start: i16, index: u32, font_height: u16, count: u8) -> i16 {
    let line_offset = (index as i16).wrapping_mul(font_height as i16);
    let gap_offset = WIDTH_BETWEEN_NEW_STRINGS * i16::from(count);
    start.wrapping_sub(line_offset).wrapping_sub(gap_offset)
}

pub fn resume(last_update: u32, now: u32, pause_start: u32) -> u32 {
    last_update.wrapping_add(now.wrapping_sub(pause_start))
}

pub fn quote_expired(now: u32, last_quote: u32, delay: u32) -> bool {
    now.wrapping_sub(last_quote) > delay
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_slot_is_not_unconditionally_removed() {
        let equal = age_line(1, 19_000, 0, 5, 6);
        assert_eq!(equal.last_update, 10_000);
        assert!(!equal.remove);
        assert!(age_line(1, 19_001, 0, 5, 6).remove);
        assert!(age_line(1, 9_999, 0, 5, 6).remove);

        let earlier = age_line(1, 19_000, 0, 4, 6);
        assert_eq!(earlier.last_update, 0);
        assert!(earlier.remove);
    }

    #[test]
    fn queue_saturates_before_multiplication() {
        assert!(!age_line(i32::MAX, 10_000, 0, 5, 6).remove);
        assert!(age_line(i32::MAX, 10_001, 0, 5, 6).remove);
        assert!(!age_line(i32::MIN, 10_000, 0, 5, 6).remove);
        assert!(age_line(i32::MIN, 10_001, 0, 5, 6).remove);
        assert_eq!(age_line(1, 7, 7, u32::MAX, 0).last_update, 7);
    }

    #[test]
    fn holes_keep_their_slots_and_the_first_begin_counts_twice() {
        let start = start_y(480, false);
        assert_eq!(start, 330);
        assert_eq!(start_y(480, true), 270);
        assert_eq!(start_y(0, true), -210);

        let count = count_begin(0, 1);
        assert_eq!(line_y(start, 0, 10, count), 325);
        let count = count_begin(count, 1);
        assert_eq!(line_y(start, 3, 10, count), 290);
        assert_eq!(count_begin(count, 2), 2);
        assert_eq!(count_begin(0, 2), 0);
        assert_eq!(line_y(0, 3, 0x1234, 1), -13_985);
        assert_eq!(line_y(0, 35, u16::MAX, 1), 30);
        assert_eq!(line_y(330, 35, u16::MAX, 36), 185);
        assert_eq!(line_y(i16::MIN, 35, 255, 37), 23_658);
    }

    #[test]
    fn timers_cross_wrap_and_keep_the_strict_limit() {
        let last = u32::MAX - 2;
        assert!(!quote_expired(2, last, 5));
        assert!(quote_expired(3, last, 5));
        assert_eq!(resume(u32::MAX - 1, 2, last), 3);
    }
}
