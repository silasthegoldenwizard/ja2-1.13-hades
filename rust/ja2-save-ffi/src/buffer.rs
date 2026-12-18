use ja2_core::save::buffer;

#[repr(C)]
pub struct Ja2SaveField {
    pub ok: u32,
    pub padding: u32,
    pub aligned: u32,
    pub next: u32,
}

#[no_mangle]
pub extern "C" fn ja2_save_read(
    start: usize,
    current: usize,
    total: i32,
    size: i32,
    has_dst: u8,
) -> u32 {
    u32::from(buffer::read(start, current, total, size, has_dst != 0))
}

#[no_mangle]
pub extern "C" fn ja2_save_elements(
    start: usize,
    current: usize,
    total: i32,
    count: u32,
    element: u32,
    trailing: u32,
) -> u32 {
    u32::from(buffer::elements(
        start, current, total, count, element, trailing,
    ))
}

#[no_mangle]
pub extern "C" fn ja2_save_field(count: u32, element: u32, size: u32) -> Ja2SaveField {
    match buffer::field(count, element, size) {
        Some(field) => Ja2SaveField {
            ok: 1,
            padding: field.padding,
            aligned: field.aligned,
            next: field.next,
        },
        None => Ja2SaveField {
            ok: 0,
            padding: 0,
            aligned: 0,
            next: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_save_input_capacity(bytes: u32) -> u32 {
    buffer::input_capacity(bytes).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn ja2_save_input_length(bytes: u32, actual: u32, read_ok: u8) -> i32 {
    buffer::input_length(bytes, actual, read_ok == 1).unwrap_or(-1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    #[test]
    fn field_layout() {
        assert_eq!(size_of::<Ja2SaveField>(), 16);
        assert_eq!(align_of::<Ja2SaveField>(), 4);
        assert_eq!(offset_of!(Ja2SaveField, ok), 0);
        assert_eq!(offset_of!(Ja2SaveField, padding), 4);
        assert_eq!(offset_of!(Ja2SaveField, aligned), 8);
        assert_eq!(offset_of!(Ja2SaveField, next), 12);
    }

    #[test]
    fn statuses() {
        assert_eq!(ja2_save_read(0, 0, 0, 0, 0), 0);
        assert_eq!(ja2_save_read(1, 1, 1, 1, 2), 1);
        assert_eq!(ja2_save_elements(1, 1, 1, 0, 0, 0), 0);
        assert_eq!(ja2_save_elements(1, 2, 1, 0, 1, 0), 1);

        let invalid = ja2_save_field(2, 0, 4);
        assert_eq!(
            [invalid.ok, invalid.padding, invalid.aligned, invalid.next],
            [0; 4]
        );
        let valid = ja2_save_field(2, 3, 4);
        assert_eq!(
            [valid.ok, valid.padding, valid.aligned, valid.next],
            [1, 1, 3, 7]
        );
    }
}

#[cfg(test)]
mod input_tests {
    use super::{ja2_save_input_capacity, ja2_save_input_length};

    #[test]
    fn capacity_abi() {
        let max = i32::MAX as u32;
        assert_eq!(ja2_save_input_capacity(0), 1);
        assert_eq!(ja2_save_input_capacity(max), max + 1);
        assert_eq!(ja2_save_input_capacity(max + 1), 0);
        assert_eq!(ja2_save_input_capacity(u32::MAX), 0);
    }

    #[test]
    fn length_abi() {
        let max = i32::MAX as u32;
        assert_eq!(ja2_save_input_length(0, 0, 1), 0);
        assert_eq!(ja2_save_input_length(max, max, 1), i32::MAX);
        assert_eq!(ja2_save_input_length(max + 1, max + 1, 1), -1);
        assert_eq!(ja2_save_input_length(8, 7, 1), -1);
        assert_eq!(ja2_save_input_length(8, 9, 1), -1);
        assert_eq!(ja2_save_input_length(8, 8, 0), -1);
        for flag in 0..=u8::MAX {
            let expected = if flag == 1 { 8 } else { -1 };
            assert_eq!(ja2_save_input_length(8, 8, flag), expected);
        }
    }
}
