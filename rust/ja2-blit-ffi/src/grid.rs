use crate::scroll::ScrollPoint;

pub(crate) enum GridKind {
    Tile,
    Cell,
    Center,
}

pub(crate) enum DistanceKind {
    CellRange,
    Pyth,
    PythSquared,
    Spaces,
    Cardinal,
}

pub(crate) fn out_of_bounds(old: i32, proposed: i32, cols: i32, rows: i32) -> bool {
    if cols <= 0 {
        return true;
    }

    let size = i64::from(cols) * i64::from(rows);
    let last_row_start = size - i64::from(cols);
    let rightmost = cols - 1;
    let old_col = old % cols;
    let on_bottom = i64::from(old) >= last_row_start;

    if old_col != 0 && old_col != rightmost && !on_bottom && old > cols {
        return false;
    }
    if proposed < 0 {
        return true;
    }

    let proposed_col = proposed % cols;
    (old_col == 0 && proposed_col == rightmost)
        || (old_col == rightmost && proposed_col == 0)
        || (on_bottom && i64::from(proposed) >= size)
}

pub(crate) fn step(old: i32, increment: i16, cols: i32, rows: i32) -> i32 {
    let proposed = old.wrapping_add(i32::from(increment));
    if out_of_bounds(old, proposed, cols, rows) {
        old
    } else {
        proposed
    }
}

pub(crate) fn direction_index(direction: u8) -> u8 {
    if direction > 7 {
        0
    } else {
        direction
    }
}

fn tile_coords(position: i32, cols: i32) -> ScrollPoint {
    ScrollPoint {
        x: (position % cols) as i16,
        y: (position / cols) as i16,
    }
}

fn scale_cell(value: i16, offset: i32) -> i16 {
    (i32::from(value) * 10 + offset) as i16
}

pub(crate) fn grid(position: i32, cols: i32, kind: GridKind, shared: bool) -> ScrollPoint {
    if cols <= 0 {
        return ScrollPoint::default();
    }

    let point = tile_coords(position, cols);
    let offset = match kind {
        GridKind::Tile => return point,
        GridKind::Cell => 0,
        GridKind::Center => 5,
    };

    let y = scale_cell(if shared { point.x } else { point.y }, offset);
    let x = scale_cell(if shared { y } else { point.x }, offset);
    ScrollPoint { x, y }
}

fn squared_length(row: i64, col: i64) -> u64 {
    row.unsigned_abs().pow(2) + col.unsigned_abs().pow(2)
}

pub(crate) fn distance(origin: i32, dest: i32, cols: i32, rows: i32, kind: DistanceKind) -> i32 {
    if cols <= 0 {
        return 0;
    }

    let axes = || {
        (
            i64::from(origin / cols) - i64::from(dest / cols),
            i64::from(origin % rows) - i64::from(dest % rows),
        )
    };
    let result = match kind {
        DistanceKind::CellRange => {
            let from = tile_coords(origin, cols);
            let to = tile_coords(dest, cols);
            let row = i64::from(to.y) - i64::from(from.y);
            let col = i64::from(to.x) - i64::from(from.x);
            return squared_length(row, col).isqrt() as i32 * 10;
        }
        _ if rows <= 0 => return 0,
        DistanceKind::Pyth | DistanceKind::PythSquared => {
            let (row, col) = axes();
            let squared = squared_length(i64::from(row as i16), i64::from(col as i16));
            if let DistanceKind::Pyth = kind {
                squared.isqrt() as i16
            } else {
                squared as i16
            }
        }
        DistanceKind::Spaces | DistanceKind::Cardinal => {
            let (row, col) = axes();
            let (row, col) = (row.abs() as i16, col.abs() as i16);
            if let DistanceKind::Spaces = kind {
                row.max(col)
            } else {
                row.wrapping_add(col)
            }
        }
    };
    i32::from(result)
}

pub(crate) fn turn(origin: i16, dest: i16, extended: bool) -> i16 {
    let difference = i32::from(origin) - i32::from(dest);
    let span = if extended { 32 } else { 8 };
    let magnitude = difference.abs();

    if magnitude == 0 {
        return 0;
    }
    if magnitude == span / 2 {
        return 1;
    }

    let direct = magnitude as i16;
    let wrapped = (span - magnitude) as i16;
    let direct_turn = if difference > 0 { -1 } else { 1 };
    if direct > wrapped {
        -direct_turn
    } else {
        direct_turn
    }
}

pub(crate) fn turns(origin: i8, dest: i8) -> i8 {
    let dest = i16::from(dest);
    let mut direction = i16::from(origin);
    let increment = turn(direction, dest, false);

    for missed in 0..=100 {
        direction += increment;
        if direction > 7 {
            direction = 0;
        } else if direction < 0 {
            direction = 7;
        }
        if direction == dest {
            return missed;
        }
    }
    0
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    #[test]
    fn bounds_preserves_legacy_early_exit_and_edges() {
        assert!(!out_of_bounds(6, -1, 5, 4));
        assert!(!out_of_bounds(1, 100, 5, 4));
        assert!(out_of_bounds(5, 4, 5, 4));
        assert!(out_of_bounds(4, 5, 5, 4));
        assert!(out_of_bounds(16, 20, 5, 4));
        assert!(out_of_bounds(0, 0, 1, 4));
    }

    #[test]
    fn bounds_widens_map_size_and_rejects_invalid_dimensions() {
        assert!(!out_of_bounds(i32::MAX, -1, 50_000, 50_000));
        assert!(out_of_bounds(0, 0, 0, 5));
        assert!(out_of_bounds(6, 7, 5, -1));
        assert!(out_of_bounds(6, 7, 5, 0));
        assert!(!out_of_bounds(-6, 1, 5, 0));
    }

    #[test]
    fn step_wraps_before_checking_bounds() {
        assert_eq!(step(i32::MIN, -1, 10, 10), i32::MAX);
        assert_eq!(step(5, -1, 5, 4), 5);
        assert_eq!(step(6, -1, 5, 4), 5);
        assert_eq!(step(6, -1, 5, 0), 6);
    }

    #[test]
    fn index_sanitizes_without_wrapping() {
        assert_eq!(direction_index(7), 7);
        assert_eq!(direction_index(9), 0);
        assert_eq!(direction_index(255), 0);
    }

    #[test]
    fn tile_coords_preserve_signed_remainder_and_narrowed_quotient() {
        assert_eq!(
            grid(-13, 5, GridKind::Tile, true),
            ScrollPoint { x: -3, y: -2 }
        );
        assert_eq!(
            grid(65_537, 2, GridKind::Tile, false),
            ScrollPoint { x: 1, y: -32_768 }
        );
        assert_eq!(
            grid(17, 0, GridKind::Tile, false),
            ScrollPoint { x: 0, y: 0 }
        );
    }

    #[test]
    fn shared_grid_scales_x_twice_and_returns_the_intermediate_y() {
        assert_eq!(
            grid(17, 5, GridKind::Cell, false),
            ScrollPoint { x: 20, y: 30 }
        );
        assert_eq!(
            grid(17, 5, GridKind::Cell, true),
            ScrollPoint { x: 200, y: 20 }
        );
        assert_eq!(
            grid(17, 5, GridKind::Center, true),
            ScrollPoint { x: 255, y: 25 }
        );
        assert_eq!(
            grid(4_000, 5_000, GridKind::Center, true),
            ScrollPoint {
                x: 6_839,
                y: -25_531
            }
        );
    }

    #[test]
    fn cell_range_truncates_before_scaling() {
        assert_eq!(distance(6, 0, 5, 4, DistanceKind::CellRange), 10);
        assert_eq!(distance(65_536, 0, 2, 4, DistanceKind::CellRange), 327_680);
        assert_eq!(distance(6, 0, 5, 0, DistanceKind::CellRange), 10);
    }

    #[test]
    fn space_distances_use_rows_for_column_remainders() {
        assert_eq!(distance(17, 0, 5, 4, DistanceKind::Pyth), 3);
        assert_eq!(distance(17, 0, 5, 4, DistanceKind::PythSquared), 10);
        assert_eq!(distance(17, 0, 5, 4, DistanceKind::Spaces), 3);
        assert_eq!(distance(17, 0, 5, 4, DistanceKind::Cardinal), 4);
    }

    #[test]
    fn space_distances_preserve_signed_narrowing() {
        assert_eq!(distance(32_769, 0, 1, 1, DistanceKind::Pyth), 32_767);
        assert_eq!(distance(32_768, 0, 1, 65_536, DistanceKind::Pyth), -19_196);
        assert_eq!(distance(200, 0, 1, 1, DistanceKind::PythSquared), -25_536);
        assert_eq!(distance(32_769, 0, 1, 1, DistanceKind::Spaces), 0);
        assert_eq!(distance(32_769, 0, 1, 1, DistanceKind::Cardinal), -32_767);
        assert_eq!(
            distance(20_000, 0, 1, 30_000, DistanceKind::Cardinal),
            -25_536
        );
    }

    #[test]
    fn turn_checks_full_width_ties_and_compares_narrowed_lengths() {
        assert_eq!(turn(4, 0, false), 1);
        assert_eq!(turn(20, 4, true), 1);
        assert_eq!(turn(0, 9, false), -1);
        assert_eq!(turn(0, 9, true), 1);
        assert_eq!(turn(32_767, -32_765, false), -1);
        assert_eq!(turn(32_767, -10, false), -1);
    }

    #[test]
    fn turns_counts_misses_and_keeps_the_original_increment() {
        assert_eq!(turns(2, 2), 0);
        assert_eq!(turns(7, 0), 0);
        assert_eq!(turns(0, 4), 3);
        assert_eq!(turns(9, 5), 5);
        assert_eq!(turns(0, 8), 0);
    }
}
