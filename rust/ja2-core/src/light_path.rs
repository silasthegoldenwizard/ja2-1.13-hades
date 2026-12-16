//! Kantenfolge eines Lichtschritts und Sichtlinie zur beleuchteten Fläche.
use crate::light_sprite::Position;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Query {
    Solid,
    South(bool),
    East(bool),
}

/// Liefert `Some(true)` bei einer Blockade und `None` bei einem Abfragefehler.
/// Das Argument von `South` und `East` gibt an, ob Fenster mitzählen.
pub fn step_wall_blocked(
    from: Position,
    to: Position,
    windows: bool,
    mut query: impl FnMut(Query, Position) -> Option<bool>,
) -> Option<bool> {
    let dx = to.x.wrapping_sub(from.x);
    let dy = to.y.wrapping_sub(from.y);

    if dx == 0 && dy == 0 {
        return Some(false);
    }
    if query(Query::Solid, to)? {
        return Some(true);
    }

    let south = Query::South(windows);
    let east = Query::East(windows);
    if dx == 0 {
        return query(south, if dy > 0 { from } else { to });
    }
    if dy == 0 {
        return query(east, if dx > 0 { from } else { to });
    }

    let x = from.x.wrapping_add(i16::from(dx > 0));
    let y = from.y.wrapping_add(i16::from(dy > 0));
    let left = x.wrapping_sub(1);
    let top = y.wrapping_sub(1);
    let upper_left = Position { x: left, y: top };

    if query(south, upper_left)?
        || query(south, Position { x, y: top })?
        || query(east, upper_left)?
    {
        return Some(true);
    }
    query(east, Position { x: left, y })
}

/// Liefert `Some(true)` bei freiem Weg und `None` bei einem Abfragefehler.
pub fn march_clear(
    from: Position,
    to: Position,
    mut query: impl FnMut(Query, Position) -> Option<bool>,
) -> Option<bool> {
    let dx = to.x.wrapping_sub(from.x);
    let dy = to.y.wrapping_sub(from.y);
    // Wie in der Referenz bleibt der Betrag von -32768 nach der Kürzung negativ.
    let abs_x = dx.wrapping_abs();
    let abs_y = dy.wrapping_abs();
    let steps = abs_x.max(abs_y);
    let sx = dx.signum();
    let sy = dy.signum();
    let mut cur = from;
    let mut err = 0;

    for _ in 0..steps {
        let mut next = cur;
        if abs_x >= abs_y {
            next.x = cur.x.wrapping_add(sx);
            err += i32::from(abs_y) * 2;
            if err > i32::from(abs_x) {
                next.y = cur.y.wrapping_add(sy);
                err -= i32::from(abs_x) * 2;
            }
        } else {
            next.y = cur.y.wrapping_add(sy);
            err += i32::from(abs_x) * 2;
            if err > i32::from(abs_y) {
                next.x = cur.x.wrapping_add(sx);
                err -= i32::from(abs_y) * 2;
            }
        }

        if step_wall_blocked(cur, next, false, &mut query)? {
            return Some(false);
        }
        cur = next;
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Call = (Query, i16, i16);
    const S: Query = Query::South(false);
    const E: Query = Query::East(false);

    fn p(x: i16, y: i16) -> Position {
        Position { x, y }
    }

    fn record(calls: &mut Vec<Call>) -> impl FnMut(Query, Position) -> Option<bool> + '_ {
        |kind, Position { x, y }| {
            calls.push((kind, x, y));
            Some(false)
        }
    }

    #[test]
    fn diagonale_spalten_und_zeilenspiegelung() {
        for (to, expected) in [
            (
                p(11, 21),
                [(S, 10, 20), (S, 11, 20), (E, 10, 20), (E, 10, 21)],
            ),
            (p(9, 21), [(S, 9, 20), (S, 10, 20), (E, 9, 20), (E, 9, 21)]),
            (
                p(11, 19),
                [(S, 10, 19), (S, 11, 19), (E, 10, 19), (E, 10, 20)],
            ),
            (p(9, 19), [(S, 9, 19), (S, 10, 19), (E, 9, 19), (E, 9, 20)]),
        ] {
            let mut calls = Vec::new();
            assert_eq!(
                step_wall_blocked(p(10, 20), to, false, record(&mut calls)),
                Some(false)
            );
            assert_eq!(calls[0], (Query::Solid, to.x, to.y));
            assert_eq!(calls[1..], expected);
        }
    }

    #[test]
    fn kantenbesitzer_und_ueberlauf() {
        for (from, to, edge) in [
            (p(0, 0), p(0, 1), (S, 0, 0)),
            (p(0, 0), p(0, -1), (S, 0, -1)),
            (p(0, 0), p(1, 0), (E, 0, 0)),
            (p(0, 0), p(-1, 0), (E, -1, 0)),
            (p(i16::MAX, 0), p(i16::MIN, 0), (E, i16::MAX, 0)),
            (p(0, 0), p(i16::MIN, 0), (E, i16::MIN, 0)),
        ] {
            let mut calls = Vec::new();
            assert_eq!(
                step_wall_blocked(from, to, false, record(&mut calls)),
                Some(false)
            );
            assert_eq!(calls, [(Query::Solid, to.x, to.y), edge]);
        }
    }

    #[test]
    fn march_x_und_y_mit_striktem_groesser() {
        for (to, expected) in [
            (
                p(2, 1),
                [
                    (Query::Solid, 1, 0),
                    (E, 0, 0),
                    (Query::Solid, 2, 1),
                    (S, 1, 0),
                    (S, 2, 0),
                    (E, 1, 0),
                    (E, 1, 1),
                ],
            ),
            (
                p(1, 2),
                [
                    (Query::Solid, 0, 1),
                    (S, 0, 0),
                    (Query::Solid, 1, 2),
                    (S, 0, 1),
                    (S, 1, 1),
                    (E, 0, 1),
                    (E, 0, 2),
                ],
            ),
        ] {
            let mut calls = Vec::new();
            assert_eq!(march_clear(p(0, 0), to, record(&mut calls)), Some(true));
            assert_eq!(calls, expected);

            let mut calls = Vec::new();
            assert_eq!(
                march_clear(p(0, 0), to, |kind, pos| {
                    calls.push((kind, pos.x, pos.y));
                    Some(kind == Query::Solid && pos == to)
                }),
                Some(false)
            );
            assert_eq!(calls, expected[..3]);
        }
    }

    #[test]
    fn kleinster_i16_wert_und_nullweg() {
        let min = i16::MIN;
        assert_eq!(
            step_wall_blocked(p(0, 0), p(0, 0), false, |_, _| panic!("Abfrage")),
            Some(false)
        );
        for to in [p(0, 0), p(min, 0), p(0, min), p(min, min)] {
            assert_eq!(
                march_clear(p(0, 0), to, |_, _| panic!("Abfrage")),
                Some(true)
            );
        }
        for (to, expected) in [
            (p(min, 1), [(Query::Solid, 0, 1), (S, 0, 0)]),
            (p(1, min), [(Query::Solid, 1, 0), (E, 0, 0)]),
        ] {
            let mut calls = Vec::new();
            assert_eq!(march_clear(p(0, 0), to, record(&mut calls)), Some(true));
            assert_eq!(calls, expected);
        }
    }

    #[test]
    fn sofortiger_abbruch_an_jeder_abfrage_des_ersten_schritts() {
        let expected = [
            (Query::Solid, 1, 1),
            (S, 0, 0),
            (S, 1, 0),
            (E, 0, 0),
            (E, 0, 1),
        ];
        for (answer, result) in [(None, None), (Some(true), Some(false))] {
            for stop in 0..expected.len() {
                let mut seen = 0;
                assert_eq!(
                    march_clear(p(0, 0), p(2, 2), |kind, Position { x, y }| {
                        assert!(seen <= stop, "Abfrage nach dem Abbruch");
                        assert_eq!((kind, x, y), expected[seen]);
                        seen += 1;
                        if seen == stop + 1 {
                            answer
                        } else {
                            Some(false)
                        }
                    }),
                    result
                );
                assert_eq!(seen, stop + 1);
            }
        }
    }
}
