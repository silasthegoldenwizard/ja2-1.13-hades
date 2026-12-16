use ja2_core::laptop::wrap::{self, Draw, Host, Mode, Style};
use std::{ffi::c_void, mem::size_of, ptr};

/// `mode` entspricht 1 (Zeichnen), 2 (Seiten) oder 3 (Höhe).
/// `chinese` und `no_shadow` sind jeweils 0 oder 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2WrapStyle {
    pub font: i32,
    pub bold: i32,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub gap: u8,
    pub color: u8,
    pub mode: u8,
    pub chinese: u8,
    pub no_shadow: u8,
}

/// `kind` bezeichnet Höhe (1), Breite (2), Schatten (3), Zeichnen (4),
/// direkte Textbreite (5), Zeile kopieren (6) oder Diagnose (7).
/// Nicht verwendete Felder sind null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2WrapEvent {
    pub font: i32,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub kind: u8,
    pub color: u8,
    pub centered: u8,
}

/// Kontext und synchroner Rückruf. Rückgaben sind Höhe, Breite
/// oder beim Kopieren einer Zeile ein Erfolgswert ungleich null.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2WrapHost {
    pub context: *mut c_void,
    pub event: Option<unsafe extern "C" fn(*mut c_void, Ja2WrapEvent, *const i32, usize) -> u16>,
}

pub(super) const EMPTY_EVENT: Ja2WrapEvent = Ja2WrapEvent {
    font: 0,
    x: 0,
    y: 0,
    width: 0,
    kind: 0,
    color: 0,
    centered: 0,
};

pub(super) struct Adapter {
    context: *mut c_void,
    event: unsafe extern "C" fn(*mut c_void, Ja2WrapEvent, *const i32, usize) -> u16,
}

/// # Safety
/// Nach erfolgreicher Adressprüfung müssen die `count` initialisierten
/// Werte in einer einzelnen Allokation für die gesamte Leihdauer lesbar
/// sein. Währenddessen darf der Speicher weder verschoben noch verändert werden.
pub(super) unsafe fn borrowed_text<'a>(input: *const i32, count: usize) -> Option<&'a [i32]> {
    if count == 0 {
        return Some(&[]);
    }
    let bytes = count.checked_mul(size_of::<i32>())?;
    if bytes > isize::MAX as usize
        || input.is_null()
        || !input.is_aligned()
        || input.addr().checked_add(bytes).is_none()
    {
        return None;
    }
    // SAFETY: Länge und Ausrichtung sind geprüft. Der Aufrufer garantiert
    // Lesbarkeit und Lebensdauer des einzelnen Eingabebereichs.
    Some(unsafe { std::slice::from_raw_parts(input, count) })
}

impl Adapter {
    /// # Safety
    /// Rückruf und Kontext müssen bis zur letzten Nutzung gültig bleiben.
    /// Der Rückruf darf weder Ausnahmen übergeben noch geliehene Texte
    /// verändern oder ihre Adressen behalten.
    pub(super) unsafe fn new(host: Ja2WrapHost) -> Option<Self> {
        if host.context.is_null() {
            return None;
        }
        Some(Self {
            context: host.context,
            event: host.event?,
        })
    }

    pub(super) fn plain_width(&self, font: i32, text: &[i32]) -> i16 {
        self.emit(
            Ja2WrapEvent {
                kind: 5,
                font,
                ..EMPTY_EVENT
            },
            text,
        ) as i16
    }

    pub(super) fn emit(&self, event: Ja2WrapEvent, text: &[i32]) -> u16 {
        let data = if text.is_empty() {
            ptr::null()
        } else {
            text.as_ptr()
        };
        // SAFETY: Der Aufrufer garantiert den Rückrufvertrag. Die Leihe gilt
        // für den gesamten synchronen Rückruf.
        unsafe { (self.event)(self.context, event, data, text.len()) }
    }
}

impl Host for Adapter {
    fn height(&mut self, font: i32) -> u16 {
        self.emit(
            Ja2WrapEvent {
                kind: 1,
                font,
                ..EMPTY_EVENT
            },
            &[],
        )
    }

    fn width(&mut self, text: &[i32], font: i32) -> u16 {
        self.emit(
            Ja2WrapEvent {
                kind: 2,
                font,
                ..EMPTY_EVENT
            },
            text,
        )
    }

    fn shadow(&mut self, shade: u8) {
        self.emit(
            Ja2WrapEvent {
                kind: 3,
                color: shade,
                ..EMPTY_EVENT
            },
            &[],
        );
    }

    fn draw(&mut self, text: &[i32], args: Draw) {
        self.emit(
            Ja2WrapEvent {
                font: args.font,
                x: args.x,
                y: args.y,
                width: args.width,
                kind: 4,
                color: args.color,
                centered: u8::from(args.centered),
            },
            text,
        );
    }
}

/// Liefert 65 536 plus Höhe oder 0 bei ungültigen Argumenten, NUL im Text
/// oder fehlgeschlagener Vorabreservierung. Bei `count == 0` wird `input` ignoriert.
///
/// # Safety
///
/// Besteht eine nichtleere Eingabe die Längen-, Null-, Ausrichtungs- und
/// Adressprüfungen, muss sie für den gesamten Aufruf als geteilte Leihe
/// gültig sein. Sie umfasst `count` vollständig initialisierte, lesbare `i32`
/// in einer einzigen Allokation. Der Speicher muss stabil und unverändert bleiben
/// und darf auch nicht über `context` aliasiert werden. Die Prüfungen
/// können die Gültigkeit des Speichers nicht feststellen.
///
/// Ein gesetzter Rückruf mit einem Kontext ungleich null muss für den
/// gesamten Aufruf gültig sein.
/// Textzeiger im Rückruf gelten nur bis zu dessen Rückkehr, enthalten keinen
/// NUL-Abschluss und sind für leere Texte Nullzeiger. Der Rückruf darf geliehene
/// Puffer weder verändern noch deren Zeiger speichern. Er darf nicht
/// abwickeln (auch keine C++-Ausnahme über die ABI-Grenze).
#[no_mangle]
pub unsafe extern "C" fn ja2_laptop_wrap_run(
    input: *const i32,
    count: usize,
    style: Ja2WrapStyle,
    host: Ja2WrapHost,
) -> u32 {
    let mode = match style.mode {
        1 => Mode::Draw,
        2 => Mode::Pages,
        3 => Mode::Height,
        _ => return 0,
    };
    if style.chinese > 1 || style.no_shadow > 1 {
        return 0;
    }
    // SAFETY: Der Aufrufer garantiert den Rückrufvertrag für diesen Aufruf.
    let Some(mut adapter) = (unsafe { Adapter::new(host) }) else {
        return 0;
    };
    // SAFETY: Die Eingabe bleibt während des gesamten Umbruchs gültig.
    let Some(text) = (unsafe { borrowed_text(input, count) }) else {
        return 0;
    };

    let style = Style {
        mode,
        x: style.x,
        y: style.y,
        width: style.width,
        gap: style.gap,
        font: style.font,
        bold: style.bold,
        color: style.color,
        chinese: style.chinese != 0,
        no_shadow: style.no_shadow != 0,
    };
    wrap::run(text, style, &mut adapter).map_or(0, |height| 65_536 + u32::from(height))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STYLE: Ja2WrapStyle = Ja2WrapStyle {
        font: 0,
        bold: 0,
        x: 0,
        y: 0,
        width: 80,
        gap: 0,
        color: 0,
        mode: 1,
        chinese: 0,
        no_shadow: 0,
    };

    unsafe extern "C" fn event(ctx: *mut c_void, _: Ja2WrapEvent, _: *const i32, _: usize) -> u16 {
        // SAFETY: Der Test übergibt einen exklusiv nutzbaren Zähler.
        let calls = unsafe { &mut *ctx.cast::<usize>() };
        *calls = calls.saturating_add(1);
        1
    }

    #[test]
    fn erfolg_und_ablehnung_ohne_rueckruf() {
        let mut calls = 0_usize;
        let host = |counter: &mut usize| Ja2WrapHost {
            context: ptr::from_mut(counter).cast(),
            event: Some(event),
        };
        let text = [65, 0, 66];
        let bad = text.as_ptr().cast::<u8>().wrapping_add(1).cast();
        let noop = Ja2WrapHost {
            event: None,
            ..host(&mut calls)
        };
        let empty = Ja2WrapHost {
            context: ptr::null_mut(),
            ..host(&mut calls)
        };
        for (input, n) in [
            (ptr::null(), 1),
            (bad, 1),
            (text.as_ptr(), usize::MAX),
            (text.as_ptr(), isize::MAX as usize / 4 + 1),
        ] {
            // SAFETY: Die numerische Prüfung lehnt diese Kombinationen vor der Leihe ab.
            assert_eq!(
                unsafe { ja2_laptop_wrap_run(input, n, STYLE, host(&mut calls)) },
                0
            );
        }
        for args in [noop, empty] {
            // SAFETY: Leere Eingabe und fehlender Rückruf oder Kontext werden vorab erkannt.
            assert_eq!(
                unsafe { ja2_laptop_wrap_run(ptr::null(), 0, STYLE, args) },
                0
            );
        }
        for style in [
            Ja2WrapStyle { mode: 0, ..STYLE },
            Ja2WrapStyle {
                chinese: 2,
                ..STYLE
            },
            Ja2WrapStyle {
                no_shadow: 2,
                ..STYLE
            },
        ] {
            // SAFETY: Die leere Eingabe erfordert keine Adressbildung.
            assert_eq!(
                unsafe { ja2_laptop_wrap_run(ptr::null(), 0, style, host(&mut calls)) },
                0
            );
        }
        // SAFETY: Beide Leihen sind für den synchronen Aufruf gültig und getrennt.
        let rejected =
            unsafe { ja2_laptop_wrap_run(text.as_ptr(), text.len(), STYLE, host(&mut calls)) };
        assert_eq!((rejected, calls), (0, 0));
        // SAFETY: Das erste Element und der separate Zähler bleiben gültig.
        let accepted = unsafe { ja2_laptop_wrap_run(text.as_ptr(), 1, STYLE, host(&mut calls)) };
        assert!((65_536..=131_071).contains(&accepted));
        assert!(calls > 0);
    }
}
