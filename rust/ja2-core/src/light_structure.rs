//! Lichtdurchlässigkeit von Kacheln, Kanten und angrenzenden offenen Türen.
use crate::light_path::Query;
use crate::light_sprite::Position;

pub(crate) const OPEN: u32 = 0x0000_0002;
pub(crate) const PASSABLE: u32 = 0x0000_0020;
pub(crate) const TREE: u32 = 0x0000_0200;
pub(crate) const FENCE: u32 = 0x0000_0400;
pub(crate) const WIREFENCE: u32 = 0x0000_0800;
pub(crate) const ANY_DOOR: u32 = 0x00cc_0000;
pub(crate) const WALL_STUFF: u32 = 0x00cf_0000;
pub(crate) const BLOCKS_MOVES: u32 = 0x0020_8f00;
pub(crate) const ROOF: u32 = 0x0700_0000;
pub(crate) const PERSON: u32 = 0x8000_0000;

pub(crate) const STRUCT_HEIGHT_CUTOFF: i8 = 2;
pub(crate) const TREE_HEIGHT_CUTOFF: i8 = 3;

pub(crate) const NO_ORIENTATION: u16 = 0;
pub(crate) const INSIDE_TOP_LEFT: u16 = 1;
pub(crate) const INSIDE_TOP_RIGHT: u16 = 2;
pub(crate) const OUTSIDE_TOP_LEFT: u16 = 3;
pub(crate) const OUTSIDE_TOP_RIGHT: u16 = 4;
pub(crate) const INSIDE_BOTTOM_CORNER: u16 = 5;
pub(crate) const OUTSIDE_BOTTOM_CORNER: u16 = 6;

const BASE_TILE: u32 = 0x0000_0001;
pub(crate) const TRANSPARENT: u32 = 0x0000_0080;
const SPECIAL: u32 = 0x0000_2000;
const WALL_N_WINDOW: u32 = 0x0002_0000;

/// Ein synchroner Durchlauf pro Feld. `start` meldet, ob das Feld gültig ist.
/// `Some(None)` meldet das Listenende. Ein äußeres `None` beendet die Abfrage
/// mit einem Fehler. Die Ausrichtung gehört zum letzten Eintrag.
pub trait Scan {
    fn start(&mut self, p: Position) -> Option<bool>;
    fn next_flags(&mut self) -> Option<Option<u32>>;
    fn orientation(&mut self) -> Option<u8>;
}

pub(crate) fn billboard(flags: u32, mut height: impl FnMut() -> Option<i8>) -> Option<bool> {
    // Die Reihenfolge zählt, weil die Höhenabfrage den Cache füllen kann.
    Some(
        (flags & TREE != 0 && flags & PASSABLE == 0 && height()? > TREE_HEIGHT_CUTOFF)
            || (height()? > STRUCT_HEIGHT_CUTOFF
                && flags & (PERSON | ROOF | PASSABLE | WIREFENCE) == 0),
    )
}

pub(crate) fn full_wall(flags: u32, orientation: impl FnOnce() -> Option<u8>) -> Option<bool> {
    Some(
        flags & WALL_STUFF != 0
            && flags & BLOCKS_MOVES != 0
            && u16::from(orientation()?) == NO_ORIENTATION,
    )
}

pub(crate) fn open_door(flags: u32) -> bool {
    flags & ANY_DOOR != 0 && flags & OPEN != 0
}

pub(crate) fn window(flags: u32) -> bool {
    flags & WALL_N_WINDOW != 0 && flags & SPECIAL == 0
}

fn edge_wall(host: &mut impl Scan, flags: u32, south: bool, windows: bool) -> Option<bool> {
    if flags & WALL_STUFF == 0 || flags & TRANSPARENT != 0 || (!windows && window(flags)) {
        return Some(false);
    }

    Some(match u16::from(host.orientation()?) {
        INSIDE_BOTTOM_CORNER | OUTSIDE_BOTTOM_CORNER => true,
        _ if open_door(flags) => false,
        NO_ORIENTATION => flags & BLOCKS_MOVES != 0,
        INSIDE_TOP_LEFT | OUTSIDE_TOP_LEFT => south,
        INSIDE_TOP_RIGHT | OUTSIDE_TOP_RIGHT => !south,
        _ => false,
    })
}

fn open_door_blocks_light(host: &mut impl Scan, p: Position, south: bool) -> Option<bool> {
    if !host.start(p)? {
        return Some(false);
    }
    while let Some(flags) = host.next_flags()? {
        if !open_door(flags) {
            continue;
        }

        // Innen zählt der Flügel auf dem Basisfeld, außen der auf dem Nachbarfeld.
        let expected = match (south, flags & BASE_TILE != 0) {
            (true, true) => INSIDE_TOP_RIGHT,
            (true, false) => OUTSIDE_TOP_RIGHT,
            (false, true) => INSIDE_TOP_LEFT,
            (false, false) => OUTSIDE_TOP_LEFT,
        };
        if u16::from(host.orientation()?) == expected {
            return Some(true);
        }
    }
    Some(false)
}

/// Prüft Vollwände oder die Süd- bzw. Ostkante einschließlich des Türflügels
/// auf der anderen Seite. Fenster zählen nur im angeforderten Modus.
pub fn boundary(host: &mut impl Scan, kind: Query, p: Position) -> Option<bool> {
    if !host.start(p)? {
        return Some(false);
    }

    let (south, windows) = match kind {
        Query::Solid => {
            while let Some(flags) = host.next_flags()? {
                if full_wall(flags, || host.orientation())? {
                    return Some(true);
                }
            }
            return Some(false);
        }
        Query::South(windows) => (true, windows),
        Query::East(windows) => (false, windows),
    };

    while let Some(flags) = host.next_flags()? {
        if edge_wall(host, flags, south, windows)? {
            return Some(true);
        }
    }

    // Erst nach Listenende den Nachbarn mit INT16-Kürzung öffnen.
    let neighbor = if south {
        Position {
            x: p.x,
            y: p.y.wrapping_add(1),
        }
    } else {
        Position {
            x: p.x.wrapping_add(1),
            y: p.y,
        }
    };
    open_door_blocks_light(host, neighbor, south)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALL: u32 = 0x0001_0000;
    const DOOR: u32 = 0x0008_0000;
    const CAVEWALL: u32 = 0x0020_0000;

    #[derive(Debug)]
    enum Call {
        Start(i16, i16, Option<bool>),
        Flags(u32),
        End,
        FlagsError,
        Orientation(Option<u8>),
    }

    use self::Call::{End, Flags, FlagsError, Orientation, Start};

    struct Script<'a>(std::slice::Iter<'a, Call>);

    impl Scan for Script<'_> {
        fn start(&mut self, p: Position) -> Option<bool> {
            match self.0.next() {
                Some(Start(x, y, result)) => {
                    assert_eq!((p.x, p.y), (*x, *y));
                    *result
                }
                call => panic!("start statt {call:?}"),
            }
        }

        fn next_flags(&mut self) -> Option<Option<u32>> {
            match self.0.next() {
                Some(Flags(flags)) => Some(Some(*flags)),
                Some(End) => Some(None),
                Some(FlagsError) => None,
                call => panic!("next_flags statt {call:?}"),
            }
        }

        fn orientation(&mut self) -> Option<u8> {
            match self.0.next() {
                Some(Orientation(result)) => *result,
                call => panic!("orientation statt {call:?}"),
            }
        }
    }

    fn at(orientation: u16) -> Call {
        Orientation(Some(orientation as u8))
    }

    fn check(kind: Query, (x, y): (i16, i16), calls: &[Call], expected: Option<bool>) {
        let mut host = Script(calls.iter());
        assert_eq!(boundary(&mut host, kind, Position { x, y }), expected);
        assert!(host.0.as_slice().is_empty(), "{:?}", host.0.as_slice());
    }

    #[test]
    fn invalid_and_empty_tiles() {
        for kind in [Query::Solid, Query::South(false), Query::East(true)] {
            check(kind, (3, 5), &[Start(3, 5, Some(false))], Some(false));
        }
        check(
            Query::Solid,
            (3, 5),
            &[Start(3, 5, Some(true)), End],
            Some(false),
        );
        check(
            Query::South(false),
            (3, 5),
            &[Start(3, 5, Some(true)), End, Start(3, 6, Some(false))],
            Some(false),
        );
    }

    #[test]
    fn solid_checks_only_full_wall_candidates() {
        check(
            Query::Solid,
            (3, 5),
            &[
                Start(3, 5, Some(true)),
                Flags(CAVEWALL),
                Flags(WALL),
                Flags(WALL | CAVEWALL),
                at(INSIDE_TOP_LEFT),
                Flags(WALL_N_WINDOW | TRANSPARENT | CAVEWALL),
                at(NO_ORIENTATION),
            ],
            Some(true),
        );
    }

    #[test]
    fn local_edge_skips_irrelevant_flags_and_stops_at_first_hit() {
        check(
            Query::South(false),
            (3, 5),
            &[
                Start(3, 5, Some(true)),
                Flags(CAVEWALL),
                Flags(WALL | TRANSPARENT),
                Flags(WALL),
                at(INSIDE_TOP_RIGHT),
                Flags(DOOR),
                at(OUTSIDE_TOP_LEFT),
            ],
            Some(true),
        );
    }

    #[test]
    fn windows_count_only_when_requested_or_special() {
        for (windows, flags) in [(true, WALL_N_WINDOW), (false, WALL_N_WINDOW | SPECIAL)] {
            check(
                Query::East(windows),
                (3, 5),
                &[Start(3, 5, Some(true)), Flags(flags), at(OUTSIDE_TOP_RIGHT)],
                Some(true),
            );
        }
        check(
            Query::East(false),
            (3, 5),
            &[
                Start(3, 5, Some(true)),
                Flags(WALL_N_WINDOW),
                End,
                Start(4, 5, Some(true)),
                End,
            ],
            Some(false),
        );
    }

    #[test]
    fn unoriented_edge_needs_movement_blocking_and_a_closed_piece() {
        for kind in [Query::South(false), Query::East(false)] {
            check(
                kind,
                (3, 5),
                &[
                    Start(3, 5, Some(true)),
                    Flags(WALL),
                    at(NO_ORIENTATION),
                    Flags(DOOR | OPEN | CAVEWALL),
                    at(NO_ORIENTATION),
                    Flags(WALL | CAVEWALL),
                    at(NO_ORIENTATION),
                ],
                Some(true),
            );
        }
    }

    #[test]
    fn open_corners_keep_both_edges_but_open_straights_do_not() {
        for (kind, straight) in [
            (Query::South(false), INSIDE_TOP_LEFT),
            (Query::East(false), INSIDE_TOP_RIGHT),
        ] {
            for corner in [INSIDE_BOTTOM_CORNER, OUTSIDE_BOTTOM_CORNER] {
                check(
                    kind,
                    (3, 5),
                    &[
                        Start(3, 5, Some(true)),
                        Flags(DOOR | OPEN | BASE_TILE),
                        at(straight),
                        Flags(DOOR | OPEN),
                        at(corner),
                    ],
                    Some(true),
                );
            }
        }
    }

    #[test]
    fn neighbor_door_pairs_base_tile_with_inside_orientation() {
        for (kind, (x, y), inside, outside) in [
            (
                Query::South(false),
                (3, 6),
                INSIDE_TOP_RIGHT,
                OUTSIDE_TOP_RIGHT,
            ),
            (Query::East(true), (4, 5), INSIDE_TOP_LEFT, OUTSIDE_TOP_LEFT),
        ] {
            for (base, hit) in [(BASE_TILE, inside), (0, outside)] {
                check(
                    kind,
                    (3, 5),
                    &[
                        Start(3, 5, Some(true)),
                        End,
                        Start(x, y, Some(true)),
                        Flags(DOOR | BASE_TILE),
                        Flags(DOOR | OPEN | BASE_TILE),
                        at(outside),
                        Flags(DOOR | OPEN),
                        at(inside),
                        Flags(DOOR | OPEN | TRANSPARENT | base),
                        at(hit),
                    ],
                    Some(true),
                );
            }
        }
    }

    #[test]
    fn neighbor_coordinates_wrap_before_start() {
        for (kind, p, neighbor) in [
            (Query::South(false), (7, i16::MAX), (7, i16::MIN)),
            (Query::East(false), (i16::MAX, 7), (i16::MIN, 7)),
        ] {
            check(
                kind,
                p,
                &[
                    Start(p.0, p.1, Some(true)),
                    End,
                    Start(neighbor.0, neighbor.1, Some(false)),
                ],
                Some(false),
            );
        }
    }

    #[test]
    fn outer_none_aborts_at_the_failed_call() {
        let kind = Query::South(false);
        check(kind, (3, 5), &[Start(3, 5, None)], None);
        check(kind, (3, 5), &[Start(3, 5, Some(true)), FlagsError], None);
        check(
            kind,
            (3, 5),
            &[Start(3, 5, Some(true)), Flags(WALL), Orientation(None)],
            None,
        );
        check(
            Query::Solid,
            (3, 5),
            &[
                Start(3, 5, Some(true)),
                Flags(WALL | CAVEWALL),
                Orientation(None),
            ],
            None,
        );
        check(
            kind,
            (3, 5),
            &[Start(3, 5, Some(true)), End, Start(3, 6, None)],
            None,
        );
        check(
            kind,
            (3, 5),
            &[
                Start(3, 5, Some(true)),
                End,
                Start(3, 6, Some(true)),
                FlagsError,
            ],
            None,
        );
        check(
            kind,
            (3, 5),
            &[
                Start(3, 5, Some(true)),
                End,
                Start(3, 6, Some(true)),
                Flags(DOOR | OPEN),
                Orientation(None),
            ],
            None,
        );
    }
}
