use super::wrap::{borrowed_text, Adapter, Ja2WrapEvent, Ja2WrapHost, EMPTY_EVENT};
use ja2_core::laptop::flow;

struct Output {
    adapter: Adapter,
    font: i32,
}

impl flow::Host for Output {
    fn width(&mut self, text: &[i32]) -> i16 {
        self.adapter.emit(
            Ja2WrapEvent {
                kind: 2,
                font: self.font,
                ..EMPTY_EVENT
            },
            text,
        ) as i16
    }

    fn append(&mut self, text: &[i32]) -> bool {
        self.adapter.emit(
            Ja2WrapEvent {
                kind: 6,
                ..EMPTY_EVENT
            },
            text,
        ) != 0
    }

    fn diagnostic(&mut self, suffix: &[i32], width: u16) {
        self.adapter.emit(
            Ja2WrapEvent {
                kind: 7,
                width,
                ..EMPTY_EVENT
            },
            suffix,
        );
    }
}

/// Null bei ungültigen Parametern. Sonst stehen oben 1 für Erfolg oder 2 für
/// einen Abbruch und unten die gemeldete Breite. Bei Abbruch müssen bereits
/// kopierte Zeilen verworfen werden.
///
/// # Safety
/// Ist die Adressprüfung erfolgreich, muss der Aufrufer die gesamte Eingabe
/// als initialisierte i32 in einer einzelnen Allokation bis zur Rückkehr
/// unverändert und lesbar halten. Bei Länge null darf der Zeiger null sein.
/// Der gültige Hostkontext darf den Text nicht überlappen. Der synchrone
/// Rückruf darf die geliehenen Texte weder ändern noch ihre Zeiger behalten.
/// Keine Ausnahme darf die ABI-Grenze überschreiten.
#[no_mangle]
pub unsafe extern "C" fn ja2_laptop_flow_lines(
    input: *const i32,
    count: usize,
    width: u16,
    font: i32,
    single: u8,
    chinese: u8,
    host: Ja2WrapHost,
) -> u32 {
    if count >= 1024 || single > 1 || chinese > 1 {
        return 0;
    }
    // SAFETY: Der Aufrufer garantiert eine gültige Eingabe und den Rückrufvertrag.
    let (Some(text), Some(adapter)) = (unsafe { borrowed_text(input, count) }, unsafe {
        Adapter::new(host)
    }) else {
        return 0;
    };
    let (ok, reported) = flow::lines(
        text,
        width,
        single != 0,
        chinese != 0,
        &mut Output { adapter, font },
    );
    (if ok { 1 << 16 } else { 2 << 16 }) | u32::from(reported)
}
