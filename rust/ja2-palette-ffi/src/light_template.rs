use core::ffi::c_void;
use ja2_core::light_template::{
    self, BeforeProjection, Bounds, Host, Node, Point, Read, ReadKind, ReadStatus, Rect,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LightTemplateRead {
    pub got: u32,
    pub raw: u16,
    // 0 = FileRead false, 1 = FileRead true, 2 = Adapterabbruch.
    pub status: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LightTemplateNode {
    pub dx: i16,
    pub dy: i16,
    pub light: u8,
    pub reserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LightTemplateBatch {
    pub nodes: [Ja2LightTemplateNode; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightTemplatePoint {
    pub x: i16,
    pub y: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightTemplateRect {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
    pub width: i16,
    pub height: i16,
    pub x_offset: i16,
    pub y_offset: i16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightTemplateProjection {
    pub cell: Ja2LightTemplatePoint,
    pub fields: Ja2LightTemplateRect,
    pub node_count: u16,
    pub ray_count: u16,
    pub slot: u8,
    pub phase: u8,
}

#[repr(C)]
pub struct Ja2LightTemplateHost {
    pub context: *mut c_void,
    pub open: Option<extern "C" fn(*mut c_void) -> u8>,
    // Art 1/2/3/4: Knotenzähler/Knotenblock/Strahlzähler/Strahlblock.
    // Argumente nach Art: Lesebytes, Allokationsbytes (0 nur bei Zählern).
    pub read: Option<extern "C" fn(*mut c_void, u8, u32, u32) -> Ja2LightTemplateRead>,
    pub close: Option<extern "C" fn(*mut c_void) -> u8>,
    pub copy_name: Option<extern "C" fn(*mut c_void, u8) -> u8>,
    pub nodes: Option<extern "C" fn(*mut c_void, u16, u8) -> Ja2LightTemplateBatch>,
    pub project:
        Option<extern "C" fn(*mut c_void, Ja2LightTemplateProjection) -> Ja2LightTemplatePoint>,
    pub finish: Option<extern "C" fn(*mut c_void, Ja2LightTemplateRect)>,
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};

    macro_rules! layout {
        ($ty:ty, $size:expr, $align:expr; $($field:ident = $offset:expr),+ $(,)?) => {
            assert!(size_of::<$ty>() == $size);
            assert!(align_of::<$ty>() == $align);
            $(assert!(offset_of!($ty, $field) == $offset);)+
        };
    }
    layout!(Ja2LightTemplateRead, 8, 4; got = 0, raw = 4, status = 6, reserved = 7);
    layout!(Ja2LightTemplateNode, 6, 2; dx = 0, dy = 2, light = 4, reserved = 5);
    layout!(Ja2LightTemplateBatch, 192, 2; nodes = 0);
    layout!(Ja2LightTemplatePoint, 4, 2; x = 0, y = 2);
    layout!(Ja2LightTemplateRect, 16, 2;
        left = 0, top = 2, right = 4, bottom = 6, width = 8, height = 10,
        x_offset = 12, y_offset = 14);
    layout!(Ja2LightTemplateProjection, 26, 2;
        cell = 0, fields = 4, node_count = 20, ray_count = 22, slot = 24, phase = 25);
    let p = size_of::<*mut c_void>();
    let a = align_of::<*mut c_void>();
    layout!(Ja2LightTemplateHost, 8 * p, a;
        context = 0, open = p, read = 2 * p, close = 3 * p, copy_name = 4 * p,
        nodes = 5 * p, project = 6 * p, finish = 7 * p);
};

struct Callbacks<'a> {
    host: &'a Ja2LightTemplateHost,
    open: extern "C" fn(*mut c_void) -> u8,
    read: extern "C" fn(*mut c_void, u8, u32, u32) -> Ja2LightTemplateRead,
    close: extern "C" fn(*mut c_void) -> u8,
    copy_name: extern "C" fn(*mut c_void, u8) -> u8,
    nodes: extern "C" fn(*mut c_void, u16, u8) -> Ja2LightTemplateBatch,
    project: extern "C" fn(*mut c_void, Ja2LightTemplateProjection) -> Ja2LightTemplatePoint,
    finish: extern "C" fn(*mut c_void, Ja2LightTemplateRect),
}

impl Ja2LightTemplateHost {
    fn callbacks(&self) -> Option<Callbacks<'_>> {
        Some(Callbacks {
            host: self,
            open: self.open?,
            read: self.read?,
            close: self.close?,
            copy_name: self.copy_name?,
            nodes: self.nodes?,
            project: self.project?,
            finish: self.finish?,
        })
    }
}

impl From<Bounds> for Ja2LightTemplateRect {
    fn from(b: Bounds) -> Self {
        Self {
            left: b.left,
            top: b.top,
            right: b.right,
            bottom: b.bottom,
            ..Self::default()
        }
    }
}

impl Host for Callbacks<'_> {
    fn open(&mut self) -> bool {
        (self.open)(self.host.context) == 1
    }

    fn read(&mut self, kind: ReadKind, bytes: u32, alloc: u32) -> Read {
        let kind = match kind {
            ReadKind::NodeCount => 1,
            ReadKind::Nodes => 2,
            ReadKind::RayCount => 3,
            ReadKind::Rays => 4,
        };
        let r = (self.read)(self.host.context, kind, bytes, alloc);
        Read {
            got: r.got,
            raw: r.raw,
            status: match (r.status, r.reserved) {
                (0, 0) => ReadStatus::False,
                (1, 0) => ReadStatus::True,
                _ => ReadStatus::Aborted,
            },
        }
    }

    fn close(&mut self) -> bool {
        (self.close)(self.host.context) == 1
    }

    fn copy_name(&mut self, slot: u8) -> bool {
        (self.copy_name)(self.host.context, slot) == 1
    }

    fn nodes(&mut self, first: u16, count: u8) -> [Node; 32] {
        (self.nodes)(self.host.context, first, count)
            .nodes
            .map(|n| Node {
                dx: n.dx,
                dy: n.dy,
                light: n.light,
            })
    }

    fn project(&mut self, cell: Point, before: BeforeProjection) -> Point {
        let mut request = Ja2LightTemplateProjection {
            cell: Ja2LightTemplatePoint {
                x: cell.x,
                y: cell.y,
            },
            ..Ja2LightTemplateProjection::default()
        };
        request.phase = match before {
            BeforeProjection::Install { slot, counts } => {
                request.slot = slot;
                request.node_count = counts.nodes;
                request.ray_count = counts.rays;
                1
            }
            BeforeProjection::BoundsAndY {
                map,
                height,
                y_offset,
            } => {
                request.fields = map.into();
                request.fields.height = height;
                request.fields.y_offset = y_offset;
                2
            }
            BeforeProjection::Height(height) => {
                request.fields.height = height;
                3
            }
            BeforeProjection::WidthAndX { width, x_offset } => {
                request.fields.width = width;
                request.fields.x_offset = x_offset;
                4
            }
        };
        let point = (self.project)(self.host.context, request);
        Point {
            x: point.x,
            y: point.y,
        }
    }

    fn finish(&mut self, rect: Rect) {
        (self.finish)(
            self.host.context,
            Ja2LightTemplateRect {
                width: rect.width,
                height: rect.height,
                x_offset: rect.x_offset,
                y_offset: rect.y_offset,
                ..rect.map.into()
            },
        );
    }
}

/// Der Kontext bleibt beim Aufrufer. Alle Rückrufe erfolgen synchron.
/// Der Adapter fängt Ausnahmen und signalisiert Fehler beim Lesen mit
/// Status 2. Ab dem ersten Knotenblock sind die Rückrufe unfehlbar.
/// Jeder Block ist einschließlich des unbenutzten Rests initialisiert.
/// Die erste Projektion überträgt den Besitz an die Vorlagentabelle.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_light_template(
    occupied: u32,
    name_valid: u8,
    host: Ja2LightTemplateHost,
) -> i32 {
    if host.context.is_null() || name_valid > 1 {
        return -1;
    }
    let Some(mut callbacks) = host.callbacks() else {
        return -1;
    };
    light_template::load(&mut callbacks, occupied, name_valid != 0)
}
