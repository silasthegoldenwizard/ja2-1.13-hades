//! C-Schnittstelle für den Zeichenplan des Posteingangs.

use ja2_core::laptop::envelope;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2EnvelopeRow {
    pub icon_x: i32,
    pub icon_y: i32,
    pub sender_x: i32,
    pub subject_x: i32,
    pub date_x: i32,
    pub day: i32,
    pub clip_top: u16,
    pub text_y: u16,
    pub icon: u8,
    pub bold: u8,
    pub sender: u8,
    pub ink: u8,
}

/// Liefert die Zeile als Wert. Ungültige Hover-Indizes markieren nichts.
#[no_mangle]
pub extern "C" fn ja2_laptop_envelope_row(
    x: i16,
    y: i16,
    index: u8,
    hover: i32,
    read: u8,
    version: u8,
    date: u32,
) -> Ja2EnvelopeRow {
    let row = envelope::row(
        x,
        y,
        index,
        u8::try_from(hover).ok(),
        read != 0,
        version,
        date,
    );
    let unread = u8::from(row.unread);
    Ja2EnvelopeRow {
        icon_x: row.icon_x,
        icon_y: row.icon_y,
        sender_x: row.sender_x,
        subject_x: row.subject_x,
        date_x: row.date_x,
        day: row.day,
        clip_top: row.clip_top,
        text_y: row.text_y,
        icon: unread,
        bold: unread,
        sender: row.sender as u8,
        ink: row.ink,
    }
}

/// Liefert 1, wenn der Betreff gekürzt werden muss.
#[no_mangle]
pub extern "C" fn ja2_laptop_envelope_reduce(pixels: i16) -> u8 {
    u8::from(envelope::needs_reduction(pixels))
}

#[cfg(test)]
mod tests {
    use super::{ja2_laptop_envelope_reduce, ja2_laptop_envelope_row};

    #[test]
    fn abi_werte() {
        let r = ja2_laptop_envelope_row(-200, -100, 17, -1, 2, 3, u32::MAX);
        assert_eq!(
            (r.icon_x, r.icon_y, r.sender_x, r.subject_x, r.date_x),
            (-72, 319, -24, 86, 339)
        );
        assert_eq!((r.day, r.clip_top, r.text_y), (0, 317, 321));
        assert_eq!((r.icon, r.bold, r.sender, r.ink), (0, 0, 2, 0));
        let r = ja2_laptop_envelope_row(0, 0, 0, 0, 0, 18, 0);
        assert_eq!((r.icon, r.bold, r.sender, r.ink), (1, 1, 1, 203));
        assert_eq!(
            (
                ja2_laptop_envelope_reduce(243),
                ja2_laptop_envelope_reduce(244)
            ),
            (0, 1)
        );
    }
}
