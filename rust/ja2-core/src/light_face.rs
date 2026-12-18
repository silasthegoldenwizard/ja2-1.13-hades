//! Sichtbarkeit der kameraseitigen Flächen von Türen, Wänden und sonstigen Strukturen.
use crate::light_path::{march_clear, Query};
use crate::light_sprite::Position;

use crate::light_structure::{
    billboard, full_wall, open_door, INSIDE_BOTTOM_CORNER, INSIDE_TOP_LEFT, INSIDE_TOP_RIGHT,
    OUTSIDE_BOTTOM_CORNER, OUTSIDE_TOP_LEFT, OUTSIDE_TOP_RIGHT, WALL_STUFF,
};

/// Äußeres `None` meldet einen Vertragsfehler. Inneres `None` bedeutet
/// keinen gültigen DB-Knoten bzw. Listenende.
pub trait Structures {
    fn outside(&mut self, tile: u32) -> Option<bool>;
    fn node(&mut self) -> Option<Option<u16>>;
    /// Rückt den Cursor vor. Feldabfragen gelten der gelieferten Struktur.
    fn next_flags(&mut self) -> Option<Option<u32>>;
    fn height(&mut self) -> Option<i8>;
    fn orientation(&mut self) -> Option<u8>;
}

fn same_wall_edge(a: u16, b: u16) -> bool {
    a == b
        || matches!(
            (a, b),
            (INSIDE_TOP_LEFT, OUTSIDE_TOP_LEFT)
                | (OUTSIDE_TOP_LEFT, INSIDE_TOP_LEFT)
                | (INSIDE_TOP_RIGHT, OUTSIDE_TOP_RIGHT)
                | (OUTSIDE_TOP_RIGHT, INSIDE_TOP_RIGHT)
        )
}

/// `ids` enthält Ziel, Quelle des letzten Schritts und Lichtursprung.
pub fn lit<H: Structures>(
    target: Position,
    origin: Position,
    ids: [u32; 3],
    host: &mut H,
    mut query: impl FnMut(&mut H, Query, Position) -> Option<bool>,
) -> Option<bool> {
    let [target_id, source_id, origin_id] = ids;
    if (target_id == source_id && target_id != origin_id)
        || host.outside(target_id)?
        || host.outside(source_id)?
    {
        return Some(false);
    }

    let Some(node_orientation) = host.node()? else {
        return Some(true);
    };

    let mut has_billboard = false;
    let mut has_full_wall = false;
    let mut door_orientation = None;

    while let Some(flags) = host.next_flags()? {
        if flags & WALL_STUFF == 0 && billboard(flags, || host.height())? {
            has_billboard = true;
        } else if full_wall(flags, || host.orientation())? {
            has_full_wall = true;
        } else if open_door(flags) {
            let orientation = u16::from(host.orientation()?);
            if same_wall_edge(orientation, node_orientation) {
                door_orientation = Some(orientation);
            }
        }
    }

    let south = Position {
        x: target.x,
        y: target.y.wrapping_add(1),
    };
    let east = Position {
        x: target.x.wrapping_add(1),
        y: target.y,
    };
    let from_south = origin.y > target.y;
    let from_east = origin.x > target.x;
    let mut reaches = |front| march_clear(origin, front, |kind, point| query(host, kind, point));

    // Bei Türen vergleicht C++ mit der um eins verringerten Koordinate in 32 Bit.
    match node_orientation {
        INSIDE_TOP_LEFT | OUTSIDE_TOP_LEFT => {
            let (plane, front) = match door_orientation {
                Some(OUTSIDE_TOP_LEFT) => (origin.x >= target.x, south),
                Some(_) => (origin.x >= target.x, target),
                None => (from_south, south),
            };
            Some(plane && reaches(front)?)
        }
        INSIDE_TOP_RIGHT | OUTSIDE_TOP_RIGHT => {
            let (plane, front) = match door_orientation {
                Some(OUTSIDE_TOP_RIGHT) => (origin.y >= target.y, east),
                Some(_) => (origin.y >= target.y, target),
                None => (from_east, east),
            };
            Some(plane && reaches(front)?)
        }
        orientation => {
            if has_full_wall || matches!(orientation, INSIDE_BOTTOM_CORNER | OUTSIDE_BOTTOM_CORNER)
            {
                Some((from_south && reaches(south)?) || (from_east && reaches(east)?))
            } else {
                Some(!has_billboard || from_south || from_east)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light_structure::{OPEN, PASSABLE, PERSON, ROOF, TREE, WIREFENCE};

    const WALL: u32 = 0x0001_0000;
    const DOOR: u32 = 0x0008_0000;

    #[derive(Clone, Copy, Debug)]
    enum Call {
        Outside(u32, Option<bool>),
        Node(Option<Option<u16>>),
        Flags(Option<Option<u32>>),
        Height(Option<i8>),
        Orientation(Option<u8>),
    }

    use Call::{Flags, Height, Node, Orientation, Outside};

    struct Script<'a>(core::slice::Iter<'a, Call>);

    impl Structures for Script<'_> {
        fn outside(&mut self, tile: u32) -> Option<bool> {
            match self.0.next().copied() {
                Some(Outside(expected, reply)) if tile == expected => reply,
                other => panic!("outside({tile}): {other:?}"),
            }
        }

        fn node(&mut self) -> Option<Option<u16>> {
            match self.0.next().copied() {
                Some(Node(reply)) => reply,
                other => panic!("node(): {other:?}"),
            }
        }

        fn next_flags(&mut self) -> Option<Option<u32>> {
            match self.0.next().copied() {
                Some(Flags(reply)) => reply,
                other => panic!("next_flags(): {other:?}"),
            }
        }

        fn height(&mut self) -> Option<i8> {
            match self.0.next().copied() {
                Some(Height(reply)) => reply,
                other => panic!("height(): {other:?}"),
            }
        }

        fn orientation(&mut self) -> Option<u8> {
            match self.0.next().copied() {
                Some(Orientation(reply)) => reply,
                other => panic!("orientation(): {other:?}"),
            }
        }
    }

    const IN_BOUNDS: [Call; 2] = [Outside(10, Some(false)), Outside(11, Some(false))];
    const IDS: [u32; 3] = [10, 11, 12];
    const END: Call = Flags(Some(None));

    fn pos(x: i16, y: i16) -> Position {
        Position { x, y }
    }

    fn check(
        target: Position,
        origin: Position,
        ids: [u32; 3],
        calls: &[Call],
        rays: &[(Query, i16, i16, Option<bool>)],
        expected: Option<bool>,
    ) {
        let mut host = Script(calls.iter());
        let mut rays = rays.iter().copied();
        let actual = lit(target, origin, ids, &mut host, |_, kind, p| {
            let (expected_kind, x, y, reply) = rays.next().expect("Unerwartete Wegabfrage");
            assert_eq!((kind, p.x, p.y), (expected_kind, x, y));
            reply
        });
        assert_eq!(actual, expected);
        assert!(host.0.next().is_none(), "Host-Aufruf fehlt");
        assert!(rays.next().is_none(), "Wegabfrage fehlt");
    }

    #[test]
    fn same_edge_keeps_exact_equality_and_only_merges_straight_pairs() {
        let orientations = [0, 1, 2, 3, 4, 5, 6, 7, 257, u16::MAX];
        for a in orientations {
            for b in orientations {
                let expected = a == b || [(1, 3), (3, 1), (2, 4), (4, 2)].contains(&(a, b));
                assert_eq!(same_wall_edge(a, b), expected, "{a}, {b}");
            }
        }
    }

    #[test]
    fn early_returns_read_only_the_required_fields() {
        let p = pos(0, 0);
        check(p, p, [10, 10, 12], &[], &[], Some(false));
        check(p, p, IDS, &[Outside(10, Some(true))], &[], Some(false));
        check(p, p, IDS, &[Outside(10, None)], &[], None);
        check(
            p,
            p,
            IDS,
            &[IN_BOUNDS[0], Outside(11, Some(true))],
            &[],
            Some(false),
        );
        check(p, p, IDS, &[IN_BOUNDS[0], Outside(11, None)], &[], None);
        for (node, expected) in [(Some(None), Some(true)), (None, None)] {
            check(
                p,
                p,
                IDS,
                &[IN_BOUNDS[0], IN_BOUNDS[1], Node(node)],
                &[],
                expected,
            );
        }
        check(
            p,
            p,
            IDS,
            &[IN_BOUNDS[0], IN_BOUNDS[1], Node(Some(Some(0))), Flags(None)],
            &[],
            None,
        );
    }

    #[test]
    fn heights_follow_tree_short_circuit_and_precede_exclusions() {
        check(
            pos(0, 0),
            pos(-1, -1),
            IDS,
            &[
                IN_BOUNDS[0],
                IN_BOUNDS[1],
                Node(Some(Some(0))),
                Flags(Some(Some(TREE))),
                Height(Some(4)),
                Flags(Some(Some(TREE))),
                Height(Some(3)),
                Height(Some(3)),
                Flags(Some(Some(TREE | PASSABLE))),
                Height(Some(4)),
                Flags(Some(Some(WALL | TREE))),
                Orientation(Some(1)),
                END,
            ],
            &[],
            Some(false),
        );
        for flags in [PASSABLE, PERSON, ROOF, WIREFENCE] {
            for (height, expected) in [(Some(4), Some(true)), (None, None)] {
                let calls = [
                    IN_BOUNDS[0],
                    IN_BOUNDS[1],
                    Node(Some(Some(0))),
                    Flags(Some(Some(flags))),
                    Height(height),
                    END,
                ];
                let count = if height.is_some() {
                    calls.len()
                } else {
                    calls.len() - 1
                };
                check(pos(0, 0), pos(-1, -1), IDS, &calls[..count], &[], expected);
            }
        }
    }

    #[test]
    fn last_matching_door_sets_the_front_even_after_a_nonmatching_door() {
        check(
            pos(10, 10),
            pos(10, 12),
            IDS,
            &[
                IN_BOUNDS[0],
                IN_BOUNDS[1],
                Node(Some(Some(1))),
                Flags(Some(Some(DOOR | OPEN | TREE))),
                Orientation(Some(1)),
                Orientation(Some(1)),
                Flags(Some(Some(DOOR | OPEN))),
                Orientation(Some(3)),
                Flags(Some(Some(DOOR | OPEN))),
                Orientation(Some(2)),
                END,
            ],
            &[
                (Query::Solid, 10, 11, Some(false)),
                (Query::South(false), 10, 11, Some(false)),
            ],
            Some(true),
        );
    }

    #[test]
    fn full_tile_wall_skips_door_test_and_tries_east_after_blocked_south() {
        check(
            pos(0, 0),
            pos(1, 1),
            IDS,
            &[
                IN_BOUNDS[0],
                IN_BOUNDS[1],
                Node(Some(Some(0))),
                Flags(Some(Some(DOOR | OPEN | TREE))),
                Orientation(Some(0)),
                END,
            ],
            &[
                (Query::Solid, 0, 1, Some(true)),
                (Query::Solid, 1, 0, Some(false)),
                (Query::South(false), 1, 0, Some(false)),
            ],
            Some(true),
        );
    }

    #[test]
    fn corners_stop_after_clear_south_or_a_query_error() {
        for orientation in [5, 6] {
            let calls = [
                IN_BOUNDS[0],
                IN_BOUNDS[1],
                Node(Some(Some(orientation))),
                END,
            ];
            check(
                pos(0, 0),
                pos(1, 1),
                IDS,
                &calls,
                &[
                    (Query::Solid, 0, 1, Some(false)),
                    (Query::East(false), 0, 1, Some(false)),
                ],
                Some(true),
            );
            check(
                pos(0, 0),
                pos(1, 1),
                IDS,
                &calls,
                &[(Query::Solid, 0, 1, None)],
                None,
            );
        }
    }

    #[test]
    fn door_plane_does_not_wrap_but_front_offset_does() {
        let p = pos(0, i16::MIN);
        check(
            p,
            p,
            [10, 10, 10],
            &[
                IN_BOUNDS[0],
                IN_BOUNDS[0],
                Node(Some(Some(2))),
                Flags(Some(Some(DOOR | OPEN))),
                Orientation(Some(2)),
                END,
            ],
            &[],
            Some(true),
        );
        check(
            pos(i16::MAX, i16::MIN),
            pos(i16::MIN + 1, i16::MIN),
            IDS,
            &[
                IN_BOUNDS[0],
                IN_BOUNDS[1],
                Node(Some(Some(2))),
                Flags(Some(Some(DOOR | OPEN))),
                Orientation(Some(4)),
                END,
            ],
            &[
                (Query::Solid, i16::MIN, i16::MIN, Some(false)),
                (Query::East(false), i16::MIN, i16::MIN, Some(false)),
            ],
            Some(true),
        );
    }
}
