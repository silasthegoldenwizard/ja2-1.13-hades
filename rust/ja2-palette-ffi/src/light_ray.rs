use crate::light_world::{Cursor, Ja2LightRead};
use ja2_core::light_ray::{self, Block, Error, Hit, Host, Line, Node, Pass, Trace};
use ja2_core::light_sprite::Position;
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightRayInput {
    pub light_type: u32,
    pub template_index: i32,
    pub sprite: u32,
    pub x: i16,
    pub y: i16,
    pub nodes: u16,
    pub words: u16,
    pub erase: u8,
    pub reserved: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightRayPoint {
    pub x: i16,
    pub y: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightRayNode {
    pub sprite_flags: u32,
    pub dx: i16,
    pub dy: i16,
    pub flags: u8,
    pub level: u8,
    pub reserved: [u8; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightRayLine {
    pub previous: Ja2LightRayPoint,
    pub target: Ja2LightRayPoint,
    pub origin: Ja2LightRayPoint,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightRayHit {
    pub line: Ja2LightRayLine,
    pub light_type: u32,
    pub flags: u32,
    pub template_index: i32,
    pub node: u16,
    pub level: u8,
    pub walls: u8,
    pub erase: u8,
    pub reserved: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2WorldRayHost {
    pub word: Option<extern "C" fn(i32, u16) -> u16>,
    pub node: Option<extern "C" fn(i32, u16, u32) -> Ja2LightRayNode>,
    pub context: *mut c_void,
    pub read: Ja2LightRead,
    pub paint: Option<extern "C" fn(Ja2LightRayHit)>,
    pub trace: Option<extern "C" fn(u8, Ja2LightRayPoint, Ja2LightRayPoint)>,
}

const _: () = {
    use std::mem::{align_of, offset_of, size_of};
    assert!(size_of::<Ja2LightRayInput>() == 24);
    assert!(align_of::<Ja2LightRayInput>() == 4);
    assert!(offset_of!(Ja2LightRayInput, nodes) == 16);
    assert!(offset_of!(Ja2LightRayInput, erase) == 20);
    assert!(size_of::<Ja2LightRayPoint>() == 4);
    assert!(size_of::<Ja2LightRayLine>() == 12);
    assert!(size_of::<Ja2LightRayNode>() == 12);
    assert!(offset_of!(Ja2LightRayNode, level) == 9);
    assert!(size_of::<Ja2LightRayHit>() == 32);
    assert!(offset_of!(Ja2LightRayHit, node) == 24);
    assert!(offset_of!(Ja2LightRayHit, erase) == 28);
    let word = size_of::<extern "C" fn()>();
    assert!(size_of::<Ja2WorldRayHost>() == 6 * word);
    assert!(align_of::<Ja2WorldRayHost>() == align_of::<*mut c_void>());
    assert!(offset_of!(Ja2WorldRayHost, word) == 0);
    assert!(offset_of!(Ja2WorldRayHost, node) == word);
    assert!(offset_of!(Ja2WorldRayHost, context) == 2 * word);
    assert!(offset_of!(Ja2WorldRayHost, read) == 3 * word);
    assert!(offset_of!(Ja2WorldRayHost, paint) == 4 * word);
    assert!(offset_of!(Ja2WorldRayHost, trace) == 5 * word);
};

struct Callbacks {
    word: extern "C" fn(i32, u16) -> u16,
    node: extern "C" fn(i32, u16, u32) -> Ja2LightRayNode,
    world: Cursor,
    paint: extern "C" fn(Ja2LightRayHit),
    trace: Option<extern "C" fn(u8, Ja2LightRayPoint, Ja2LightRayPoint)>,
}

impl Ja2WorldRayHost {
    fn callbacks(self) -> Option<Callbacks> {
        Some(Callbacks {
            word: self.word?,
            node: self.node?,
            world: Cursor::new(self.context, self.read)?,
            paint: self.paint?,
            trace: self.trace,
        })
    }
}

impl From<Position> for Ja2LightRayPoint {
    fn from(point: Position) -> Self {
        Self {
            x: point.x,
            y: point.y,
        }
    }
}

impl From<Line> for Ja2LightRayLine {
    fn from(line: Line) -> Self {
        Self {
            previous: line.previous.into(),
            target: line.target.into(),
            origin: line.origin.into(),
        }
    }
}

impl Host for Callbacks {
    fn word(&mut self, template_index: i32, index: u16) -> u16 {
        (self.word)(template_index, index)
    }

    fn node(&mut self, template_index: i32, index: u16, sprite: u32) -> Option<Node> {
        let view = (self.node)(template_index, index, sprite);
        // C++ liefert eine vollständig initialisierte Sicht. Fremde Flagbits bleiben erhalten.
        if view.reserved != [0; 2] {
            return None;
        }
        Some(Node {
            sprite_flags: view.sprite_flags,
            dx: view.dx,
            dy: view.dy,
            flags: view.flags,
            level: view.level,
        })
    }

    fn block(&mut self, line: Line) -> Option<Block> {
        ja2_core::light_tile::classify(line.previous, line.target, line.origin, &mut self.world)
    }

    fn paint(&mut self, hit: Hit) {
        (self.paint)(Ja2LightRayHit {
            line: hit.line.into(),
            light_type: hit.light_type,
            flags: hit.flags,
            template_index: hit.template_index,
            node: hit.node,
            level: hit.level,
            walls: u8::from(hit.walls),
            erase: u8::from(hit.erase),
            reserved: [0; 3],
        });
    }

    fn trace(&mut self, event: Trace) -> bool {
        let Some(trace) = self.trace else {
            return false;
        };
        let zero = Ja2LightRayPoint::default();
        let (tag, first, second) = match event {
            Trace::Start => (0, zero, zero),
            Trace::Node(offset) => (1, offset.into(), zero),
            Trace::Blocked => (2, zero, zero),
            Trace::SoftBlocked => (3, zero, zero),
            Trace::NewRay => (4, zero, zero),
            Trace::BlockedEdge(from, to) => (5, from.into(), to.into()),
        };
        trace(tag, first, second);
        true
    }
}

/// C++ prüft die Tabellen und löscht DRAWN vor dem Aufruf. Der Host
/// liefert Werte synchron. Er darf keine Ausnahmen über die ABI tragen.
/// Jeder Aufruf hat einen eigenen Lesekontext für Kartenfeld und Kanten.
/// Rust bewahrt den Kontext nur für diesen Aufruf auf. Diagnose 5 meldet
/// beide Endpunkte einer gesperrten Kante, auch beim Entfernen des Lichts.
/// Die Rückgabewerte sind 0 für Erfolg, 1 für fehlerhafte Übergaben,
/// 2 für einen erreichten ungültigen Knoten und 3 für eine ungültige Weltabfrage.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_world_ray(input: Ja2LightRayInput, host: Ja2WorldRayHost) -> u8 {
    if input.erase > 1
        || input.reserved != [0; 3]
        || !(0..32).contains(&input.template_index)
        || input.sprite >= 4096
    {
        return 1;
    }

    let Some(mut callbacks) = host.callbacks() else {
        return 1;
    };

    let pass = Pass {
        light_type: input.light_type,
        template_index: input.template_index,
        sprite: input.sprite,
        origin: Position {
            x: input.x,
            y: input.y,
        },
        node_count: input.nodes,
        word_count: input.words,
        erase: input.erase != 0,
    };

    match light_ray::run(&mut callbacks, pass) {
        Ok(()) => 0,
        Err(Error::InvalidAbi) => 1,
        Err(Error::InvalidNodeIndex) => 2,
        Err(Error::InvalidBlock) => 3,
    }
}
