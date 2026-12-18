//! Lichtdurchlass, Dämpfung und Schatten eines Kartenfelds.
use crate::light_path::{step_wall_blocked, Query};
use crate::light_ray::Block;
use crate::light_sprite::Position;
use crate::light_structure::{
    billboard, open_door, window, FENCE, PASSABLE, PERSON, ROOF, STRUCT_HEIGHT_CUTOFF, TRANSPARENT,
    TREE, TREE_HEIGHT_CUTOFF, WALL_STUFF, WIREFENCE,
};

/// Äußeres `None` meldet einen Abfragefehler.
pub trait Tiles {
    fn resolve(&mut self, position: Position) -> Option<u32>;
    fn outside(&mut self, tile: u32) -> Option<bool>;
    fn ground(&mut self, tile: u32) -> Option<u8>;
    fn begin(&mut self, tile: u32) -> Option<()>;
    /// `Some(None)` beendet den Strukturdurchlauf.
    fn next_flags(&mut self) -> Option<Option<u32>>;
    fn height(&mut self) -> Option<i8>;
    /// Nutzt einen separaten Cursor und lässt den Strukturdurchlauf unverändert.
    fn edge(&mut self, query: Query, position: Position) -> Option<bool>;
}

fn adjacent(from: Position, target: Position) -> bool {
    (i32::from(target.x) - i32::from(from.x)).abs() <= 1
        && (i32::from(target.y) - i32::from(from.y)).abs() <= 1
}

fn hard_block(
    from: Position,
    target: Position,
    origin: Position,
    host: &mut impl Tiles,
) -> Option<Block> {
    let dst = host.resolve(target)?;
    let src = host.resolve(from)?;
    let start = host.resolve(origin)?;
    if host.outside(dst)? || host.outside(src)? || host.outside(start)? {
        return Some(Block::Free);
    }

    if host.ground(dst)? > host.ground(src)? {
        return Some(Block::Hard);
    }
    if dst == src {
        return Some(Block::Free);
    }

    let near = adjacent(from, target);
    if near && step_wall_blocked(from, target, false, |q, p| host.edge(q, p))? {
        return Some(Block::Edge);
    }

    host.begin(dst)?;
    while let Some(flags) = host.next_flags()? {
        if flags & WALL_STUFF != 0 {
            if !near {
                if window(flags) {
                    return Some(Block::Free);
                }
                if !open_door(flags) {
                    return Some(Block::Hard);
                }
            }
            continue;
        }
        if billboard(flags, || host.height())? {
            return Some(Block::Hard);
        }
    }
    Some(Block::Free)
}

pub fn soft(target: Position, origin: Position, host: &mut impl Tiles) -> Option<bool> {
    let dst = host.resolve(target)?;
    let start = host.resolve(origin)?;
    if host.outside(dst)? || host.outside(start)? || dst == start {
        return Some(false);
    }

    host.begin(dst)?;
    while let Some(flags) = host.next_flags()? {
        if flags & TREE != 0 && (flags & PASSABLE != 0 || host.height()? <= TREE_HEIGHT_CUTOFF) {
            return Some(true);
        }

        // Nach einem erfolglosen Baumtest wird die Höhe erneut abgefragt.
        if host.height()? <= STRUCT_HEIGHT_CUTOFF
            && flags & (PERSON | ROOF | PASSABLE) == 0
            && (flags & WALL_STUFF == 0 || flags & TRANSPARENT != 0 || window(flags))
        {
            return Some(true);
        }
        if flags & (WIREFENCE | FENCE) != 0 {
            return Some(true);
        }
    }
    Some(false)
}

pub fn has_wall(from: Position, target: Position, host: &mut impl Tiles) -> Option<bool> {
    let dst = host.resolve(target)?;
    let src = host.resolve(from)?;
    if dst == src || host.outside(dst)? || host.outside(src)? {
        return Some(false);
    }

    let near = adjacent(from, target);
    host.begin(dst)?;
    while let Some(flags) = host.next_flags()? {
        if flags & WALL_STUFF != 0 {
            // Jeder Wandeintrag löst seine eigene Kantenprüfung aus.
            if !near || step_wall_blocked(from, target, true, |q, p| host.edge(q, p))? {
                return Some(true);
            }
            continue;
        }
        if billboard(flags, || host.height())? {
            return Some(true);
        }
    }
    Some(false)
}

pub fn classify(
    from: Position,
    target: Position,
    origin: Position,
    host: &mut impl Tiles,
) -> Option<Block> {
    let block = hard_block(from, target, origin, host)?;
    if block == Block::Free && soft(target, origin, host)? {
        Some(Block::Soft)
    } else {
        Some(block)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light_structure::OPEN;
    use Query::{East, Solid};

    type P = (i16, i16);
    const SRC: P = (0, 0);
    const DST: P = (1, 0);
    const START: P = (-1, 0);
    const WALL: u32 = 0x0001_0000;
    const WINDOW: u32 = 0x0002_0000;
    const DOOR: u32 = 0x0004_0000;

    fn pos((x, y): P) -> Position {
        Position { x, y }
    }

    fn xy(p: Position) -> P {
        (p.x, p.y)
    }

    #[derive(Clone, Copy, Debug)]
    enum Step {
        Resolve(P, u32),
        Outside(u32, bool),
        Ground(u32, u8),
        Begin(u32),
        Flags(u32),
        End,
        Height(Option<i8>),
        Edge(Query, P, bool),
    }
    use Step::*;

    struct Script<'a>(&'a [Step]);

    impl Script<'_> {
        fn pop(&mut self) -> Step {
            let (&step, rest) = self.0.split_first().expect("Zusätzlicher Hostaufruf");
            self.0 = rest;
            step
        }
    }

    macro_rules! take {
        ($host:ident, $pat:pat $(if $guard:expr)? => $result:expr) => {
            match $host.pop() {
                $pat $(if $guard)? => $result,
                step => panic!("Unerwarteter Skriptschritt {step:?}"),
            }
        };
    }

    impl Tiles for Script<'_> {
        fn resolve(&mut self, p: Position) -> Option<u32> {
            take!(self, Resolve(at, id) if at == xy(p) => Some(id))
        }

        fn outside(&mut self, id: u32) -> Option<bool> {
            take!(self, Outside(tile, value) if tile == id => Some(value))
        }

        fn ground(&mut self, id: u32) -> Option<u8> {
            take!(self, Ground(tile, value) if tile == id => Some(value))
        }

        fn begin(&mut self, id: u32) -> Option<()> {
            take!(self, Begin(tile) if tile == id => Some(()))
        }

        fn next_flags(&mut self) -> Option<Option<u32>> {
            match self.pop() {
                Flags(flags) => Some(Some(flags)),
                End => Some(None),
                step => panic!("Unerwarteter Skriptschritt {step:?}"),
            }
        }

        fn height(&mut self) -> Option<i8> {
            take!(self, Height(value) => value)
        }

        fn edge(&mut self, q: Query, p: Position) -> Option<bool> {
            take!(self, Edge(kind, at, value) if kind == q && at == xy(p) => Some(value))
        }
    }

    fn check<R: Eq + std::fmt::Debug>(
        steps: &[Step],
        expected: R,
        run: impl FnOnce(&mut Script<'_>) -> R,
    ) {
        let mut host = Script(steps);
        assert_eq!(run(&mut host), expected);
        assert!(host.0.is_empty(), "Übrige Skriptschritte {:?}", host.0);
    }

    #[test]
    fn hard_edge_is_distinct_and_skips_soft() {
        const MAX: u32 = u32::MAX;
        check(
            &[
                Resolve(DST, MAX),
                Resolve(SRC, 2),
                Resolve(START, 3),
                Outside(MAX, false),
                Outside(2, false),
                Outside(3, false),
                Ground(MAX, 0),
                Ground(2, 0),
                Edge(Solid, DST, false),
                Edge(East(false), SRC, true),
            ],
            Some(Block::Edge),
            |h| classify(pos(SRC), pos(DST), pos(START), h),
        );
    }

    #[test]
    fn blocked_checks_ground_before_id_equality() {
        check(
            &[
                Resolve(DST, 1),
                Resolve(SRC, 1),
                Resolve(START, 3),
                Outside(1, false),
                Outside(1, false),
                Outside(3, false),
                Ground(1, 2),
                Ground(1, 1),
            ],
            Some(Block::Hard),
            |h| hard_block(pos(SRC), pos(DST), pos(START), h),
        );
    }

    #[test]
    fn distant_open_door_then_window_ends_hard_scan() {
        const LEFT: P = (i16::MIN, 0);
        const RIGHT: P = (i16::MAX, 0);
        check(
            &[
                Resolve(RIGHT, 1),
                Resolve(LEFT, 2),
                Resolve(START, 3),
                Outside(1, false),
                Outside(2, false),
                Outside(3, false),
                Ground(1, 0),
                Ground(2, 0),
                Begin(1),
                Flags(DOOR | OPEN),
                Flags(WINDOW),
            ],
            Some(Block::Free),
            |h| hard_block(pos(LEFT), pos(RIGHT), pos(START), h),
        );
    }

    #[test]
    fn soft_skips_solid_wall_and_reads_tree_height_twice() {
        check(
            &[
                Resolve(DST, 1),
                Resolve(START, 3),
                Outside(1, false),
                Outside(3, false),
                Begin(1),
                Flags(WALL),
                Height(Some(2)),
                Flags(TREE),
                Height(Some(4)),
                Height(Some(2)),
            ],
            Some(true),
            |h| soft(pos(DST), pos(START), h),
        );
    }

    #[test]
    fn soft_propagates_height_error_before_fence() {
        check(
            &[
                Resolve(DST, 1),
                Resolve(START, 3),
                Outside(1, false),
                Outside(3, false),
                Begin(1),
                Flags(FENCE),
                Height(None),
            ],
            None,
            |h| soft(pos(DST), pos(START), h),
        );
    }

    #[test]
    fn wall_checks_each_piece_then_reads_billboard_height_twice() {
        check(
            &[
                Resolve(DST, 1),
                Resolve(SRC, 2),
                Outside(1, false),
                Outside(2, false),
                Begin(1),
                Flags(WALL),
                Edge(Solid, DST, false),
                Edge(East(true), SRC, false),
                Flags(WINDOW),
                Edge(Solid, DST, false),
                Edge(East(true), SRC, false),
                Flags(TREE),
                Height(Some(3)),
                Height(Some(3)),
            ],
            Some(true),
            |h| has_wall(pos(SRC), pos(DST), h),
        );
    }

    #[test]
    fn wall_checks_id_equality_before_bounds() {
        check(&[Resolve(DST, 1), Resolve(SRC, 1)], Some(false), |h| {
            has_wall(pos(SRC), pos(DST), h)
        });
    }

    #[test]
    fn classify_restarts_scan_for_soft_and_passable_tree_skips_height() {
        check(
            &[
                Resolve(DST, 1),
                Resolve(SRC, 2),
                Resolve(START, 3),
                Outside(1, false),
                Outside(2, false),
                Outside(3, false),
                Ground(1, 0),
                Ground(2, 0),
                Edge(Solid, DST, false),
                Edge(East(false), SRC, false),
                Begin(1),
                Flags(WALL),
                Flags(TREE | PASSABLE),
                Height(Some(4)),
                End,
                Resolve(DST, 1),
                Resolve(START, 3),
                Outside(1, false),
                Outside(3, false),
                Begin(1),
                Flags(WALL),
                Height(Some(2)),
                Flags(TREE | PASSABLE),
            ],
            Some(Block::Soft),
            |h| classify(pos(SRC), pos(DST), pos(START), h),
        );
    }
}
