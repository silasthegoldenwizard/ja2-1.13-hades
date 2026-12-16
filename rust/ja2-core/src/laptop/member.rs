pub fn move_index(index: u8, count: u8, forward: bool, ten: bool, control: bool) -> u8 {
    let last = count.wrapping_sub(1);
    let step = if ten { 10 } else { 1 };

    if forward {
        if index >= count.saturating_sub(1) {
            0
        } else if control {
            last
        } else {
            index.saturating_add(step).min(last)
        }
    } else if index == 0 {
        last
    } else if control {
        0
    } else {
        index.saturating_sub(step)
    }
}

pub fn color(value: i8) -> u8 {
    match value {
        80..=i8::MAX => 2,
        20..=79 => 1,
        _ => 0,
    }
}

const PORTRAIT: u8 = 0;
const KEYBOARD_CONFIRM: u8 = 1;
const CONTACT_BUTTON: u8 = 2;
const KEYBOARD_BACK: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contact {
    pub video: u8,
    pub first: u8,
    pub dismiss: bool,
    pub back: bool,
}

pub fn contact(source: u8, video: u8, first: u8, popup: u8, dead: bool) -> Contact {
    let mut result = Contact {
        video,
        first,
        dismiss: false,
        back: false,
    };
    match source {
        PORTRAIT if !dead => {
            result.video = 1;
            result.first = 1;
        }
        KEYBOARD_CONFIRM | CONTACT_BUTTON if popup != 2 && (source == CONTACT_BUTTON || !dead) => {
            if video == 0 {
                result.video = 1;
                result.first = 1;
            }
            result.dismiss = true;
        }
        KEYBOARD_BACK if popup != 2 => {
            if video == 0 {
                result.back = true;
            } else {
                result.video = 7;
            }
        }
        _ => {}
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(index: u8, count: u8, forward: bool, ten: bool, control: bool) -> u8 {
        let index = i16::from(index);
        let last = i16::from(count) - 1;
        let step = if ten { 10 } else { 1 };
        let result = match (forward, control) {
            (true, _) if index >= last => 0,
            (true, true) => last,
            (true, false) => (index + step).min(last),
            (false, _) if index == 0 => last,
            (false, true) => 0,
            (false, false) => (index - step).max(0),
        };
        result.rem_euclid(256) as u8
    }

    #[test]
    fn navigation_matches_signed_reference() {
        for count in 0..=u8::MAX {
            for index in 0..=u8::MAX {
                for forward in [false, true] {
                    for ten in [false, true] {
                        for control in [false, true] {
                            assert_eq!(
                                move_index(index, count, forward, ten, control),
                                reference(index, count, forward, ten, control),
                                "index={index}, count={count}, forward={forward}, ten={ten}, control={control}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn color_boundaries() {
        for (value, slot) in [
            (i8::MIN, 0),
            (19, 0),
            (20, 1),
            (79, 1),
            (80, 2),
            (i8::MAX, 2),
        ] {
            assert_eq!(color(value), slot);
        }
    }

    #[test]
    fn contact_transitions() {
        for ((source, video, first, popup, dead), expected) in [
            ((0, 9, 8, 2, false), (1, 1, false, false)),
            ((0, 9, 8, 0, true), (9, 8, false, false)),
            ((1, 0, 8, 3, false), (1, 1, true, false)),
            ((1, 9, 8, 0, false), (9, 8, true, false)),
            ((1, 0, 8, 0, true), (0, 8, false, false)),
            ((1, 0, 8, 2, false), (0, 8, false, false)),
            ((2, 0, 8, 3, true), (1, 1, true, false)),
            ((2, 9, 8, 0, true), (9, 8, true, false)),
            ((2, 0, 8, 2, true), (0, 8, false, false)),
            ((3, 9, 8, 3, true), (7, 8, false, false)),
            ((3, 0, 8, 0, false), (0, 8, false, true)),
            ((3, 9, 8, 2, false), (9, 8, false, false)),
            ((3, 0, 8, 2, false), (0, 8, false, false)),
            ((255, 9, 8, 0, false), (9, 8, false, false)),
        ] {
            let next = contact(source, video, first, popup, dead);
            assert_eq!((next.video, next.first, next.dismiss, next.back), expected);
        }
    }
}
