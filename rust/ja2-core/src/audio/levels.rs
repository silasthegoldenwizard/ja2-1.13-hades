//! Lautstärkestufen und Panorama nach der Projektion auf den Bildschirm.

pub fn cap(request: u32) -> u32 {
    request.min(127)
}

/// Division und Produkt erfolgen in einfacher Genauigkeit. Erst danach
/// wird für die Addition von 0,5 zur doppelten Genauigkeit gewechselt.
pub fn scale(input: u32, level: u32) -> Option<u32> {
    let relative = input as f32 / 127.0;
    let biased = f64::from(relative * level as f32) + 0.5;
    (biased < 4294967296.0).then_some(biased as u32)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Axis {
    pub start: i16,
    pub end: i16,
    pub position: i16,
}

impl Axis {
    fn span(self) -> i32 {
        i32::from(self.end) - i32::from(self.start)
    }

    fn half(self) -> i32 {
        self.span() / 2
    }

    fn offset(self) -> i16 {
        let middle = i32::from(self.start) + self.half();
        (middle as i16).wrapping_sub(self.position)
    }

    fn distance(self) -> i32 {
        // Das Zwischenfeld des Originals ist auch nach abs vorzeichenbehaftet.
        i32::from(self.offset().wrapping_abs())
    }

    fn limit(self) -> Option<i16> {
        i16::try_from(self.span() * 3 / 2).ok()
    }
}

pub fn pan(x: Axis) -> u8 {
    if x.distance() <= 64 {
        return 128;
    }
    match (x.offset() > 0, x.distance() > x.half()) {
        (true, true) => 0,
        (true, false) => 96,
        (false, true) => 255,
        (false, false) => 160,
    }
}

pub fn discrete(x: Axis, y: Axis, initial: i8) -> i32 {
    let volume = i32::from(initial);
    if (x.distance() > 64 || y.distance() > 64)
        && (x.distance() > x.half() || y.distance() > y.half())
    {
        (volume - 25).max(25)
    } else {
        volume
    }
}

fn length(x: i16, y: i16) -> f64 {
    let x = f64::from(x);
    let y = f64::from(y);
    (x * x + y * y).sqrt()
}

/// Positionierte Töne werden entlang der Diagonale gedämpft. Die
/// ursprüngliche Skalierung kürzt die beiden Radien vor der Norm.
pub fn continuous(x: Axis, y: Axis, initial: i8) -> Option<i8> {
    let limit = length(x.limit()?, y.limit()?);
    let distance = length(x.offset(), y.offset());
    if distance == 0.0 {
        return Some(initial);
    }
    if limit == 0.0 {
        return None;
    }
    let factor = (limit - distance.min(limit)) / limit;
    Some((f64::from(initial) * factor) as i8)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn axis(half: i16, position: i16) -> Axis {
        Axis {
            start: -half,
            end: half,
            position,
        }
    }

    #[test]
    fn pan_uses_strict_boundaries_and_signed_narrowing() {
        for (pos, expected) in [
            (-101, 0),
            (-100, 96),
            (-65, 96),
            (-64, 128),
            (64, 128),
            (65, 160),
            (100, 160),
            (101, 255),
            (i16::MIN, 128),
        ] {
            assert_eq!(pan(axis(100, pos)), expected);
        }
        let x = Axis {
            start: 4,
            end: -1,
            position: 67,
        };
        assert_eq!((x.half(), x.offset(), pan(x)), (-2, -65, 255));
    }

    #[test]
    fn discrete_tests_both_axes_in_each_condition() {
        assert_eq!(discrete(axis(100, 65), axis(20, 21), 80), 55);
        assert_eq!(discrete(axis(100, 64), axis(20, 21), 80), 80);
        assert_eq!(discrete(axis(50, 0), axis(100, 101), -70), 25);
        assert_eq!(discrete(axis(50, 0), axis(100, 100), -70), -70);
    }

    #[test]
    fn continuous_distances_include_negative_and_coincident_points() {
        let center = axis(0, 0);
        assert_eq!(continuous(center, center, -8), Some(-8));
        assert_eq!(continuous(center, axis(0, 1), 8), None);
        assert_eq!(continuous(axis(200, 300), center, 127), Some(63));
        assert_eq!(continuous(axis(200, -300), center, -127), Some(-63));
        assert_eq!(continuous(axis(200, 601), center, 127), Some(0));
        assert_eq!(continuous(axis(10923, 0), center, 1), None);
        assert_eq!(continuous(axis(10922, i16::MIN), center, 127), Some(0));
    }

    #[test]
    fn level_and_conversion_limits() {
        for i in [0, 1, 126, 127, 128, u32::MAX] {
            assert_eq!(cap(i), if i > 127 { 127 } else { i });
            assert_eq!(scale(i, 0), Some(0));
        }
        assert_eq!(scale(u32::MAX, 127), None);
        assert_eq!(scale(127, 127), Some(127));
        assert_eq!(scale(64, 1), Some(1));
        assert_eq!(scale(63, 1), Some(0));
    }
}

#[cfg(test)]
mod round_tests {
    use super::scale;

    // Rundet (a/b) * 2^e auf 24 signifikante Bits, zur nächsten
    // Zahl und bei Gleichstand zur geraden. Ergebnis: q * 2^p.
    fn round24(a: u128, b: u128, e: i32) -> (u128, i32) {
        // Alle Aufrufe haben 0 < a < 2^32 und 1 <= b <= 255.
        let mut l = b.leading_zeros() as i32 - a.leading_zeros() as i32;
        let below = if l >= 0 { a < b << l } else { a << -l < b };
        if below {
            l -= 1;
        }
        // Jetzt ist l = floor(log2(a/b)), also -8 <= l <= 31.
        // Die Vergleichs- und Skalierungsschübe sind höchstens 31,
        // ihre Operanden haben höchstens 32 Bits. Auch 2*r passt.
        let s = 23 - l;
        let (num, den) = if s >= 0 { (a << s, b) } else { (a, b << -s) };
        let mut q = num / den;
        let r = num % den;
        if 2 * r > den || (2 * r == den && q & 1 != 0) {
            q += 1;
        }

        let p = e - s;
        if q == 1 << 24 {
            (q >> 1, p + 1)
        } else {
            (q, p)
        }
    }

    fn model(n: u32, k: u32) -> Option<u32> {
        let m = 127_u32;
        if n == 0 || k == 0 {
            return Some(0);
        }

        // m und k sind in binary32 exakt. q hat jeweils 24 Bits,
        // daher hat auch das ungerundete Produkt q*k höchstens 32 Bits.
        let (q, e) = round24(n as u128, 1, 0);
        let (q, e) = round24(q, m as u128, e);
        let (q, e) = round24(q * k as u128, 1, e);

        // Das gerundete Produkt liegt in [2^-8, 2^40), also
        // -31 <= e <= 16. Auf dem gemeinsamen Raster 2^base hat
        // die Summe mit 1/2 höchstens 41 Bits: Die Fortsetzung und
        // Addition sind somit in binary64 exakt und passen in u128.
        let base = e.min(-1);
        let sum = (q << (e - base)) + (1u128 << (-1 - base));
        let result = sum >> -base;
        u32::try_from(result).ok()
    }

    #[test]
    fn compare_binary32_chain_to_exact_integer_model() {
        let mut differs = false;
        for k in 0..=127 {
            for n in (0..=1024).chain([
                0x00ff_ffff,
                0x0100_0000,
                0x0100_0001,
                0x8000_0000,
                u32::MAX - 255,
                u32::MAX,
            ]) {
                let computed = scale(n, k);
                assert_eq!(computed, model(n, k));
                let exact = (u64::from(n) * u64::from(k) + 63) / 127;
                differs |= computed.is_some_and(|x| u64::from(x) != exact);
            }
        }
        assert!(differs);
    }
}
