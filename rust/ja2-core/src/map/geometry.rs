pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[repr(u8)]
pub enum Font {
    BlockFont2 = 0,
    Font12Arial = 1,
}

pub struct ViewLayout {
    pub border: Rect,
    pub view: Rect,
    pub grid: Point,
    pub numbers: Rect,
    pub alphabet: Rect,
    pub level: Point,
    pub clock_x: i32,
    pub start_y: i32,
    pub hour_x: i32,
    pub min_x: i32,
    pub popup: Rect,
    pub upper_y: i32,
    pub alternate_height: i32,
    pub font: Font,
    pub eta_font: Font,
}

pub struct BorderLayout {
    pub buttons: [Point; 7],
    pub weather_y: u16,
    pub intel_y: u16,
    pub marker: Rect,
}

pub struct Sector {
    pub x: i16,
    pub y: i16,
}

enum Variant {
    Small,
    Medium,
    Wide,
    Large,
}

fn variant(resolution: i32) -> Variant {
    match resolution {
        i32::MIN..=1 => Variant::Small,
        2..=3 => Variant::Medium,
        4 => Variant::Wide,
        _ => Variant::Large,
    }
}

fn point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

impl Rect {
    fn relative(&self, x: i32, y: i32, width: i32, height: i32) -> Self {
        rect(
            self.x.wrapping_add(x),
            self.y.wrapping_add(y),
            width,
            height,
        )
    }
}

const MAX_SECTOR_X: i32 = 16;
const MAX_SECTOR_Y: i32 = 16;

pub fn view_layout(
    resolution: i32,
    width: u16,
    height: u16,
    offset_x: u16,
    offset_y: u16,
    screen_x: i16,
    screen_y: i16,
) -> ViewLayout {
    let variant = variant(resolution);
    let (grid, border_width, extra_height, numbers_origin, alphabet_origin, font) = match variant {
        Variant::Small => (
            point(21, 18),
            380,
            10,
            point(31, 11),
            point(15, 29),
            Font::BlockFont2,
        ),
        Variant::Medium => (
            point(30, 25),
            540,
            17,
            point(38, 15),
            point(19, 36),
            Font::BlockFont2,
        ),
        Variant::Wide | Variant::Large => (
            point(43, 35),
            764,
            27,
            point(53, 19),
            point(24, 44),
            Font::Font12Arial,
        ),
    };
    let (border_offset_x, border_y, border_height) = match variant {
        Variant::Wide => (0, 0, 605),
        Variant::Small => (i32::from(offset_x), i32::from(offset_y), 360),
        Variant::Medium => (i32::from(offset_x), i32::from(offset_y), 479),
        Variant::Large => (i32::from(offset_x), i32::from(offset_y), 647),
    };
    let border = rect(
        i32::from(width) - border_offset_x - border_width,
        border_y,
        border_width,
        border_height,
    );
    let view = border.relative(
        9,
        10,
        grid.x * MAX_SECTOR_X,
        grid.y * MAX_SECTOR_Y + extra_height,
    );
    let numbers = border.relative(numbers_origin.x, numbers_origin.y, grid.x, 0);
    let alphabet = border.relative(alphabet_origin.x, alphabet_origin.y, 0, grid.y);
    let clock_x = view.x + view.width / 2;
    let bottom = view.y.wrapping_add(view.height);
    let popup_x = 400_i32 + i32::from(screen_x);
    let popup_y = 250_i32 + i32::from(screen_y);
    let upper_y = 50_i32 + i32::from(screen_y);

    let (level_y, popup, upper_y, alternate_height, eta_font) = match variant {
        Variant::Small => (
            i32::from(height) - 175,
            rect(popup_x, popup_y, 120, 68),
            upper_y,
            74,
            Font::BlockFont2,
        ),
        Variant::Medium => (
            view.y + 600 - 175,
            rect(popup_x, popup_y + 58, 120, 68),
            upper_y - 40,
            74,
            Font::BlockFont2,
        ),
        Variant::Wide => (
            bottom - 25,
            rect(clock_x, bottom - 100, 120, 76),
            upper_y - 100,
            97,
            Font::BlockFont2,
        ),
        Variant::Large => (
            bottom - 25,
            rect(popup_x, popup_y + 120, 120, 76),
            upper_y - 100,
            97,
            Font::Font12Arial,
        ),
    };

    ViewLayout {
        border,
        view,
        grid,
        numbers,
        alphabet,
        level: point(clock_x, level_y),
        clock_x,
        start_y: bottom - 15,
        hour_x: clock_x + 38,
        min_x: clock_x + 54,
        popup,
        upper_y,
        alternate_height,
        font,
        eta_font,
    }
}

pub fn border_layout(resolution: i32, border: &Rect, bottom_x: u16, bottom_y: u16) -> BorderLayout {
    let (town_x, town_y, disease_x, marker_x) = match variant(resolution) {
        Variant::Wide => {
            let first_row = bottom_y.wrapping_add(1);
            let second_row = bottom_y.wrapping_add(38);
            let buttons = [
                (746, first_row),
                (788, first_row),
                (917, first_row),
                (960, first_row),
                (746, second_row),
                (788, second_row),
                (831, second_row),
            ]
            .map(|(dx, y)| point(i32::from(bottom_x.wrapping_add(dx)), i32::from(y)));
            return BorderLayout {
                buttons,
                weather_y: second_row,
                intel_y: second_row,
                marker: rect(
                    i32::from(bottom_x).wrapping_add(840),
                    i32::from(bottom_y),
                    55,
                    8,
                ),
            };
        }
        Variant::Small => (35, 325, 361, 303),
        Variant::Medium => (115, 444, 450, 383),
        Variant::Large => (228, 612, 560, 495),
    };
    let x = border.x.wrapping_add(town_x);
    let y = border.y.wrapping_add(town_y);
    let buttons = core::array::from_fn(|i| {
        let button_x = if i == 6 {
            border.x.wrapping_add(disease_x)
        } else {
            x.wrapping_add((i as i32).wrapping_mul(43))
        };
        point(button_x, y)
    });

    BorderLayout {
        buttons,
        weather_y: y as u16,
        intel_y: y as u16,
        marker: rect(border.x.wrapping_add(marker_x), y, 55, 8),
    }
}

pub fn hit(view: &Rect, grid: &Point, x: i16, y: i16) -> Option<Sector> {
    let x = i32::from(i32::from(x).wrapping_sub(view.x) as i16);
    let y = i32::from(i32::from(y).wrapping_sub(view.y) as i16);
    if x < grid.x
        || y < grid.y
        || x < 1
        || y < 1
        || x > view.width.wrapping_add(grid.x).wrapping_sub(1)
        || y > view.height.wrapping_add(7)
        || grid.x == 0
        || grid.y == 0
    {
        return None;
    }
    Some(Sector {
        x: (x / grid.x) as i16,
        y: (y / grid.y) as i16,
    })
}

pub fn screen(view: &Rect, grid: &Point, x: i16, y: i16) -> Point {
    fn axis(origin: i32, step: i32, sector: i16) -> i32 {
        i32::from(i32::from(sector).wrapping_mul(step).wrapping_add(origin) as i16)
    }

    point(axis(view.x, grid.x, x), axis(view.y, grid.y, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xy(p: Point) -> (i32, i32) {
        (p.x, p.y)
    }

    fn bounds(r: Rect) -> (i32, i32, i32, i32) {
        (r.x, r.y, r.width, r.height)
    }

    fn coords(sector: Option<Sector>) -> Option<(i16, i16)> {
        sector.map(|s| (s.x, s.y))
    }

    #[test]
    fn view_variants() {
        let cases = [
            (
                [i32::MIN, 1],
                (609, 13, 380, 360),
                (618, 23, 336, 298),
                (21, 18),
                (640, 24, 21, 0),
                (624, 42, 0, 18),
                (786, 525),
                (786, 306, 824, 840),
                (383, 227, 120, 68),
                (27, 74, 0, 0),
            ),
            (
                [2, 3],
                (449, 13, 540, 479),
                (458, 23, 480, 417),
                (30, 25),
                (487, 28, 30, 0),
                (468, 49, 0, 25),
                (698, 448),
                (698, 425, 736, 752),
                (383, 285, 120, 68),
                (-13, 74, 0, 0),
            ),
            (
                [4, 4],
                (236, 0, 764, 605),
                (245, 10, 688, 587),
                (43, 35),
                (289, 19, 43, 0),
                (260, 44, 0, 35),
                (589, 572),
                (589, 582, 627, 643),
                (589, 497, 120, 76),
                (-73, 97, 1, 0),
            ),
            (
                [5, i32::MAX],
                (225, 13, 764, 647),
                (234, 23, 688, 587),
                (43, 35),
                (278, 32, 43, 0),
                (249, 57, 0, 35),
                (578, 585),
                (578, 595, 616, 632),
                (383, 347, 120, 76),
                (-73, 97, 1, 1),
            ),
        ];
        for (resolutions, border, view, grid, numbers, alphabet, level, clock, popup, tail) in cases
        {
            for resolution in resolutions {
                let v = view_layout(resolution, 1000, 700, 11, 13, -17, -23);
                assert!(bounds(v.border) == border, "border bounds");
                assert!(
                    bounds(v.view) == view && xy(v.grid) == grid,
                    "view and grid"
                );
                assert!(
                    bounds(v.numbers) == numbers && bounds(v.alphabet) == alphabet,
                    "labels"
                );
                assert!(xy(v.level) == level, "level");
                assert!((v.clock_x, v.start_y, v.hour_x, v.min_x) == clock, "clock");
                assert!(bounds(v.popup) == popup, "popup");
                assert!(
                    (
                        v.upper_y,
                        v.alternate_height,
                        v.font as u8,
                        v.eta_font as u8
                    ) == tail,
                    "popup options and fonts",
                );
            }
        }
    }

    #[test]
    fn border_variants_and_narrowing() {
        let border = rect(-40, -500, 0, 0);
        for (resolution, columns, row, marker_x) in [
            (1, [-5, 38, 81, 124, 167, 210, 321], -175, 263),
            (2, [75, 118, 161, 204, 247, 290, 410], -56, 343),
            (5, [188, 231, 274, 317, 360, 403, 520], 112, 455),
        ] {
            let b = border_layout(resolution, &border, 65530, 65535);
            assert!(
                b.buttons.map(xy) == columns.map(|x| (x, row)),
                "single-row buttons"
            );
            assert!(
                (b.weather_y, b.intel_y) == (row as u16, row as u16),
                "narrowed rows"
            );
            assert!(
                bounds(b.marker) == (marker_x, row, 55, 8),
                "single-row marker"
            );
        }

        let wide = border_layout(4, &border, 65530, 65535);
        assert!(
            wide.buttons.map(xy)
                == [
                    (740, 0),
                    (782, 0),
                    (911, 0),
                    (954, 0),
                    (740, 37),
                    (782, 37),
                    (825, 37)
                ],
            "wrapped widescreen buttons",
        );
        assert!(
            (wide.weather_y, wide.intel_y) == (37, 37),
            "widescreen rows"
        );
        assert!(
            bounds(wide.marker) == (66370, 65535, 55, 8),
            "promoted widescreen marker"
        );

        let extreme = border_layout(1, &rect(i32::MAX, i32::MAX, 0, 0), 0, 0);
        assert!(
            bounds(extreme.marker) == (i32::MIN + 302, i32::MIN + 324, 55, 8),
            "wrapped border arithmetic",
        )
    }

    #[test]
    fn hit_bounds_are_asymmetric() {
        let view = rect(100, 200, 336, 298);
        let grid = point(21, 18);
        for (x, y, expected) in [
            (121, 218, Some((1, 1))),
            (120, 218, None),
            (121, 217, None),
            (456, 505, Some((16, 16))),
            (457, 505, None),
            (456, 506, None),
        ] {
            assert!(coords(hit(&view, &grid, x, y)) == expected, "hit boundary");
        }
        assert!(
            coords(hit(&rect(0, 0, 100, 100), &point(5, 4), 104, 107)) == Some((20, 26)),
            "unclamped sector",
        )
    }

    #[test]
    fn hit_signed_steps_and_zero_divisors() {
        let view = rect(0, 0, 40, 30);
        let grid = point(-3, -4);
        for (x, y, expected) in [
            (1, 1, Some((0, 0))),
            (7, 9, Some((-2, -2))),
            (0, 1, None),
            (1, 0, None),
            (-1, 1, None),
            (1, -1, None),
        ] {
            assert!(
                coords(hit(&view, &grid, x, y)) == expected,
                "signed step or minimum delta"
            );
        }
        for grid in [point(0, 4), point(3, 0), point(0, 0)] {
            assert!(hit(&view, &grid, 7, 9).is_none(), "zero divisor");
        }
        assert!(
            hit(&rect(0, 0, i32::MAX, 30), &point(3, 4), 7, 9).is_none()
                && hit(&rect(0, 0, 40, i32::MAX), &point(3, 4), 7, 9).is_none(),
            "wrapped upper bounds",
        )
    }

    #[test]
    fn signed_coordinate_truncation() {
        let view = rect(65535, 65535, 40, 30);
        let grid = point(1, 1);
        assert!(
            coords(hit(&view, &grid, 0, 0)) == Some((1, 1)),
            "narrowed hit delta"
        );
        assert!(
            hit(&view, &grid, i16::MAX, 0).is_none(),
            "negative narrowed delta"
        );
        assert!(
            coords(hit(&rect(i32::MIN, i32::MAX, 40, 30), &grid, 1, 0)) == Some((1, 1)),
            "wrapped hit subtraction",
        );
        assert!(
            xy(screen(&view, &grid, 0, 0)) == (-1, -1),
            "screen sign extension"
        );
        assert!(
            xy(screen(&view, &point(i32::MAX, i32::MIN), 2, -1)) == (-3, -1),
            "wrapped screen arithmetic",
        )
    }

    #[test]
    fn valid_sectors_round_trip() {
        for resolution in [1, 2, 4, 5] {
            let layout = view_layout(resolution, 1024, 768, 11, 13, -17, -23);
            for y in 1..=MAX_SECTOR_Y as i16 {
                for x in 1..=MAX_SECTOR_X as i16 {
                    let p = screen(&layout.view, &layout.grid, x, y);
                    assert!(
                        coords(hit(&layout.view, &layout.grid, p.x as i16, p.y as i16))
                            == Some((x, y)),
                        "sector round trip",
                    );
                }
            }
        }
    }
}
