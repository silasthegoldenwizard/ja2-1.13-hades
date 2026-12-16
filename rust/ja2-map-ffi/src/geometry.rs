use ja2_core::map::geometry;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapView {
    pub border: Ja2MapRect,
    pub view: Ja2MapRect,
    pub grid: Ja2MapPoint,
    pub numbers: Ja2MapRect,
    pub alphabet: Ja2MapRect,
    pub level: Ja2MapPoint,
    pub clock_x: i32,
    pub start_y: i32,
    pub hour_x: i32,
    pub min_x: i32,
    pub popup: Ja2MapRect,
    pub upper_y: i32,
    pub alternate_height: i32,
    pub font: u8,
    pub eta_font: u8,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapBorder {
    pub buttons: [Ja2MapPoint; 7],
    pub weather_y: u16,
    pub intel_y: u16,
    pub marker: Ja2MapRect,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Ja2MapHit {
    pub x: i16,
    pub y: i16,
    pub valid: u8,
}

impl Ja2MapPoint {
    fn into_core(self) -> geometry::Point {
        geometry::Point {
            x: self.x,
            y: self.y,
        }
    }

    fn from_core(p: geometry::Point) -> Self {
        Self { x: p.x, y: p.y }
    }
}

impl Ja2MapRect {
    fn into_core(self) -> geometry::Rect {
        geometry::Rect {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }

    fn from_core(r: geometry::Rect) -> Self {
        Self {
            x: r.x,
            y: r.y,
            width: r.width,
            height: r.height,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_view(
    resolution: i32,
    width: u16,
    height: u16,
    offset_x: u16,
    offset_y: u16,
    screen_x: i16,
    screen_y: i16,
) -> Ja2MapView {
    let v = geometry::view_layout(
        resolution, width, height, offset_x, offset_y, screen_x, screen_y,
    );
    Ja2MapView {
        border: Ja2MapRect::from_core(v.border),
        view: Ja2MapRect::from_core(v.view),
        grid: Ja2MapPoint::from_core(v.grid),
        numbers: Ja2MapRect::from_core(v.numbers),
        alphabet: Ja2MapRect::from_core(v.alphabet),
        level: Ja2MapPoint::from_core(v.level),
        clock_x: v.clock_x,
        start_y: v.start_y,
        hour_x: v.hour_x,
        min_x: v.min_x,
        popup: Ja2MapRect::from_core(v.popup),
        upper_y: v.upper_y,
        alternate_height: v.alternate_height,
        font: v.font as u8,
        eta_font: v.eta_font as u8,
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_border(
    resolution: i32,
    border: Ja2MapRect,
    bottom_x: u16,
    bottom_y: u16,
) -> Ja2MapBorder {
    let b = geometry::border_layout(resolution, &border.into_core(), bottom_x, bottom_y);
    Ja2MapBorder {
        buttons: b.buttons.map(Ja2MapPoint::from_core),
        weather_y: b.weather_y,
        intel_y: b.intel_y,
        marker: Ja2MapRect::from_core(b.marker),
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_hit(view: Ja2MapRect, grid: Ja2MapPoint, x: i16, y: i16) -> Ja2MapHit {
    match geometry::hit(&view.into_core(), &grid.into_core(), x, y) {
        Some(sector) => Ja2MapHit {
            x: sector.x,
            y: sector.y,
            valid: 1,
        },
        None => Ja2MapHit {
            x: 0,
            y: 0,
            valid: 0,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_map_screen(
    view: Ja2MapRect,
    grid: Ja2MapPoint,
    x: i16,
    y: i16,
) -> Ja2MapPoint {
    Ja2MapPoint::from_core(geometry::screen(&view.into_core(), &grid.into_core(), x, y))
}
