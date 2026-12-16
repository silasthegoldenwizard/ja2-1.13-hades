use ja2_core::events::notice;

#[repr(C)]
pub struct Ja2Complaint {
    pub idle: u8,
    pub eligible: u8,
    pub number: u8,
}

#[no_mangle]
pub extern "C" fn ja2_event_notice(
    current: u8,
    highest: u8,
    flags: u16,
    alert: u8,
    day: u32,
    last: u16,
) -> u8 {
    notice::select(current, highest, flags, alert != 0, day, last) as u8
}

#[no_mangle]
pub extern "C" fn ja2_event_complaint(idle: u8, tolerance: u8, flags: u16) -> Ja2Complaint {
    let result = notice::complaint(idle, tolerance, flags);
    Ja2Complaint {
        idle: result.idle,
        eligible: u8::from(result.eligible),
        number: result.number,
    }
}

#[cfg(test)]
mod tests {
    use super::{ja2_event_complaint, ja2_event_notice};

    #[test]
    fn abi_conversions() {
        assert_eq!(ja2_event_notice(255, 255, 0xff00, 128, 0, 0), 1);
        assert_eq!(ja2_event_notice(255, 255, 0xff20, 128, 0, 0), 2);
        assert_eq!(ja2_event_notice(0, 0, 0, 0, 65_536, u16::MAX), 8);

        let result = ja2_event_complaint(255, 0, 128 | 256);
        assert_eq!((result.idle, result.eligible, result.number), (0, 1, 3));
        let result = ja2_event_complaint(255, 1, 0);
        assert_eq!((result.idle, result.eligible, result.number), (0, 0, 0));
    }
}
