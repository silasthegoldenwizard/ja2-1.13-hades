//! Reine Werte für Aufbau, Abbau und Hintergrundrechtecke des Hauptmenüs.
//! Der Adapter verwaltet Maske, Bilder und Schaltflächen. Er berechnet den
//! Ursprung vor jedem Aufruf zum Auf- oder Abbau der Schaltflächen neu,
//! auch wenn die Aktion `Idle` ist, sowie vor der Hintergrundwiederherstellung.

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuToggle {
    Idle = 0,
    Create = 1,
    Remove = 2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Origin {
    pub x: u32,
    pub y: u32,
    pub spacing: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Picture {
    pub source: u8,
    pub gray: i8,
    pub normal: i8,
    pub hover: i8,
    pub pressed: i8,
    pub highlight: i8,
    pub width_slot: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Geometry {
    pub left: i16,
    pub top: i16,
    pub back_top: i16,
    pub back_width: i16,
    pub back_height: i16,
}

pub fn toggle(create: u8, present: u8) -> MenuToggle {
    match (create != 0, present != 0) {
        (true, false) => MenuToggle::Create,
        (false, true) => MenuToggle::Remove,
        _ => MenuToggle::Idle,
    }
}

pub fn origin(width: u16, height: u16, x: u32, y: u32, spacing: u32) -> Origin {
    Origin {
        x: u32::from(width).wrapping_mul(x) / 640,
        y: u32::from(height).wrapping_mul(y) / 480,
        spacing,
    }
}

const fn picture(source: u8, frames: [i8; 5], width_slot: u8) -> Picture {
    let [gray, normal, hover, pressed, highlight] = frames;
    Picture {
        source,
        gray,
        normal,
        hover,
        pressed,
        highlight,
        width_slot,
    }
}

// Quelle 2 verwendet die bereits geladene Bildkennung des ersten Eintrags.
static PICTURES: [Picture; 6] = [
    picture(0, [0, 0, 1, 2, -1], 0),
    picture(1, [0, 0, 1, 2, -1], 0),
    picture(2, [6, 3, 4, 5, -1], 3),
    picture(2, [7, 7, 8, 9, -1], 7),
    picture(2, [13, 10, 11, 12, -1], 10),
    picture(2, [14, 14, 15, 16, -1], 15),
];
const DEMO_FIRST: Picture = picture(0, [17, 17, 18, 19, -1], 0);

pub fn pictures(demo: u8) -> [Picture; 6] {
    let mut slots = PICTURES;
    if demo != 0 {
        slots[0] = DEMO_FIRST;
    }
    slots
}

pub fn geometry(x: u32, y: u32, spacing: u32, index: u8, width: u16, foreign: u8) -> Geometry {
    let index = u32::from(index);
    let normal_top = y.wrapping_add(index.wrapping_mul(spacing));
    let top = if foreign == 0 { normal_top } else { index * 18 };

    Geometry {
        left: x.wrapping_sub(u32::from(width / 2)) as i16,
        top: top as i16,
        back_top: normal_top.wrapping_sub(1) as i16,
        back_width: width.wrapping_add(1) as i16,
        back_height: 23,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_compares_truth_values() {
        assert_eq!(toggle(0, 0), MenuToggle::Idle);
        assert_eq!(toggle(255, 2), MenuToggle::Idle);
        assert_eq!(toggle(128, 0), MenuToggle::Create);
        assert_eq!(toggle(0, 255), MenuToggle::Remove);
    }

    #[test]
    fn origin_wraps_before_dividing() {
        assert_eq!(
            origin(2, 2, 0x8000_0140, 0x8000_01e0, u32::MAX),
            Origin {
                x: 1,
                y: 2,
                spacing: u32::MAX
            },
        );
        assert_eq!(
            origin(639, 479, 1, 1, 0),
            Origin {
                x: 0,
                y: 0,
                spacing: 0
            }
        );
    }

    #[test]
    fn picture_order_and_demo_override() {
        let fields = |p: Picture| {
            (
                p.source,
                [p.gray, p.normal, p.hover, p.pressed, p.highlight],
                p.width_slot,
            )
        };
        let normal = pictures(0).map(fields);
        assert_eq!(
            normal,
            [
                (0, [0, 0, 1, 2, -1], 0),
                (1, [0, 0, 1, 2, -1], 0),
                (2, [6, 3, 4, 5, -1], 3),
                (2, [7, 7, 8, 9, -1], 7),
                (2, [13, 10, 11, 12, -1], 10),
                (2, [14, 14, 15, 16, -1], 15),
            ],
        );
        let demo = pictures(255).map(fields);
        assert_eq!(demo[0], (0, [17, 17, 18, 19, -1], 0));
        assert_eq!(demo[1..], normal[1..]);
    }

    #[test]
    fn geometry_wraps_and_keeps_the_normal_background_top() {
        let normal = geometry(0, u32::MAX, u32::MAX, 255, u16::MAX, 0);
        assert_eq!(
            normal,
            Geometry {
                left: -32767,
                top: -256,
                back_top: -257,
                back_width: 0,
                back_height: 23
            },
        );
        assert_eq!(
            geometry(0, u32::MAX, u32::MAX, 255, u16::MAX, 2),
            Geometry {
                top: 4590,
                ..normal
            },
        );
        let wide = geometry(20_000, 0, 0, 0, 32_768, 0);
        assert_eq!(
            (wide.left, wide.back_top, wide.back_width),
            (3616, -1, -32767)
        );
    }
}
