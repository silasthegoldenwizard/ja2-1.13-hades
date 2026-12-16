use ja2_core::message_scroll;

#[repr(C)]
pub struct Ja2MessageAge {
    pub last_update: u32,
    pub remove: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_message_age_line(
    queue: i32,
    timer: u32,
    last_update: u32,
    index: u32,
    lines: u8,
) -> Ja2MessageAge {
    let result = message_scroll::age_line(queue, timer, last_update, index, lines);
    Ja2MessageAge {
        last_update: result.last_update,
        remove: u8::from(result.remove),
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_message_start_y(screen_height: u16, new_inventory: u8) -> i16 {
    message_scroll::start_y(screen_height, new_inventory != 0)
}

#[no_mangle]
pub extern "C" fn ja2_save_message_count_begin(count: u8, begin: u8) -> u8 {
    message_scroll::count_begin(count, begin)
}

#[no_mangle]
pub extern "C" fn ja2_save_message_line_y(
    start: i16,
    index: u32,
    font_height: u16,
    count: u8,
) -> i16 {
    message_scroll::line_y(start, index, font_height, count)
}

#[no_mangle]
pub extern "C" fn ja2_save_message_resume(last_update: u32, now: u32, pause_start: u32) -> u32 {
    message_scroll::resume(last_update, now, pause_start)
}

#[no_mangle]
pub extern "C" fn ja2_save_message_quote_expired(now: u32, last_quote: u32, delay: u32) -> u8 {
    u8::from(message_scroll::quote_expired(now, last_quote, delay))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_result_uses_named_fields_and_canonical_flags() {
        assert_eq!(std::mem::size_of::<Ja2MessageAge>(), 8);
        assert_eq!(std::mem::offset_of!(Ja2MessageAge, remove), 4);
        let kept = ja2_save_message_age_line(i32::MAX, 10_000, 7, 35, 36);
        assert_eq!(kept.last_update, 10_000);
        assert_eq!(kept.remove, 0);

        let removed = ja2_save_message_age_line(i32::MAX, 9_999, 7, 35, 36);
        assert_eq!(removed.last_update, 10_000);
        assert_eq!(removed.remove, 1);

        let no_slot = ja2_save_message_age_line(1, 7, 7, u32::MAX, 0);
        assert_eq!(no_slot.last_update, 7);
        assert_eq!(no_slot.remove, 0);
    }

    #[test]
    fn raw_begin_is_not_a_truthy_flag() {
        assert_eq!(ja2_save_message_count_begin(0, 255), 0);
        assert_eq!(ja2_save_message_count_begin(0, 1), 1);
        assert_eq!(ja2_save_message_count_begin(255, 1), 255);
        assert_eq!(
            ja2_save_message_line_y(ja2_save_message_start_y(480, 1), 35, 255, 0),
            -8_655
        );
    }

    #[test]
    fn timer_exports_use_modular_arithmetic() {
        assert_eq!(ja2_save_message_resume(u32::MAX, 0, u32::MAX), 0);
        assert_eq!(ja2_save_message_quote_expired(0, u32::MAX, 1), 0);
        assert_eq!(ja2_save_message_quote_expired(0, u32::MAX, 0), 1);
    }
}
