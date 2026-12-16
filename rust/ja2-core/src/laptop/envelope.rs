//! Berechnet die Darstellung einer Posteingangszeile ohne Seiteneffekte.

/// Legt fest, woher der Absendertext kommt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sender {
    None = 0,
    Table = 1,
    Nickname = 2,
}

/// Zeichenplan für eine Zeile. `unread` bestimmt Symbol und Fettdruck.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Row {
    pub icon_x: i32,
    pub icon_y: i32,
    pub sender_x: i32,
    pub subject_x: i32,
    pub date_x: i32,
    pub day: i32,
    pub clip_top: u16,
    pub text_y: u16,
    pub unread: bool,
    pub sender: Sender,
    pub ink: u8,
}

/// Plant eine Zeile. Koordinaten für den Textbereich werden modulo 65536 gekürzt.
pub fn row(
    x: i16,
    y: i16,
    index: u8,
    hover: Option<u8>,
    read: bool,
    version: u8,
    date: u32,
) -> Row {
    let x = i32::from(x);
    let top = i32::from(y) + 94 + 19 * i32::from(index);
    let sender = match version {
        1..=3 => Sender::Nickname,
        0 | 4..=7 | 18 => Sender::Table,
        _ => Sender::None,
    };

    Row {
        icon_x: x + 128,
        icon_y: top + 2,
        sender_x: x + 176,
        subject_x: x + 286,
        date_x: x + 539,
        day: (date as i32) / 1440,
        clip_top: top as u16,
        text_y: (top + 4) as u16,
        unread: !read,
        sender,
        ink: if hover == Some(index) {
            203
        } else if read {
            0
        } else {
            163
        },
    }
}

/// Ab dieser Breite kürzt die Anzeige den Betreff.
pub fn needs_reduction(pixels: i16) -> bool {
    pixels >= 254 - 10
}

#[cfg(test)]
mod tests {
    use super::{needs_reduction, row, Sender};

    #[test]
    fn absender_fuer_alle_versionen() {
        use Sender::{Nickname as N, None as X, Table as T};
        let expected = [T, N, N, N, T, T, T, T, X, X, X, X, X, X, X, X, X, X, T];
        for version in 0..=u8::MAX {
            let sender = expected.get(usize::from(version)).copied().unwrap_or(X);
            assert_eq!(row(0, 0, 0, None, false, version, 0).sender, sender);
        }
    }

    #[test]
    fn negative_koordinaten_und_zeile_17() {
        let first = row(-200, -100, 0, None, false, 0, u32::MAX - 2878);
        assert_eq!((first.icon_x, first.icon_y, first.day), (-72, -4, -1));
        assert_eq!(
            (first.clip_top, first.text_y, first.ink),
            (65530, 65534, 163)
        );
        let last = row(-200, -100, 17, Some(17), true, 0, 1440);
        assert_eq!(
            (last.clip_top, last.text_y, last.ink, last.day),
            (317, 321, 203, 1)
        );
        assert!(!needs_reduction(243));
        assert!(needs_reduction(244));
    }
}
