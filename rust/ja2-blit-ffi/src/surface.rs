//! Safe pixel operations used by P710 native surfaces.
//!
//! Ownership, locks, aliases, and snapshots stay in the C++ adapter. This
//! module only accepts disjoint Rust slices whose byte capacities are known.

pub mod image;

/// Native surfaces never exceed this dimension.
pub const MAX_SURFACE_DIMENSION: u32 = 65_535;

/// Formats supported by the native surface manager.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PixelFormat {
    Indexed8,
    Rgb565,
}

impl PixelFormat {
    const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Indexed8 => 1,
            Self::Rgb565 => 2,
        }
    }
}

/// Geometry and byte pitch for one surface. Capacity comes from the slice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SurfaceLayout {
    pub width: u32,
    pub height: u32,
    pub pitch_bytes: u32,
    pub format: PixelFormat,
}

/// A half-open rectangle unless an operation explicitly documents otherwise.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SurfaceError {
    InvalidLayout,
    InvalidGeometry,
    InvalidImage,
    InvalidColor,
    UnsupportedFormats,
    MissingPalette,
    InvalidTable,
    InvalidStep,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct WideRect {
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
}

impl WideRect {
    fn from_rect(rect: Rect) -> Self {
        Self {
            left: i64::from(rect.left),
            top: i64::from(rect.top),
            right: i64::from(rect.right),
            bottom: i64::from(rect.bottom),
        }
    }

    fn ordered(self) -> bool {
        self.left < self.right && self.top < self.bottom
    }

    fn intersect(self, other: Self) -> Self {
        Self {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ValidatedSurface {
    width: i64,
    height: i64,
    pitch: usize,
    bytes_per_pixel: usize,
    format: PixelFormat,
}

impl ValidatedSurface {
    fn new(layout: SurfaceLayout, capacity: usize) -> Result<Self, SurfaceError> {
        if layout.width == 0
            || layout.height == 0
            || layout.width > MAX_SURFACE_DIMENSION
            || layout.height > MAX_SURFACE_DIMENSION
        {
            return Err(SurfaceError::InvalidLayout);
        }

        let bytes_per_pixel = layout.format.bytes_per_pixel();
        let width = usize::try_from(layout.width).map_err(|_| SurfaceError::InvalidLayout)?;
        let height = usize::try_from(layout.height).map_err(|_| SurfaceError::InvalidLayout)?;
        let pitch = usize::try_from(layout.pitch_bytes).map_err(|_| SurfaceError::InvalidLayout)?;
        let row_bytes = width
            .checked_mul(bytes_per_pixel)
            .ok_or(SurfaceError::InvalidLayout)?;
        if pitch < row_bytes {
            return Err(SurfaceError::InvalidLayout);
        }
        let required = (height - 1)
            .checked_mul(pitch)
            .and_then(|offset| offset.checked_add(row_bytes))
            .ok_or(SurfaceError::InvalidLayout)?;
        if required > capacity {
            return Err(SurfaceError::InvalidLayout);
        }

        Ok(Self {
            width: i64::from(layout.width),
            height: i64::from(layout.height),
            pitch,
            bytes_per_pixel,
            format: layout.format,
        })
    }

    fn bounds(self) -> WideRect {
        WideRect {
            left: 0,
            top: 0,
            right: self.width,
            bottom: self.height,
        }
    }

    fn offset(self, x: i64, y: i64) -> usize {
        debug_assert!(x >= 0 && x < self.width);
        debug_assert!(y >= 0 && y < self.height);
        y as usize * self.pitch + x as usize * self.bytes_per_pixel
    }
}

fn read_pixel(bytes: &[u8], surface: ValidatedSurface, x: i64, y: i64) -> u16 {
    let offset = surface.offset(x, y);
    match surface.format {
        PixelFormat::Indexed8 => u16::from(bytes[offset]),
        PixelFormat::Rgb565 => u16::from_ne_bytes([bytes[offset], bytes[offset + 1]]),
    }
}

fn write_pixel(bytes: &mut [u8], surface: ValidatedSurface, x: i64, y: i64, color: u16) {
    let offset = surface.offset(x, y);
    match surface.format {
        PixelFormat::Indexed8 => bytes[offset] = color as u8,
        PixelFormat::Rgb565 => {
            let encoded = color.to_ne_bytes();
            bytes[offset] = encoded[0];
            bytes[offset + 1] = encoded[1];
        }
    }
}

fn validate_conversion(
    source: ValidatedSurface,
    destination: ValidatedSurface,
    palette: Option<&[u16]>,
) -> Result<Option<&[u16]>, SurfaceError> {
    match (source.format, destination.format) {
        (PixelFormat::Indexed8, PixelFormat::Indexed8)
        | (PixelFormat::Rgb565, PixelFormat::Rgb565) => Ok(None),
        (PixelFormat::Indexed8, PixelFormat::Rgb565) => palette
            .filter(|colors| colors.len() >= 256)
            .map(|colors| Some(&colors[..256]))
            .ok_or(SurfaceError::MissingPalette),
        (PixelFormat::Rgb565, PixelFormat::Indexed8) => Err(SurfaceError::UnsupportedFormats),
    }
}

fn converted_color(raw: u16, palette: Option<&[u16]>) -> u16 {
    match palette {
        Some(colors) => colors[usize::from(raw)],
        None => raw,
    }
}

/// Fill a half-open rectangle, optionally intersected with a half-open clip.
///
/// An ordered request remains successful when clipping leaves no pixels.
pub fn fill(
    destination: &mut [u8],
    layout: SurfaceLayout,
    rect: Rect,
    clip: Option<Rect>,
    color: u16,
) -> Result<(), SurfaceError> {
    let surface = ValidatedSurface::new(layout, destination.len())?;
    let mut visible = WideRect::from_rect(rect);
    if !visible.ordered() {
        return Err(SurfaceError::InvalidGeometry);
    }
    if surface.format == PixelFormat::Indexed8 && color > u16::from(u8::MAX) {
        return Err(SurfaceError::InvalidColor);
    }

    visible = visible.intersect(surface.bounds());
    if let Some(clip) = clip {
        visible = visible.intersect(WideRect::from_rect(clip));
    }
    if !visible.ordered() {
        return Ok(());
    }

    for y in visible.top..visible.bottom {
        for x in visible.left..visible.right {
            write_pixel(destination, surface, x, y, color);
        }
    }
    Ok(())
}

/// Copy a source rectangle to `destination_x`, `destination_y`.
///
/// `source_rect` and `clip` are half-open. The key is compared with the raw
/// source pixel before an indexed pixel is mapped through `palette`.
#[allow(clippy::too_many_arguments)]
pub fn copy(
    destination: &mut [u8],
    destination_layout: SurfaceLayout,
    source: &[u8],
    source_layout: SurfaceLayout,
    source_rect: Rect,
    destination_x: i32,
    destination_y: i32,
    clip: Option<Rect>,
    color_key: Option<u16>,
    palette: Option<&[u16]>,
) -> Result<(), SurfaceError> {
    let destination_surface = ValidatedSurface::new(destination_layout, destination.len())?;
    let source_surface = ValidatedSurface::new(source_layout, source.len())?;
    let palette = validate_conversion(source_surface, destination_surface, palette)?;
    let source_rect = WideRect::from_rect(source_rect);
    if !source_rect.ordered() {
        return Err(SurfaceError::InvalidGeometry);
    }

    let delta_x = i64::from(destination_x) - source_rect.left;
    let delta_y = i64::from(destination_y) - source_rect.top;
    let mut destination_clip = destination_surface.bounds();
    if let Some(clip) = clip {
        destination_clip = destination_clip.intersect(WideRect::from_rect(clip));
    }
    let mapped_clip = WideRect {
        left: destination_clip.left - delta_x,
        top: destination_clip.top - delta_y,
        right: destination_clip.right - delta_x,
        bottom: destination_clip.bottom - delta_y,
    };
    let visible = source_rect
        .intersect(source_surface.bounds())
        .intersect(mapped_clip);
    if !visible.ordered() {
        return Ok(());
    }

    for source_y in visible.top..visible.bottom {
        for source_x in visible.left..visible.right {
            let raw = read_pixel(source, source_surface, source_x, source_y);
            if color_key == Some(raw) {
                continue;
            }
            write_pixel(
                destination,
                destination_surface,
                source_x + delta_x,
                source_y + delta_y,
                converted_color(raw, palette),
            );
        }
    }
    Ok(())
}

fn scaled_coordinate(position: i64, destination: WideRect, source: WideRect, x: bool) -> i64 {
    let (position, destination_start, destination_end, source_start, source_end) = if x {
        (
            position,
            destination.left,
            destination.right,
            source.left,
            source.right,
        )
    } else {
        (
            position,
            destination.top,
            destination.bottom,
            source.top,
            source.bottom,
        )
    };
    let offset = (position - destination_start) as u64;
    let source_extent = (source_end - source_start) as u64;
    let destination_extent = (destination_end - destination_start) as u64;
    // Each extent is at most UINT32_MAX because the public coordinates are
    // i32. Since offset < destination_extent, this product fits u64.
    source_start + (offset * source_extent / destination_extent) as i64
}

/// Nearest-neighbour scaling with the mapping anchored at the original,
/// unclipped destination rectangle.
#[allow(clippy::too_many_arguments)]
pub fn scale(
    destination: &mut [u8],
    destination_layout: SurfaceLayout,
    source: &[u8],
    source_layout: SurfaceLayout,
    source_rect: Rect,
    destination_rect: Rect,
    clip: Option<Rect>,
    color_key: Option<u16>,
    palette: Option<&[u16]>,
) -> Result<(), SurfaceError> {
    let destination_surface = ValidatedSurface::new(destination_layout, destination.len())?;
    let source_surface = ValidatedSurface::new(source_layout, source.len())?;
    let palette = validate_conversion(source_surface, destination_surface, palette)?;
    let source_rect = WideRect::from_rect(source_rect);
    let destination_rect = WideRect::from_rect(destination_rect);
    if !source_rect.ordered() || !destination_rect.ordered() {
        return Err(SurfaceError::InvalidGeometry);
    }

    let mut visible = destination_rect.intersect(destination_surface.bounds());
    if let Some(clip) = clip {
        visible = visible.intersect(WideRect::from_rect(clip));
    }
    if !visible.ordered() {
        return Ok(());
    }

    for destination_y in visible.top..visible.bottom {
        let source_y = scaled_coordinate(destination_y, destination_rect, source_rect, false);
        if source_y < 0 || source_y >= source_surface.height {
            continue;
        }
        for destination_x in visible.left..visible.right {
            let source_x = scaled_coordinate(destination_x, destination_rect, source_rect, true);
            if source_x < 0 || source_x >= source_surface.width {
                continue;
            }
            let raw = read_pixel(source, source_surface, source_x, source_y);
            if color_key == Some(raw) {
                continue;
            }
            write_pixel(
                destination,
                destination_surface,
                destination_x,
                destination_y,
                converted_color(raw, palette),
            );
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ShadowPlan {
    RejectedNarrow,
    Empty,
    Visible(WideRect),
}

fn shadow_plan(
    surface: ValidatedSurface,
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
    clip: WideRect,
) -> ShadowPlan {
    let left = left.max(0);
    let top = top.max(0);
    let right = right.min(surface.width - 1);
    let bottom = bottom.min(surface.height - 1);
    // This intentionally happens before the global clip and rejects a
    // one-pixel-wide or one-pixel-high historical request.
    if right <= left || bottom <= top {
        return ShadowPlan::RejectedNarrow;
    }
    let visible = WideRect {
        left,
        top,
        right: right + 1,
        bottom: bottom + 1,
    }
    .intersect(clip);
    if visible.ordered() {
        ShadowPlan::Visible(visible)
    } else {
        ShadowPlan::Empty
    }
}

fn validate_shadow<'a>(
    destination: &[u8],
    layout: SurfaceLayout,
    table: &'a [u16],
) -> Result<(ValidatedSurface, &'a [u16]), SurfaceError> {
    let surface = ValidatedSurface::new(layout, destination.len())?;
    if surface.format != PixelFormat::Rgb565 {
        return Err(SurfaceError::UnsupportedFormats);
    }
    if table.len() < usize::from(u16::MAX) + 1 {
        return Err(SurfaceError::InvalidTable);
    }
    Ok((surface, &table[..usize::from(u16::MAX) + 1]))
}

fn apply_shadow(
    destination: &mut [u8],
    surface: ValidatedSurface,
    table: &[u16],
    plan: ShadowPlan,
) {
    let ShadowPlan::Visible(visible) = plan else {
        return;
    };
    for y in visible.top..visible.bottom {
        for x in visible.left..visible.right {
            let old = read_pixel(destination, surface, x, y);
            write_pixel(destination, surface, x, y, table[usize::from(old)]);
        }
    }
}

/// Apply a 65,536-word lookup table to an inclusive historical rectangle.
///
/// The legacy operation rejects a clamped width or height of one before it
/// applies the global half-open clip.
#[allow(clippy::too_many_arguments)]
pub fn shadow_rect(
    destination: &mut [u8],
    layout: SurfaceLayout,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    clip: Rect,
    table: &[u16],
) -> Result<(), SurfaceError> {
    let (surface, table) = validate_shadow(destination, layout, table)?;
    let plan = shadow_plan(
        surface,
        i64::from(left),
        i64::from(top),
        i64::from(right),
        i64::from(bottom),
        WideRect::from_rect(clip),
    );
    if plan == ShadowPlan::RejectedNarrow {
        return Err(SurfaceError::InvalidGeometry);
    }
    apply_shadow(destination, surface, table, plan);
    Ok(())
}

/// Draw the two historical shadow strips used for a video-surface image.
///
/// Their inclusive legacy endpoints make each strip four pixels thick.
/// The horizontal strip is applied first. Consequently their shared corner
/// is looked up twice, matching `ShadowVideoSurfaceImage`.
#[allow(clippy::too_many_arguments)]
pub fn shadow_image(
    destination: &mut [u8],
    layout: SurfaceLayout,
    x: i32,
    y: i32,
    image_width: u32,
    image_height: u32,
    clip: Rect,
    table: &[u16],
) -> Result<(), SurfaceError> {
    let (surface, table) = validate_shadow(destination, layout, table)?;
    if image_width == 0
        || image_height == 0
        || image_width > MAX_SURFACE_DIMENSION
        || image_height > MAX_SURFACE_DIMENSION
    {
        return Err(SurfaceError::InvalidGeometry);
    }
    let x = i64::from(x);
    let y = i64::from(y);
    let right = x + i64::from(image_width);
    let bottom = y + i64::from(image_height);
    let maximum = i64::from(i32::MAX);
    if x + 3 > maximum || y + 3 > maximum || right + 3 > maximum || bottom + 3 > maximum {
        return Err(SurfaceError::InvalidGeometry);
    }

    let clip = WideRect::from_rect(clip);
    let horizontal = shadow_plan(surface, x + 3, bottom, right, bottom + 3, clip);
    let vertical = shadow_plan(surface, right, y + 3, right + 3, bottom, clip);
    apply_shadow(destination, surface, table, horizontal);
    apply_shadow(destination, surface, table, vertical);
    Ok(())
}

/// Convert an indexed, locked source rectangle into a known RGB565 target.
///
/// `source_rect` is half-open and must be wholly inside the source. Step two
/// truncates both result dimensions exactly like the native implementation.
#[allow(clippy::too_many_arguments)]
pub fn blit_indexed(
    destination: &mut [u8],
    destination_layout: SurfaceLayout,
    source: &[u8],
    source_layout: SurfaceLayout,
    source_rect: Rect,
    destination_x: i32,
    destination_y: i32,
    step: u32,
    palette: &[u16],
) -> Result<(), SurfaceError> {
    let destination_surface = ValidatedSurface::new(destination_layout, destination.len())?;
    let source_surface = ValidatedSurface::new(source_layout, source.len())?;
    if destination_surface.format != PixelFormat::Rgb565
        || source_surface.format != PixelFormat::Indexed8
    {
        return Err(SurfaceError::UnsupportedFormats);
    }
    if destination_surface.pitch % 2 != 0 {
        return Err(SurfaceError::InvalidLayout);
    }
    if palette.len() < 256 {
        return Err(SurfaceError::MissingPalette);
    }
    if step != 1 && step != 2 {
        return Err(SurfaceError::InvalidStep);
    }
    if destination_x < 0 || destination_y < 0 {
        return Err(SurfaceError::InvalidGeometry);
    }

    let source_rect = WideRect::from_rect(source_rect);
    let source_bounds = source_surface.bounds();
    if !source_rect.ordered()
        || source_rect.left < source_bounds.left
        || source_rect.top < source_bounds.top
        || source_rect.right > source_bounds.right
        || source_rect.bottom > source_bounds.bottom
    {
        return Err(SurfaceError::InvalidGeometry);
    }
    let width = (source_rect.right - source_rect.left) / i64::from(step);
    let height = (source_rect.bottom - source_rect.top) / i64::from(step);
    if width == 0 || height == 0 {
        return Ok(());
    }
    let destination_x = i64::from(destination_x);
    let destination_y = i64::from(destination_y);
    if destination_x + width > destination_surface.width
        || destination_y + height > destination_surface.height
    {
        return Err(SurfaceError::InvalidGeometry);
    }

    for row in 0..height {
        for column in 0..width {
            let source_x = source_rect.left + column * i64::from(step);
            let source_y = source_rect.top + row * i64::from(step);
            let index = read_pixel(source, source_surface, source_x, source_y);
            write_pixel(
                destination,
                destination_surface,
                destination_x + column,
                destination_y + row,
                palette[usize::from(index)],
            );
        }
    }
    Ok(())
}

pub(crate) fn smk_source_len(width: u32, height: u32) -> Result<usize, SurfaceError> {
    if width == 0 || height == 0 {
        return Err(SurfaceError::InvalidImage);
    }
    let width = usize::try_from(width).map_err(|_| SurfaceError::InvalidImage)?;
    let height = usize::try_from(height).map_err(|_| SurfaceError::InvalidImage)?;
    width.checked_mul(height).ok_or(SurfaceError::InvalidImage)
}

/// Copy an opaque, tightly packed SMK frame at its unsigned screen offset.
/// The logical screen clips the frame. The actual RGB565 target must then
/// cover every visible pixel, including the last row at its own byte pitch.
#[allow(clippy::too_many_arguments)]
pub fn blit_smk(
    destination: &mut [u8],
    destination_layout: SurfaceLayout,
    source: &[u8],
    source_width: u32,
    source_height: u32,
    left: u32,
    top: u32,
    screen_width: u32,
    screen_height: u32,
    palette: &[u16],
) -> Result<(), SurfaceError> {
    let target = ValidatedSurface::new(destination_layout, destination.len())?;
    if target.format != PixelFormat::Rgb565 {
        return Err(SurfaceError::UnsupportedFormats);
    }
    if target.pitch % 2 != 0 {
        return Err(SurfaceError::InvalidLayout);
    }
    let source_len = smk_source_len(source_width, source_height)?;
    let source = source.get(..source_len).ok_or(SurfaceError::InvalidImage)?;
    if palette.len() < 256 {
        return Err(SurfaceError::MissingPalette);
    }

    let columns = source_width.min(screen_width.saturating_sub(left));
    let rows = source_height.min(screen_height.saturating_sub(top));
    if columns == 0 || rows == 0 {
        return Ok(());
    }

    let right = left + columns;
    let bottom = top + rows;
    if right > destination_layout.width || bottom > destination_layout.height {
        return Err(SurfaceError::InvalidGeometry);
    }

    let source_pitch = source_width as usize;
    let columns = columns as usize;
    let first = top as usize * target.pitch + left as usize * 2;
    let end = (bottom as usize - 1) * target.pitch + right as usize * 2;
    let destination_rows = destination[first..end].chunks_mut(target.pitch);
    for (output, input) in destination_rows.zip(source.chunks_exact(source_pitch)) {
        for (pixel, &index) in output[..columns * 2]
            .chunks_exact_mut(2)
            .zip(&input[..columns])
        {
            pixel.copy_from_slice(&palette[usize::from(index)].to_ne_bytes());
        }
    }
    Ok(())
}

/// Clip a decoded RGB565 movie against the right and bottom edges.
/// Each axis is clipped independently, including a completely hidden frame.
pub fn blit_movie(
    destination: &mut [u8],
    destination_layout: SurfaceLayout,
    source: &[u8],
    source_layout: SurfaceLayout,
    left: u32,
    top: u32,
) -> Result<(u32, u32), SurfaceError> {
    let destination_surface = ValidatedSurface::new(destination_layout, destination.len())?;
    let source_surface = ValidatedSurface::new(source_layout, source.len())?;

    if destination_surface.format != PixelFormat::Rgb565
        || source_surface.format != PixelFormat::Rgb565
    {
        return Err(SurfaceError::UnsupportedFormats);
    }

    let width = source_layout
        .width
        .min(destination_layout.width.saturating_sub(left));
    let height = source_layout
        .height
        .min(destination_layout.height.saturating_sub(top));

    if width != 0 && height != 0 {
        let row_bytes = width as usize * source_surface.bytes_per_pixel;
        for row in 0..i64::from(height) {
            let from = source_surface.offset(0, row);
            let to = destination_surface.offset(i64::from(left), i64::from(top) + row);
            destination[to..to + row_bytes].copy_from_slice(&source[from..from + row_bytes]);
        }
    }

    Ok((width, height))
}

#[cfg(test)]
mod smk_tests {
    use super::{blit_smk, PixelFormat, SurfaceError, SurfaceLayout};

    const LAYOUT: SurfaceLayout = SurfaceLayout {
        width: 4,
        height: 3,
        pitch_bytes: 12,
        format: PixelFormat::Rgb565,
    };

    #[test]
    fn clips_to_screen_without_changing_either_stride() {
        let source = [0, 1, 99, 99, 2, 3, 99, 99, 99, 99, 99, 99];
        let mut palette = [0xeeee; 256];
        palette[..4].copy_from_slice(&[0x1234, 0, 0xabcd, 0xffff]);
        let mut destination = [0xa5; 36];

        assert_eq!(
            blit_smk(
                &mut destination,
                LAYOUT,
                &source,
                4,
                3,
                1,
                1,
                3,
                3,
                &palette
            ),
            Ok(())
        );

        let mut expected = [0xa5; 36];
        for (offset, word) in [
            (14, palette[0]),
            (16, palette[1]),
            (26, palette[2]),
            (28, palette[3]),
        ] {
            expected[offset..offset + 2].copy_from_slice(&word.to_ne_bytes());
        }
        assert_eq!(destination, expected);
    }

    #[test]
    fn source_dimensions_are_not_managed_surface_dimensions() {
        let mut source = vec![0; 2 * 65_536];
        source[65_536] = 1;
        let mut palette = [0; 256];
        palette[1] = 0xbeef;
        let mut destination = [0xa5; 36];

        assert_eq!(
            blit_smk(
                &mut destination,
                LAYOUT,
                &source,
                65_536,
                2,
                0,
                0,
                1,
                u32::MAX,
                &palette,
            ),
            Ok(())
        );
        assert_eq!(destination[..2], palette[0].to_ne_bytes());
        assert_eq!(destination[12..14], palette[1].to_ne_bytes());

        assert_eq!(
            blit_smk(
                &mut destination,
                LAYOUT,
                &source,
                1,
                65_536,
                0,
                0,
                1,
                1,
                &palette
            ),
            Ok(())
        );
    }

    #[test]
    fn empty_intersections_do_not_require_destination_coverage() {
        let mut destination = [0xa5; 36];
        for (left, top, screen_width, screen_height) in [
            (u32::MAX, 0, u32::MAX, 3),
            (0, u32::MAX, 4, u32::MAX),
            (0, 0, 0, 3),
            (0, 0, 4, 0),
        ] {
            assert_eq!(
                blit_smk(
                    &mut destination,
                    LAYOUT,
                    &[0],
                    1,
                    1,
                    left,
                    top,
                    screen_width,
                    screen_height,
                    &[0; 256],
                ),
                Ok(())
            );
        }
        assert_eq!(destination, [0xa5; 36]);
    }

    #[test]
    fn rejects_uncovered_extent_or_short_buffer_before_writing() {
        let mut destination = [0xa5; 36];
        let source = [0; 4];
        let palette = [0; 256];

        for (left, top) in [(3, 0), (0, 2)] {
            assert_eq!(
                blit_smk(
                    &mut destination,
                    LAYOUT,
                    &source,
                    2,
                    2,
                    left,
                    top,
                    8,
                    8,
                    &palette,
                ),
                Err(SurfaceError::InvalidGeometry)
            );
        }
        assert_eq!(
            blit_smk(
                &mut destination[..31],
                LAYOUT,
                &source,
                2,
                2,
                0,
                0,
                4,
                3,
                &palette
            ),
            Err(SurfaceError::InvalidLayout)
        );
        assert_eq!(
            blit_smk(
                &mut destination,
                LAYOUT,
                &source[..3],
                2,
                2,
                0,
                0,
                1,
                1,
                &palette
            ),
            Err(SurfaceError::InvalidImage)
        );
        assert_eq!(destination, [0xa5; 36]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn indexed(width: u32, height: u32, pitch_bytes: u32) -> SurfaceLayout {
        SurfaceLayout {
            width,
            height,
            pitch_bytes,
            format: PixelFormat::Indexed8,
        }
    }

    fn rgb565(width: u32, height: u32, pitch_bytes: u32) -> SurfaceLayout {
        SurfaceLayout {
            width,
            height,
            pitch_bytes,
            format: PixelFormat::Rgb565,
        }
    }

    fn full_clip(layout: SurfaceLayout) -> Rect {
        Rect::new(0, 0, layout.width as i32, layout.height as i32)
    }

    fn set_indexed(bytes: &mut [u8], layout: SurfaceLayout, x: usize, y: usize, value: u8) {
        bytes[y * layout.pitch_bytes as usize + x] = value;
    }

    fn get_indexed(bytes: &[u8], layout: SurfaceLayout, x: usize, y: usize) -> u8 {
        bytes[y * layout.pitch_bytes as usize + x]
    }

    fn set_rgb565(bytes: &mut [u8], layout: SurfaceLayout, x: usize, y: usize, value: u16) {
        let offset = y * layout.pitch_bytes as usize + x * 2;
        bytes[offset..offset + 2].copy_from_slice(&value.to_ne_bytes());
    }

    fn get_rgb565(bytes: &[u8], layout: SurfaceLayout, x: usize, y: usize) -> u16 {
        let offset = y * layout.pitch_bytes as usize + x * 2;
        u16::from_ne_bytes([bytes[offset], bytes[offset + 1]])
    }

    fn palette() -> Vec<u16> {
        (0..256).map(|value| 0x4000 | value).collect()
    }

    fn increment_table() -> Vec<u16> {
        (0..=u16::MAX).map(|value| value.wrapping_add(1)).collect()
    }

    #[test]
    fn fill_is_half_open_clipped_and_keeps_padding() {
        let layout = indexed(4, 3, 6);
        let mut bytes = vec![0xa5; 18];
        for y in 0..3 {
            for x in 0..4 {
                set_indexed(&mut bytes, layout, x, y, 0);
            }
        }

        fill(
            &mut bytes,
            layout,
            Rect::new(-1, 0, 4, 3),
            Some(Rect::new(1, 1, 3, 3)),
            7,
        )
        .unwrap();

        for y in 0..3 {
            for x in 0..4 {
                let expected = u8::from(y >= 1 && (1..3).contains(&x)) * 7;
                assert_eq!(get_indexed(&bytes, layout, x, y), expected);
            }
            assert_eq!(&bytes[y * 6 + 4..y * 6 + 6], &[0xa5, 0xa5]);
        }
    }

    #[test]
    fn fill_rgb565_handles_extreme_coordinates() {
        let layout = rgb565(1, 1, 4);
        let mut bytes = vec![0xa5; 4];
        fill(
            &mut bytes,
            layout,
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            None,
            0xbeef,
        )
        .unwrap();
        assert_eq!(get_rgb565(&bytes, layout, 0, 0), 0xbeef);
        assert_eq!(&bytes[2..], &[0xa5, 0xa5]);
    }

    #[test]
    fn invalid_fill_and_empty_clip_are_atomic() {
        let layout = indexed(2, 2, 2);
        let original = vec![0x5a; 4];
        let mut bytes = original.clone();
        assert_eq!(
            fill(&mut bytes, layout, Rect::new(0, 0, 2, 2), None, 256),
            Err(SurfaceError::InvalidColor)
        );
        assert_eq!(bytes, original);

        assert_eq!(
            fill(&mut bytes, layout, Rect::new(1, 0, 1, 2), None, 1),
            Err(SurfaceError::InvalidGeometry)
        );
        assert_eq!(bytes, original);

        fill(
            &mut bytes,
            layout,
            Rect::new(0, 0, 2, 2),
            Some(Rect::new(4, 4, 5, 5)),
            1,
        )
        .unwrap();
        assert_eq!(bytes, original);

        let mut short = vec![0x5a; 3];
        assert_eq!(
            fill(&mut short, layout, Rect::new(0, 0, 2, 2), None, 1),
            Err(SurfaceError::InvalidLayout)
        );
        assert_eq!(short, vec![0x5a; 3]);
    }

    #[test]
    fn indexed_copy_clips_and_compares_key_before_palette() {
        let source_layout = indexed(4, 2, 6);
        let mut source = vec![0xee; 12];
        for y in 0..2 {
            for x in 0..4 {
                set_indexed(&mut source, source_layout, x, y, (y * 4 + x) as u8);
            }
        }
        let source_before = source.clone();
        let destination_layout = rgb565(5, 3, 12);
        let mut destination = vec![0xa5; 36];
        for y in 0..3 {
            for x in 0..5 {
                set_rgb565(&mut destination, destination_layout, x, y, 0x7777);
            }
        }
        let colors = palette();

        copy(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(1, 0, 4, 2),
            1,
            1,
            Some(Rect::new(2, 0, 5, 3)),
            Some(2),
            Some(&colors),
        )
        .unwrap();

        assert_eq!(get_rgb565(&destination, destination_layout, 2, 1), 0x7777);
        assert_eq!(get_rgb565(&destination, destination_layout, 3, 1), 0x4003);
        assert_eq!(get_rgb565(&destination, destination_layout, 2, 2), 0x4006);
        assert_eq!(get_rgb565(&destination, destination_layout, 3, 2), 0x4007);
        for y in 0..3 {
            assert_eq!(&destination[y * 12 + 10..y * 12 + 12], &[0xa5, 0xa5]);
        }
        assert_eq!(source, source_before);
    }

    #[test]
    fn direct_copy_supports_both_formats_and_all_rgb565_values() {
        let indexed_layout = indexed(3, 1, 5);
        let source8 = [2, 4, 6, 0xa5, 0xa5];
        let mut destination8 = [9, 9, 9, 0x5a, 0x5a];
        copy(
            &mut destination8,
            indexed_layout,
            &source8,
            indexed_layout,
            Rect::new(0, 0, 3, 1),
            0,
            0,
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(destination8, [2, 4, 6, 0x5a, 0x5a]);

        let layout = rgb565(256, 256, 512);
        let source_words: Vec<u16> = (0..=u16::MAX).collect();
        let source: Vec<u8> = source_words
            .iter()
            .flat_map(|value| value.to_ne_bytes())
            .collect();
        let mut destination = vec![0x5a; source.len()];
        copy(
            &mut destination,
            layout,
            &source,
            layout,
            Rect::new(0, 0, 256, 256),
            0,
            0,
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(destination, source);
    }

    #[test]
    fn copy_rejections_leave_destination_unchanged() {
        let source8_layout = indexed(2, 2, 2);
        let source16_layout = rgb565(2, 2, 4);
        let source8 = [0u8, 1, 2, 3];
        let source16 = [0u8; 8];
        let original = vec![0x5a; 8];
        let colors = palette();

        let mut destination = original.clone();
        assert_eq!(
            copy(
                &mut destination,
                source16_layout,
                &source8,
                source8_layout,
                Rect::new(0, 0, 2, 2),
                0,
                0,
                None,
                None,
                None,
            ),
            Err(SurfaceError::MissingPalette)
        );
        assert_eq!(destination, original);

        let mut destination = vec![0x5a; 4];
        assert_eq!(
            copy(
                &mut destination,
                source8_layout,
                &source16,
                source16_layout,
                Rect::new(0, 0, 2, 2),
                0,
                0,
                None,
                None,
                Some(&colors),
            ),
            Err(SurfaceError::UnsupportedFormats)
        );
        assert_eq!(destination, vec![0x5a; 4]);

        let mut destination = original.clone();
        assert_eq!(
            copy(
                &mut destination,
                source16_layout,
                &source8[..3],
                source8_layout,
                Rect::new(0, 0, 2, 2),
                0,
                0,
                None,
                None,
                Some(&colors),
            ),
            Err(SurfaceError::InvalidLayout)
        );
        assert_eq!(destination, original);
    }

    #[test]
    fn copy_extreme_translation_can_be_an_empty_success() {
        let layout = indexed(2, 2, 2);
        let source = [1, 2, 3, 4];
        let mut destination = [9; 4];
        copy(
            &mut destination,
            layout,
            &source,
            layout,
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            i32::MAX,
            i32::MAX,
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(destination, [9; 4]);
    }

    #[test]
    fn copy_clips_an_outside_subrectangle_without_reanchoring() {
        let source_layout = indexed(2, 2, 2);
        let source = [1, 2, 3, 4];
        let destination_layout = indexed(4, 4, 4);
        let mut destination = [9; 16];
        copy(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(-1, -1, 2, 2),
            0,
            0,
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(get_indexed(&destination, destination_layout, 1, 1), 1);
        assert_eq!(get_indexed(&destination, destination_layout, 2, 1), 2);
        assert_eq!(get_indexed(&destination, destination_layout, 1, 2), 3);
        assert_eq!(get_indexed(&destination, destination_layout, 2, 2), 4);
        assert_eq!(get_indexed(&destination, destination_layout, 0, 0), 9);
    }

    #[test]
    fn scale_mapping_stays_relative_to_unclipped_destination() {
        let source_layout = indexed(4, 1, 4);
        let source = [0, 1, 2, 3];
        let destination_layout = rgb565(6, 1, 14);
        let mut destination = vec![0xa5; 14];
        for x in 0..6 {
            set_rgb565(&mut destination, destination_layout, x, 0, 0x7777);
        }
        let colors = palette();

        scale(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(0, 0, 4, 1),
            Rect::new(-2, 0, 6, 1),
            Some(Rect::new(2, 0, 6, 1)),
            Some(2),
            Some(&colors),
        )
        .unwrap();

        assert_eq!(get_rgb565(&destination, destination_layout, 0, 0), 0x7777);
        assert_eq!(get_rgb565(&destination, destination_layout, 1, 0), 0x7777);
        assert_eq!(get_rgb565(&destination, destination_layout, 2, 0), 0x7777);
        assert_eq!(get_rgb565(&destination, destination_layout, 3, 0), 0x7777);
        assert_eq!(get_rgb565(&destination, destination_layout, 4, 0), 0x4003);
        assert_eq!(get_rgb565(&destination, destination_layout, 5, 0), 0x4003);
        assert_eq!(&destination[12..], &[0xa5, 0xa5]);
    }

    #[test]
    fn scale_skips_samples_outside_source() {
        let layout = indexed(2, 1, 2);
        let source = [4, 5];
        let mut destination = [9, 9];
        scale(
            &mut destination,
            layout,
            &source,
            layout,
            Rect::new(-2, 0, 2, 1),
            Rect::new(0, 0, 2, 1),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(destination, [9, 4]);
    }

    #[test]
    fn scale_rgb565_is_direct_and_reverse_conversion_is_rejected() {
        let source_layout = rgb565(2, 1, 4);
        let mut source = [0; 4];
        set_rgb565(&mut source, source_layout, 0, 0, 0x1234);
        set_rgb565(&mut source, source_layout, 1, 0, 0xabcd);
        let destination_layout = rgb565(4, 1, 8);
        let mut destination = [0; 8];
        scale(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(0, 0, 2, 1),
            Rect::new(0, 0, 4, 1),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(get_rgb565(&destination, destination_layout, 0, 0), 0x1234);
        assert_eq!(get_rgb565(&destination, destination_layout, 1, 0), 0x1234);
        assert_eq!(get_rgb565(&destination, destination_layout, 2, 0), 0xabcd);
        assert_eq!(get_rgb565(&destination, destination_layout, 3, 0), 0xabcd);

        let indexed_layout = indexed(4, 1, 4);
        let mut indexed_destination = [0x5a; 4];
        assert_eq!(
            scale(
                &mut indexed_destination,
                indexed_layout,
                &source,
                source_layout,
                Rect::new(0, 0, 2, 1),
                Rect::new(0, 0, 4, 1),
                None,
                None,
                None,
            ),
            Err(SurfaceError::UnsupportedFormats)
        );
        assert_eq!(indexed_destination, [0x5a; 4]);
    }

    #[test]
    fn scale_uses_full_u64_products_at_i32_extremes() {
        let layout = indexed(2, 1, 2);
        let source = [0x2a, 0x7b];
        let mut destination = [0, 0];
        scale(
            &mut destination,
            layout,
            &source,
            layout,
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            Rect::new(i32::MIN, i32::MIN, i32::MAX, i32::MAX),
            None,
            None,
            None,
        )
        .unwrap();
        // For destination X = 1, (1 - INT32_MIN) * UINT32_MAX is greater
        // than INT64_MAX. Identical rectangles must still select source X = 1.
        assert_eq!(destination, source);
    }

    #[test]
    fn invalid_scale_is_atomic() {
        let source_layout = indexed(2, 2, 2);
        let destination_layout = rgb565(2, 2, 4);
        let source = [0, 1, 2, 3];
        let original = vec![0x5a; 8];
        let mut destination = original.clone();
        assert_eq!(
            scale(
                &mut destination,
                destination_layout,
                &source,
                source_layout,
                Rect::new(0, 0, 2, 2),
                Rect::new(0, 0, 2, 2),
                None,
                None,
                Some(&[0; 255]),
            ),
            Err(SurfaceError::MissingPalette)
        );
        assert_eq!(destination, original);

        assert_eq!(
            scale(
                &mut destination,
                destination_layout,
                &source,
                source_layout,
                Rect::new(0, 0, 2, 2),
                Rect::new(0, 0, 0, 2),
                None,
                None,
                Some(&palette()),
            ),
            Err(SurfaceError::InvalidGeometry)
        );
        assert_eq!(destination, original);
    }

    #[test]
    fn shadow_rect_has_inclusive_edges_and_preserves_padding() {
        let layout = rgb565(4, 4, 10);
        let mut destination = vec![0xa5; 40];
        for y in 0..4 {
            for x in 0..4 {
                set_rgb565(&mut destination, layout, x, y, (y * 4 + x) as u16);
            }
        }
        let table = increment_table();
        shadow_rect(
            &mut destination,
            layout,
            1,
            1,
            2,
            2,
            full_clip(layout),
            &table,
        )
        .unwrap();

        for y in 0..4 {
            for x in 0..4 {
                let original = (y * 4 + x) as u16;
                let expected = if (1..=2).contains(&x) && (1..=2).contains(&y) {
                    original + 1
                } else {
                    original
                };
                assert_eq!(get_rgb565(&destination, layout, x, y), expected);
            }
            assert_eq!(&destination[y * 10 + 8..y * 10 + 10], &[0xa5, 0xa5]);
        }
    }

    #[test]
    fn shadow_narrow_rejects_before_clip_but_empty_clip_succeeds() {
        let layout = rgb565(4, 4, 8);
        let table = increment_table();
        let original = vec![0x5a; 32];
        let mut destination = original.clone();
        assert_eq!(
            shadow_rect(
                &mut destination,
                layout,
                1,
                0,
                1,
                3,
                Rect::new(10, 10, 11, 11),
                &table,
            ),
            Err(SurfaceError::InvalidGeometry)
        );
        assert_eq!(destination, original);

        shadow_rect(
            &mut destination,
            layout,
            0,
            0,
            3,
            3,
            Rect::new(10, 10, 11, 11),
            &table,
        )
        .unwrap();
        assert_eq!(destination, original);

        assert_eq!(
            shadow_rect(
                &mut destination,
                layout,
                0,
                0,
                3,
                3,
                full_clip(layout),
                &table[..65_535],
            ),
            Err(SurfaceError::InvalidTable)
        );
        assert_eq!(destination, original);
    }

    #[test]
    fn shadow_table_covers_every_rgb565_value() {
        let layout = rgb565(256, 256, 512);
        let words: Vec<u16> = (0..=u16::MAX).collect();
        let mut destination: Vec<u8> = words.iter().flat_map(|value| value.to_ne_bytes()).collect();
        let table: Vec<u16> = (0..=u16::MAX).map(|value| !value).collect();
        shadow_rect(
            &mut destination,
            layout,
            0,
            0,
            255,
            255,
            full_clip(layout),
            &table,
        )
        .unwrap();
        let actual: Vec<u16> = destination
            .chunks_exact(2)
            .map(|pair| u16::from_ne_bytes([pair[0], pair[1]]))
            .collect();
        assert_eq!(actual, table);
    }

    #[test]
    fn shadow_rect_accepts_independent_shade_and_intensity_tables() {
        let layout = rgb565(2, 2, 4);
        let mut shaded = vec![0; 8];
        let mut intensity = vec![0; 8];
        for bytes in [&mut shaded, &mut intensity] {
            for y in 0..2 {
                for x in 0..2 {
                    set_rgb565(bytes, layout, x, y, 0x7bef);
                }
            }
        }
        let shade_table: Vec<u16> = (0..=u16::MAX).map(|value| value >> 1).collect();
        let intensity_table: Vec<u16> = (0..=u16::MAX).map(|value| value >> 2).collect();
        shadow_rect(
            &mut shaded,
            layout,
            0,
            0,
            1,
            1,
            full_clip(layout),
            &shade_table,
        )
        .unwrap();
        shadow_rect(
            &mut intensity,
            layout,
            0,
            0,
            1,
            1,
            full_clip(layout),
            &intensity_table,
        )
        .unwrap();
        assert_eq!(get_rgb565(&shaded, layout, 1, 1), 0x7bef >> 1);
        assert_eq!(get_rgb565(&intensity, layout, 1, 1), 0x7bef >> 2);
    }

    #[test]
    fn image_shadow_applies_shared_corner_twice() {
        let layout = rgb565(12, 12, 24);
        let mut destination = vec![0; 12 * 24];
        let table = increment_table();
        shadow_image(
            &mut destination,
            layout,
            1,
            1,
            4,
            4,
            full_clip(layout),
            &table,
        )
        .unwrap();

        assert_eq!(get_rgb565(&destination, layout, 5, 5), 2);
        assert_eq!(get_rgb565(&destination, layout, 4, 5), 1);
        assert_eq!(get_rgb565(&destination, layout, 5, 4), 1);
        assert_eq!(get_rgb565(&destination, layout, 8, 5), 1);
        assert_eq!(get_rgb565(&destination, layout, 5, 8), 1);
        assert_eq!(get_rgb565(&destination, layout, 4, 4), 0);
    }

    #[test]
    fn image_shadow_ignores_narrow_strips_and_rejects_overflow_atomically() {
        let layout = rgb565(4, 4, 8);
        let table = increment_table();
        let original = vec![0; 32];
        let mut destination = original.clone();
        shadow_image(
            &mut destination,
            layout,
            0,
            0,
            1,
            1,
            full_clip(layout),
            &table,
        )
        .unwrap();
        assert_eq!(destination, original);

        assert_eq!(
            shadow_image(
                &mut destination,
                layout,
                i32::MAX - 2,
                0,
                1,
                1,
                full_clip(layout),
                &table,
            ),
            Err(SurfaceError::InvalidGeometry)
        );
        assert_eq!(destination, original);
    }

    #[test]
    fn indexed_step_two_rounds_down_and_keeps_padding() {
        let source_layout = indexed(5, 5, 7);
        let mut source = vec![0xee; 35];
        for y in 0..5 {
            for x in 0..5 {
                set_indexed(&mut source, source_layout, x, y, (y * 5 + x) as u8);
            }
        }
        let source_before = source.clone();
        let destination_layout = rgb565(4, 4, 10);
        let mut destination = vec![0xa5; 40];
        for y in 0..4 {
            for x in 0..4 {
                set_rgb565(&mut destination, destination_layout, x, y, 0x7777);
            }
        }
        let colors = palette();

        blit_indexed(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(0, 0, 5, 5),
            1,
            1,
            2,
            &colors,
        )
        .unwrap();

        assert_eq!(get_rgb565(&destination, destination_layout, 1, 1), 0x4000);
        assert_eq!(get_rgb565(&destination, destination_layout, 2, 1), 0x4002);
        assert_eq!(get_rgb565(&destination, destination_layout, 1, 2), 0x400a);
        assert_eq!(get_rgb565(&destination, destination_layout, 2, 2), 0x400c);
        assert_eq!(get_rgb565(&destination, destination_layout, 3, 3), 0x7777);
        for y in 0..4 {
            assert_eq!(&destination[y * 10 + 8..y * 10 + 10], &[0xa5, 0xa5]);
        }
        assert_eq!(source, source_before);
    }

    #[test]
    fn indexed_step_one_uses_the_complete_subrectangle() {
        let source_layout = indexed(4, 3, 4);
        let source: Vec<u8> = (0..12).collect();
        let destination_layout = rgb565(3, 2, 6);
        let mut destination = vec![0; 12];
        let colors = palette();
        blit_indexed(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(1, 1, 4, 3),
            0,
            0,
            1,
            &colors,
        )
        .unwrap();
        let mut actual = Vec::new();
        for y in 0..2 {
            for x in 0..3 {
                actual.push(get_rgb565(&destination, destination_layout, x, y));
            }
        }
        assert_eq!(actual, vec![0x4005, 0x4006, 0x4007, 0x4009, 0x400a, 0x400b]);
    }

    #[test]
    fn indexed_zero_result_is_a_success() {
        let source_layout = indexed(1, 2, 1);
        let destination_layout = rgb565(1, 1, 2);
        let source = [1, 2];
        let mut destination = [0x5a; 2];
        blit_indexed(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(0, 0, 1, 2),
            0,
            0,
            2,
            &palette(),
        )
        .unwrap();
        assert_eq!(destination, [0x5a; 2]);
    }

    #[test]
    fn indexed_rejections_are_atomic() {
        let source_layout = indexed(2, 2, 2);
        let destination_layout = rgb565(2, 2, 4);
        let source = [0, 1, 2, 3];
        let colors = palette();
        let original = vec![0x5a; 8];

        let cases = [
            (
                destination_layout,
                source_layout,
                Rect::new(0, 0, 2, 2),
                0,
                0,
                3,
                colors.as_slice(),
                SurfaceError::InvalidStep,
            ),
            (
                destination_layout,
                source_layout,
                Rect::new(-1, 0, 2, 2),
                0,
                0,
                1,
                colors.as_slice(),
                SurfaceError::InvalidGeometry,
            ),
            (
                destination_layout,
                source_layout,
                Rect::new(0, 0, 2, 2),
                -1,
                0,
                1,
                colors.as_slice(),
                SurfaceError::InvalidGeometry,
            ),
            (
                destination_layout,
                source_layout,
                Rect::new(0, 0, 2, 2),
                1,
                0,
                1,
                colors.as_slice(),
                SurfaceError::InvalidGeometry,
            ),
            (
                destination_layout,
                source_layout,
                Rect::new(0, 0, 2, 2),
                0,
                0,
                1,
                &colors[..255],
                SurfaceError::MissingPalette,
            ),
        ];
        for (dst_layout, src_layout, rect, x, y, step, colors, expected) in cases {
            let mut destination = original.clone();
            assert_eq!(
                blit_indexed(
                    &mut destination,
                    dst_layout,
                    &source,
                    src_layout,
                    rect,
                    x,
                    y,
                    step,
                    colors,
                ),
                Err(expected)
            );
            assert_eq!(destination, original);
        }

        let odd_pitch = rgb565(2, 1, 5);
        let mut destination = vec![0x5a; 5];
        assert_eq!(
            blit_indexed(
                &mut destination,
                odd_pitch,
                &source,
                source_layout,
                Rect::new(0, 0, 2, 1),
                0,
                0,
                1,
                &colors,
            ),
            Err(SurfaceError::InvalidLayout)
        );
        assert_eq!(destination, vec![0x5a; 5]);
    }

    #[test]
    fn exact_capacities_and_maximum_dimension_are_accepted() {
        let source_layout = indexed(MAX_SURFACE_DIMENSION, 1, MAX_SURFACE_DIMENSION);
        let mut source = vec![0; MAX_SURFACE_DIMENSION as usize];
        source[MAX_SURFACE_DIMENSION as usize - 1] = 9;
        let destination_layout = rgb565(1, 1, 2);
        let mut destination = [0; 2];
        let colors = palette();
        blit_indexed(
            &mut destination,
            destination_layout,
            &source,
            source_layout,
            Rect::new(65_534, 0, 65_535, 1),
            0,
            0,
            1,
            &colors,
        )
        .unwrap();
        assert_eq!(u16::from_ne_bytes(destination), 0x4009);

        let too_wide = indexed(MAX_SURFACE_DIMENSION + 1, 1, MAX_SURFACE_DIMENSION + 1);
        let mut unchanged = [0x5a; 2];
        assert_eq!(
            blit_indexed(
                &mut unchanged,
                destination_layout,
                &source,
                too_wide,
                Rect::new(0, 0, 1, 1),
                0,
                0,
                1,
                &colors,
            ),
            Err(SurfaceError::InvalidLayout)
        );
        assert_eq!(unchanged, [0x5a; 2]);
    }
}
