use ja2_core::laptop::mail;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2MailFirst {
    pub lowest: u32,
    pub chosen: i32,
}

impl From<mail::First> for Ja2MailFirst {
    fn from(first: mail::First) -> Self {
        Self {
            lowest: first.lowest,
            chosen: first.chosen,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_mail_swap(
    kind: u8,
    upwards: u8,
    left: u32,
    right: u32,
    text_order: i32,
) -> u8 {
    let pair = match kind {
        0 | 2 => mail::Pair::Text(text_order),
        1 => mail::Pair::Dates(left, right),
        3 => mail::Pair::ReadFlags(left, right),
        _ => return 0,
    };
    u8::from(mail::swap(pair, upwards != 0))
}

#[no_mangle]
pub extern "C" fn ja2_laptop_mail_unread(found: u8, read: u8) -> u8 {
    u8::from(mail::unread(found, read))
}

#[no_mangle]
pub extern "C" fn ja2_laptop_mail_notice(previous: u8, found: u8) -> u8 {
    match mail::notice(previous, found) {
        mail::Notice::Unchanged => 0,
        mail::Notice::Announce => 1,
        mail::Notice::Clear => 2,
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_mail_first(
    lowest: u32,
    chosen: i32,
    date: u32,
    id: i32,
    read: u8,
) -> Ja2MailFirst {
    mail::first(mail::First { lowest, chosen }, date, id, read).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_mail_begin() -> Ja2MailFirst {
    mail::begin().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_dispatch_and_direction() {
        for upwards in 0..=u8::MAX {
            for kind in [0, 2] {
                for (text_order, down, up) in [
                    (i32::MIN, 0, 1),
                    (-37, 0, 1),
                    (0, 0, 0),
                    (19, 1, 0),
                    (i32::MAX, 1, 0),
                ] {
                    let expected = if upwards == 0 { down } else { up };
                    for (left, right) in [(0, u32::MAX), (u32::MAX, 0)] {
                        assert_eq!(
                            ja2_laptop_mail_swap(kind, upwards, left, right, text_order),
                            expected
                        );
                    }
                }
            }

            let dates = [0, 1, 0x7fff_ffff, 0x8000_0000, u32::MAX];
            for (i, &left) in dates.iter().enumerate() {
                for (j, &right) in dates.iter().enumerate() {
                    let expected = u8::from(if upwards == 0 { i < j } else { i > j });
                    for text_order in [i32::MIN, i32::MAX] {
                        assert_eq!(
                            ja2_laptop_mail_swap(1, upwards, left, right, text_order),
                            expected
                        );
                    }
                }
            }

            for (left, right, expected) in [(0, 0, 0), (0, 255, 0), (255, 0, 1), (255, 1, 0)] {
                assert_eq!(ja2_laptop_mail_swap(3, upwards, left, right, -1), expected);
            }

            for kind in 4..=u8::MAX {
                assert_eq!(ja2_laptop_mail_swap(kind, upwards, u32::MAX, 0, -1), 0);
                assert_eq!(ja2_laptop_mail_swap(kind, upwards, 0, u32::MAX, 1), 0);
            }
        }
    }

    #[test]
    fn read_sort_all_byte_pairs() {
        for left in 0..=255 {
            for right in 0..=255 {
                let expected = u8::from(matches!((left, right), (1..=255, 0)));
                assert_eq!(ja2_laptop_mail_swap(3, 0, left, right, 1), expected);
                assert_eq!(ja2_laptop_mail_swap(3, 255, left, right, -1), expected);
            }
        }
    }

    #[test]
    fn unread_and_notice_all_byte_pairs() {
        for a in 0..=u8::MAX {
            for b in 0..=u8::MAX {
                let unread = if (a, b) == (0, 0) || a != 0 { 1 } else { 0 };
                let notice = match (a, b) {
                    (0, 0) | (1, 1..=255) => 0,
                    (_, 0) => 2,
                    _ => 1,
                };
                assert_eq!(ja2_laptop_mail_unread(a, b), unread);
                assert_eq!(ja2_laptop_mail_notice(a, b), notice);
            }
        }
    }

    #[test]
    fn first_boundaries() {
        assert_eq!(
            ja2_laptop_mail_begin(),
            Ja2MailFirst {
                lowest: 9_999_999,
                chosen: -1,
            }
        );
        for (lowest, date, earlier) in [
            (0, 0, false),
            (0, u32::MAX, false),
            (1, 0, true),
            (9_999_999, 9_999_998, true),
            (9_999_999, 9_999_999, false),
            (9_999_999, 10_000_000, false),
            (0x8000_0000, 0x7fff_ffff, true),
            (u32::MAX, u32::MAX - 1, true),
            (u32::MAX, u32::MAX, false),
        ] {
            for chosen in [i32::MIN, -1, i32::MAX] {
                for id in [i32::MIN, -1, 0, i32::MAX] {
                    for read in 0..=u8::MAX {
                        let expected = if earlier && read == 0 {
                            Ja2MailFirst {
                                lowest: date,
                                chosen: id,
                            }
                        } else {
                            Ja2MailFirst { lowest, chosen }
                        };
                        assert_eq!(
                            ja2_laptop_mail_first(lowest, chosen, date, id, read),
                            expected
                        );
                    }
                }
            }
        }
    }
}
