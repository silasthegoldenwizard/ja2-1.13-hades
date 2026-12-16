use super::wrap::{borrowed_text, Adapter, Ja2WrapHost};
use ja2_core::laptop::trim::{self, Decision};

/// Eingabeblock mit einer zusätzlichen Einheit zum Vorausschauen.
#[repr(C)]
pub struct Ja2StripInput {
    pub units: [i32; 65],
}

/// Ausgabeblock mit der Anzahl geschriebener und verbrauchter Einheiten.
#[repr(C)]
pub struct Ja2StripBlock {
    pub units: [i32; 64],
    pub written: u8,
    pub consumed: u8,
}

/// Entfernt Steuerzeichen aus einem Block.
#[no_mangle]
pub extern "C" fn ja2_laptop_trim_strip(input: Ja2StripInput, budget: u8) -> Ja2StripBlock {
    let block = trim::strip(&input.units, budget);
    Ja2StripBlock {
        units: block.units,
        written: block.written,
        consumed: block.consumed,
    }
}

/// Liefert −2 bei Ablehnung, −1 für unveränderten Text oder die Präfixlänge.
///
/// # Safety
/// Wenn die Zeigerprüfungen erfolgreich sind und `count > 0` ist, muss
/// `input` für `count` initialisierte `i32` in einer einzigen Allokation
/// lesbar sein. Der Speicher muss bis zur Rückkehr gültig und unverändert
/// bleiben. Ein Nullzeiger ist nur bei `count == 0` zulässig.
/// Der Hostkontext muss bis zur Rückkehr gültig sein, darf den Textspeicher
/// nicht überlappen und muss die Rust-Aliasregeln einhalten. Der Callback
/// darf übergebene Textzeiger weder speichern noch darüber schreiben.
/// Keine Ausnahme und kein Panic-Unwind darf die ABI-Grenze überschreiten.
#[no_mangle]
pub unsafe extern "C" fn ja2_laptop_trim_prefix(
    input: *const i32,
    count: usize,
    width: u32,
    total: i16,
    font: i32,
    host: Ja2WrapHost,
) -> i32 {
    if count >= 1024 {
        return -2;
    }
    // SAFETY: Der Aufrufer garantiert gültigen, stabilen Textspeicher.
    let Some(text) = (unsafe { borrowed_text(input, count) }) else {
        return -2;
    };
    // SAFETY: Der Aufrufer garantiert die Gültigkeit von Kontext und Callback.
    let Some(adapter) = (unsafe { Adapter::new(host) }) else {
        return -2;
    };
    match trim::prefix(text, width, total, |part| adapter.plain_width(font, part)) {
        Decision::Reject => -2,
        Decision::Keep => -1,
        Decision::Prefix(count) => i32::from(count),
    }
}
