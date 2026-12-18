//! Gemeinsamer Leser für Lichtwege und beleuchtete Strukturen.
use crate::light_ray::Ja2LightRayPoint;
use ja2_core::light_face::Structures;
use ja2_core::light_sprite::Position;
use ja2_core::light_structure::Scan;
use std::ffi::c_void;

/// Die Operationen 0 bis 4 lesen Bereichsstatus, Bildausrichtung, nächste
/// Strukturflags, Höhenbyte und Strukturausrichtung. Bei 1 und 2 bedeutet
/// 2^32, dass der Eintrag fehlt. Operation 5 beginnt eine Liste an den
/// gepackten 16-Bit-Koordinaten und meldet, ob das Feld gültig ist.
/// Operation 6 löst dieselben Koordinaten zur Kartennummer auf und 7
/// liefert die Geländehöhe. 8 beginnt die äußere Liste, 9 und 10 lesen
/// ihre Flags und die Höhe. 11 meldet eine gesperrte Kante. 8 und 11
/// bestätigen den Erfolg mit 0, bei 9 gilt dasselbe Listenende wie bei 2.
pub type Ja2LightRead = Option<extern "C" fn(*mut c_void, u8, u32) -> u64>;

const ABSENT: u64 = 1 << 32;
pub(super) const ERROR: u8 = 2;

#[repr(u8)]
enum Op {
    Outside = 0,
    Node = 1,
    Next = 2,
    Height = 3,
    Orientation = 4,
    Start = 5,
    Resolve = 6,
    Ground = 7,
    BeginTile = 8,
    NextTile = 9,
    TileHeight = 10,
    BlockedEdge = 11,
}

pub(super) struct Cursor {
    context: *mut c_void,
    read: extern "C" fn(*mut c_void, u8, u32) -> u64,
}

impl Cursor {
    pub(super) fn new(context: *mut c_void, read: Ja2LightRead) -> Option<Self> {
        let read = read?;
        (!context.is_null()).then_some(Self { context, read })
    }

    fn call(&mut self, op: Op, arg: u32) -> u64 {
        (self.read)(self.context, op as u8, arg)
    }

    pub(super) fn blocked_edge(&mut self) -> Option<u8> {
        (self.call(Op::BlockedEdge, 0) == 0).then_some(1)
    }

    fn boolean(&mut self, op: Op, arg: u32) -> Option<bool> {
        match self.call(op, arg) {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

fn optional_field<T: TryFrom<u64>>(value: u64) -> Option<Option<T>> {
    match value {
        ABSENT => Some(None),
        n => T::try_from(n).ok().map(Some),
    }
}

impl Structures for Cursor {
    fn outside(&mut self, tile: u32) -> Option<bool> {
        self.boolean(Op::Outside, tile)
    }

    fn node(&mut self) -> Option<Option<u16>> {
        optional_field(self.call(Op::Node, 0))
    }

    fn next_flags(&mut self) -> Option<Option<u32>> {
        optional_field(self.call(Op::Next, 0))
    }

    fn height(&mut self) -> Option<i8> {
        let byte = u8::try_from(self.call(Op::Height, 0)).ok()?;
        Some(i8::from_ne_bytes([byte]))
    }

    fn orientation(&mut self) -> Option<u8> {
        u8::try_from(self.call(Op::Orientation, 0)).ok()
    }
}

fn packed(Position { x, y }: Position) -> u32 {
    u32::from(x as u16) | (u32::from(y as u16) << 16)
}

impl Scan for Cursor {
    fn start(&mut self, point: Position) -> Option<bool> {
        self.boolean(Op::Start, packed(point))
    }

    fn next_flags(&mut self) -> Option<Option<u32>> {
        Structures::next_flags(self)
    }

    fn orientation(&mut self) -> Option<u8> {
        Structures::orientation(self)
    }
}

impl ja2_core::light_tile::Tiles for Cursor {
    fn resolve(&mut self, point: Position) -> Option<u32> {
        u32::try_from(self.call(Op::Resolve, packed(point))).ok()
    }

    fn outside(&mut self, tile: u32) -> Option<bool> {
        Structures::outside(self, tile)
    }

    fn ground(&mut self, tile: u32) -> Option<u8> {
        u8::try_from(self.call(Op::Ground, tile)).ok()
    }

    fn begin(&mut self, tile: u32) -> Option<()> {
        (self.call(Op::BeginTile, tile) == 0).then_some(())
    }

    fn next_flags(&mut self) -> Option<Option<u32>> {
        optional_field(self.call(Op::NextTile, 0))
    }

    fn height(&mut self) -> Option<i8> {
        let byte = u8::try_from(self.call(Op::TileHeight, 0)).ok()?;
        Some(i8::from_ne_bytes([byte]))
    }

    fn edge(&mut self, query: ja2_core::light_path::Query, point: Position) -> Option<bool> {
        ja2_core::light_structure::boundary(self, query, point)
    }
}

pub(super) fn position(Ja2LightRayPoint { x, y }: Ja2LightRayPoint) -> Position {
    Position { x, y }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light_face::{ja2_palette_world_face, Ja2LightFace};
    use crate::light_path::{ja2_palette_world_line, path};
    use crate::light_ray::Ja2LightRayLine;
    use ja2_core::light_path::Query;
    use std::mem::{align_of, size_of};
    use std::ptr::null_mut;

    const FROM: Ja2LightRayPoint = Ja2LightRayPoint { x: 4, y: 5 };
    const SOUTH: Ja2LightRayPoint = Ja2LightRayPoint { x: 4, y: 6 };
    const EAST: Ja2LightRayPoint = Ja2LightRayPoint { x: 5, y: 5 };
    const FROM_ARG: u32 = (5 << 16) | 4;
    const SOUTH_ARG: u32 = (6 << 16) | 4;
    const EAST_ARG: u32 = (5 << 16) | 5;

    fn line(to: Ja2LightRayPoint) -> Ja2LightRayLine {
        Ja2LightRayLine {
            previous: FROM,
            target: to,
            origin: FROM,
        }
    }

    fn context() -> *mut c_void {
        static TOKEN: u8 = 0;
        std::ptr::addr_of!(TOKEN).cast_mut().cast()
    }

    extern "C" fn invalid(_: *mut c_void, _: u8, _: u32) -> u64 {
        u64::MAX
    }

    extern "C" fn max_fields(_: *mut c_void, op: u8, arg: u32) -> u64 {
        match (op, arg) {
            (0, u32::MAX) => 1,
            (1, 0) => u64::from(u16::MAX),
            (2, 0) => u64::from(u32::MAX),
            (3 | 4, 0) => 255,
            _ => u64::MAX,
        }
    }

    extern "C" fn absent(_: *mut c_void, _: u8, _: u32) -> u64 {
        ABSENT
    }

    #[test]
    fn layout_and_missing_callbacks() {
        assert_eq!(
            (size_of::<Ja2LightFace>(), align_of::<Ja2LightFace>()),
            (20, 4)
        );

        let face = Ja2LightFace::default();
        assert_eq!(ja2_palette_world_face(face, null_mut(), Some(invalid)), 2);
        assert_eq!(ja2_palette_world_face(face, context(), None), 2);
        assert_eq!(ja2_palette_world_face(face, context(), Some(invalid)), 2);

        for mode in 0..=4 {
            for to in [FROM, SOUTH] {
                assert_eq!(
                    ja2_palette_world_line(line(to), mode, context(), None),
                    u8::MAX
                );
                assert_eq!(
                    ja2_palette_world_line(line(to), mode, null_mut(), Some(invalid)),
                    u8::MAX
                );
            }
        }
    }

    #[test]
    fn field_widths_and_sentinels() {
        let mut host = Cursor {
            context: context(),
            read: invalid,
        };

        assert_eq!(host.outside(0), None);
        assert_eq!(host.node(), None);
        assert_eq!(Structures::next_flags(&mut host), None);
        assert_eq!(Scan::next_flags(&mut host), None);
        assert_eq!(host.height(), None);
        assert_eq!(Structures::orientation(&mut host), None);
        assert_eq!(Scan::orientation(&mut host), None);

        host.read = max_fields;
        assert_eq!(host.outside(u32::MAX), Some(true));
        assert_eq!(host.node(), Some(Some(u16::MAX)));
        assert_eq!(Structures::next_flags(&mut host), Some(Some(u32::MAX)));
        assert_eq!(Scan::next_flags(&mut host), Some(Some(u32::MAX)));
        assert_eq!(host.height(), Some(-1));
        assert_eq!(Structures::orientation(&mut host), Some(u8::MAX));
        assert_eq!(Scan::orientation(&mut host), Some(u8::MAX));

        host.read = absent;
        assert_eq!(host.outside(0), None);
        assert_eq!(host.node(), Some(None));
        assert_eq!(Structures::next_flags(&mut host), Some(None));
        assert_eq!(Scan::next_flags(&mut host), Some(None));
        assert_eq!(host.height(), None);
        assert_eq!(Structures::orientation(&mut host), None);
        assert_eq!(Scan::orientation(&mut host), None);
        assert_eq!(host.start(position(FROM)), None);
    }

    extern "C" fn packed_start(ctx: *mut c_void, op: u8, arg: u32) -> u64 {
        if ctx != context() {
            return u64::MAX;
        }
        match (op, arg) {
            (5, 0x8000_ffff) => 1,
            (5, 0xffff_8000) => 0,
            _ => u64::MAX,
        }
    }

    #[test]
    fn scan_packs_signed_coordinates_and_forwards_context() {
        let mut host = Cursor {
            context: context(),
            read: packed_start,
        };
        assert_eq!(host.start(Position { x: -1, y: i16::MIN }), Some(true));
        assert_eq!(host.start(Position { x: i16::MIN, y: -1 }), Some(false));
        assert_eq!(host.start(position(FROM)), None);
    }

    fn walls(kind: Query, Position { x, y }: Position) -> Option<bool> {
        match (kind, x, y) {
            (Query::Solid, 4, 6) | (Query::Solid, 5, 5) => Some(false),
            (Query::South(windows), 4, 5) => Some(windows),
            (Query::East(windows), 4, 5) => Some(!windows),
            _ => None,
        }
    }

    #[test]
    fn modes_edges_windows_and_answers() {
        for (mode, south, east) in [(0, false, true), (1, true, false), (2, true, false)] {
            assert_eq!(
                path(position(FROM), position(SOUTH), mode, walls),
                Some(south)
            );
            assert_eq!(
                path(position(FROM), position(EAST), mode, walls),
                Some(east)
            );
        }
    }

    extern "C" fn empty_path(_: *mut c_void, op: u8, arg: u32) -> u64 {
        match (op, arg) {
            (5, FROM_ARG | SOUTH_ARG | EAST_ARG) => 1,
            (2, 0) => ABSENT,
            _ => u64::MAX,
        }
    }

    extern "C" fn invalid_edge(_: *mut c_void, op: u8, arg: u32) -> u64 {
        match (op, arg) {
            (5, EAST_ARG) => 1,
            (2, 0) => ABSENT,
            _ => u64::MAX,
        }
    }

    extern "C" fn invalid_flags(_: *mut c_void, op: u8, arg: u32) -> u64 {
        match (op, arg) {
            (5, SOUTH_ARG) => 1,
            (2, 0) => ABSENT + 1,
            _ => u64::MAX,
        }
    }

    #[test]
    fn path_reads_target_and_edge() {
        for (mode, expected) in [(0, 0), (1, 0), (2, 1)] {
            for to in [SOUTH, EAST] {
                assert_eq!(
                    ja2_palette_world_line(line(to), mode, context(), Some(empty_path)),
                    expected
                );
            }
            assert_eq!(
                ja2_palette_world_line(line(FROM), mode, context(), Some(invalid)),
                expected
            );
        }
    }

    #[test]
    fn invalid_values_and_modes() {
        for mode in 0..=2 {
            for read in [
                invalid as extern "C" fn(*mut c_void, u8, u32) -> u64,
                invalid_flags,
            ] {
                assert_eq!(
                    ja2_palette_world_line(line(SOUTH), mode, context(), Some(read)),
                    u8::MAX
                );
            }
            assert_eq!(
                ja2_palette_world_line(line(EAST), mode, context(), Some(invalid_edge)),
                u8::MAX
            );
        }
        for mode in [5, u8::MAX] {
            assert_eq!(
                ja2_palette_world_line(line(SOUTH), mode, context(), Some(empty_path)),
                u8::MAX
            );
        }
    }

    extern "C" fn face_without_node(_: *mut c_void, op: u8, arg: u32) -> u64 {
        match (op, arg) {
            (0, 10 | 20) => 0,
            (1, 0) => ABSENT,
            _ => u64::MAX,
        }
    }

    const ORIGIN: u32 = (8 << 16) | 4;

    extern "C" fn face_march(ctx: *mut c_void, op: u8, arg: u32) -> u64 {
        const FIRST_STEP: u32 = (7 << 16) | 4;

        if ctx != context() {
            return u64::MAX;
        }
        match (op, arg) {
            (0, 10 | 20) => 0,
            (1, 0) => 5, // Innere untere Ecke mit Sichtlinie zur Südseite.
            (2, 0) => ABSENT,
            // Die erste Südkante prüft auch den Türflügel am Ausgangspunkt.
            (5, FIRST_STEP | SOUTH_ARG | ORIGIN) => 1,
            _ => u64::MAX,
        }
    }

    extern "C" fn invalid_neighbor(ctx: *mut c_void, op: u8, arg: u32) -> u64 {
        if (op, arg) == (5, ORIGIN) {
            ABSENT
        } else {
            face_march(ctx, op, arg)
        }
    }

    extern "C" fn face_march_error(ctx: *mut c_void, op: u8, arg: u32) -> u64 {
        if (op, arg) == (5, SOUTH_ARG) {
            ABSENT
        } else {
            face_march(ctx, op, arg)
        }
    }

    #[test]
    fn face_reuses_reader_for_march() {
        let face = Ja2LightFace {
            target: FROM,
            origin: Ja2LightRayPoint { x: 4, y: 8 },
            tile: 10,
            source: 20,
            start: 30,
        };
        assert_eq!(
            ja2_palette_world_face(face, context(), Some(face_without_node)),
            1
        );
        assert_eq!(ja2_palette_world_face(face, context(), Some(face_march)), 1);
        assert_eq!(
            ja2_palette_world_face(face, context(), Some(invalid_neighbor)),
            2
        );
        assert_eq!(
            ja2_palette_world_face(face, context(), Some(face_march_error)),
            2
        );
    }
}
