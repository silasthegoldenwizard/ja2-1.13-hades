//! Die C-Schnittstelle des Titelmenüs übergibt nur Werte.

use ja2_core::platform::widgets::{self, MenuToggle, Picture};

#[repr(C)]
pub struct Ja2MenuOrigin {
    pub x: u32,
    pub y: u32,
    pub spacing: u32,
}

#[repr(C)]
pub struct Ja2MenuPicture {
    pub source: u8,
    pub gray: i8,
    pub normal: i8,
    pub hover: i8,
    pub pressed: i8,
    pub highlight: i8,
    pub width_slot: u8,
}

#[repr(C)]
pub struct Ja2MenuPictures {
    pub slots: [Ja2MenuPicture; 6],
}

#[repr(C)]
pub struct Ja2MenuGeometry {
    pub left: i16,
    pub top: i16,
    pub back_top: i16,
    pub back_width: i16,
    pub back_height: i16,
}

impl From<Picture> for Ja2MenuPicture {
    fn from(picture: Picture) -> Self {
        Self {
            source: picture.source,
            gray: picture.gray,
            normal: picture.normal,
            hover: picture.hover,
            pressed: picture.pressed,
            highlight: picture.highlight,
            width_slot: picture.width_slot,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_toggle(create: u8, present: u8) -> MenuToggle {
    widgets::toggle(create, present)
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_origin(
    width: u16,
    height: u16,
    x: u32,
    y: u32,
    spacing: u32,
) -> Ja2MenuOrigin {
    let widgets::Origin { x, y, spacing } = widgets::origin(width, height, x, y, spacing);
    Ja2MenuOrigin { x, y, spacing }
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_pictures(demo: u8) -> Ja2MenuPictures {
    Ja2MenuPictures {
        slots: widgets::pictures(demo).map(Ja2MenuPicture::from),
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_menu_geometry(
    x: u32,
    y: u32,
    spacing: u32,
    index: u8,
    width: u16,
    foreign: u8,
) -> Ja2MenuGeometry {
    let widgets::Geometry {
        left,
        top,
        back_top,
        back_width,
        back_height,
    } = widgets::geometry(x, y, spacing, index, width, foreign);
    Ja2MenuGeometry {
        left,
        top,
        back_top,
        back_width,
        back_height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::size_of;

    #[test]
    fn abi_sizes_and_picture_values() {
        assert_eq!(size_of::<MenuToggle>(), 1);
        assert_eq!(size_of::<Ja2MenuOrigin>(), 12);
        assert_eq!(size_of::<Ja2MenuPicture>(), 7);
        assert_eq!(size_of::<Ja2MenuPictures>(), 42);
        assert_eq!(size_of::<Ja2MenuGeometry>(), 10);

        let slots = ja2_platform_menu_pictures(128).slots;
        assert_eq!(
            (slots[0].normal, slots[0].highlight, slots[0].width_slot),
            (17, -1, 0)
        );
        assert_eq!(
            (slots[5].source, slots[5].hover, slots[5].width_slot),
            (2, 15, 15)
        );
    }

    #[test]
    fn geometry_preserves_distinct_coordinates() {
        let rect = ja2_platform_menu_geometry(20, 100, 31, 2, 11, 255);
        assert_eq!(
            (
                rect.left,
                rect.top,
                rect.back_top,
                rect.back_width,
                rect.back_height
            ),
            (15, 36, 161, 12, 23),
        );
    }
}
