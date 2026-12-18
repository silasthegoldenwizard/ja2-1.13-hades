//! Gemeinsamer Durchlauf für das Hinzufügen und Entfernen von Licht.
use crate::light_sprite::{Position, MERC_LIGHT, ON_ROOF};

const DRAWN: u8 = 0x01;
const ROOF_ONLY: u32 = 0x0000_1000;
pub(crate) const BACKLIGHT: u16 = 0x4000;
pub(crate) const NEW_RAY: u16 = 0x8000;
const FAKE: u32 = 0x1000_0000;
const FULL_DIM: u8 = 100;
const LIGHT_SOFTBLOCK_DIM: u8 = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pass {
    pub light_type: u32,
    pub template_index: i32,
    pub sprite: u32,
    pub origin: Position,
    pub node_count: u16,
    pub word_count: u16,
    pub erase: bool,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Node {
    pub sprite_flags: u32,
    pub dx: i16,
    pub dy: i16,
    pub flags: u8,
    pub level: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Line {
    pub previous: Position,
    pub target: Position,
    pub origin: Position,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hit {
    pub line: Line,
    pub light_type: u32,
    pub flags: u32,
    pub template_index: i32,
    pub node: u16,
    pub level: u8,
    pub walls: bool,
    pub erase: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Block {
    Free,
    Hard,
    /// Sperre an einer Kante mit eigener Diagnose vor dem Strahlwechsel.
    Edge,
    Soft,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Trace {
    Start,
    Node(Position),
    BlockedEdge(Position, Position),
    Blocked,
    SoftBlocked,
    NewRay,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidAbi,
    InvalidNodeIndex,
    InvalidBlock,
}

pub trait Host {
    fn word(&mut self, template_index: i32, index: u16) -> u16;

    // None kennzeichnet eine ungültige Rückgabe des Adapters.
    fn node(&mut self, template_index: i32, index: u16, sprite: u32) -> Option<Node>;

    fn block(&mut self, line: Line) -> Option<Block>;

    // Der Host setzt DRAWN auch bei einem erfolglosen Empfängeraufruf.
    fn paint(&mut self, hit: Hit);

    // Nach einem Protokollaufruf liest der Kern den Knoten erneut.
    fn trace(&mut self, _event: Trace) -> bool {
        false
    }
}

impl Node {
    fn target(self, origin: Position) -> Position {
        Position {
            x: origin.x.wrapping_add(self.dx),
            y: origin.y.wrapping_add(self.dy),
        }
    }
}

fn read_node(host: &mut impl Host, pass: Pass, index: u16) -> Result<Node, Error> {
    host.node(pass.template_index, index, pass.sprite)
        .ok_or(Error::InvalidAbi)
}

pub(crate) fn find_next_ray<E>(
    mut cursor: u32,
    end: u32,
    mut word: impl FnMut(u16) -> Result<u16, E>,
) -> Result<u32, E> {
    // Wie LightFindNextRay ab dem aktuellen Wort nach einem Marker suchen.
    while cursor < end && word(cursor as u16)? & NEW_RAY == 0 {
        cursor += 1;
    }
    Ok(cursor)
}

/// Der Host besitzt die Tabellen und hält ihre Längen für diesen Aufruf stabil.
/// Ein später Fehler lässt bereits ausgeführte Beiträge bestehen.
pub fn run(host: &mut impl Host, pass: Pass) -> Result<(), Error> {
    let origin = pass.origin;
    let mut previous = origin;
    let mut dim = FULL_DIM;
    let end = u32::from(pass.word_count);
    let mut cursor = 0_u32;

    if !pass.erase {
        host.trace(Trace::Start);
    }

    while cursor < end {
        let word = host.word(pass.template_index, cursor as u16);
        if cursor != 0 && host.word(pass.template_index, (cursor - 1) as u16) & NEW_RAY != 0 {
            dim = FULL_DIM;
        }

        if word & NEW_RAY != 0 {
            if !pass.erase {
                host.trace(Trace::NewRay);
            }
            previous = origin;
            dim = FULL_DIM;
            cursor += 1;
            continue;
        }

        let index = word & !BACKLIGHT;
        if index >= pass.node_count {
            return Err(Error::InvalidNodeIndex);
        }
        let mut node = read_node(host, pass, index)?;
        if !pass.erase
            && host.trace(Trace::Node(Position {
                x: node.dx,
                y: node.dy,
            }))
        {
            node = read_node(host, pass, index)?;
        }

        let line = |node: Node| Line {
            previous,
            target: node.target(origin),
            origin,
        };

        let mut walls = false;
        let mut stopped = false;
        if node.sprite_flags & ON_ROOF == 0 {
            let segment = line(node);
            let block = host.block(segment).ok_or(Error::InvalidBlock)?;
            let stop_trace = match block {
                Block::Free => None,
                Block::Hard | Block::Edge => {
                    if block == Block::Edge {
                        host.trace(Trace::BlockedEdge(segment.previous, segment.target));
                    }
                    walls = true;
                    dim = FULL_DIM;
                    Some(Trace::Blocked)
                }
                Block::Soft => {
                    dim = dim.saturating_sub(LIGHT_SOFTBLOCK_DIM);
                    (dim == 0).then_some(Trace::SoftBlocked)
                }
            };

            if let Some(event) = stop_trace {
                stopped = true;
                cursor = find_next_ray(cursor, end, |index| {
                    Ok::<_, Error>(host.word(pass.template_index, index))
                })?;
                if !pass.erase {
                    host.trace(event);
                    if cursor < end {
                        host.trace(Trace::NewRay);
                    }
                }
            }
            node = read_node(host, pass, index)?;
        }

        if node.flags & DRAWN == 0 && node.level != 0 {
            let mut flags = u32::from(word & BACKLIGHT);
            if node.sprite_flags & MERC_LIGHT != 0 {
                flags |= FAKE;
            }
            if node.sprite_flags & ON_ROOF != 0 {
                flags |= ROOF_ONLY;
            }
            host.paint(Hit {
                line: line(node),
                light_type: pass.light_type,
                flags,
                template_index: pass.template_index,
                node: index,
                level: ((u16::from(node.level) * u16::from(dim)) / 100) as u8,
                walls,
                erase: pass.erase,
            });
            if !stopped {
                node = read_node(host, pass, index)?;
            }
        }

        if stopped {
            previous = origin;
        } else {
            previous = node.target(origin);
        }
        // Den gefundenen Marker überspringen. Auch end + 1 ist in u32 darstellbar.
        cursor += 1;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Event {
        Trace(Trace),
        Block,
        Paint(u16),
    }

    #[derive(Default)]
    struct TestHost {
        words: Vec<u16>,
        nodes: Vec<Node>,
        blocks: Vec<Block>,
        lines: Vec<Line>,
        hits: Vec<Hit>,
        events: Vec<Event>,
        reads: Vec<u16>,
        mutate: bool,
        invalid_block: bool,
    }

    impl Host for TestHost {
        fn word(&mut self, template_index: i32, index: u16) -> u16 {
            assert_eq!(template_index, 7);
            self.words[usize::from(index)]
        }

        fn node(&mut self, template_index: i32, index: u16, sprite: u32) -> Option<Node> {
            assert_eq!((template_index, sprite), (7, 42));
            self.reads.push(index);
            Some(self.nodes[usize::from(index)])
        }

        fn block(&mut self, line: Line) -> Option<Block> {
            let result = self
                .blocks
                .get(self.lines.len())
                .copied()
                .unwrap_or(Block::Free);
            self.lines.push(line);
            self.events.push(Event::Block);
            if self.mutate && self.lines.len() == 1 {
                self.nodes[0].dx = 3;
                self.nodes[0].sprite_flags = MERC_LIGHT | ON_ROOF;
            }
            (!self.invalid_block).then_some(result)
        }

        fn paint(&mut self, hit: Hit) {
            self.events.push(Event::Paint(hit.node));
            self.hits.push(hit);
            let node = &mut self.nodes[usize::from(hit.node)];
            node.flags |= DRAWN;
            if self.mutate {
                node.dx = 5;
                node.sprite_flags = 0;
            }
        }

        fn trace(&mut self, event: Trace) -> bool {
            self.events.push(Event::Trace(event));
            true
        }
    }

    fn point(x: i16, y: i16) -> Position {
        Position { x, y }
    }

    fn node(dx: i16, level: u8) -> Node {
        Node {
            dx,
            level,
            ..Node::default()
        }
    }

    fn execute(host: &mut TestHost, erase: bool) -> Result<(), Error> {
        let pass = Pass {
            light_type: 0x1234_5678,
            template_index: 7,
            sprite: 42,
            origin: point(10, 20),
            node_count: host.nodes.len().try_into().unwrap(),
            word_count: host.words.len().try_into().unwrap(),
            erase,
        };
        run(host, pass)
    }

    #[test]
    fn edge_trace_precedes_the_jump_and_also_runs_on_erase() {
        for erase in [false, true] {
            let mut host = TestHost {
                words: vec![0, 1, 999, NEW_RAY],
                nodes: vec![node(1, 12), node(2, 13)],
                blocks: vec![Block::Free, Block::Edge],
                ..TestHost::default()
            };
            assert_eq!(execute(&mut host, erase), Ok(()));
            let edge = Event::Trace(Trace::BlockedEdge(point(11, 20), point(12, 20)));
            let mut events = vec![Event::Block, Event::Paint(0), Event::Block, edge];
            if !erase {
                events.insert(0, Event::Trace(Trace::Start));
                events.insert(1, Event::Trace(Trace::Node(point(1, 0))));
                events.insert(4, Event::Trace(Trace::Node(point(2, 0))));
                events.extend([Event::Trace(Trace::Blocked), Event::Trace(Trace::NewRay)]);
            }
            events.push(Event::Paint(1));
            assert_eq!(host.events, events);
            assert!(host.hits[1].walls);
        }
    }

    #[test]
    fn hard_block_skips_invalid_word_and_logs_before_paint() {
        let mut host = TestHost {
            words: vec![NEW_RAY | 999, BACKLIGHT, 999, NEW_RAY | 999, 1],
            nodes: vec![node(i16::MAX, 17), node(2, 21)],
            blocks: vec![Block::Hard],
            ..TestHost::default()
        };

        assert_eq!(execute(&mut host, false), Ok(()));
        assert_eq!(
            host.events,
            [
                Event::Trace(Trace::Start),
                Event::Trace(Trace::NewRay),
                Event::Trace(Trace::Node(point(i16::MAX, 0))),
                Event::Block,
                Event::Trace(Trace::Blocked),
                Event::Trace(Trace::NewRay),
                Event::Paint(0),
                Event::Trace(Trace::Node(point(2, 0))),
                Event::Block,
                Event::Paint(1),
            ]
        );
        assert_eq!(host.hits[0].line.target, point(-32759, 20));
        assert_eq!(host.hits[0].flags, u32::from(BACKLIGHT));
        assert_eq!(host.hits[0].light_type, 0x1234_5678);
        assert_eq!(host.hits[0].template_index, 7);
        assert_eq!(host.hits[0].level, 17);
        assert!(host.hits[0].walls);
        assert_eq!(host.hits[1].line.previous, point(10, 20));
        assert_eq!(host.hits[1].level, 21);
        assert!(!host.hits[1].walls);
    }

    #[test]
    fn soft_block_paints_zero_then_restarts_at_full_dim_in_both_modes() {
        for erase in [false, true] {
            let mut words: Vec<u16> = (0..17).collect();
            words.extend([999, NEW_RAY, 17]);
            let mut host = TestHost {
                words,
                nodes: (0..18).map(|dx| node(dx, 100)).collect(),
                blocks: vec![Block::Soft; 17],
                ..TestHost::default()
            };

            assert_eq!(execute(&mut host, erase), Ok(()));
            let levels: Vec<_> = host.hits.iter().map(|hit| hit.level).collect();
            assert_eq!(
                levels,
                [94, 88, 82, 76, 70, 64, 58, 52, 46, 40, 34, 28, 22, 16, 10, 4, 0, 100]
            );
            assert!(host.hits.iter().all(|hit| hit.erase == erase && !hit.walls));
            assert_eq!(host.hits[17].line.previous, point(10, 20));
            if erase {
                assert!(!host
                    .events
                    .iter()
                    .any(|event| matches!(event, Event::Trace(_))));
            } else {
                let stop = host
                    .events
                    .iter()
                    .position(|event| *event == Event::Trace(Trace::SoftBlocked))
                    .unwrap();
                assert_eq!(
                    host.events[stop - 1..stop + 3],
                    [
                        Event::Block,
                        Event::Trace(Trace::SoftBlocked),
                        Event::Trace(Trace::NewRay),
                        Event::Paint(16),
                    ]
                );
            }
        }
    }

    #[test]
    fn fresh_snapshots_and_world_checks_for_duplicates_and_zero_level() {
        let mut host = TestHost {
            words: vec![0, 0, 1, 2],
            nodes: vec![
                node(1, 10),
                node(6, 0),
                Node {
                    sprite_flags: ON_ROOF,
                    ..node(7, 20)
                },
            ],
            mutate: true,
            ..TestHost::default()
        };

        assert_eq!(execute(&mut host, true), Ok(()));
        assert_eq!(
            host.lines
                .iter()
                .map(|line| line.target)
                .collect::<Vec<_>>(),
            [point(11, 20), point(15, 20), point(16, 20)]
        );
        assert_eq!(host.lines[1].previous, point(15, 20));
        assert_eq!(host.hits.len(), 2);
        assert_eq!(host.hits[0].line.target, point(13, 20));
        assert_eq!(host.hits[0].flags, FAKE | ROOF_ONLY);
        assert_eq!(host.hits[1].node, 2);
        assert_eq!(host.hits[1].flags, ROOF_ONLY);
        assert_eq!(host.hits[1].line.previous, point(16, 20));
    }

    #[test]
    fn reached_invalid_index_preserves_earlier_hit() {
        let mut host = TestHost {
            words: vec![0, 1],
            nodes: vec![node(1, 10)],
            ..TestHost::default()
        };

        assert_eq!(execute(&mut host, true), Err(Error::InvalidNodeIndex));
        assert_eq!(host.hits.len(), 1);
        assert_eq!(host.reads, [0, 0, 0]);
        assert_eq!(host.nodes[0].flags & DRAWN, DRAWN);
    }

    #[test]
    fn max_word_count_without_next_marker_finishes_after_hit() {
        let mut host = TestHost {
            words: vec![1; usize::from(u16::MAX)],
            nodes: vec![node(1, 10)],
            blocks: vec![Block::Hard],
            ..TestHost::default()
        };
        host.words[0] = 0;

        assert_eq!(execute(&mut host, true), Ok(()));
        assert_eq!(host.hits.len(), 1);
        assert!(host.hits[0].walls);
        assert_eq!(host.reads, [0, 0]);
    }

    #[test]
    fn invalid_block_result_stops_before_paint() {
        let mut host = TestHost {
            words: vec![0],
            nodes: vec![node(1, 10)],
            invalid_block: true,
            ..TestHost::default()
        };

        assert_eq!(execute(&mut host, true), Err(Error::InvalidBlock));
        assert_eq!(host.lines.len(), 1);
        assert!(host.hits.is_empty());
    }
}
