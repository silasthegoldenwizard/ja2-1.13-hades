use ja2_core::laptop::navigation as nav;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Ja2LaptopRoute {
    pub action: u8,
    pub mode: u8,
    pub start: u8,
    pub reserved: u8,
}

impl From<nav::Route> for Ja2LaptopRoute {
    fn from(route: nav::Route) -> Self {
        let (action, mode) = match route.action {
            nav::Action::Consume => (0, 0),
            nav::Action::Assign(mode) => (1, mode as u8),
            nav::Action::Redraw => (2, 0),
            nav::Action::Forward => (3, 0),
        };
        Self {
            action,
            mode,
            start: route.start,
            reserved: 0,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_aim_key(
    page: u8,
    key: u32,
    first: u8,
    count: u8,
    start: u8,
) -> Ja2LaptopRoute {
    nav::aim_key(page, key, first, count, start).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_page(count: u8, start: u8) -> u8 {
    nav::next(count, start)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_page_label(count: u8, start: u8) -> u8 {
    nav::page_label(count, start)
}

#[no_mangle]
pub extern "C" fn ja2_laptop_face(
    reason: i32,
    has_face: u8,
    start: u8,
    slot: u8,
) -> Ja2LaptopRoute {
    nav::face(reason, has_face != 0, start, slot).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(action: u8, mode: u8, start: u8) -> Ja2LaptopRoute {
        Ja2LaptopRoute {
            action,
            mode,
            start,
            reserved: 0,
        }
    }

    #[test]
    fn key_routes() {
        for (key, mode) in [(b'h', 18), (b'l', 19), (b'p', 17)] {
            assert_eq!(
                ja2_laptop_aim_key(11, u32::from(key), 0, 0, 7),
                route(1, mode, 7)
            );
        }
        for key in [8, u32::from(b'q')] {
            assert_eq!(ja2_laptop_aim_key(14, key, 0, 0, 7), route(1, 11, 7));
            assert_eq!(ja2_laptop_aim_key(13, key, 0, 0, 7), route(1, 14, 7));
        }
        assert_eq!(ja2_laptop_aim_key(11, 13, 255, 0, 7), route(0, 0, 7));
        assert_eq!(ja2_laptop_aim_key(13, 0x100fb, 0, 255, 80), route(3, 0, 80));
        assert_eq!(ja2_laptop_aim_key(13, 251, 0, 40, 0), route(0, 0, 0));
        assert_eq!(ja2_laptop_aim_key(13, 251, 0, 255, 80), route(2, 0, 0));
    }

    #[test]
    fn page_boundaries() {
        for (count, start, next, label) in [
            (40, 0, 40, 5),
            (41, 40, 0, 1),
            (80, 40, 0, 1),
            (81, 40, 80, 3),
            (255, 80, 0, 4),
            (255, 160, 0, 255),
        ] {
            assert_eq!(ja2_laptop_page(count, start), next);
            assert_eq!(ja2_laptop_page_label(count, start), label);
        }
    }

    #[test]
    fn face_routes() {
        assert_eq!(ja2_laptop_face(41, 255, 255, 1), route(0, 0, 255));
        assert_eq!(ja2_laptop_face(40, 255, 255, 1), route(1, 12, 0));
        assert_eq!(ja2_laptop_face(40, 0, 255, 1), route(1, 14, 255));
    }
}
