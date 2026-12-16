//! Zustandslogik ohne Uhrzugriff, Zufall, Ton oder Grafik.

const STATIC_INTERVAL_MS: u32 = 2500;
const VC_CONTACT_FUZZY_LINE_TIME: u32 = 100;

const VC_NO_STATIC: u8 = 0;
const VC_FUZZY_LINE: u8 = 1;
const VC_STRAIGHTLINE: u8 = 2;
const VC_BW_SNOW: u8 = 4;
const VC_PIXELATE: u8 = 5;
const VC_TRANS_SNOW_IN: u8 = 6;
const VC_TRANS_SNOW_OUT: u8 = 7;

const KIND_TRANSPARENT: u8 = 0;
const KIND_LINE: u8 = 1;
const KIND_PIXELATE: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoiseFrame {
    pub last: u32,
    /// Bildindex vor dem Zurücksetzen. Beim Abdunkeln steht hier der Zähler.
    pub frame: u16,
    /// Gespeicherte Zählerbits nach einem möglichen Zurücksetzen.
    pub count: u8,
    /// Modus nach dem Zeichnen.
    pub next: u8,
}

fn elapsed_over(last: u32, now: u32, interval: u32) -> bool {
    now.wrapping_sub(last) > interval
}

pub fn tick(last: u32, now: u32) -> bool {
    elapsed_over(last, now, STATIC_INTERVAL_MS)
}

/// Wählt den neuen Modus ausgehend von VC_NO_STATIC.
pub fn sample(value: u8) -> u8 {
    match value {
        0..=14 => VC_FUZZY_LINE,
        15..=24 => VC_STRAIGHTLINE,
        25..=34 => VC_BW_SNOW,
        35..=39 => VC_PIXELATE,
        40..=79 => VC_TRANS_SNOW_OUT,
        80..=99 => VC_TRANS_SNOW_IN,
        _ => VC_NO_STATIC,
    }
}

/// Berechnet den Index und den Zustand, den der Aufrufer weiterführt.
pub fn frame(
    last: u32,
    now: u32,
    count: u8,
    kind: u8,
    mode: u8,
    limit: u8,
    forward: bool,
) -> NoiseFrame {
    let advance = elapsed_over(last, now, VC_CONTACT_FUZZY_LINE_TIME);
    let updated_last = if advance { now } else { last };
    match kind {
        KIND_TRANSPARENT => transparent(updated_last, count, mode, limit, forward, advance),
        KIND_LINE => unsigned_frame(updated_last, count, mode, limit, advance, false),
        KIND_PIXELATE => unsigned_frame(updated_last, count, mode, limit, advance, true),
        _ => NoiseFrame {
            last,
            frame: u16::from(count),
            count,
            next: mode,
        },
    }
}

fn transparent(
    last: u32,
    count: u8,
    mode: u8,
    limit: u8,
    forward: bool,
    advance: bool,
) -> NoiseFrame {
    // Vergleiche erfolgen vorzeichenbehaftet und breiter als acht Bit.
    let end = i16::from(limit) - 1;
    let mut count = count as i8;
    if advance {
        count = if forward {
            if i16::from(count) > end {
                0
            } else {
                count.wrapping_add(1)
            }
        } else if count <= 0 {
            end as i8
        } else {
            count.wrapping_sub(1)
        };
    }
    if i16::from(count) >= i16::from(limit) {
        count = end as i8;
    }

    let sprite = i16::from(count) as u16;
    let terminal = if forward {
        i16::from(count) == end
    } else {
        count == 0
    };
    let next = if !terminal {
        mode
    } else if forward {
        VC_BW_SNOW
    } else {
        VC_NO_STATIC
    };
    NoiseFrame {
        last,
        frame: sprite,
        count: if terminal { 0 } else { count as u8 },
        next,
    }
}

fn unsigned_frame(
    last: u32,
    mut count: u8,
    mode: u8,
    limit: u8,
    advance: bool,
    pixelate: bool,
) -> NoiseFrame {
    let end = i16::from(limit) - 1;
    if advance {
        count = if i16::from(count) >= end {
            0
        } else {
            count.wrapping_add(1)
        };
    }
    if !pixelate && count >= limit {
        count = end as u8;
    }

    let terminal = i16::from(count) == end;
    let next = if pixelate {
        if terminal {
            VC_NO_STATIC
        } else {
            VC_PIXELATE
        }
    } else if !terminal {
        mode
    } else if mode == VC_BW_SNOW {
        VC_TRANS_SNOW_OUT
    } else {
        VC_NO_STATIC
    };
    NoiseFrame {
        last,
        frame: u16::from(count),
        count: if terminal { 0 } else { count },
        next,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_boundaries_across_wrap() {
        assert!(!tick(u32::MAX, 2499));
        assert!(tick(u32::MAX, 2500));
        assert_eq!(
            frame(u32::MAX, 99, 255, KIND_LINE, 1, 3, false),
            NoiseFrame {
                last: u32::MAX,
                frame: 2,
                count: 0,
                next: 0
            },
        );
        assert_eq!(
            frame(u32::MAX, 100, 255, KIND_LINE, 1, 3, false),
            NoiseFrame {
                last: 100,
                frame: 0,
                count: 0,
                next: 1
            },
        );
    }

    #[test]
    fn sample_cutoffs() {
        for (input, expected) in [
            (0, 1),
            (14, 1),
            (15, 2),
            (24, 2),
            (25, 4),
            (34, 4),
            (35, 5),
            (39, 5),
            (40, 7),
            (79, 7),
            (80, 6),
            (99, 6),
            (100, 0),
            (255, 0),
        ] {
            assert_eq!(sample(input), expected, "input={input}");
        }
    }

    #[test]
    fn transparent_signed_limits() {
        for (now, count, limit, forward, sprite, stored, next) in [
            (101, 0, 0, true, 0xffff, 0, 4),
            (101, 0, 0, false, 0xffff, 255, 6),
            (101, 0, 1, true, 0, 0, 4),
            (101, 0, 1, false, 0, 0, 0),
            (100, 127, 128, true, 127, 0, 4),
            (101, 127, 128, true, 0xff80, 128, 6),
            (101, 0, 129, false, 0xff80, 128, 6),
            (101, 0, 255, false, 0xfffe, 254, 6),
        ] {
            let actual = frame(0, now, count, KIND_TRANSPARENT, 6, limit, forward);
            assert_eq!(
                (actual.frame, actual.count, actual.next),
                (sprite, stored, next),
                "now={now}, count={count}, limit={limit}, forward={forward}",
            );
        }
    }

    #[test]
    fn unsigned_zero_limit_and_pixelate_mode() {
        assert_eq!(
            frame(0, 101, 42, KIND_LINE, 4, 0, false),
            NoiseFrame {
                last: 101,
                frame: 255,
                count: 255,
                next: 4
            },
        );
        assert_eq!(
            frame(0, 101, 42, KIND_PIXELATE, 4, 0, false),
            NoiseFrame {
                last: 101,
                frame: 0,
                count: 0,
                next: 5
            },
        );
        assert_eq!(
            frame(0, 100, 255, KIND_PIXELATE, 4, 1, false),
            NoiseFrame {
                last: 0,
                frame: 255,
                count: 255,
                next: 5
            },
        );
        assert_eq!(
            frame(0, 101, 255, KIND_PIXELATE, 4, 1, false),
            NoiseFrame {
                last: 101,
                frame: 0,
                count: 0,
                next: 0
            },
        );
    }

    #[test]
    fn terminal_index_precedes_reset() {
        assert_eq!(
            frame(0, 101, 253, KIND_LINE, 4, 255, false),
            NoiseFrame {
                last: 101,
                frame: 254,
                count: 0,
                next: 7
            },
        );
        assert_eq!(
            frame(0, 101, 127, KIND_PIXELATE, 7, 129, false),
            NoiseFrame {
                last: 101,
                frame: 128,
                count: 0,
                next: 0
            },
        );
    }

    #[test]
    fn unknown_kind_preserves_state() {
        assert_eq!(
            frame(12, 700, 255, 255, 42, 0, true),
            NoiseFrame {
                last: 12,
                frame: 255,
                count: 255,
                next: 42
            },
        );
    }
}
