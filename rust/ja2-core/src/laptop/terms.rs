#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price {
    pub weekly: u32,
    pub biweekly: u32,
    pub daily: i16,
    pub deposit: u16,
    pub extra: u16,
    pub duration: u8,
    pub medical: bool,
    pub client: bool,
    pub buy: bool,
}

pub fn price(input: Price) -> i32 {
    let mut total = match input.duration {
        0 => i32::from(input.daily),
        1 => input.weekly as i32,
        2 => input.biweekly as i32,
        _ => 0,
    };
    if input.medical && !input.client {
        total = total.wrapping_add(i32::from(input.deposit));
    }
    if input.buy {
        total = total.wrapping_add(i32::from(input.extra));
    }
    total
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lights {
    pub y: [u32; 5],
    pub x: [u16; 2],
    pub green: u32,
}

pub fn lights(
    left: u16,
    right: u16,
    top: u16,
    duration: u8,
    buy: u8,
    press_duration: bool,
    press_buy: bool,
) -> Lights {
    let mut result = Lights {
        y: [0; 5],
        x: [left.wrapping_add(105), right.wrapping_add(105)],
        green: 0,
    };

    let rows = [
        (0, duration, press_duration),
        (1, duration, press_duration),
        (2, duration, press_duration),
        (0, buy, press_buy),
        (1, buy, press_buy),
    ];
    for (bit, (y, (row, selection, pressed))) in result.y.iter_mut().zip(rows).enumerate() {
        let selected = row == selection;
        let base = top.wrapping_add(23 * u16::from(row));
        *y = u32::from(base) + if selected && pressed { 8 } else { 7 };
        if selected {
            result.green |= 1 << bit;
        }
    }
    result
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Terms {
    pub down: bool,
    pub up: bool,
    pub lost: bool,
    /// Bei 1 wird die Uhr vor der Preisberechnung gelesen, bei 2 danach. 0 überspringt die Abfrage.
    pub clock: u8,
}

pub fn terms(flags: u32, reason: u32, choice: u8) -> Terms {
    if flags & 1 == 0 {
        return Terms::default();
    }

    let up = reason & 8 != 0;
    Terms {
        down: reason & 4 != 0,
        up,
        lost: reason & 64 != 0,
        clock: match (up, choice) {
            (false, _) => 0,
            (true, 0) => 1,
            (true, _) => 2,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{lights, price, terms, Lights, Price, Terms};

    const BASE: Price = Price {
        weekly: i32::MAX as u32,
        biweekly: u32::MAX,
        daily: i16::MIN,
        deposit: 1,
        extra: 1,
        duration: 0,
        medical: false,
        client: false,
        buy: false,
    };

    #[test]
    fn price_endpoints_and_wrap() {
        assert_eq!(price(BASE), i32::from(i16::MIN));
        assert_eq!(
            price(Price {
                daily: i16::MAX,
                ..BASE
            }),
            i32::from(i16::MAX)
        );
        assert_eq!(
            price(Price {
                duration: 1,
                ..BASE
            }),
            i32::MAX
        );
        assert_eq!(
            price(Price {
                duration: 1,
                medical: true,
                ..BASE
            }),
            i32::MIN
        );
        assert_eq!(
            price(Price {
                duration: 2,
                ..BASE
            }),
            -1
        );
        assert_eq!(
            price(Price {
                duration: 2,
                buy: true,
                ..BASE
            }),
            0
        );
    }

    #[test]
    fn unknown_duration_still_applies_charges() {
        let input = Price {
            duration: u8::MAX,
            medical: true,
            buy: true,
            deposit: u16::MAX,
            extra: u16::MAX,
            ..BASE
        };
        assert_eq!(price(input), 131_070);
        assert_eq!(
            price(Price {
                client: true,
                ..input
            }),
            65_535
        );
    }

    #[test]
    fn light_coordinates_wrap_only_before_fill_offset() {
        assert_eq!(
            lights(u16::MAX, u16::MAX - 104, u16::MAX, 2, 0, true, true),
            Lights {
                y: [65_542, 29, 53, 65_543, 29],
                x: [104, 0],
                green: 0b01100,
            }
        );
        assert_eq!(lights(0, 0, u16::MAX - 22, 0, 0, false, false).y[1], 7);
    }

    #[test]
    fn light_selection_endpoints() {
        assert_eq!(
            lights(0, 0, 0, 0, 1, false, false),
            Lights {
                y: [7, 30, 53, 7, 30],
                x: [105, 105],
                green: 0b10001,
            }
        );
        assert_eq!(
            lights(0, 0, 0, 3, 2, true, true),
            Lights {
                y: [7, 30, 53, 7, 30],
                x: [105, 105],
                green: 0,
            }
        );
    }

    #[test]
    fn combined_button_events() {
        let reason = 4 | 8 | 64;
        let combined = Terms {
            down: true,
            up: true,
            lost: true,
            clock: 1,
        };
        assert_eq!(terms(2, reason, 0), Terms::default());
        assert_eq!(terms(3, reason, 0), combined);
        assert_eq!(
            terms(1, reason, u8::MAX),
            Terms {
                clock: 2,
                ..combined
            }
        );
        assert_eq!(
            terms(1, 4 | 64, 0),
            Terms {
                up: false,
                clock: 0,
                ..combined
            }
        );
    }
}
