//! Restrict a logical mouse rectangle to whole window units.

#[derive(Clone, Copy)]
pub struct Axis {
    pub lo: i32,
    pub hi: i32,
    pub logical: i32,
    pub window: i32,
    pub pixel: i32,
    pub offset: i32,
    pub content: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Barrier {
    Invalid,
    Empty,
    Rect {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
}

/// Round the near edges up and the far edges down, as in the
/// extended-precision C++ calculation in round-to-nearest mode.
/// The second result preserves the sticky inexact flag, even on an empty clip.
pub fn barrier(horizontal: Axis, vertical: Axis) -> (Barrier, bool) {
    let (Some((x, right, dx)), Some((y, bottom, dy))) =
        (axis_bounds(horizontal), axis_bounds(vertical))
    else {
        return (Barrier::Invalid, false);
    };
    let result = if right <= x || bottom <= y {
        Barrier::Empty
    } else {
        Barrier::Rect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    };
    (result, dx || dy)
}

fn axis_bounds(a: Axis) -> Option<(i32, i32, bool)> {
    if a.logical <= 0
        || a.window <= 0
        || a.pixel <= 0
        || a.offset < 0
        || a.content <= 0
        || i64::from(a.offset) + i64::from(a.content) > i64::from(a.pixel)
        || a.lo < 0
        || a.lo >= a.hi
        || a.hi > a.logical
    {
        return None;
    }

    let logical = a.logical as u128;
    let base = a.offset as u128 * logical;
    let d = logical * a.pixel as u128;

    let edge = |i: i32| {
        let n = (base + i as u128 * a.content as u128) * a.window as u128;
        let rounded = round_product(n);
        let (floor, ceil, div_inexact) = division_bounds(rounded, d);
        (floor, ceil, rounded != n || div_inexact)
    };

    let (_, near, near_inexact) = edge(a.lo);
    let (far, _, far_inexact) = edge(a.hi);
    Some((
        i32::try_from(near).ok()?,
        i32::try_from(far).ok()?,
        near_inexact || far_inexact,
    ))
}

// Round the at-most-93-bit product to a 64-bit significand, ties to even.
fn round_product(n: u128) -> u128 {
    let shift = (u128::BITS - n.leading_zeros()).saturating_sub(64);
    if shift == 0 {
        return n;
    }

    let step = 1_u128 << shift;
    let low = n & (step - 1);
    let half = step >> 1;
    let up = low > half || (low == half && n & step != 0);
    (n & !(step - 1)) + if up { step } else { 0 }
}

fn division_bounds(n: u128, d: u128) -> (u128, u128, bool) {
    // Dividing by the odd part gives both the exactness test and floor(n/d).
    // With at most 64 significant bits in n, the quotient is representable
    // exactly when the odd part of d divides n. Neither exponent is extreme.
    let twos = d.trailing_zeros();
    let odd = d >> twos;
    let t = n / odd;
    let inexact = n != t * odd;
    let q = t >> twos;
    let r = n - q * d;

    if r == 0 {
        return (q, q, inexact);
    }
    if q == 0 {
        // With d < 2^62, rounding cannot reach either endpoint.
        return (0, 1, inexact);
    }

    // Both endpoints are even on the grid inside [q, q + 1].
    let e = q.ilog2();
    let threshold = d << e;
    if (r << 64) <= threshold {
        (q, q, inexact)
    } else if ((d - r) << 64) <= threshold {
        (q + 1, q + 1, inexact)
    } else {
        (q, q + 1, inexact)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent oracle: normalize, then generate all 64 bits by division.
    fn rounded(mut n: u128, mut d: u128) -> (u128, i32, bool) {
        if n == 0 {
            return (0, 0, false);
        }
        let mut exponent = 0;
        while n < d {
            n *= 2;
            exponent -= 1;
        }
        while n >= 2 * d {
            d *= 2;
            exponent += 1;
        }

        let mut significand = 1;
        let mut remainder = n - d;
        for _ in 0..63 {
            remainder *= 2;
            significand = 2 * significand + remainder / d;
            remainder %= d;
        }
        if 2 * remainder > d || (2 * remainder == d && significand % 2 != 0) {
            significand += 1;
        }
        (significand, exponent - 63, remainder != 0)
    }

    fn oracle_axis(a: Axis) -> (i32, i32, bool) {
        let edge = |i| {
            let l = a.logical as u128;
            let n = (a.offset as u128 * l + i as u128 * a.content as u128) * a.window as u128;
            let (s, p, lost) = rounded(n, 1);
            let n = if p < 0 { s >> -p } else { s << p };
            let (s, p, divided) = rounded(n, l * a.pixel as u128);
            if p >= 0 {
                let integer = s << p;
                (integer, integer, lost || divided)
            } else {
                let scale = 1_u128 << -p;
                (s / scale, s.div_ceil(scale), lost || divided)
            }
        };
        let near = edge(a.lo);
        let far = edge(a.hi);
        (
            i32::try_from(near.1).unwrap(),
            i32::try_from(far.0).unwrap(),
            near.2 || far.2,
        )
    }

    fn full(size: i32) -> Axis {
        Axis {
            lo: 0,
            hi: size,
            logical: size,
            window: size,
            pixel: size,
            offset: 0,
            content: size,
        }
    }

    #[test]
    fn numerator_rounding_changes_the_rectangle() {
        for (pixel, window, lo, hi, x) in [
            (2_147_483_645, 2_147_418_111, 32_767, 32_768, 2_147_418_110),
            (2_147_483_647, 2_147_418_113, 32_766, 32_767, 2_147_418_111),
        ] {
            let a = Axis {
                lo,
                hi,
                logical: 32_768,
                window,
                pixel,
                offset: pixel - 32_769,
                content: 32_769,
            };
            let d = a.logical as u128 * pixel as u128;
            let n = |i| {
                (a.offset as u128 * a.logical as u128 + i as u128 * a.content as u128)
                    * window as u128
            };
            assert_eq!(n(lo).div_ceil(d), n(hi) / d);
            assert_eq!(oracle_axis(a), (x, x + 1, true));
            assert_eq!(
                barrier(a, full(1)),
                (
                    Barrier::Rect {
                        x,
                        y: 0,
                        width: 1,
                        height: 1
                    },
                    true
                ),
            );
        }
    }

    #[test]
    fn inexact_and_empty_are_independent() {
        let half = Axis {
            lo: 1,
            logical: 2,
            hi: 2,
            ..full(1)
        };
        let third = Axis { logical: 3, ..half };
        assert_eq!(barrier(half, half), (Barrier::Empty, false));
        assert_eq!(barrier(half, third), (Barrier::Empty, true));
        assert_eq!(axis_bounds(half), Some((1, 1, false)));
        assert_eq!(axis_bounds(third), Some((1, 0, true)));
        assert_eq!(division_bounds(3, 6), (0, 1, false));
        assert_eq!(division_bounds(2, 6), (0, 1, true));
        let size = 1 << 30;
        let product = Axis {
            window: i32::MAX,
            offset: 1,
            content: size - 1,
            hi: size - 1,
            ..full(size)
        };
        assert_eq!(axis_bounds(product), Some(oracle_axis(product)));
        assert!(oracle_axis(product).2);
    }

    #[test]
    fn rounding_boundaries() {
        let base = 1_u128 << 76;
        for (n, expected) in [
            (0, 0),
            (u64::MAX as u128, u64::MAX as u128),
            ((1_u128 << 77) - 4_096, 1_u128 << 77),
            (base + 4_096, base),
            (base + 4_097, base + 8_192),
            (base + 12_288, base + 16_384),
        ] {
            assert_eq!(round_product(n), expected);
        }

        let d = 1_u128 << 61;
        assert_eq!(division_bounds(d - 1, d), (0, 1, false));
        assert_eq!(division_bounds(31 * d + 2, d), (31, 31, false));
        assert_eq!(division_bounds(31 * d + 3, d), (31, 32, false));
        assert_eq!(division_bounds(32 * d - 3, d), (31, 32, false));
        assert_eq!(division_bounds(32 * d - 2, d), (32, 32, false));
        assert_eq!(division_bounds(32 * d + 4, d), (32, 32, false));
        assert_eq!(division_bounds(32 * d + 5, d), (32, 33, false));
    }

    #[test]
    fn extremes_empty_and_invalid() {
        let max = full(i32::MAX);
        assert_eq!(axis_bounds(max), Some(oracle_axis(max)));
        assert_eq!(
            barrier(max, max),
            (
                Barrier::Rect {
                    x: 0,
                    y: 0,
                    width: i32::MAX,
                    height: i32::MAX
                },
                true
            ),
        );

        let last = Axis {
            lo: i32::MAX - 1,
            ..max
        };
        assert_eq!(axis_bounds(last), Some((i32::MAX - 1, i32::MAX, true)));
        assert_eq!(axis_bounds(last), Some(oracle_axis(last)));

        let tiny = Axis {
            lo: 1,
            hi: 2,
            window: 1,
            content: 1,
            ..max
        };
        assert_eq!(axis_bounds(tiny), Some((1, 0, true)));
        assert_eq!(axis_bounds(tiny), Some(oracle_axis(tiny)));
        assert_eq!(barrier(tiny, max), (Barrier::Empty, true));

        for invalid in [
            Axis {
                offset: i32::MAX,
                ..max
            },
            Axis { content: 0, ..max },
            Axis { logical: 0, ..max },
            Axis { pixel: 0, ..max },
            Axis { window: 0, ..max },
            Axis { offset: -1, ..max },
            Axis { lo: -1, ..max },
            Axis { hi: 0, ..max },
            Axis { hi: 2, ..full(1) },
        ] {
            assert_eq!(barrier(tiny, invalid), (Barrier::Invalid, false));
        }
    }

    #[test]
    fn compares_with_independent_oracle() {
        let mut state = 1_u64;
        let mut below = |limit: i32| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            ((state >> 32) % limit as u64) as i32
        };
        for _ in 0..4096 {
            let logical = 1 + below(i32::MAX);
            let pixel = 1 + below(i32::MAX);
            let offset = below(pixel);
            let lo = below(logical);
            let a = Axis {
                lo,
                hi: lo + 1 + below(logical - lo),
                logical,
                window: 1 + below(i32::MAX),
                pixel,
                offset,
                content: 1 + below(pixel - offset),
            };
            assert_eq!(axis_bounds(a), Some(oracle_axis(a)));
        }
    }
}
