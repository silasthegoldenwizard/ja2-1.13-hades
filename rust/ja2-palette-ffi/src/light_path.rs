use crate::light_ray::Ja2LightRayLine;
use crate::light_world::{position, Cursor, Ja2LightRead};
use ja2_core::light_path::{self, Query};
use ja2_core::light_sprite::Position;
use ja2_core::light_structure::boundary;
use ja2_core::{light_ray::Block, light_tile};
use std::ffi::c_void;

pub(super) fn path(
    from: Position,
    to: Position,
    mode: u8,
    probe: impl FnMut(Query, Position) -> Option<bool>,
) -> Option<bool> {
    match mode {
        0 | 1 => light_path::step_wall_blocked(from, to, mode == 1, probe),
        2 => light_path::march_clear(from, to, probe),
        _ => None,
    }
}

/// Modi 0 und 1 melden eine Sperre ohne bzw. mit Fensterprüfung. Modus 2
/// meldet eine freie Sichtlinie, Modus 3 eine Wandfläche. In Modus 4
/// bedeuten 0, 1 und 2 freien, gesperrten und gedämpften Lichtdurchgang.
/// Ein Vertragsfehler liefert 255. Der Leser arbeitet synchron und
/// verwendet für Kanten einen vom Feld getrennten Cursor.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn ja2_palette_world_line(
    line: Ja2LightRayLine,
    mode: u8,
    context: *mut c_void,
    read: Ja2LightRead,
) -> u8 {
    let Some(mut host) = Cursor::new(context, read) else {
        return u8::MAX;
    };
    let from = position(line.previous);
    let to = position(line.target);
    match mode {
        0..=2 => path(from, to, mode, |kind, point| {
            boundary(&mut host, kind, point)
        })
        .map(u8::from),
        3 => light_tile::has_wall(from, to, &mut host).map(u8::from),
        4 => light_tile::classify(from, to, position(line.origin), &mut host).and_then(|result| {
            match result {
                Block::Free => Some(0),
                Block::Hard => Some(1),
                Block::Edge => host.blocked_edge(),
                Block::Soft => Some(2),
            }
        }),
        _ => None,
    }
    .unwrap_or(u8::MAX)
}
