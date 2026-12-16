use ja2_core::laptop::paint::{self, Action, Reply};
use std::ffi::c_void;

/// Synchroner Aufruf. Der Host behält Zeilen, Schrift und Zeichenpuffer.
/// Rückgabe sind zwei 16-Bit-Werte ab Bit 0 und 16 oder u64::MAX bei Abbruch.
#[repr(C)]
pub struct Ja2PaintHost {
    pub context: *mut c_void,
    pub event: Option<unsafe extern "C" fn(*mut c_void, u8, i32, i32, i32, i32) -> u64>,
}

// SAFETY: Der Aufrufer garantiert für die gesamte Verwendung der Closure
// einen synchronen Rückruf mit gültigem Kontext, auch bei verschachteltem Zeichnen.
unsafe fn callback(host: Ja2PaintHost) -> Option<impl FnMut(Action, [i32; 4]) -> Reply> {
    if host.context.is_null() {
        return None;
    }
    let event = host.event?;
    Some(move |action: Action, [x, y, right, bottom]: [i32; 4]| {
        // SAFETY: Der geprüfte Rückruf erfüllt den Vertrag des jeweiligen Exports.
        let value = unsafe { event(host.context, action as u8, x, y, right, bottom) };
        if value == u64::MAX {
            None
        } else {
            Some((value as u16, (value >> 16) as u16))
        }
    })
}

/// Gibt 1 bei Erfolg und 0 bei Abbruch zurück.
///
/// # Safety
/// Ein vorhandener Callback muss mit `host.context` für alle synchronen
/// Aufrufe bis zur Rückkehr gültig sein. Er darf den Kontext nicht über
/// diesen Aufruf hinaus ausleihen oder Ausnahmen über die ABI weitergeben.
#[no_mangle]
pub unsafe extern "C" fn ja2_laptop_paint_text(
    x: u16,
    y: u16,
    flags: u32,
    dirty: u8,
    host: Ja2PaintHost,
) -> u8 {
    let Some(mut emit) = (unsafe { callback(host) }) else {
        return 0;
    };
    u8::from(paint::text(x, y, flags, dirty, &mut emit).is_some())
}

/// Gibt 1 bei Erfolg und 0 bei Abbruch zurück.
///
/// # Safety
/// Ein vorhandener Callback muss mit `host.context` für alle synchronen
/// Aufrufe bis zur Rückkehr gültig sein. Er darf den Kontext nicht über
/// diesen Aufruf hinaus ausleihen oder Ausnahmen über die ABI weitergeben.
#[no_mangle]
pub unsafe extern "C" fn ja2_laptop_paint_shadow(x: u16, y: u16, host: Ja2PaintHost) -> u8 {
    let Some(mut emit) = (unsafe { callback(host) }) else {
        return 0;
    };
    u8::from(paint::shadow(x, y, &mut emit).is_some())
}

/// Gibt 65536 plus Höhe bei Erfolg und 0 bei Abbruch zurück.
///
/// # Safety
/// Ein vorhandener Callback muss mit `host.context` für alle synchronen
/// Aufrufe bis zur Rückkehr gültig sein. Er darf den Kontext nicht über
/// diesen Aufruf hinaus ausleihen oder Ausnahmen über die ABI weitergeben.
#[no_mangle]
pub unsafe extern "C" fn ja2_laptop_paint_rows(y: u16, gap: u8, host: Ja2PaintHost) -> u32 {
    let Some(mut emit) = (unsafe { callback(host) }) else {
        return 0;
    };
    match paint::rows(y, gap, &mut emit) {
        Some(height) => 65536 + u32::from(height),
        None => 0,
    }
}
