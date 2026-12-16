//! Neuzeichnen aller Lichtquellen und Änderungen an einer Tür.
use crate::light_sprite::{Position, Snapshot, ACTIVE, ERASE, ON};

const REDRAW: u32 = 0x0010;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offset {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

impl Offset {
    fn hits(self, origin: Position, door: Position) -> bool {
        // Jede Summe wird einzeln auf INT16 verengt. Die Kanten bleiben unsortiert.
        let left = origin.x.wrapping_add(self.left);
        let right = origin.x.wrapping_add(self.right);
        let top = origin.y.wrapping_add(self.top);
        let bottom = origin.y.wrapping_add(self.bottom);

        door.x >= left && door.x <= right && door.y >= top && door.y <= bottom
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    RenderAll,
    Pre { door: Position, offset: Offset },
    Post { door: Position, offset: Offset },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    None,
    EraseDirty,
    DrawDirty,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PassResult {
    pub flags: u32,
    pub after_clear: u32,
    pub after_set: u32,
    pub effect: Effect,
    pub copy_position: bool,
    pub matched: bool,
}

impl PassResult {
    fn unchanged(flags: u32) -> Self {
        Self {
            flags,
            after_clear: 0,
            after_set: 0,
            effect: Effect::None,
            copy_position: false,
            matched: false,
        }
    }

    fn draw(self) -> Self {
        Self {
            after_set: ERASE,
            effect: Effect::DrawDirty,
            matched: true,
            ..self
        }
    }
}

fn active_and_on(flags: u32) -> bool {
    flags & (ACTIVE | ON) == (ACTIVE | ON)
}

/// Berechnet den Beitrag eines Platzes zum aktuellen Durchlauf.
pub fn step(slot: Snapshot, op: Operation) -> PassResult {
    let flags = slot.flags;
    let unchanged = PassResult::unchanged(flags);

    match op {
        Operation::RenderAll => {
            let result = PassResult {
                flags: flags & !ERASE,
                copy_position: true,
                matched: true,
                ..unchanged
            };
            if active_and_on(flags) {
                result.draw()
            } else {
                result
            }
        }
        Operation::Pre { door, offset } => {
            if flags & (ACTIVE | ERASE) != (ACTIVE | ERASE) || !offset.hits(slot.position, door) {
                return unchanged;
            }

            if slot.contains(slot.position) {
                // Erst löschen und markieren, dann frische Flags ändern.
                PassResult {
                    after_clear: ERASE,
                    after_set: REDRAW,
                    effect: Effect::EraseDirty,
                    matched: true,
                    ..unchanged
                }
            } else {
                PassResult {
                    flags: (flags & !ERASE) | REDRAW,
                    matched: true,
                    ..unchanged
                }
            }
        }
        Operation::Post { door, offset } => {
            if flags & REDRAW == 0 || !offset.hits(slot.position, door) {
                return unchanged;
            }

            // Der Rechtecktreffer verbraucht REDRAW auch ohne Draw und fDone.
            let result = PassResult {
                flags: flags & !REDRAW,
                ..unchanged
            };
            if active_and_on(result.flags) && slot.contains(slot.position) {
                result.draw()
            } else {
                result
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OTHER: u32 = 0x8000_0000;
    const CHANGED: u32 = 0x4000_0000;
    const POINT: Offset = Offset {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };

    fn pos(x: i16, y: i16) -> Position {
        Position { x, y }
    }

    fn slot(flags: u32, x: i16, y: i16) -> Snapshot {
        Snapshot {
            flags,
            cols: 10,
            rows: 20,
            position: pos(x, y),
        }
    }

    fn pre(door: Position) -> Operation {
        Operation::Pre {
            door,
            offset: POINT,
        }
    }

    fn post(door: Position) -> Operation {
        Operation::Post {
            door,
            offset: POINT,
        }
    }

    fn apply_masks(result: PassResult, fresh: u32) -> u32 {
        (fresh & !result.after_clear) | result.after_set
    }

    #[test]
    fn rectangle_includes_edges_and_excludes_adjacent_points() {
        let offset = Offset {
            left: -2,
            top: -3,
            right: 4,
            bottom: 5,
        };
        let origin = pos(10, 20);
        for (x, y) in [(8, 17), (14, 17), (8, 25), (14, 25), (10, 20)] {
            assert!(offset.hits(origin, pos(x, y)));
        }
        for (x, y) in [(7, 20), (15, 20), (10, 16), (10, 26)] {
            assert!(!offset.hits(origin, pos(x, y)));
        }
    }

    #[test]
    fn rectangle_wraps_both_ways_without_reordering_edges() {
        let origin = pos(i16::MAX, i16::MIN);
        let offset = Offset {
            left: 1,
            right: 2,
            top: -2,
            bottom: -1,
        };
        assert!(offset.hits(origin, pos(i16::MIN, i16::MAX - 1)));
        assert!(offset.hits(origin, pos(i16::MIN + 1, i16::MAX)));
        assert!(!offset.hits(origin, pos(i16::MIN + 2, i16::MAX)));
        assert!(!offset.hits(origin, pos(i16::MIN, i16::MAX - 2)));

        let inverted_x = Offset {
            left: 0,
            right: 1,
            ..POINT
        };
        for x in [i16::MIN, 0, i16::MAX] {
            assert!(!inverted_x.hits(pos(i16::MAX, 0), pos(x, 0)));
        }
        let inverted_y = Offset {
            top: -1,
            bottom: 0,
            ..POINT
        };
        for y in [i16::MIN, 0, i16::MAX] {
            assert!(!inverted_y.hits(pos(0, i16::MIN), pos(0, y)));
        }
    }

    #[test]
    fn render_all_clears_erase_and_copies_position_even_without_draw() {
        for state in [0, ACTIVE, ON, ACTIVE | ON] {
            let flags = state | ERASE | REDRAW | OTHER;
            let result = step(slot(flags, 10, 20), Operation::RenderAll);
            let draws = state == (ACTIVE | ON);
            assert!(result.matched && result.copy_position);
            assert_eq!(result.flags, flags & !ERASE);
            assert_eq!(result.after_clear, 0);
            assert_eq!(result.after_set, if draws { ERASE } else { 0 });
            assert_eq!(
                result.effect,
                if draws {
                    Effect::DrawDirty
                } else {
                    Effect::None
                }
            );
            assert_eq!(apply_masks(result, CHANGED), CHANGED | result.after_set);
        }
    }

    #[test]
    fn pre_and_post_use_only_strict_i32_upper_bounds() {
        for (x, y, cols, rows, inside) in [
            (9, 19, 10, 20, true),
            (10, 19, 10, 20, false),
            (9, 20, 10, 20, false),
            (11, 21, 10, 20, false),
            (-1, 19, 10, 20, true),
            (9, -1, 10, 20, true),
            (-2, -2, -1, -1, true),
            (-1, -2, -1, -1, false),
            (i16::MAX, i16::MAX, 32_768, i32::MAX, true),
            (i16::MIN, 0, i32::MIN, 20, false),
        ] {
            let before_pre = ACTIVE | ERASE | OTHER; // ON ist für Pre unerheblich.
            let s = Snapshot {
                cols,
                rows,
                ..slot(before_pre, x, y)
            };
            let result = step(s, pre(s.position));
            let expected = if inside {
                PassResult {
                    effect: Effect::EraseDirty,
                    after_clear: ERASE,
                    after_set: REDRAW,
                    ..PassResult::unchanged(before_pre)
                }
            } else {
                PassResult::unchanged(ACTIVE | REDRAW | OTHER)
            };
            assert_eq!(
                result,
                PassResult {
                    matched: true,
                    ..expected
                }
            );
            let fresh = CHANGED | ERASE | ON;
            assert_eq!(
                apply_masks(result, fresh),
                if inside { CHANGED | ON | REDRAW } else { fresh }
            );

            let s = Snapshot {
                flags: ACTIVE | ON | REDRAW | OTHER,
                ..s
            };
            let result = step(s, post(s.position));
            let base = PassResult::unchanged(ACTIVE | ON | OTHER);
            assert_eq!(result, if inside { base.draw() } else { base });
            // Beim Draw neu gesetztes REDRAW bleibt erhalten.
            assert_eq!(
                apply_masks(result, CHANGED | REDRAW),
                CHANGED | REDRAW | if inside { ERASE } else { 0 }
            );
        }
    }

    #[test]
    fn no_rectangle_hit_preserves_flags_and_post_can_clear_without_matching() {
        let door = pos(1, 1);
        let outside = pos(2, 1);
        let running = ACTIVE | ON | ERASE | REDRAW | OTHER;
        for op in [pre(outside), post(outside)] {
            assert_eq!(
                step(slot(running, 1, 1), op),
                PassResult::unchanged(running)
            );
        }

        for flags in [ERASE | OTHER, ACTIVE | OTHER] {
            assert_eq!(
                step(slot(flags, 1, 1), pre(door)),
                PassResult::unchanged(flags)
            );
        }
        let no_redraw = running & !REDRAW;
        assert_eq!(
            step(slot(no_redraw, 1, 1), post(door)),
            PassResult::unchanged(no_redraw)
        );

        for state in [0, ACTIVE, ON] {
            let flags = state | REDRAW | ERASE | OTHER;
            assert_eq!(
                step(slot(flags, 1, 1), post(door)),
                PassResult::unchanged(flags & !REDRAW)
            );
        }
    }
}
