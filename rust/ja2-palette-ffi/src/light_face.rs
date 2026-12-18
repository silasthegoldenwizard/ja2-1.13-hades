use crate::light_ray::Ja2LightRayPoint;
use crate::light_world::{position, Cursor, Ja2LightRead, ERROR};
use ja2_core::light_face::lit;
use ja2_core::light_structure::boundary;
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightFace {
    pub target: Ja2LightRayPoint,
    pub origin: Ja2LightRayPoint,
    pub tile: u32,
    pub source: u32,
    pub start: u32,
}

/// Liefert 0 für unbeleuchtet, 1 für beleuchtet und 2 bei einem Vertragsfehler.
/// Flächenprüfung und Sichtlinie verwenden denselben synchronen Leser.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_world_face(
    face: Ja2LightFace,
    context: *mut c_void,
    read: Ja2LightRead,
) -> u8 {
    let Some(mut host) = Cursor::new(context, read) else {
        return ERROR;
    };

    lit(
        position(face.target),
        position(face.origin),
        [face.tile, face.source, face.start],
        &mut host,
        boundary,
    )
    .map_or(ERROR, u8::from)
}
