use ja2_core::map::roster::{self, Key};

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapSortMode {
    pub method: i32,
    pub reverse: u8,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapSortKey {
    pub value: i32,
    pub detail: i32,
}

impl From<Ja2MapSortKey> for Key {
    fn from(key: Ja2MapSortKey) -> Self {
        Self {
            value: key.value,
            detail: key.detail,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_sort_mode(
    requested: i32,
    alternate: u8,
    previous: i32,
    reverse: u8,
) -> Ja2MapSortMode {
    let (method, reverse) =
        roster::sort_mode(requested.into(), alternate, previous.into(), reverse);
    Ja2MapSortMode {
        method: method.into(),
        reverse,
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_sort_pair(
    method: i32,
    reverse: u8,
    vehicle: i8,
    left: Ja2MapSortKey,
    right: Ja2MapSortKey,
) -> u8 {
    u8::from(roster::sort_pair(
        method.into(),
        reverse != 0,
        vehicle,
        left.into(),
        right.into(),
    ))
}

#[no_mangle]
pub extern "C" fn ja2_map_sort_location(sector: u8, depth: i8) -> i16 {
    roster::sort_location(sector, depth)
}

#[no_mangle]
pub extern "C" fn ja2_map_sort_expiry(eligible: u8, end: i32) -> i32 {
    roster::sort_expiry(eligible, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_preserve_signed_widths_and_byte_flag_rules() {
        let mode = ja2_map_sort_mode(0, 255, 6, 2);
        assert_eq!((mode.method, mode.reverse), (6, 2));
        let mode = ja2_map_sort_mode(i32::MIN, 255, i32::MIN, 1);
        assert_eq!((mode.method, mode.reverse), (i32::MIN, 0));

        let low = Ja2MapSortKey {
            value: i32::MIN,
            detail: 0,
        };
        let high = Ja2MapSortKey {
            value: i32::MAX,
            detail: 0,
        };
        assert_eq!(ja2_map_sort_pair(5, 255, i8::MIN, low, high), 1);
        assert_eq!(ja2_map_sort_pair(5, 0, i8::MIN, low, high), 0);
        assert_eq!(ja2_map_sort_pair(i32::MAX, 255, i8::MIN, low, high), 0);
        assert_eq!(ja2_map_sort_location(255, i8::MIN), 3_327);
        assert_eq!(ja2_map_sort_location(255, i8::MAX), -3_817);
        assert_eq!(ja2_map_sort_expiry(0, i32::MIN), 999_999);
        assert_eq!(ja2_map_sort_expiry(255, i32::MIN), i32::MIN);
    }
}
