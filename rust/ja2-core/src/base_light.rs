const BRIGHTEST: u8 = 1;
const DARKEST: u8 = 15;
const DUSK_CUTOFF: u8 = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BaseLightAction {
    Set,
    Add,
    Subtract,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BaseLight {
    pub ambient: u8,
    pub tile: u8,
}

/// Nur Set begrenzt den Kachelwert. Add und Subtract begrenzen das Grundlicht einseitig.
pub fn base_light(action: BaseLightAction, ambient: u8, amount: u8) -> BaseLight {
    let (ambient, tile) = match action {
        BaseLightAction::Set => (amount, amount.clamp(BRIGHTEST, DARKEST)),
        BaseLightAction::Add => (ambient.saturating_sub(amount).max(BRIGHTEST), amount),
        BaseLightAction::Subtract => (
            (u16::from(ambient) + u16::from(amount)).min(u16::from(DARKEST)) as u8,
            amount,
        ),
    };

    BaseLight { ambient, tile }
}

pub fn shadows(ambient: u8) -> bool {
    ambient < DUSK_CUTOFF
}

/// Nur für einen gefundenen Knoten aufrufen. Den Strukturbonus liefert C++.
pub fn true_light(natural: u8, sum: u8, fake: u8, bonus: i32) -> u8 {
    let shade = i64::from(natural) - i64::from(sum) + i64::from(fake) + i64::from(bonus);
    shade.clamp(i64::from(BRIGHTEST), i64::from(DARKEST)) as u8
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MapDimensions {
    pub cols: i32,
    pub rows: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TilePosition {
    pub x: i16,
    pub y: i16,
}

/// Inklusive relative Grenzen. DX läuft außen und DY innen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LightBounds {
    pub x_lo: i8,
    pub x_hi: i8,
    pub y_lo: i8,
    pub y_hi: i8,
}

impl LightBounds {
    pub const EMPTY: Self = Self {
        x_lo: 0,
        x_hi: -1,
        y_lo: 0,
        y_hi: -1,
    };
}

/// Das alte Gitter adressiert eine zusammenhängende Fläche mit vorzeichenbehafteten Indizes.
pub fn light_bounds(
    position: TilePosition,
    dimensions: MapDimensions,
    improved: bool,
) -> LightBounds {
    let MapDimensions { cols, rows } = dimensions;
    if cols <= 0 || rows <= 0 || cols.checked_mul(rows).is_none() {
        return LightBounds::EMPTY;
    }

    let (lo, hi) = if improved { (-2, 1) } else { (0, 0) };
    let Some((x_lo, x_hi)) = clip_axis(position.x, cols, lo, hi) else {
        return LightBounds::EMPTY;
    };
    let Some((y_lo, y_hi)) = clip_axis(position.y, rows, lo, hi) else {
        return LightBounds::EMPTY;
    };

    LightBounds {
        x_lo,
        x_hi,
        y_lo,
        y_hi,
    }
}

fn clip_axis(position: i16, size: i32, lo: i32, hi: i32) -> Option<(i8, i8)> {
    let position = i64::from(position);
    let lo = i64::from(lo).max(-position);
    let hi = i64::from(hi).min(i64::from(size) - 1 - position);
    if lo > hi {
        return None;
    }
    Some((lo as i8, hi as i8))
}

#[cfg(test)]
mod tests {
    use super::*;
    use BaseLightAction::{Add, Set, Subtract};

    #[test]
    fn base_light_keeps_the_one_sided_limits() {
        for (action, old, amount, ambient, tile) in [
            (Set, 9, 0, 0, 1),
            (Set, 9, 255, 255, 15),
            (Add, 255, 0, 255, 0),
            (Add, 0, 255, 1, 255),
            (Subtract, 0, 0, 0, 0),
            (Subtract, 255, 255, 15, 255),
        ] {
            assert_eq!(base_light(action, old, amount), BaseLight { ambient, tile });
        }
    }

    #[test]
    fn base_light_sequence_and_shadow_cutoff() {
        let mut ambient = 0;
        for (action, amount, expected, enabled) in [
            (Set, 8, 8, false),
            (Add, 1, 7, true),
            (Subtract, 1, 8, false),
            (Subtract, 20, 15, false),
            (Add, 20, 1, true),
        ] {
            ambient = base_light(action, ambient, amount).ambient;
            assert_eq!(ambient, expected);
            assert_eq!(shadows(ambient), enabled);
        }
        assert!(shadows(0));
        assert!(!shadows(255));
    }

    #[test]
    fn true_light_uses_signed_intermediates() {
        for (natural, sum, fake, bonus, expected) in [
            (4, 10, 9, 2, 5),
            (0, 255, 0, 0, 1),
            (255, 0, 255, 0, 15),
            (0, 255, 0, i32::MIN, 1),
            (255, 0, 255, i32::MAX, 15),
            (8, 0, 0, -3, 5),
        ] {
            assert_eq!(true_light(natural, sum, fake, bonus), expected);
        }
    }

    fn bounds(x: i16, y: i16, cols: i32, rows: i32, improved: bool) -> (i8, i8, i8, i8) {
        let b = light_bounds(
            TilePosition { x, y },
            MapDimensions { cols, rows },
            improved,
        );
        (b.x_lo, b.x_hi, b.y_lo, b.y_hi)
    }

    #[test]
    fn bounds_clip_each_axis_and_normalize_empty_results() {
        for (x, y, cols, rows, improved, expected) in [
            (0, 0, 1, 1, false, (0, 0, 0, 0)),
            (-1, 0, 3, 5, false, (0, -1, 0, -1)),
            (-1, -1, 3, 5, true, (1, 1, 1, 1)),
            (4, 6, 3, 5, true, (-2, -2, -2, -2)),
            (2, 7, 3, 5, true, (0, -1, 0, -1)),
            (i16::MIN, 0, i32::MAX, 1, true, (0, -1, 0, -1)),
            (i16::MAX, 0, i32::MAX, 1, true, (-2, 1, 0, 0)),
            (0, i16::MAX, 1, i32::MAX, true, (0, 0, -2, 1)),
            (0, i16::MIN, 1, i32::MAX, true, (0, -1, 0, -1)),
            (0, 0, i32::MAX, 2, true, (0, -1, 0, -1)),
            (0, 0, i32::MIN, i32::MIN, true, (0, -1, 0, -1)),
            (0, 0, 5, 0, true, (0, -1, 0, -1)),
        ] {
            assert_eq!(bounds(x, y, cols, rows, improved), expected);
        }
    }

    #[test]
    fn offsets_follow_dx_then_dy_as_dimensions_change() {
        let small = [(-1, -2)];
        let large = [
            (-1, -2),
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -2),
            (0, -1),
            (0, 0),
            (0, 1),
            (1, -2),
            (1, -1),
            (1, 0),
            (1, 1),
        ];

        for (cols, rows, expected) in [
            (1, 1, small.as_slice()),
            (3, 5, large.as_slice()),
            (1, 1, small.as_slice()),
        ] {
            let (x_lo, x_hi, y_lo, y_hi) = bounds(1, 2, cols, rows, true);
            let offsets: Vec<_> = (x_lo..=x_hi)
                .flat_map(|dx| (y_lo..=y_hi).map(move |dy| (dx, dy)))
                .collect();
            assert_eq!(offsets.as_slice(), expected);
        }
    }
}
