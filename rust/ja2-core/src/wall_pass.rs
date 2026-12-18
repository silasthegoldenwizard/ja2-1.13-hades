//! Wandtransluzenz entlang einer Lichtvorlage.

use crate::light_ray::{find_next_ray, BACKLIGHT, NEW_RAY};
use crate::light_sprite::Position;
use crate::light_structure::{
    INSIDE_TOP_LEFT, INSIDE_TOP_RIGHT, OUTSIDE_TOP_LEFT, OUTSIDE_TOP_RIGHT,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    Hide,
    Reveal,
    HideRays,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pass {
    pub origin: Position,
    pub cols: i32,
    pub rows: i32,
    pub nodes: u16,
    pub words: u16,
    pub operation: Operation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Input,
    Index,
    Reply,
}

pub trait Host {
    fn word(&mut self, index: u16) -> Result<u16, Error>;
    fn offset(&mut self, index: u16) -> Result<Position, Error>;
    fn select(&mut self, target: Position) -> Result<(), Error>;
    fn fence(&mut self) -> Result<bool, Error>;
    /// Setzt den Cursor an den Listenanfang.
    fn first(&mut self) -> Result<Option<u16>, Error>;
    /// Rückt den Cursor vor. Wie bei `first` endet die Liste am ersten ungültigen Index.
    fn next(&mut self) -> Result<Option<u16>, Error>;
    fn mark(&mut self, reveal: bool) -> Result<(), Error>;
    fn redraw(&mut self, marked: bool) -> Result<(), Error>;
}

fn walls(
    host: &mut impl Host,
    target: Position,
    source: Position,
    reveal: bool,
) -> Result<bool, Error> {
    host.select(target)?;
    if reveal && host.fence()? {
        return Ok(false);
    }

    let mut right = target.x >= source.x;
    let mut left = target.y >= source.y;

    // Erst Sperren ermitteln, dann Wände bearbeiten.
    let mut node = host.first()?;
    while let Some(orientation) = node {
        match orientation {
            INSIDE_TOP_RIGHT | OUTSIDE_TOP_RIGHT if !right => left = false,
            INSIDE_TOP_LEFT | OUTSIDE_TOP_LEFT if !left => right = false,
            _ => {}
        }
        node = host.next()?;
    }

    let mut hit = false;
    let mut rerender = false;
    node = host.first()?;
    while let Some(orientation) = node {
        let allowed = match orientation {
            INSIDE_TOP_RIGHT | OUTSIDE_TOP_RIGHT => Some(right),
            INSIDE_TOP_LEFT | OUTSIDE_TOP_LEFT => Some(left),
            _ => None,
        };
        if let Some(allowed) = allowed {
            hit = true;
            if allowed {
                host.mark(reveal)?;
                rerender = true;
            }
        }
        node = host.next()?;
    }
    if rerender {
        host.redraw(false)?;
    }
    Ok(hit)
}

fn clamp(x: i32, y: i32, pass: Pass) -> Position {
    Position {
        x: x.clamp(0, pass.cols - 1) as i16,
        y: y.clamp(0, pass.rows - 1) as i16,
    }
}

/// Bei einem Fehler bleiben bereits ausgeführte Änderungen bestehen.
pub fn run(host: &mut impl Host, pass: Pass) -> Result<(), Error> {
    let end = u32::from(pass.words);
    let mut cursor = 0;
    while cursor < end {
        let word = host.word(cursor as u16)?;
        if word & NEW_RAY == 0 {
            if !(1..=32768).contains(&pass.cols) || !(1..=32768).contains(&pass.rows) {
                return Err(Error::Input);
            }
            let index = word & !BACKLIGHT;
            if index >= pass.nodes {
                return Err(Error::Index);
            }
            let offset = host.offset(index)?;
            let x = i32::from(pass.origin.x);
            let y = i32::from(pass.origin.y);
            let raw = pass.operation == Operation::HideRays;
            let (source, target) = if raw {
                // Der Diagnosepfad verengt das Ziel vor dem Feldzugriff.
                let target = Position {
                    x: pass.origin.x.wrapping_add(offset.x),
                    y: pass.origin.y.wrapping_add(offset.y),
                };
                if !(0..pass.cols).contains(&i32::from(target.x))
                    || !(0..pass.rows).contains(&i32::from(target.y))
                {
                    return Err(Error::Input);
                }
                (pass.origin, target)
            } else {
                (
                    clamp(x, y, pass),
                    clamp(x + i32::from(offset.x), y + i32::from(offset.y), pass),
                )
            };
            if walls(host, target, source, pass.operation == Operation::Reveal)? {
                cursor = find_next_ray(cursor, end, |index| host.word(index))?;
                host.redraw(raw)?;
            }
        }
        cursor += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Event::*;

    #[derive(Debug, Eq, PartialEq)]
    enum Event {
        Word(u16),
        Offset(u16),
        Select(Position),
        Fence,
        First,
        Next,
        Mark(bool),
        Redraw,
        Marked,
    }

    #[derive(Default)]
    struct TestHost {
        words: Vec<u16>,
        list: Vec<Option<u16>>,
        events: Vec<Event>,
        delta: (i16, i16),
        cursor: usize,
        fenced: bool,
        marked: bool,
        rewrite: Option<u16>,
        fail_at: Option<usize>,
    }

    impl TestHost {
        fn record(&mut self, event: Event) -> Result<(), Error> {
            self.events.push(event);
            if self.fail_at == Some(self.events.len()) {
                Err(Error::Reply)
            } else {
                Ok(())
            }
        }
    }

    impl Host for TestHost {
        fn word(&mut self, index: u16) -> Result<u16, Error> {
            self.record(Word(index))?;
            let slot = &mut self.words[usize::from(index)];
            let word = *slot;
            if let Some(replacement) = self.rewrite.take() {
                *slot = replacement;
            }
            Ok(word)
        }

        fn offset(&mut self, index: u16) -> Result<Position, Error> {
            self.record(Offset(index))?;
            Ok(pos(self.delta.0, self.delta.1))
        }

        fn select(&mut self, target: Position) -> Result<(), Error> {
            self.record(Select(target))
        }

        fn fence(&mut self) -> Result<bool, Error> {
            self.record(Fence)?;
            Ok(self.fenced)
        }

        fn first(&mut self) -> Result<Option<u16>, Error> {
            self.record(First)?;
            self.cursor = 0;
            Ok(self.list.first().copied().flatten())
        }

        fn next(&mut self) -> Result<Option<u16>, Error> {
            self.record(Next)?;
            self.cursor += 1;
            Ok(self.list.get(self.cursor).copied().flatten())
        }

        fn mark(&mut self, reveal: bool) -> Result<(), Error> {
            self.record(Mark(reveal))?;
            self.marked = reveal;
            Ok(())
        }

        fn redraw(&mut self, marked: bool) -> Result<(), Error> {
            self.record(if marked { Marked } else { Redraw })
        }
    }

    fn pos(x: i16, y: i16) -> Position {
        Position { x, y }
    }

    fn pass(words: u16) -> Pass {
        Pass {
            origin: pos(2, 2),
            cols: 4,
            rows: 4,
            nodes: 1,
            words,
            operation: Operation::Reveal,
        }
    }

    #[test]
    fn welt_und_index_erst_bei_nichtmarker_pruefen() {
        let mut host = TestHost {
            words: vec![NEW_RAY | 0x2000, 0],
            ..TestHost::default()
        };
        let bad = Pass {
            cols: 0,
            rows: 32769,
            ..pass(0)
        };
        assert_eq!(run(&mut host, bad), Ok(()));
        assert!(host.events.is_empty());
        assert_eq!(run(&mut host, Pass { words: 1, ..bad }), Ok(()));
        assert_eq!(host.events, [Word(0)]);
        host.events.clear();
        assert_eq!(run(&mut host, Pass { words: 2, ..bad }), Err(Error::Input));
        assert_eq!(host.events, [Word(0), Word(1)]);
        for word in [1, BACKLIGHT | 0x2000] {
            host.words[0] = word;
            host.events.clear();
            assert_eq!(run(&mut host, pass(1)), Err(Error::Index));
            assert_eq!(host.events, [Word(0)]);
        }
    }

    #[test]
    fn addition_vor_clamp_und_leere_strukturliste() {
        for (origin, delta, target) in [
            (
                pos(i16::MAX, i16::MIN),
                (i16::MAX, i16::MIN),
                pos(i16::MAX, 0),
            ),
            (pos(-2, 4), (3, -1), pos(1, 0)),
        ] {
            let mut host = TestHost {
                words: vec![BACKLIGHT],
                delta,
                ..TestHost::default()
            };
            let p = Pass {
                origin,
                cols: 32768,
                rows: 1,
                ..pass(1)
            };
            assert_eq!(run(&mut host, p), Ok(()));
            assert_eq!(
                host.events,
                [Word(0), Offset(0), Select(target), Fence, First, First]
            );
        }
    }

    #[test]
    fn spaete_sperre_wirkt_auf_fruehe_wand() {
        let mut host = TestHost {
            words: vec![0],
            list: vec![
                Some(INSIDE_TOP_LEFT),
                Some(OUTSIDE_TOP_RIGHT),
                None,
                Some(INSIDE_TOP_RIGHT),
            ],
            delta: (-1, 0),
            ..TestHost::default()
        };
        assert_eq!(run(&mut host, pass(1)), Ok(()));
        assert_eq!(
            host.events,
            [
                Word(0),
                Offset(0),
                Select(pos(1, 2)),
                Fence,
                First,
                Next,
                Next,
                First,
                Next,
                Next,
                Word(0),
                Redraw
            ]
        );
    }

    #[test]
    fn zaun_sperrt_nur_reveal() {
        let mut host = TestHost {
            words: vec![0],
            list: vec![Some(OUTSIDE_TOP_LEFT)],
            fenced: true,
            marked: true,
            ..TestHost::default()
        };
        assert_eq!(run(&mut host, pass(1)), Ok(()));
        assert_eq!(host.events, [Word(0), Offset(0), Select(pos(2, 2)), Fence]);
        assert!(host.marked);
        host.events.clear();
        assert_eq!(
            run(
                &mut host,
                Pass {
                    operation: Operation::Hide,
                    ..pass(1)
                }
            ),
            Ok(())
        );
        assert_eq!(
            host.events,
            [
                Word(0),
                Offset(0),
                Select(pos(2, 2)),
                First,
                Next,
                First,
                Mark(false),
                Next,
                Redraw,
                Word(0),
                Redraw
            ]
        );
        assert!(!host.marked);
    }

    #[test]
    fn bereits_gesetzt_und_sprungwort_wird_neu_gelesen() {
        for changed in [false, true] {
            let mut host = TestHost {
                words: vec![0, 0x2000, NEW_RAY | 0x2000, NEW_RAY],
                list: vec![Some(INSIDE_TOP_RIGHT)],
                marked: true,
                rewrite: changed.then_some(NEW_RAY),
                ..TestHost::default()
            };
            let result = run(&mut host, pass(4));
            assert_eq!(
                host.events[..11],
                [
                    Word(0),
                    Offset(0),
                    Select(pos(2, 2)),
                    Fence,
                    First,
                    Next,
                    First,
                    Mark(true),
                    Next,
                    Redraw,
                    Word(0)
                ]
            );
            if changed {
                assert_eq!(result, Err(Error::Index));
                assert_eq!(host.events[11..], [Redraw, Word(1)]);
            } else {
                assert_eq!(result, Ok(()));
                assert_eq!(host.events[11..], [Word(1), Word(2), Redraw, Word(3)]);
            }
        }
    }

    #[test]
    fn folgefehler_bricht_ohne_ruecknahme_ab() {
        for fail_at in [9, 11] {
            let mut host = TestHost {
                words: vec![0],
                list: vec![Some(INSIDE_TOP_RIGHT)],
                fail_at: Some(fail_at),
                ..TestHost::default()
            };
            assert_eq!(run(&mut host, pass(1)), Err(Error::Reply));
            assert!(host.marked);
            assert_eq!(
                host.events,
                [
                    Word(0),
                    Offset(0),
                    Select(pos(2, 2)),
                    Fence,
                    First,
                    Next,
                    First,
                    Mark(true),
                    Next,
                    Redraw,
                    Word(0)
                ][..fail_at]
            );
        }
    }

    #[test]
    fn raw_diagnostic_coordinates_and_rendering() {
        let p = Pass {
            operation: Operation::HideRays,
            origin: pos(i16::MIN, 1),
            ..pass(1)
        };
        let mut host = TestHost {
            words: vec![0],
            list: vec![Some(INSIDE_TOP_RIGHT)],
            delta: (i16::MIN, 0),
            marked: true,
            ..TestHost::default()
        };
        assert_eq!(run(&mut host, p), Ok(()));
        assert_eq!(
            host.events,
            [
                Word(0),
                Offset(0),
                Select(pos(0, 1)),
                First,
                Next,
                First,
                Mark(false),
                Next,
                Redraw,
                Word(0),
                Marked
            ]
        );
        assert!(!host.marked);
        host.events.clear();
        host.delta = (1, 0);
        assert_eq!(run(&mut host, p), Err(Error::Input));
        assert_eq!(host.events, [Word(0), Offset(0)]);
    }

    #[test]
    fn maximale_wortzahl_ohne_umlauf() {
        let mut host = TestHost {
            words: vec![NEW_RAY; usize::from(u16::MAX)],
            list: vec![Some(INSIDE_TOP_RIGHT)],
            ..TestHost::default()
        };
        let last = u16::MAX - 1;
        host.words[usize::from(last)] = 0;
        assert_eq!(run(&mut host, pass(u16::MAX)), Ok(()));
        assert_eq!(host.events.len(), usize::from(last) + 12);
        assert_eq!(host.events[usize::from(last)], Word(last));
        assert!(host.events.ends_with(&[Redraw, Word(last), Redraw]));
    }
}
