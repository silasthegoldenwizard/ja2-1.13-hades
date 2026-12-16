const NODE_BYTES: u32 = 6;
const WORD_BYTES: u32 = 2;
const CELL_X_SIZE: i32 = 10;
const CELL_Y_SIZE: i32 = 10;
const WORLD_TILE_X: i16 = 40;
const WORLD_TILE_Y: i16 = 20;
const BATCH: u16 = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i16,
    pub y: i16,
}

#[derive(Clone, Copy, Default)]
pub struct Node {
    pub dx: i16,
    pub dy: i16,
    pub light: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadKind {
    NodeCount,
    Nodes,
    RayCount,
    Rays,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadStatus {
    False,
    True,
    Aborted,
}

#[derive(Clone, Copy)]
pub struct Read {
    pub got: u32,
    pub raw: u16,
    pub status: ReadStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub nodes: u16,
    pub rays: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bounds {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub map: Bounds,
    pub width: i16,
    pub height: i16,
    pub x_offset: i16,
    pub y_offset: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeforeProjection {
    Install {
        slot: u8,
        counts: Counts,
    },
    BoundsAndY {
        map: Bounds,
        height: i16,
        y_offset: i16,
    },
    Height(i16),
    WidthAndX {
        width: i16,
        x_offset: i16,
    },
}

pub trait Host {
    fn open(&mut self) -> bool;
    fn read(&mut self, kind: ReadKind, bytes: u32, alloc: u32) -> Read;
    fn close(&mut self) -> bool;
    fn copy_name(&mut self, slot: u8) -> bool;

    // Ab hier gilt der unfehlbare Produktionsvertrag.
    fn nodes(&mut self, first: u16, count: u8) -> [Node; 32];
    fn project(&mut self, cell: Point, before: BeforeProjection) -> Point;
    fn finish(&mut self, rect: Rect);
}

fn first_free(occupied: u32) -> Option<u8> {
    let slot = occupied.trailing_ones();
    (slot < 32).then_some(slot as u8)
}

fn read_count(host: &mut impl Host, kind: ReadKind) -> Option<u16> {
    let r = host.read(kind, WORD_BYTES, 0);
    match r.status {
        ReadStatus::True if r.got == WORD_BYTES => Some(r.raw),
        ReadStatus::False if r.got < WORD_BYTES => Some(r.raw),
        _ => None,
    }
}

fn read_block(host: &mut impl Host, kind: ReadKind, count: u16, stride: u32) -> bool {
    let bytes = u32::from(count) * stride;
    let r = host.read(kind, bytes, bytes.max(stride));
    r.status == ReadStatus::True && r.got == bytes
}

fn prepare(host: &mut impl Host) -> Option<Counts> {
    let nodes = read_count(host, ReadKind::NodeCount)?;
    if !read_block(host, ReadKind::Nodes, nodes, NODE_BYTES) {
        return None;
    }
    let rays = read_count(host, ReadKind::RayCount)?;
    read_block(host, ReadKind::Rays, rays, WORD_BYTES).then_some(Counts { nodes, rays })
}

/// Ermittelt den freien Platz und bereitet beide Blöcke vor. Der Host
/// veröffentlicht sie vor der ersten Projektion und behält den Besitz.
pub fn load(host: &mut impl Host, occupied: u32, name_valid: bool) -> i32 {
    if !name_valid {
        return -1;
    }
    let Some(slot) = first_free(occupied) else {
        return -1;
    };
    if !host.open() {
        return -1;
    }

    let prepared = prepare(host);
    // Auch bei gescheiterter Vorbereitung ausführen, bevor ihr Status geprüft wird.
    let closed = host.close();
    let Some(counts) = prepared else {
        return -1;
    };
    if !closed || !host.copy_name(slot) {
        return -1;
    }

    calc_rect(host, slot, counts);
    i32::from(slot)
}

fn calc_rect(host: &mut impl Host, slot: u8, counts: Counts) {
    let (mut left, mut top, mut right, mut bottom) = (99999_i32, 99999_i32, -99999_i32, -99999_i32);
    let mut first = 0;
    while first < counts.nodes {
        let count = (counts.nodes - first).min(BATCH);
        let batch = host.nodes(first, count as u8);
        for n in batch.into_iter().take(usize::from(count)) {
            if n.light != 0 {
                let (x, y) = (i32::from(n.dx), i32::from(n.dy));
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
            }
        }
        first += count;
    }

    // Zellkoordinaten aus den unverengten Grenzen bilden, auch bei Sentinels.
    let cell = |x: i32, y: i32| Point {
        x: (x * CELL_X_SIZE) as i16,
        y: (y * CELL_Y_SIZE) as i16,
    };
    let y = host
        .project(cell(left, top), BeforeProjection::Install { slot, counts })
        .y;
    let mut rect = Rect {
        map: Bounds {
            left: left as i16,
            top: top as i16,
            right: right as i16,
            bottom: bottom as i16,
        },
        height: y.wrapping_neg(),
        y_offset: y,
        ..Rect::default()
    };

    let y = host
        .project(
            cell(right, bottom),
            BeforeProjection::BoundsAndY {
                map: rect.map,
                height: rect.height,
                y_offset: rect.y_offset,
            },
        )
        .y;
    rect.height = rect.height.wrapping_add(y);

    let x = host
        .project(cell(left, bottom), BeforeProjection::Height(rect.height))
        .x;
    rect.width = x.wrapping_neg();
    rect.x_offset = x;

    let x = host
        .project(
            cell(right, top),
            BeforeProjection::WidthAndX {
                width: rect.width,
                x_offset: rect.x_offset,
            },
        )
        .x;
    rect.width = rect.width.wrapping_add(x);

    rect.height = rect.height.wrapping_add(WORLD_TILE_X * 2);
    rect.width = rect.width.wrapping_add(WORLD_TILE_Y * 3);
    rect.x_offset = rect.x_offset.wrapping_sub(WORLD_TILE_X * 2);
    rect.y_offset = rect.y_offset.wrapping_sub(WORLD_TILE_Y * 2);
    host.finish(rect);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ReadKind::*;
    use ReadStatus::*;

    #[derive(Debug, PartialEq, Eq)]
    enum Event {
        Open,
        Read(ReadKind, u32, u32),
        Close,
        Name(u8),
        Nodes(u16, u8),
        Project(Point, BeforeProjection),
        Finish(Rect),
    }

    struct Fake {
        log: Vec<Event>,
        reads: [Read; 4],
        next: usize,
        open: bool,
        close: bool,
        name: bool,
        lit: bool,
    }

    fn reply(status: ReadStatus, got: u32, raw: u16) -> Read {
        Read { status, got, raw }
    }

    impl Fake {
        fn new(nodes: u16) -> Self {
            Self {
                log: Vec::new(),
                reads: [
                    reply(True, 2, nodes),
                    reply(True, u32::from(nodes) * NODE_BYTES, 0),
                    reply(False, 0, 0),
                    reply(True, 0, 0),
                ],
                next: 0,
                open: true,
                close: true,
                name: true,
                lit: false,
            }
        }
    }

    impl Host for Fake {
        fn open(&mut self) -> bool {
            self.log.push(Event::Open);
            self.open
        }
        fn read(&mut self, kind: ReadKind, bytes: u32, alloc: u32) -> Read {
            self.log.push(Event::Read(kind, bytes, alloc));
            let r = self.reads[self.next];
            self.next += 1;
            r
        }
        fn close(&mut self) -> bool {
            self.log.push(Event::Close);
            self.close
        }
        fn copy_name(&mut self, slot: u8) -> bool {
            self.log.push(Event::Name(slot));
            self.name
        }
        fn nodes(&mut self, first: u16, count: u8) -> [Node; 32] {
            self.log.push(Event::Nodes(first, count));
            let mut batch = [Node {
                dx: i16::MIN,
                dy: i16::MAX,
                light: 0,
            }; 32];
            if self.lit && first == 0 {
                batch[0] = Node {
                    dx: -4,
                    dy: 7,
                    light: 1,
                };
            }
            if self.lit && first == 64 {
                batch[0] = Node {
                    dx: 5,
                    dy: -8,
                    light: 255,
                };
                batch[1] = Node {
                    dx: i16::MIN,
                    dy: i16::MAX,
                    light: 1,
                };
            }
            batch
        }
        fn project(&mut self, cell: Point, before: BeforeProjection) -> Point {
            self.log.push(Event::Project(cell, before));
            match before {
                BeforeProjection::Install { .. } => Point { x: 17, y: i16::MIN },
                BeforeProjection::BoundsAndY { .. } => Point { x: 19, y: -1 },
                BeforeProjection::Height(_) => Point { x: i16::MIN, y: 21 },
                BeforeProjection::WidthAndX { .. } => Point { x: -1, y: 23 },
            }
        }
        fn finish(&mut self, rect: Rect) {
            self.log.push(Event::Finish(rect));
        }
    }

    #[test]
    fn full_or_missing_input_never_opens_a_file() {
        assert_eq!(first_free(0x8000_0003), Some(2));
        assert_eq!(first_free(0x7fff_ffff), Some(31));
        assert_eq!(first_free(u32::MAX), None);
        let mut h = Fake::new(0);
        assert_eq!(load(&mut h, 0, false), -1);
        assert_eq!(load(&mut h, u32::MAX, true), -1);
        assert!(h.log.is_empty());
        h.open = false;
        assert_eq!(load(&mut h, 0, true), -1);
        assert_eq!(h.log, [Event::Open]);
    }

    #[test]
    fn count_status_and_length_decide_whether_to_keep_the_raw_value() {
        for status in [False, True, Aborted] {
            for got in 0..=3 {
                let mut h = Fake::new(0);
                h.reads[0] = reply(status, got, 0x00a5);
                let valid = (status == True && got == 2) || (status == False && got < 2);
                assert_eq!(read_count(&mut h, NodeCount), valid.then_some(0x00a5));
                assert_eq!(h.log, [Event::Read(NodeCount, 2, 0)]);
            }
        }
    }

    #[test]
    fn failed_preparation_closes_before_copying_the_name() {
        for (i, r) in [
            (0, reply(Aborted, 0, 0)),
            (1, reply(False, 0, 0)),
            (2, reply(False, 2, 0)),
            (3, reply(True, 1, 0)),
        ] {
            let mut h = Fake::new(0);
            h.reads[i] = r;
            h.close = false;
            assert_eq!(load(&mut h, 0, true), -1);
            assert_eq!(h.next, i + 1);
            assert_eq!(h.log.len(), i + 3);
            assert_eq!(h.log.last(), Some(&Event::Close));
        }
        let mut h = Fake::new(0);
        h.close = false;
        assert_eq!(load(&mut h, 0, true), -1);
        assert_eq!(h.log.len(), 6);
        assert_eq!(h.log.last(), Some(&Event::Close));

        let mut h = Fake::new(0);
        h.name = false;
        assert_eq!(load(&mut h, 0, true), -1);
        assert_eq!(&h.log[5..], &[Event::Close, Event::Name(0)]);
    }

    fn check_rect(log: &[Event], slot: u8, nodes: u16, map: Bounds, cells: [(i16, i16); 4]) {
        let [a, b, c, d] = cells.map(|(x, y)| Point { x, y });
        use BeforeProjection::*;
        assert_eq!(
            log,
            [
                Event::Project(
                    a,
                    Install {
                        slot,
                        counts: Counts { nodes, rays: 0 }
                    }
                ),
                Event::Project(
                    b,
                    BoundsAndY {
                        map,
                        height: i16::MIN,
                        y_offset: i16::MIN
                    }
                ),
                Event::Project(c, Height(i16::MAX)),
                Event::Project(
                    d,
                    WidthAndX {
                        width: i16::MIN,
                        x_offset: i16::MIN
                    }
                ),
                Event::Finish(Rect {
                    map,
                    width: -32709,
                    height: -32689,
                    x_offset: 32688,
                    y_offset: 32728
                }),
            ]
        );
    }

    #[test]
    fn empty_and_unlit_templates_keep_sentinels() {
        for n in [0, 1] {
            let mut h = Fake::new(n);
            assert_eq!(load(&mut h, 0, true), 0);
            assert_eq!(
                &h.log[..7],
                &[
                    Event::Open,
                    Event::Read(NodeCount, 2, 0),
                    Event::Read(Nodes, u32::from(n) * 6, 6),
                    Event::Read(RayCount, 2, 0),
                    Event::Read(Rays, 0, 2),
                    Event::Close,
                    Event::Name(0),
                ]
            );
            if n != 0 {
                assert_eq!(h.log[7], Event::Nodes(0, 1));
            }
            check_rect(
                &h.log[7 + usize::from(n)..],
                0,
                n,
                Bounds {
                    left: -31073,
                    top: -31073,
                    right: 31073,
                    bottom: 31073,
                },
                [
                    (16950, 16950),
                    (-16950, -16950),
                    (16950, -16950),
                    (-16950, 16950),
                ],
            );
        }
    }

    #[test]
    fn batches_precede_publication_and_four_projections() {
        let mut h = Fake::new(65);
        h.lit = true;
        assert_eq!(load(&mut h, 3, true), 2);
        assert_eq!(
            &h.log[7..10],
            &[
                Event::Nodes(0, 32),
                Event::Nodes(32, 32),
                Event::Nodes(64, 1)
            ]
        );
        check_rect(
            &h.log[10..],
            2,
            65,
            Bounds {
                left: -4,
                top: -8,
                right: 5,
                bottom: 7,
            },
            [(-40, -80), (50, 70), (-40, 70), (50, -80)],
        );
    }
}
