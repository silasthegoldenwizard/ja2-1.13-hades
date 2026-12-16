//! Fit the logical image in drawable pixels, then map points in window units.
//! A pixel and a window unit may differ by a nonintegral scale on either axis.

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ja2Viewport {
    pub logical_width: i32,
    pub logical_height: i32,
    pub window_width: i32,
    pub window_height: i32,
    pub pixel_width: i32,
    pub pixel_height: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ja2ViewportPoint {
    pub x: f64,
    pub y: f64,
    /// 0 leaves both destinations untouched. 1 writes a finite result.
    /// 2 writes both results before reporting arithmetic overflow.
    pub status: u32,
}

impl Ja2Viewport {
    pub fn fit(logical: (i32, i32), window: (i32, i32), pixels: (i32, i32)) -> Option<Self> {
        let (lw, lh) = logical;
        let (ww, wh) = window;
        let (pw, ph) = pixels;
        if [lw, lh, ww, wh, pw, ph].into_iter().any(|n| n <= 0) {
            return None;
        }
        let scaled_height = i64::from(pw) * i64::from(lh);
        let scaled_width = i64::from(ph) * i64::from(lw);
        // The smaller cross product selects the dimension that fits, so the
        // quotient cannot exceed the corresponding positive pixel extent.
        let (width, height) = if scaled_height <= scaled_width {
            (pw, (scaled_height / i64::from(lw)) as i32)
        } else {
            ((scaled_width / i64::from(lh)) as i32, ph)
        };
        if width == 0 || height == 0 {
            return None;
        }
        Some(Self {
            logical_width: lw,
            logical_height: lh,
            window_width: ww,
            window_height: wh,
            pixel_width: pw,
            pixel_height: ph,
            x: (pw - width) / 2,
            y: (ph - height) / 2,
            width,
            height,
        })
    }

    fn accepts(self, x: f64, y: f64) -> bool {
        x.is_finite()
            && y.is_finite()
            && [
                self.logical_width,
                self.logical_height,
                self.window_width,
                self.window_height,
                self.pixel_width,
                self.pixel_height,
                self.width,
                self.height,
            ]
            .into_iter()
            .all(|n| n > 0)
    }

    pub fn to_logical(self, x: f64, y: f64) -> Ja2ViewportPoint {
        if !self.accepts(x, y) {
            return Ja2ViewportPoint::default();
        }
        // Keep P710's evaluation order even when intermediate products overflow.
        let axis =
            |value: f64, pixels: i32, window: i32, offset: i32, logical: i32, extent: i32| {
                (value * f64::from(pixels) / f64::from(window) - f64::from(offset))
                    * f64::from(logical)
                    / f64::from(extent)
            };
        Ja2ViewportPoint::computed(
            axis(
                x,
                self.pixel_width,
                self.window_width,
                self.x,
                self.logical_width,
                self.width,
            ),
            axis(
                y,
                self.pixel_height,
                self.window_height,
                self.y,
                self.logical_height,
                self.height,
            ),
        )
    }

    pub fn to_window(self, x: f64, y: f64) -> Ja2ViewportPoint {
        if !self.accepts(x, y) {
            return Ja2ViewportPoint::default();
        }
        let axis =
            |value: f64, pixels: i32, window: i32, offset: i32, logical: i32, extent: i32| {
                (f64::from(offset) + value * f64::from(extent) / f64::from(logical))
                    * f64::from(window)
                    / f64::from(pixels)
            };
        Ja2ViewportPoint::computed(
            axis(
                x,
                self.pixel_width,
                self.window_width,
                self.x,
                self.logical_width,
                self.width,
            ),
            axis(
                y,
                self.pixel_height,
                self.window_height,
                self.y,
                self.logical_height,
                self.height,
            ),
        )
    }

    pub fn contains(self, x: f64, y: f64) -> bool {
        let point = self.to_logical(x, y);
        point.status == 1
            && point.x >= 0.0
            && point.y >= 0.0
            && point.x < f64::from(self.logical_width)
            && point.y < f64::from(self.logical_height)
    }
}

impl Ja2ViewportPoint {
    fn computed(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            status: if x.is_finite() && y.is_finite() { 1 } else { 2 },
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_fit(
    lw: i32,
    lh: i32,
    ww: i32,
    wh: i32,
    pw: i32,
    ph: i32,
) -> Ja2Viewport {
    Ja2Viewport::fit((lw, lh), (ww, wh), (pw, ph)).unwrap_or_default()
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_to_logical(
    view: Ja2Viewport,
    x: f64,
    y: f64,
) -> Ja2ViewportPoint {
    view.to_logical(x, y)
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_to_window(
    view: Ja2Viewport,
    x: f64,
    y: f64,
) -> Ja2ViewportPoint {
    view.to_window(x, y)
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_contains(view: Ja2Viewport, x: f64, y: f64) -> u32 {
    u32::from(view.contains(x, y))
}

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ja2ViewportScaled {
    pub width: i32,
    pub height: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ja2ViewportLayout {
    pub resolution: i32,
    pub width: i32,
    pub height: i32,
    pub screen_x: i32,
    pub screen_y: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub size_x: i32,
    pub size_y: i32,
}

const VIEWPORT_PRESETS: [(i32, i32); 25] = [
    (640, 480),
    (960, 540),
    (800, 600),
    (1024, 600),
    (1280, 720),
    (1024, 768),
    (1280, 768),
    (1360, 768),
    (1366, 768),
    (1280, 800),
    (1440, 900),
    (1600, 900),
    (1280, 960),
    (1440, 960),
    (1770, 1000),
    (1280, 1024),
    (1360, 1024),
    (1600, 1024),
    (1440, 1050),
    (1680, 1050),
    (1920, 1080),
    (1600, 1200),
    (1920, 1200),
    (2560, 1440),
    (2560, 1600),
];

fn viewport_scaled(display_width: i32, display_height: i32, scale: i32) -> Ja2ViewportScaled {
    if display_width <= 0 || display_height <= 0 || !(1..=4).contains(&scale) {
        return Ja2ViewportScaled::default();
    }

    let dw = i64::from(display_width);
    let dh = i64::from(display_height);
    let mut width = i64::from((display_width / scale).max(1280));
    let mut height = i64::from((display_height / scale).max(720));

    if width * dh < height * dw {
        width = (height * dw + dh - 1) / dh;
    } else {
        height = (width * dh + dw - 1) / dw;
    }

    width = (width + 1) & !1;
    height = (height + 1) & !1;
    if width > 32768 || height > 32768 {
        return Ja2ViewportScaled::default();
    }

    Ja2ViewportScaled {
        width: width as i32,
        height: height as i32,
    }
}

fn viewport_layout(requested: i32, borderless: bool, width: i32, height: i32) -> Ja2ViewportLayout {
    let (resolution, width, height) = if borderless {
        if !(1280..=32768).contains(&width)
            || !(720..=32768).contains(&height)
            || width % 2 != 0
            || height % 2 != 0
        {
            return Ja2ViewportLayout::default();
        }
        let tier = if height >= 768 { 5 } else { 4 };
        (tier, width, height)
    } else if requested == 25 {
        let width = width.max(640);
        let height = height.max(480);
        let tier = if width < 800 || height < 600 {
            0
        } else if width < 1024 || height < 768 {
            2
        } else {
            5
        };
        (tier, width, height)
    } else {
        let resolution = if (0..25).contains(&requested) {
            requested
        } else {
            2
        };
        let (width, height) = VIEWPORT_PRESETS[resolution as usize];
        (resolution, width, height)
    };

    if width > 32768 || height > 32768 {
        return Ja2ViewportLayout {
            resolution,
            ..Ja2ViewportLayout::default()
        };
    }

    let (base_width, base_height) = match resolution {
        0..=1 => (640, 480),
        2..=4 => (800, 600),
        _ => (1024, 768),
    };
    let offset_x = (width - base_width) / 2;
    let offset_y = (height - base_height) / 2;

    Ja2ViewportLayout {
        resolution,
        width,
        height,
        screen_x: (width - 640) / 2,
        screen_y: (height - 480) / 2,
        offset_x,
        offset_y,
        size_x: width - 2 * offset_x,
        size_y: height - 2 * offset_y,
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_scaled(
    display_width: i32,
    display_height: i32,
    scale: i32,
) -> Ja2ViewportScaled {
    viewport_scaled(display_width, display_height, scale)
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_layout(
    requested: i32,
    borderless: u8,
    width: i32,
    height: i32,
) -> Ja2ViewportLayout {
    match borderless {
        0 => viewport_layout(requested, false, width, height),
        1 => viewport_layout(requested, true, width, height),
        _ => Ja2ViewportLayout::default(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_blt_viewport_frame(running: u8, quit: u8, terminated: u8, focused: u8) -> u8 {
    u8::from(running == 1 && quit == 0 && terminated == 0 && focused <= 1)
}

#[cfg(test)]
mod screen_tests {
    use super::*;

    #[test]
    fn scaled_aspect_rounding_and_bounds() {
        for (dw, dh, scale, width, height) in [
            (1920, 1080, 1, 1920, 1080),
            (1920, 1080, 2, 1280, 720),
            (3840, 2160, 3, 1280, 720),
            (7683, 4320, 4, 1922, 1080),
            (1920, 1200, 2, 1280, 800),
            (1024, 480, 1, 1536, 720),
            (1921, 1080, 2, 1282, 720),
            (1920, 1081, 2, 1280, 722),
            (1365, 767, 1, 1366, 768),
            (1365, 767, 2, 1282, 720),
            (1, 1, 4, 1280, 1280),
            (32767, 32768, 1, 32768, 32768),
            (32768, 32767, 1, 32768, 32768),
            (32769, 32768, 1, 0, 0),
            (32768, 32769, 1, 0, 0),
            (i32::MAX, i32::MAX, 1, 0, 0),
            (i32::MAX, i32::MAX - 1, 4, 0, 0),
            (i32::MAX, 1, 4, 0, 0),
            (1, i32::MAX, 4, 0, 0),
            (i32::MIN, 1080, 1, 0, 0),
            (1920, i32::MIN, 1, 0, 0),
            (0, 1080, 1, 0, 0),
            (1920, 0, 1, 0, 0),
            (1920, 1080, i32::MIN, 0, 0),
            (1920, 1080, 0, 0, 0),
            (1920, 1080, 5, 0, 0),
            (1920, 1080, i32::MAX, 0, 0),
        ] {
            assert_eq!(
                ja2_blt_viewport_scaled(dw, dh, scale),
                Ja2ViewportScaled { width, height },
                "{dw}x{dh} at scale {scale}"
            );
        }
    }

    #[test]
    fn presets_and_unknown_ids() {
        for (id, (width, height)) in (0..).zip([
            (640, 480),
            (960, 540),
            (800, 600),
            (1024, 600),
            (1280, 720),
            (1024, 768),
            (1280, 768),
            (1360, 768),
            (1366, 768),
            (1280, 800),
            (1440, 900),
            (1600, 900),
            (1280, 960),
            (1440, 960),
            (1770, 1000),
            (1280, 1024),
            (1360, 1024),
            (1600, 1024),
            (1440, 1050),
            (1680, 1050),
            (1920, 1080),
            (1600, 1200),
            (1920, 1200),
            (2560, 1440),
            (2560, 1600),
        ]) {
            let (size_x, size_y) = if id <= 1 {
                (640, 480)
            } else if id <= 4 {
                (800, 600)
            } else {
                (1024, 768)
            };
            assert_eq!(
                ja2_blt_viewport_layout(id, 0, i32::MIN, i32::MAX),
                Ja2ViewportLayout {
                    resolution: id,
                    width,
                    height,
                    screen_x: (width - 640) / 2,
                    screen_y: (height - 480) / 2,
                    offset_x: (width - size_x) / 2,
                    offset_y: (height - size_y) / 2,
                    size_x,
                    size_y,
                },
                "preset {id}"
            );
        }

        let fallback = ja2_blt_viewport_layout(2, 0, 0, 0);
        for id in [i32::MIN, -1, 26, i32::MAX] {
            assert_eq!(ja2_blt_viewport_layout(id, 0, 1280, 720), fallback);
        }
    }

    #[test]
    fn custom_clamps_and_selects_tier_on_both_axes() {
        for (raw_width, raw_height, width, height, resolution) in [
            (i32::MIN, i32::MIN, 640, 480, 0),
            (i32::MIN, 768, 640, 768, 0),
            (1024, i32::MIN, 1024, 480, 0),
            (799, 600, 799, 600, 0),
            (800, 599, 800, 599, 0),
            (800, 600, 800, 600, 2),
            (1023, 768, 1023, 768, 2),
            (1024, 767, 1024, 767, 2),
            (1280, 720, 1280, 720, 2),
            (1024, 768, 1024, 768, 5),
        ] {
            let layout = ja2_blt_viewport_layout(25, 0, raw_width, raw_height);
            assert_eq!(
                (layout.width, layout.height, layout.resolution),
                (width, height, resolution)
            );
        }

        for (width, height, resolution) in [
            (i32::MAX, i32::MIN, 0),
            (i32::MIN, i32::MAX, 0),
            (32769, 600, 2),
            (800, 32769, 2),
            (32769, 768, 5),
            (1024, 32769, 5),
            (i32::MAX, i32::MAX, 5),
        ] {
            assert_eq!(
                ja2_blt_viewport_layout(25, 0, width, height),
                Ja2ViewportLayout {
                    resolution,
                    ..Ja2ViewportLayout::default()
                }
            );
        }
    }

    #[test]
    fn custom_preserves_all_parity_remainders() {
        for (resolution, base_width, base_height) in [(0, 640, 480), (2, 800, 600), (5, 1024, 768)]
        {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 2), (3, 3)] {
                let width = base_width + dx;
                let height = base_height + dy;
                assert_eq!(
                    ja2_blt_viewport_layout(25, 0, width, height),
                    Ja2ViewportLayout {
                        resolution,
                        width,
                        height,
                        screen_x: (base_width - 640) / 2 + dx / 2,
                        screen_y: (base_height - 480) / 2 + dy / 2,
                        offset_x: dx / 2,
                        offset_y: dy / 2,
                        size_x: base_width + dx % 2,
                        size_y: base_height + dy % 2,
                    }
                );
            }
        }
    }

    #[test]
    fn borderless_priority_and_geometry_bounds() {
        assert_eq!(
            ja2_blt_viewport_layout(25, 1, 1280, 720),
            Ja2ViewportLayout {
                resolution: 4,
                width: 1280,
                height: 720,
                screen_x: 320,
                screen_y: 120,
                offset_x: 240,
                offset_y: 60,
                size_x: 800,
                size_y: 600,
            }
        );
        assert_eq!(ja2_blt_viewport_layout(5, 1, 1280, 766).resolution, 4);
        assert_eq!(ja2_blt_viewport_layout(0, 1, 1280, 768).resolution, 5);

        let largest = Ja2ViewportLayout {
            resolution: 5,
            width: 32768,
            height: 32768,
            screen_x: 16064,
            screen_y: 16144,
            offset_x: 15872,
            offset_y: 16000,
            size_x: 1024,
            size_y: 768,
        };
        assert_eq!(ja2_blt_viewport_layout(i32::MAX, 1, 32768, 32768), largest);
        assert_eq!(ja2_blt_viewport_layout(25, 0, 32768, 32768), largest);

        for (width, height) in [
            (1278, 720),
            (1280, 718),
            (1281, 720),
            (1280, 721),
            (1281, 721),
            (32767, 720),
            (1280, 32767),
            (32770, 720),
            (1280, 32770),
            (i32::MIN, i32::MAX),
            (i32::MAX, i32::MIN),
        ] {
            assert_eq!(
                ja2_blt_viewport_layout(25, 1, width, height),
                Ja2ViewportLayout::default()
            );
        }
        for tag in 2..=u8::MAX {
            assert_eq!(
                ja2_blt_viewport_layout(25, tag, 1280, 720),
                Ja2ViewportLayout::default()
            );
        }
    }

    #[test]
    fn frame_validates_tags_and_ignores_valid_focus() {
        let tags = [0, 1, 2, u8::MAX];
        for running in tags {
            for quit in tags {
                for terminated in tags {
                    for focused in tags {
                        let expected = u8::from(matches!(
                            (running, quit, terminated, focused),
                            (1, 0, 0, 0 | 1)
                        ));
                        assert_eq!(
                            ja2_blt_viewport_frame(running, quit, terminated, focused),
                            expected
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_keeps_the_odd_pixel_at_the_far_edge() {
        let a = Ja2Viewport::fit((32, 20), (160, 96), (320, 192)).unwrap();
        assert_eq!((a.x, a.y, a.width, a.height), (6, 0, 307, 192));
        let b = Ja2Viewport::fit((20, 32), (96, 160), (192, 320)).unwrap();
        assert_eq!((b.x, b.y, b.width, b.height), (0, 6, 192, 307));
        let max = (i32::MAX, i32::MAX);
        assert_eq!(Ja2Viewport::fit(max, max, max).unwrap().width, i32::MAX);
        assert!(Ja2Viewport::fit((1, i32::MAX), max, (1, 1)).is_none());
        assert!(Ja2Viewport::fit((i32::MAX, 1), max, (1, 1)).is_none());
        assert!(Ja2Viewport::fit(max, (0, -1), max).is_none());
    }

    #[test]
    fn coordinates_use_window_units_and_half_open_edges() {
        let g = Ja2Viewport::fit((32, 20), (256, 192), (512, 384)).unwrap();
        assert_eq!(
            g.to_logical(104., 136.),
            Ja2ViewportPoint {
                x: 13.,
                y: 15.,
                status: 1
            }
        );
        assert_eq!(
            g.to_window(13., 15.),
            Ja2ViewportPoint {
                x: 104.,
                y: 136.,
                status: 1
            }
        );
        assert!(g.contains(-0.0, 16.));
        assert!(!g.contains(0., 15.999));
        assert!(!g.contains(256., 16.));
        assert!(!g.contains(0., 176.));
        assert_eq!(g.to_logical(-0., 16.).x.to_bits(), (-0.0f64).to_bits());
    }

    #[test]
    fn rejection_and_overflow_have_different_write_contracts() {
        let g = Ja2Viewport::fit((1, 1), (3, 4), (9, 9)).unwrap();
        assert_eq!(g.to_window(0., f64::NAN).status, 0);
        assert_eq!(g.to_logical(f64::INFINITY, 1.).status, 0);
        assert_eq!(Ja2Viewport { width: 0, ..g }.to_window(1., 1.).status, 0);
        assert_eq!(
            g.to_logical(f64::MAX, 2.),
            Ja2ViewportPoint {
                x: f64::INFINITY,
                y: 0.5,
                status: 2
            }
        );
        assert_eq!(
            g.to_window(1., -f64::MAX),
            Ja2ViewportPoint {
                x: 3.,
                y: f64::NEG_INFINITY,
                status: 2
            }
        );
        assert!(!g.contains(f64::MAX, 0.));
    }
}
