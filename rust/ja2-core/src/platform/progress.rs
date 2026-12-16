#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: u16,
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub start: f64,
    pub end: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Fill {
    pub last: f64,
    pub end: i32,
}

const MAX_SCREEN_DIMENSION: u16 = 32768;

fn trunc_i32(value: f64) -> Option<i32> {
    let value = value.trunc();
    if (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) {
        Some(value as i32)
    } else {
        None
    }
}

fn trunc_u16(value: f32) -> Option<u16> {
    let value = value.trunc();
    if (0.0..=f32::from(u16::MAX)).contains(&value) {
        Some(value as u16)
    } else {
        None
    }
}

pub fn rect(width: u16, height: u16, aspect: f32, mode: u32) -> Option<Rect> {
    if !(1..=MAX_SCREEN_DIMENSION).contains(&width) || !(1..=MAX_SCREEN_DIMENSION).contains(&height)
    {
        return None;
    }

    let w = f32::from(width);
    let h = f32::from(height);
    if matches!(mode, 1 | 2) && (!aspect.is_finite() || aspect < 0.0) {
        return None;
    }

    let (left, right) = if mode == 1 || (mode == 2 && aspect > w / h) {
        let calculated = trunc_i32(f64::from(h * aspect + 0.5))?;
        let center = ((i64::from(width) - i64::from(calculated)) / 2) as f32;
        let calculated = calculated as f32;
        (
            center + (calculated * 162.0 / 640.0) + 0.5,
            center + (calculated * 478.0 / 640.0) + 0.5,
        )
    } else {
        (w * 162.0 / 640.0 + 0.5, w * 478.0 / 640.0 + 0.5)
    };

    Some(Rect {
        left: trunc_u16(left)?,
        top: trunc_u16(h * 427.0 / 480.0 + 0.5)?,
        right: trunc_u16(right)?,
        bottom: trunc_u16(h * 443.0 / 480.0 + 0.5)?,
    })
}

pub fn range(start: u16, end: u16) -> Range {
    let factor = f64::from(0.01_f32);
    Range {
        start: f64::from(start) * factor,
        end: f64::from(end) * factor,
    }
}

pub fn offset(height: u16) -> u8 {
    if height > MAX_SCREEN_DIMENSION {
        return 0;
    }
    (3.0_f32 * f32::from(height) / 480.0 + 0.5) as u8
}

pub fn title(left: u16, right: u16, pixels: i16) -> u16 {
    let left = i32::from(left);
    (left + (i32::from(right) - left) / 2 - i32::from(pixels) / 2) as u16
}

pub fn fill(start: f64, end: f64, percentage: u32, left: u16, right: u16) -> Option<Fill> {
    let actual = start + (end - start) * f64::from(percentage) * 0.01;
    let last = trunc_i32((actual * 100.0).round())?;

    let left = i32::from(left);
    let right = i32::from(right);
    let raw_end = trunc_i32(f64::from(left) + (actual * f64::from(right - left)).round())?;
    let end = if raw_end < left {
        left
    } else if raw_end > right {
        right
    } else {
        raw_end
    };

    Some(Fill {
        last: f64::from(last) * 0.01,
        end,
    })
}

pub fn poll(now: u32, previous: u32) -> bool {
    now > previous.wrapping_add(200)
}

pub fn delay(enabled: bool, seconds: u32, hint: u16) -> Option<u32> {
    (enabled && seconds > 0 && hint != 0).then_some(seconds.wrapping_mul(1000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_modes_and_integer_centering() {
        let normal = Some(Rect {
            left: 162,
            top: 427,
            right: 478,
            bottom: 443,
        });
        assert_eq!(rect(640, 480, f32::NAN, 0), normal);
        assert_eq!(rect(640, 480, f32::NEG_INFINITY, u32::MAX), normal);
        assert_eq!(rect(640, 480, 0.0, 2), normal);
        assert_eq!(
            rect(640, 480, 0.0, 1).map(|r| (r.left, r.right)),
            Some((320, 320))
        );
        assert_eq!(
            rect(641, 1, 642.0, 2).map(|r| (r.left, r.right)),
            Some((163, 479))
        );
        assert_eq!(
            rect(32768, 1, 40_000.0, 2).map(|r| (r.left, r.right)),
            Some((6509, 26259))
        );
    }

    #[test]
    fn rect_checks_dimensions_and_truncated_casts() {
        assert_eq!(rect(314, 1, 640.0, 1).map(|r| r.left), Some(0));
        assert_eq!(rect(312, 1, 640.0, 1), None);
        assert_eq!(rect(640, 480, -1.0, 2), None);
        assert_eq!(rect(640, 480, f32::INFINITY, 1), None);
        assert_eq!(rect(640, 1, 2_147_483_648.0, 1), None);
        assert_eq!(rect(0, 480, 1.0, 0), None);
        assert_eq!(rect(640, 32769, 1.0, 0), None);
        assert_eq!(trunc_i32(2_147_483_647.75), Some(i32::MAX));
        assert_eq!(trunc_i32(-2_147_483_648.75), Some(i32::MIN));
        assert_eq!(trunc_i32(2_147_483_648.0), None);
        assert_eq!(trunc_i32(-2_147_483_649.0), None);
    }

    #[test]
    fn range_widens_the_factor_before_multiplication() {
        let factor = 5_368_709.0_f64 / 536_870_912.0;
        let result = range(u16::MAX, 101);
        assert_eq!(result.start.to_bits(), (65_535.0 * factor).to_bits());
        assert_eq!(result.end.to_bits(), (101.0 * factor).to_bits());
    }

    #[test]
    fn text_positions() {
        assert_eq!(offset(79), 0);
        assert_eq!(offset(80), 1);
        assert_eq!(offset(32768), 205);
        assert_eq!(offset(32769), 0);
        assert_eq!(title(6, 3, 3), 4);
        assert_eq!(title(0, 0, 3), u16::MAX);
        assert_eq!(title(u16::MAX, u16::MAX, -3), 0);
    }

    #[test]
    fn fill_rounds_ties_and_keeps_last_unclamped() {
        let positive = fill(0.0, 0.25, 50, 10, 14).expect("gültiger Füllwert");
        assert_eq!(positive.last.to_bits(), 0.13_f64.to_bits());
        assert_eq!(positive.end, 11);

        let negative = fill(-0.125, -0.125, 0, 10, 14).expect("gültiger Füllwert");
        assert_eq!(negative.last.to_bits(), (-0.13_f64).to_bits());
        assert_eq!(negative.end, 10);

        let over = fill(0.0, 1.0, 125, 10, 14).expect("gültiger Füllwert");
        assert_eq!(over.last.to_bits(), 1.25_f64.to_bits());
        assert_eq!(over.end, 14);
    }

    #[test]
    fn fill_preserves_branch_order_and_checks_both_casts() {
        assert_eq!(fill(0.25, 0.25, 0, 20, 10).map(|f| f.end), Some(20));
        assert_eq!(fill(0.0, 0.0, 0, 20, 10).map(|f| f.end), Some(10));
        assert!(fill(21_474_836.48, 21_474_836.48, 0, 0, 0).is_none());
        assert!(fill(65_536.0, 65_536.0, 0, 0, u16::MAX).is_none());
        assert!(fill(f64::NAN, 0.0, 0, 0, 1).is_none());
    }

    #[test]
    fn timers_wrap_before_comparison_or_return() {
        assert!(!poll(201, 1));
        assert!(poll(202, 1));
        assert!(!poll(99, u32::MAX - 100));
        assert!(poll(100, u32::MAX - 100));
        assert!(poll(u32::MAX - 100, u32::MAX - 100));
        assert_eq!(delay(false, 1, 1), None);
        assert_eq!(delay(true, 0, 1), None);
        assert_eq!(delay(true, 1, 0), None);
        assert_eq!(delay(true, 1, 1), Some(1000));
        assert_eq!(delay(true, 1 << 29, 1), Some(0));
    }
}
