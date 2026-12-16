use ja2_core::laptop::letter;
use std::sync::{Mutex, MutexGuard, PoisonError};

static LETTERS: Mutex<letter::Letters> = Mutex::new(letter::Letters::new());

pub(super) fn letters() -> MutexGuard<'static, letter::Letters> {
    LETTERS.lock().unwrap_or_else(PoisonError::into_inner)
}

#[repr(C)]
pub struct Ja2LetterText {
    pub units: [i32; 640],
}

#[repr(C)]
pub struct Ja2LetterRow {
    pub text: Ja2LetterText,
    pub next: u32,
    pub valid: u32,
}

#[repr(C)]
pub struct Ja2LetterLayout {
    pub top: i32,
    pub total: i32,
    pub single: u32,
}

#[no_mangle]
pub extern "C" fn ja2_laptop_letter_add(line: Ja2LetterText) -> u32 {
    letters().add(line.units)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_letter_get(handle: u32) -> Ja2LetterRow {
    match letters().read(handle) {
        Some((units, next)) => Ja2LetterRow {
            text: Ja2LetterText { units },
            next,
            valid: 1,
        },
        None => Ja2LetterRow {
            text: Ja2LetterText { units: [0; 640] },
            next: 0,
            valid: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_letter_clear() -> u32 {
    letters().clear()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_letter_fits(position: i32, height: u16, limit: i32) -> u8 {
    u8::from(letter::fits(position, height, limit))
}

#[no_mangle]
pub extern "C" fn ja2_laptop_letter_layout(
    measured: i32,
    font: u16,
    minimum: u16,
    limit: i32,
) -> Ja2LetterLayout {
    let layout = letter::layout(measured, font, minimum, limit);
    Ja2LetterLayout {
        top: layout.top,
        total: layout.total,
        single: u32::from(layout.single),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_letter_buttons(
    show: u8,
    count: i32,
    current: i32,
    following: u8,
) -> u8 {
    letter::buttons(show != 0, count, current, following != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_api() {
        assert_eq!(ja2_laptop_letter_clear(), 0);
        assert_eq!(ja2_laptop_letter_add(Ja2LetterText { units: [1; 640] }), 0);

        let mut units = [7; 640];
        units[0] = -1;
        units[1] = 0;
        assert_eq!(ja2_laptop_letter_add(Ja2LetterText { units }), 1);
        assert_eq!(ja2_laptop_letter_add(Ja2LetterText { units: [0; 640] }), 2);

        let row = ja2_laptop_letter_get(1);
        assert_eq!((row.valid, row.next), (1, 2));
        assert_eq!(row.text.units[0], -1);
        assert_eq!(row.text.units[1..], [0; 639]);
        let end = ja2_laptop_letter_get(2);
        assert_eq!((end.valid, end.next), (1, 0));

        assert_eq!(ja2_laptop_letter_clear(), 2);
        for handle in [0, 1, u32::MAX] {
            let missing = ja2_laptop_letter_get(handle);
            assert_eq!((missing.valid, missing.next), (0, 0));
            assert_eq!(missing.text.units, [0; 640]);
        }
        assert_eq!(row.text.units[0], -1);
        assert_eq!(ja2_laptop_letter_add(Ja2LetterText { units: [0; 640] }), 1);
        assert_eq!(ja2_laptop_letter_clear(), 1);
    }

    #[test]
    fn numeric_flags() {
        assert_eq!(ja2_laptop_letter_fits(4, 6, 10), 1);
        assert_eq!(ja2_laptop_letter_fits(4, 6, 9), 0);

        let layout = ja2_laptop_letter_layout(30, 10, 3, 40);
        assert_eq!((layout.top, layout.total, layout.single), (115, 40, 0));
        assert_eq!(ja2_laptop_letter_layout(30, 10, 3, 41).single, 1);

        assert_eq!(ja2_laptop_letter_buttons(0, 3, -1, 255), 0);
        assert_eq!(ja2_laptop_letter_buttons(255, 2, -1, 255), 0);
        assert_eq!(ja2_laptop_letter_buttons(1, i32::MIN, 1, 1), 0);
        assert_eq!(ja2_laptop_letter_buttons(2, 3, 0, 0), 4);
        assert_eq!(ja2_laptop_letter_buttons(2, 3, -1, 0), 5);
        assert_eq!(ja2_laptop_letter_buttons(2, 3, 0, 255), 6);
        assert_eq!(ja2_laptop_letter_buttons(255, 3, -1, 2), 7);
    }
}
