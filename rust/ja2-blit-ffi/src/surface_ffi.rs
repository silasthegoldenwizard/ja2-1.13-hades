use crate::surface::{self, PixelFormat, Rect, SurfaceError, SurfaceLayout};
use std::mem::{align_of, size_of};
use std::ops::Range;
use std::slice;

pub const JA2_SURFACE_FORMAT_INDEXED8: u32 = 1;
pub const JA2_SURFACE_FORMAT_RGB565: u32 = 2;

pub const JA2_SURFACE_OPTION_CLIP: u32 = 1;
pub const JA2_SURFACE_OPTION_COLOR_KEY: u32 = 2;

pub const JA2_SURFACE_STATUS_OK: i32 = 0;
pub const JA2_SURFACE_STATUS_INVALID_VALUE: i32 = 1;
pub const JA2_SURFACE_STATUS_INVALID_LAYOUT: i32 = 2;
pub const JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT: i32 = 3;
pub const JA2_SURFACE_STATUS_MISSING_TABLE: i32 = 4;
pub const JA2_SURFACE_STATUS_OVERLAP: i32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2SurfaceLayout {
    pub bytes: usize,
    pub pitch_bytes: u32,
    pub width: u32,
    pub height: u32,
    pub format: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2SurfaceRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl From<Ja2SurfaceRect> for Rect {
    fn from(value: Ja2SurfaceRect) -> Self {
        Self::new(value.left, value.top, value.right, value.bottom)
    }
}

fn layout(value: Ja2SurfaceLayout) -> Result<SurfaceLayout, i32> {
    let format = match value.format {
        JA2_SURFACE_FORMAT_INDEXED8 => PixelFormat::Indexed8,
        JA2_SURFACE_FORMAT_RGB565 => PixelFormat::Rgb565,
        _ => return Err(JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT),
    };
    Ok(SurfaceLayout {
        width: value.width,
        height: value.height,
        pitch_bytes: value.pitch_bytes,
        format,
    })
}

fn byte_span<T>(pointer: *const T, elements: usize) -> Option<Range<usize>> {
    if pointer.is_null() || pointer.addr() % align_of::<T>() != 0 {
        return None;
    }
    let bytes = elements.checked_mul(size_of::<T>())?;
    if bytes > isize::MAX as usize {
        return None;
    }
    let start = pointer.addr();
    Some(start..start.checked_add(bytes)?)
}

fn checked_surface(
    pointer: *const u8,
    value: Ja2SurfaceLayout,
) -> Result<(SurfaceLayout, usize, Range<usize>), i32> {
    let layout = layout(value)?;
    if pointer.is_null()
        || value.width == 0
        || value.height == 0
        || value.width > surface::MAX_SURFACE_DIMENSION
        || value.height > surface::MAX_SURFACE_DIMENSION
        || byte_span(pointer, value.bytes).is_none()
    {
        return Err(JA2_SURFACE_STATUS_INVALID_LAYOUT);
    }
    let bytes_per_pixel = match layout.format {
        PixelFormat::Indexed8 => 1usize,
        PixelFormat::Rgb565 => 2usize,
    };
    let row_bytes = value
        .width
        .try_into()
        .ok()
        .and_then(|width: usize| width.checked_mul(bytes_per_pixel))
        .ok_or(JA2_SURFACE_STATUS_INVALID_LAYOUT)?;
    let pitch =
        usize::try_from(value.pitch_bytes).map_err(|_| JA2_SURFACE_STATUS_INVALID_LAYOUT)?;
    if pitch < row_bytes {
        return Err(JA2_SURFACE_STATUS_INVALID_LAYOUT);
    }
    let required = usize::try_from(value.height - 1)
        .ok()
        .and_then(|rows| rows.checked_mul(pitch))
        .and_then(|offset| offset.checked_add(row_bytes))
        .filter(|required| *required <= value.bytes)
        .ok_or(JA2_SURFACE_STATUS_INVALID_LAYOUT)?;
    let span = byte_span(pointer, required).ok_or(JA2_SURFACE_STATUS_INVALID_LAYOUT)?;
    Ok((layout, required, span))
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    !left.is_empty() && !right.is_empty() && left.start < right.end && right.start < left.end
}

fn map_error(error: SurfaceError) -> i32 {
    match error {
        SurfaceError::InvalidLayout => JA2_SURFACE_STATUS_INVALID_LAYOUT,
        SurfaceError::InvalidImage
        | SurfaceError::InvalidGeometry
        | SurfaceError::InvalidColor
        | SurfaceError::InvalidStep => JA2_SURFACE_STATUS_INVALID_VALUE,
        SurfaceError::UnsupportedFormats => JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT,
        SurfaceError::MissingPalette | SurfaceError::InvalidTable => {
            JA2_SURFACE_STATUS_MISSING_TABLE
        }
    }
}

fn result_status(result: Result<(), SurfaceError>) -> i32 {
    result.map_or_else(map_error, |()| JA2_SURFACE_STATUS_OK)
}

fn optional_clip(options: u32, clip: Ja2SurfaceRect) -> Option<Rect> {
    (options & JA2_SURFACE_OPTION_CLIP != 0).then(|| clip.into())
}

fn palette_required(source: SurfaceLayout, destination: SurfaceLayout) -> bool {
    source.format == PixelFormat::Indexed8 && destination.format == PixelFormat::Rgb565
}

fn table_span(pointer: *const u16, words: usize, required: usize) -> Result<Range<usize>, i32> {
    if words < required {
        return Err(JA2_SURFACE_STATUS_MISSING_TABLE);
    }
    byte_span(pointer, required).ok_or(JA2_SURFACE_STATUS_MISSING_TABLE)
}

/// # Safety
/// A non-null `destination` must denote one allocation of
/// `destination_layout.bytes` initialized bytes. Its required surface prefix
/// must be writable and exclusively accessible for the duration of the call.
/// The pointer is not retained. Null is rejected before a slice is formed.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_surface_fill(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    rect: Ja2SurfaceRect,
    clip: Ja2SurfaceRect,
    options: u32,
    color: u16,
) -> i32 {
    if options & !JA2_SURFACE_OPTION_CLIP != 0 {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }
    let (layout, destination_bytes, _) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    // SAFETY: the caller provides the live allocation; numeric range and
    // maximum Rust slice length were checked above.
    let destination = unsafe { slice::from_raw_parts_mut(destination, destination_bytes) };
    result_status(surface::fill(
        destination,
        layout,
        rect.into(),
        optional_clip(options, clip),
        color,
    ))
}

/// # Safety
/// The two surface pointers and a palette used by the selected format
/// conversion must denote initialized allocations of their declared lengths.
/// The required destination prefix is writable and exclusively accessible for
/// the duration of the call. No borrowed ranges may overlap, and none is
/// accessed concurrently or retained. Null pointers are rejected before any
/// slice is formed unless the corresponding optional palette is unused.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ja2_blt_surface_copy(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    source: *const u8,
    source_layout: Ja2SurfaceLayout,
    source_rect: Ja2SurfaceRect,
    destination_x: i32,
    destination_y: i32,
    clip: Ja2SurfaceRect,
    options: u32,
    color_key: u16,
    palette: *const u16,
    palette_words: usize,
) -> i32 {
    if options & !(JA2_SURFACE_OPTION_CLIP | JA2_SURFACE_OPTION_COLOR_KEY) != 0 {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }
    let (destination_surface, destination_bytes, destination_span) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    let (source_surface, source_bytes, source_span) = match checked_surface(source, source_layout) {
        Ok(value) => value,
        Err(status) => return status,
    };
    if options & JA2_SURFACE_OPTION_COLOR_KEY != 0
        && source_surface.format == PixelFormat::Indexed8
        && color_key > u16::from(u8::MAX)
    {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }
    if overlaps(&destination_span, &source_span) {
        return JA2_SURFACE_STATUS_OVERLAP;
    }
    let palette_span = if palette_required(source_surface, destination_surface) {
        let span = match table_span(palette, palette_words, 256) {
            Ok(value) => value,
            Err(status) => return status,
        };
        if overlaps(&destination_span, &span) || overlaps(&source_span, &span) {
            return JA2_SURFACE_STATUS_OVERLAP;
        }
        Some(span)
    } else {
        None
    };

    // SAFETY: the caller provides live allocations. All numeric spans were
    // checked and the writable range is disjoint from every borrowed input.
    let (destination, source, palette) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_bytes),
            slice::from_raw_parts(source, source_bytes),
            palette_span.map(|_| slice::from_raw_parts(palette, 256)),
        )
    };
    result_status(surface::copy(
        destination,
        destination_surface,
        source,
        source_surface,
        source_rect.into(),
        destination_x,
        destination_y,
        optional_clip(options, clip),
        (options & JA2_SURFACE_OPTION_COLOR_KEY != 0).then_some(color_key),
        palette,
    ))
}

/// # Safety
/// The pointer, capacity, initialization, exclusivity and lifetime contracts
/// are the same as for [`ja2_blt_surface_copy`].
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ja2_blt_surface_scale(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    source: *const u8,
    source_layout: Ja2SurfaceLayout,
    source_rect: Ja2SurfaceRect,
    destination_rect: Ja2SurfaceRect,
    clip: Ja2SurfaceRect,
    options: u32,
    color_key: u16,
    palette: *const u16,
    palette_words: usize,
) -> i32 {
    if options & !(JA2_SURFACE_OPTION_CLIP | JA2_SURFACE_OPTION_COLOR_KEY) != 0 {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }
    let (destination_surface, destination_bytes, destination_span) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    let (source_surface, source_bytes, source_span) = match checked_surface(source, source_layout) {
        Ok(value) => value,
        Err(status) => return status,
    };
    if options & JA2_SURFACE_OPTION_COLOR_KEY != 0
        && source_surface.format == PixelFormat::Indexed8
        && color_key > u16::from(u8::MAX)
    {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }
    if overlaps(&destination_span, &source_span) {
        return JA2_SURFACE_STATUS_OVERLAP;
    }
    let palette_span = if palette_required(source_surface, destination_surface) {
        let span = match table_span(palette, palette_words, 256) {
            Ok(value) => value,
            Err(status) => return status,
        };
        if overlaps(&destination_span, &span) || overlaps(&source_span, &span) {
            return JA2_SURFACE_STATUS_OVERLAP;
        }
        Some(span)
    } else {
        None
    };

    // SAFETY: the caller provides live allocations. All numeric spans were
    // checked and the writable range is disjoint from every borrowed input.
    let (destination, source, palette) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_bytes),
            slice::from_raw_parts(source, source_bytes),
            palette_span.map(|_| slice::from_raw_parts(palette, 256)),
        )
    };
    result_status(surface::scale(
        destination,
        destination_surface,
        source,
        source_surface,
        source_rect.into(),
        destination_rect.into(),
        optional_clip(options, clip),
        (options & JA2_SURFACE_OPTION_COLOR_KEY != 0).then_some(color_key),
        palette,
    ))
}

/// # Safety
/// `destination` is a writable initialized allocation of
/// `destination_layout.bytes`; `table` is an initialized allocation of
/// `table_words` words. The required destination prefix is exclusively
/// accessible for the duration of the call. The ranges must be disjoint and
/// are not retained. Null pointers are rejected before slices are formed.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ja2_blt_surface_shadow_rect(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    rect: Ja2SurfaceRect,
    clip: Ja2SurfaceRect,
    table: *const u16,
    table_words: usize,
) -> i32 {
    let (layout, destination_bytes, destination_span) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    let table_span = match table_span(table, table_words, 65_536) {
        Ok(value) => value,
        Err(status) => return status,
    };
    if overlaps(&destination_span, &table_span) {
        return JA2_SURFACE_STATUS_OVERLAP;
    }
    // SAFETY: the two live allocations are disjoint and their numeric spans
    // and maximum slice lengths were checked above.
    let (destination, table) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_bytes),
            slice::from_raw_parts(table, 65_536),
        )
    };
    result_status(surface::shadow_rect(
        destination,
        layout,
        rect.left,
        rect.top,
        rect.right,
        rect.bottom,
        clip.into(),
        table,
    ))
}

/// # Safety
/// The pointer, capacity, initialization, exclusivity and lifetime contracts
/// are the same as for [`ja2_blt_surface_shadow_rect`].
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ja2_blt_surface_shadow_image(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    x: i32,
    y: i32,
    image_width: u32,
    image_height: u32,
    clip: Ja2SurfaceRect,
    table: *const u16,
    table_words: usize,
) -> i32 {
    let (layout, destination_bytes, destination_span) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    let table_span = match table_span(table, table_words, 65_536) {
        Ok(value) => value,
        Err(status) => return status,
    };
    if overlaps(&destination_span, &table_span) {
        return JA2_SURFACE_STATUS_OVERLAP;
    }
    // SAFETY: the two live allocations are disjoint and their numeric spans
    // and maximum slice lengths were checked above.
    let (destination, table) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_bytes),
            slice::from_raw_parts(table, 65_536),
        )
    };
    result_status(surface::shadow_image(
        destination,
        layout,
        x,
        y,
        image_width,
        image_height,
        clip.into(),
        table,
    ))
}

/// # Safety
/// The surface pointers and palette must denote initialized allocations of
/// their declared lengths. The required destination prefix is writable and
/// exclusively accessible for the duration of the call. The borrowed ranges
/// must be disjoint, and none is accessed concurrently or retained. Null
/// pointers are rejected before slices are formed.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ja2_blt_surface_indexed(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    source: *const u8,
    source_layout: Ja2SurfaceLayout,
    source_rect: Ja2SurfaceRect,
    destination_x: i32,
    destination_y: i32,
    step: u32,
    palette: *const u16,
    palette_words: usize,
) -> i32 {
    let (destination_surface, destination_bytes, destination_span) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    let (source_surface, source_bytes, source_span) = match checked_surface(source, source_layout) {
        Ok(value) => value,
        Err(status) => return status,
    };
    let palette_span = match table_span(palette, palette_words, 256) {
        Ok(value) => value,
        Err(status) => return status,
    };
    if overlaps(&destination_span, &source_span)
        || overlaps(&destination_span, &palette_span)
        || overlaps(&source_span, &palette_span)
    {
        return JA2_SURFACE_STATUS_OVERLAP;
    }
    // SAFETY: all three live allocations are disjoint and their numeric spans
    // and maximum slice lengths were checked above.
    let (destination, source, palette) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_bytes),
            slice::from_raw_parts(source, source_bytes),
            slice::from_raw_parts(palette, 256),
        )
    };
    result_status(surface::blit_indexed(
        destination,
        destination_surface,
        source,
        source_surface,
        source_rect.into(),
        destination_x,
        destination_y,
        step,
        palette,
    ))
}

pub const JA2_SURFACE_IMAGE_INDEXED8: u32 = 1;
pub const JA2_SURFACE_IMAGE_RGB565: u32 = 2;
pub const JA2_SURFACE_IMAGE_ETRLE8: u32 = 3;
pub const JA2_SURFACE_IMAGE_TGA555: u32 = 4;
pub const JA2_SURFACE_IMAGE_BGR: u32 = 5;
pub const JA2_SURFACE_IMAGE_BGRX: u32 = 6;
pub const JA2_SURFACE_IMAGE_RGB: u32 = 7;
pub const JA2_SURFACE_IMAGE_RGBA: u32 = 8;

/// Convert exactly one image frame, preserving transparent pixels and padding.
///
/// # Safety
/// Non-null buffers must remain live in single allocations of the stated
/// lengths. The destination prefix through the last pixel must be initialized,
/// writable and exclusively available. The source and the 256 native u16
/// palette words for indexed-to-RGB565 conversion must be initialized and
/// stable. Other conversions take a null palette with zero words. Overlapping
/// spans are rejected before creating references. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_surface_image(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    source: *const u8,
    source_bytes: usize,
    kind: u32,
    palette: *const u16,
    palette_words: usize,
) -> i32 {
    use surface::image::ImageFormat;

    let format = match kind {
        JA2_SURFACE_IMAGE_INDEXED8 => ImageFormat::Indexed8,
        JA2_SURFACE_IMAGE_RGB565 => ImageFormat::Rgb565,
        JA2_SURFACE_IMAGE_ETRLE8 => ImageFormat::Etrle8,
        JA2_SURFACE_IMAGE_TGA555 => ImageFormat::Tga555,
        JA2_SURFACE_IMAGE_BGR => ImageFormat::Bgr,
        JA2_SURFACE_IMAGE_BGRX => ImageFormat::Bgrx,
        JA2_SURFACE_IMAGE_RGB => ImageFormat::Rgb,
        JA2_SURFACE_IMAGE_RGBA => ImageFormat::Rgba,
        _ => return JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT,
    };
    let (layout, required, output) = match checked_surface(destination, destination_layout) {
        Ok(value) => value,
        Err(status) => return status,
    };
    let Some(input) = byte_span(source, source_bytes) else {
        return JA2_SURFACE_STATUS_INVALID_LAYOUT;
    };
    if overlaps(&output, &input) {
        return JA2_SURFACE_STATUS_OVERLAP;
    }
    let use_palette = format.indexed() && layout.format == PixelFormat::Rgb565;
    if use_palette {
        if palette_words != 256 {
            return JA2_SURFACE_STATUS_MISSING_TABLE;
        }
        let Some(table) = byte_span(palette, palette_words) else {
            return JA2_SURFACE_STATUS_MISSING_TABLE;
        };
        if overlaps(&output, &table) || overlaps(&input, &table) {
            return JA2_SURFACE_STATUS_OVERLAP;
        }
    } else if !palette.is_null() || palette_words != 0 {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }

    // SAFETY: the live allocations are provided by the caller. Their accessed
    // spans are aligned, representable and disjoint, including row gaps.
    let (destination, source, palette) = unsafe {
        (
            slice::from_raw_parts_mut(destination, required),
            slice::from_raw_parts(source, source_bytes),
            use_palette.then(|| slice::from_raw_parts(palette, palette_words)),
        )
    };
    result_status(surface::image::convert(
        destination,
        layout,
        source,
        format,
        palette,
    ))
}

/// Blit one decoded SMK frame. Failure leaves the entire destination intact.
///
/// # Safety
/// Each non-null pointer with a numerically valid declared span must point to
/// initialized storage for its declared length in a single live allocation.
/// Lengths are `destination_layout.bytes` bytes, `source_bytes` bytes, and
/// `palette_words` `u16` elements, respectively. The required destination
/// prefix must be writable and exclusively accessible during the call. No
/// borrowed input may be mutated concurrently. The palette must be aligned.
/// Null pointers, invalid spans and any overlap between the three required
/// prefixes are rejected before slices are formed. No pointer is retained.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn ja2_blt_surface_smk(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    source: *const u8,
    source_bytes: usize,
    source_width: u32,
    source_height: u32,
    left: u32,
    top: u32,
    screen_width: u32,
    screen_height: u32,
    palette: *const u16,
    palette_words: usize,
) -> i32 {
    let (destination_surface, destination_bytes, destination_span) =
        match checked_surface(destination.cast_const(), destination_layout) {
            Ok(value) => value,
            Err(status) => return status,
        };
    if destination_surface.format != PixelFormat::Rgb565 {
        return JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT;
    }

    let source_len = match surface::smk_source_len(source_width, source_height) {
        Ok(len) => len,
        Err(error) => return map_error(error),
    };
    if source_len > source_bytes || byte_span(source, source_bytes).is_none() {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    }
    let Some(source_span) = byte_span(source, source_len) else {
        return JA2_SURFACE_STATUS_INVALID_VALUE;
    };

    if byte_span(palette, palette_words).is_none() {
        return JA2_SURFACE_STATUS_MISSING_TABLE;
    }
    let palette_span = match table_span(palette, palette_words, 256) {
        Ok(span) => span,
        Err(status) => return status,
    };

    if overlaps(&destination_span, &source_span)
        || overlaps(&destination_span, &palette_span)
        || overlaps(&source_span, &palette_span)
    {
        return JA2_SURFACE_STATUS_OVERLAP;
    }

    // SAFETY: The checked prefixes are disjoint and fit their declared spans.
    // The caller guarantees initialization, allocation validity, and access.
    let (destination, source, palette) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_bytes),
            slice::from_raw_parts(source, source_len),
            slice::from_raw_parts(palette, 256),
        )
    };
    result_status(surface::blit_smk(
        destination,
        destination_surface,
        source,
        source_width,
        source_height,
        left,
        top,
        screen_width,
        screen_height,
        palette,
    ))
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2MovieCopy {
    pub status: i32,
    pub width: u32,
    pub height: u32,
}

/// Copies a clipped RGB565 movie frame into a destination surface.
///
/// # Safety
///
/// If the arguments pass the layout, format, and overlap checks, each pointer
/// must provide provenance and access to its required prefix within a single
/// live allocation. The required prefix is `(height - 1) * pitch_bytes +
/// width * 2` bytes, including any padding between rows. Both prefixes must
/// be initialized, and the destination prefix must be writable. For the
/// duration of the call, no other access may read or write the destination
/// prefix, and no other access may modify the source prefix. Bytes beyond
/// the required prefixes are not accessed. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_surface_movie(
    destination: *mut u8,
    destination_layout: Ja2SurfaceLayout,
    source: *const u8,
    source_layout: Ja2SurfaceLayout,
    left: u32,
    top: u32,
) -> Ja2MovieCopy {
    const REJECTED: Ja2MovieCopy = Ja2MovieCopy {
        status: JA2_SURFACE_STATUS_INVALID_LAYOUT,
        width: 0,
        height: 0,
    };

    let destination_checked = checked_surface(destination.cast_const(), destination_layout);
    let source_checked = checked_surface(source, source_layout);
    let (
        (destination_layout, destination_required, destination_span),
        (source_layout, source_required, source_span),
    ) = match (destination_checked, source_checked) {
        (Ok(destination), Ok(source)) => (destination, source),
        (Err(status), _) | (_, Err(status)) => return Ja2MovieCopy { status, ..REJECTED },
    };

    if destination_layout.format != PixelFormat::Rgb565
        || source_layout.format != PixelFormat::Rgb565
    {
        return Ja2MovieCopy {
            status: map_error(SurfaceError::UnsupportedFormats),
            ..REJECTED
        };
    }

    if overlaps(&destination_span, &source_span) {
        return Ja2MovieCopy {
            status: JA2_SURFACE_STATUS_OVERLAP,
            ..REJECTED
        };
    }

    // SAFETY: The checks establish non-null pointers, bounded lengths, and
    // disjoint required prefixes. The caller guarantees allocation validity,
    // initialization, and the access permissions for these prefixes.
    let (destination, source) = unsafe {
        (
            slice::from_raw_parts_mut(destination, destination_required),
            slice::from_raw_parts(source, source_required),
        )
    };

    match surface::blit_movie(
        destination,
        destination_layout,
        source,
        source_layout,
        left,
        top,
    ) {
        Ok((width, height)) => Ja2MovieCopy {
            status: JA2_SURFACE_STATUS_OK,
            width,
            height,
        },
        Err(error) => Ja2MovieCopy {
            status: map_error(error),
            ..REJECTED
        },
    }
}

#[cfg(test)]
mod movie_tests {
    use super::{
        ja2_blt_surface_movie, Ja2MovieCopy, Ja2SurfaceLayout, JA2_SURFACE_FORMAT_INDEXED8,
        JA2_SURFACE_FORMAT_RGB565, JA2_SURFACE_STATUS_INVALID_LAYOUT, JA2_SURFACE_STATUS_OK,
        JA2_SURFACE_STATUS_OVERLAP, JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT,
    };

    fn outcome(result: Ja2MovieCopy) -> (i32, u32, u32) {
        (result.status, result.width, result.height)
    }

    const RGB_2X2: Ja2SurfaceLayout = Ja2SurfaceLayout {
        bytes: 8,
        pitch_bytes: 4,
        width: 2,
        height: 2,
        format: JA2_SURFACE_FORMAT_RGB565,
    };

    #[test]
    fn copies_clipped_rows_without_touching_padding_or_tail() {
        // Rechts und unten abschneiden und die unterschiedlichen Zeilenabstände beachten.
        let source = [
            1, 2, 3, 4, 5, 6, 90, 7, 8, 9, 10, 11, 12, 91, 13, 14, 15, 16, 17, 18,
        ];
        let mut destination = [0xee; 24];
        let source_layout = Ja2SurfaceLayout {
            bytes: source.len(),
            pitch_bytes: 7,
            width: 3,
            height: 3,
            format: JA2_SURFACE_FORMAT_RGB565,
        };
        let destination_layout = Ja2SurfaceLayout {
            bytes: destination.len(),
            pitch_bytes: 8,
            ..source_layout
        };

        // SAFETY: Both prefixes are initialized and backed by separate arrays.
        let result = unsafe {
            ja2_blt_surface_movie(
                destination.as_mut_ptr(),
                destination_layout,
                source.as_ptr(),
                source_layout,
                1,
                1,
            )
        };
        assert_eq!(outcome(result), (JA2_SURFACE_STATUS_OK, 2, 2));
        let mut expected = [0xee; 24];
        expected[10..14].copy_from_slice(&[1, 2, 3, 4]);
        expected[18..22].copy_from_slice(&[7, 8, 9, 10]);
        assert_eq!(destination, expected);
    }

    #[test]
    fn clips_unsigned_axes_independently() {
        // Ein Überlauf bei Addition oder eine Vorzeichenumwandlung wäre hier sichtbar.
        let source = [0x13; 8];
        let mut destination = [0x42; 8];
        for (left, top, width, height) in [
            (2, 0, 0, 2),
            (0, 2, 2, 0),
            (u32::MAX, 1, 0, 1),
            (1, u32::MAX, 1, 0),
            (u32::MAX, u32::MAX, 0, 0),
        ] {
            // SAFETY: Both prefixes are initialized and backed by separate arrays.
            let result = unsafe {
                ja2_blt_surface_movie(
                    destination.as_mut_ptr(),
                    RGB_2X2,
                    source.as_ptr(),
                    RGB_2X2,
                    left,
                    top,
                )
            };
            assert_eq!(outcome(result), (JA2_SURFACE_STATUS_OK, width, height));
        }
        assert_eq!(destination, [0x42; 8]);
    }

    #[test]
    fn rejects_short_prefixes_before_copying_any_row() {
        // Auch bei Clipping muss die zweite Zeile vollständig in den Puffer passen.
        let source = [0x13; 8];
        let mut destination = [0x42; 8];
        let short = Ja2SurfaceLayout {
            bytes: 7,
            ..RGB_2X2
        };
        for (destination_layout, source_layout) in [(short, RGB_2X2), (RGB_2X2, short)] {
            for left in [0, u32::MAX] {
                // SAFETY: Both arrays back the declared sizes. The short layout is rejected.
                let result = unsafe {
                    ja2_blt_surface_movie(
                        destination.as_mut_ptr(),
                        destination_layout,
                        source.as_ptr(),
                        source_layout,
                        left,
                        0,
                    )
                };
                assert_eq!(outcome(result), (JA2_SURFACE_STATUS_INVALID_LAYOUT, 0, 0));
            }
        }
        assert_eq!(destination, [0x42; 8]);
    }

    #[test]
    fn rejects_indexed_surfaces_with_format_status() {
        // Das Indexed8-Layout ist gültig, das Format für Filme aber nicht.
        let source = [0x13; 8];
        let mut destination = [0x42; 8];
        let indexed = Ja2SurfaceLayout {
            format: JA2_SURFACE_FORMAT_INDEXED8,
            ..RGB_2X2
        };
        for (destination_layout, source_layout) in
            [(indexed, RGB_2X2), (RGB_2X2, indexed), (indexed, indexed)]
        {
            // SAFETY: Both arrays are initialized and back all declared sizes.
            let result = unsafe {
                ja2_blt_surface_movie(
                    destination.as_mut_ptr(),
                    destination_layout,
                    source.as_ptr(),
                    source_layout,
                    u32::MAX,
                    0,
                )
            };
            assert_eq!(
                outcome(result),
                (JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT, 0, 0)
            );
        }
        assert_eq!(destination, [0x42; 8]);
    }

    #[test]
    fn rejects_null_on_either_side() {
        // Ein Nullzeiger bleibt auch bei vollständig abgeschnittenem Bild ungültig.
        let source = [0x13; 8];
        let mut destination = [0x42; 8];
        for (destination_pointer, source_pointer) in [
            (std::ptr::null_mut(), source.as_ptr()),
            (destination.as_mut_ptr(), std::ptr::null()),
        ] {
            // SAFETY: The null pointer is rejected before slice creation. The other pointer is valid.
            let result = unsafe {
                ja2_blt_surface_movie(
                    destination_pointer,
                    RGB_2X2,
                    source_pointer,
                    RGB_2X2,
                    0,
                    u32::MAX,
                )
            };
            assert_eq!(outcome(result), (JA2_SURFACE_STATUS_INVALID_LAYOUT, 0, 0));
        }
        assert_eq!(destination, [0x42; 8]);
    }

    #[test]
    fn rejects_exact_and_partial_prefix_aliases() {
        // Auch zwei gemeinsame Bytes oder ein vollständig abgeschnittenes Bild zählen.
        let mut buffer = [0x42; 16];
        let pointer = buffer.as_mut_ptr();
        for (offset, left) in [(0, 0), (6, 0), (6, u32::MAX)] {
            // SAFETY: Both ranges are backed by the array. Overlap is rejected
            // before either reference can be formed.
            let result = unsafe {
                ja2_blt_surface_movie(
                    pointer,
                    RGB_2X2,
                    pointer.wrapping_add(offset).cast_const(),
                    RGB_2X2,
                    left,
                    0,
                )
            };
            assert_eq!(outcome(result), (JA2_SURFACE_STATUS_OVERLAP, 0, 0));
        }
        assert_eq!(buffer, [0x42; 16]);
    }

    #[test]
    fn accepts_adjacent_prefixes_with_overlapping_declared_tails() {
        // Die Quelle beginnt direkt hinter dem benötigten Zielpräfix.
        let mut buffer = [0xee, 0xee, 0xee, 0xee, 1, 2, 3, 4, 5, 6, 7, 8];
        let layout = Ja2SurfaceLayout {
            height: 1,
            ..RGB_2X2
        };
        let pointer = buffer.as_mut_ptr();

        // SAFETY: Both declared spans fit the array. The initialized prefixes
        // are disjoint: destination bytes 0..4 and source bytes 4..8.
        let result = unsafe {
            ja2_blt_surface_movie(
                pointer,
                layout,
                pointer.wrapping_add(4).cast_const(),
                layout,
                0,
                0,
            )
        };
        assert_eq!(outcome(result), (JA2_SURFACE_STATUS_OK, 2, 1));
        assert_eq!(buffer, [1, 2, 3, 4, 1, 2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn accepts_unaligned_byte_pointers() {
        // Beide Startadressen sind absichtlich nicht auf zwei Bytes ausgerichtet.
        #[repr(align(2))]
        struct Aligned([u8; 10]);

        let source = Aligned([90, 1, 2, 3, 4, 5, 6, 7, 8, 91]);
        let mut destination = Aligned([0xee; 10]);
        // SAFETY: Bytes 1..9 of each array are valid, initialized, and disjoint.
        // Byte slices do not require two-byte alignment.
        let result = unsafe {
            ja2_blt_surface_movie(
                destination.0.as_mut_ptr().wrapping_add(1),
                RGB_2X2,
                source.0.as_ptr().wrapping_add(1),
                RGB_2X2,
                0,
                0,
            )
        };
        assert_eq!(outcome(result), (JA2_SURFACE_STATUS_OK, 2, 2));
        assert_eq!(destination.0, [0xee, 1, 2, 3, 4, 5, 6, 7, 8, 0xee]);
    }

    #[test]
    fn rejects_extreme_dimensions_and_invalid_pitches() {
        // Die angegebenen Puffergrößen bleiben echt, auch bei extremen Layoutwerten.
        let source = [0x13; 8];
        let mut destination = [0x42; 8];
        for layout in [
            Ja2SurfaceLayout {
                width: 0,
                ..RGB_2X2
            },
            Ja2SurfaceLayout {
                height: u32::MAX,
                ..RGB_2X2
            },
            Ja2SurfaceLayout {
                width: u32::MAX,
                ..RGB_2X2
            },
            Ja2SurfaceLayout {
                pitch_bytes: u32::MAX,
                ..RGB_2X2
            },
            Ja2SurfaceLayout {
                pitch_bytes: 3,
                ..RGB_2X2
            },
        ] {
            // SAFETY: Both declared sizes are backed by real arrays. The
            // malformed destination layout is rejected before slice creation.
            let result = unsafe {
                ja2_blt_surface_movie(
                    destination.as_mut_ptr(),
                    layout,
                    source.as_ptr(),
                    RGB_2X2,
                    0,
                    0,
                )
            };
            assert_eq!(outcome(result), (JA2_SURFACE_STATUS_INVALID_LAYOUT, 0, 0));
        }
        assert_eq!(destination, [0x42; 8]);
    }
}

#[cfg(test)]
mod smk_tests {
    use super::*;

    type SmkBlit = unsafe extern "C" fn(
        *mut u8,
        Ja2SurfaceLayout,
        *const u8,
        usize,
        u32,
        u32,
        u32,
        u32,
        u32,
        u32,
        *const u16,
        usize,
    ) -> i32;

    const BLIT: SmkBlit = ja2_blt_surface_smk;
    const LAYOUT: Ja2SurfaceLayout = Ja2SurfaceLayout {
        bytes: 30,
        pitch_bytes: 10,
        width: 3,
        height: 3,
        format: JA2_SURFACE_FORMAT_RGB565,
    };

    #[test]
    fn abi_clips_packed_input_and_preserves_padding() {
        let mut destination = [0xa5; 30];
        let source = [0, 1, 9, 2, 3, 9];
        let mut palette = [0xeeee; 256];
        palette[..4].copy_from_slice(&[0x1234, 0, 0xabcd, 0xffff]);

        // SAFETY: The declared buffers are initialized and disjoint.
        let status = unsafe {
            BLIT(
                destination.as_mut_ptr(),
                LAYOUT,
                source.as_ptr(),
                source.len(),
                3,
                2,
                1,
                1,
                3,
                u32::MAX,
                palette.as_ptr(),
                palette.len(),
            )
        };
        assert_eq!(status, JA2_SURFACE_STATUS_OK);

        let mut expected = [0xa5; 30];
        for (offset, word) in [
            (12, palette[0]),
            (14, palette[1]),
            (22, palette[2]),
            (24, palette[3]),
        ] {
            expected[offset..offset + 2].copy_from_slice(&word.to_ne_bytes());
        }
        assert_eq!(destination, expected);
    }

    #[test]
    fn abi_rejects_each_overlapping_pair_even_when_offscreen() {
        let mut destination = [0xa5; 30];
        let source = [0_u8];
        let palette = [0_u16; 256];
        let mut shared = [0x1234_u16; 256];
        let shared_words = shared.as_mut_ptr();
        let shared_bytes = shared_words.cast::<u8>();
        let destination_ptr = destination.as_mut_ptr();

        for (output, input, table) in [
            (shared_bytes, shared_bytes.cast_const(), palette.as_ptr()),
            (shared_bytes, source.as_ptr(), shared_words.cast_const()),
            (
                destination_ptr,
                shared_bytes.cast_const(),
                shared_words.cast_const(),
            ),
        ] {
            // SAFETY: All declared spans are backed by initialized storage;
            // the overlapping prefixes must be rejected without borrowing.
            let status = unsafe {
                BLIT(
                    output,
                    LAYOUT,
                    input,
                    1,
                    1,
                    1,
                    u32::MAX,
                    0,
                    3,
                    3,
                    table,
                    256,
                )
            };
            assert_eq!(status, JA2_SURFACE_STATUS_OVERLAP);
        }
        assert_eq!(destination, [0xa5; 30]);
        assert_eq!(shared, [0x1234; 256]);
    }

    #[test]
    fn abi_checks_coverage_format_and_destination_capacity() {
        let mut destination = [0xa5; 30];
        let source = [0; 4];
        let palette = [0; 256];
        let short = Ja2SurfaceLayout {
            bytes: 25,
            ..LAYOUT
        };

        for (layout, left, expected) in [
            (LAYOUT, u32::MAX, JA2_SURFACE_STATUS_OK),
            (LAYOUT, 2, JA2_SURFACE_STATUS_INVALID_VALUE),
            (short, 0, JA2_SURFACE_STATUS_INVALID_LAYOUT),
            (
                Ja2SurfaceLayout {
                    format: JA2_SURFACE_FORMAT_INDEXED8,
                    ..LAYOUT
                },
                0,
                JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT,
            ),
        ] {
            // SAFETY: Every declared length fits its initialized, disjoint buffer.
            let status = unsafe {
                BLIT(
                    destination.as_mut_ptr(),
                    layout,
                    source.as_ptr(),
                    source.len(),
                    2,
                    2,
                    left,
                    0,
                    u32::MAX,
                    3,
                    palette.as_ptr(),
                    palette.len(),
                )
            };
            assert_eq!(status, expected);
            assert_eq!(destination, [0xa5; 30]);
        }
    }

    #[test]
    fn abi_validates_full_frame_and_palette_even_when_offscreen() {
        let mut destination = [0xa5; 30];
        let source = [0; 4];
        let palette = [0; 256];
        for (input, bytes, width, height, table, words, expected) in [
            (
                source.as_ptr(),
                4,
                0,
                2,
                palette.as_ptr(),
                256,
                JA2_SURFACE_STATUS_INVALID_VALUE,
            ),
            (
                source.as_ptr(),
                4,
                2,
                0,
                palette.as_ptr(),
                256,
                JA2_SURFACE_STATUS_INVALID_VALUE,
            ),
            (
                source.as_ptr(),
                3,
                2,
                2,
                palette.as_ptr(),
                256,
                JA2_SURFACE_STATUS_INVALID_VALUE,
            ),
            (
                source.as_ptr(),
                4,
                u32::MAX,
                u32::MAX,
                palette.as_ptr(),
                256,
                JA2_SURFACE_STATUS_INVALID_VALUE,
            ),
            (
                std::ptr::null(),
                4,
                2,
                2,
                palette.as_ptr(),
                256,
                JA2_SURFACE_STATUS_INVALID_VALUE,
            ),
            (
                source.as_ptr(),
                4,
                2,
                2,
                std::ptr::null(),
                256,
                JA2_SURFACE_STATUS_MISSING_TABLE,
            ),
            (
                source.as_ptr(),
                4,
                2,
                2,
                palette.as_ptr(),
                255,
                JA2_SURFACE_STATUS_MISSING_TABLE,
            ),
        ] {
            // SAFETY: Non-null declared spans are initialized and disjoint.
            let status = unsafe {
                BLIT(
                    destination.as_mut_ptr(),
                    LAYOUT,
                    input,
                    bytes,
                    width,
                    height,
                    u32::MAX,
                    0,
                    3,
                    3,
                    table,
                    words,
                )
            };
            assert_eq!(status, expected);
            assert_eq!(destination, [0xa5; 30]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    fn indexed(bytes: usize, width: u32, height: u32, pitch_bytes: u32) -> Ja2SurfaceLayout {
        Ja2SurfaceLayout {
            bytes,
            pitch_bytes,
            width,
            height,
            format: JA2_SURFACE_FORMAT_INDEXED8,
        }
    }

    fn rgb565(bytes: usize, width: u32, height: u32, pitch_bytes: u32) -> Ja2SurfaceLayout {
        Ja2SurfaceLayout {
            bytes,
            pitch_bytes,
            width,
            height,
            format: JA2_SURFACE_FORMAT_RGB565,
        }
    }

    const FULL: Ja2SurfaceRect = Ja2SurfaceRect {
        left: 0,
        top: 0,
        right: 3,
        bottom: 2,
    };

    #[test]
    fn six_exports_modify_only_selected_pixels() {
        let source = [0u8, 1, 2, 0xa5, 3, 4, 5, 0xa5];
        let source_layout = indexed(source.len(), 3, 2, 4);
        let mut palette = [0u16; 256];
        for (index, color) in palette.iter_mut().enumerate() {
            *color = 0x1000 + index as u16;
        }
        let mut destination = [0x5au8; 16];
        let destination_layout = rgb565(destination.len(), 3, 2, 8);
        let clip = FULL;

        // SAFETY: all pointers describe live, disjoint arrays with exact sizes.
        unsafe {
            assert_eq!(
                ja2_blt_surface_fill(
                    destination.as_mut_ptr(),
                    destination_layout,
                    FULL,
                    clip,
                    0,
                    0x2345,
                ),
                JA2_SURFACE_STATUS_OK
            );
            assert_eq!(destination[6], 0x5a);
            assert_eq!(destination[7], 0x5a);

            assert_eq!(
                ja2_blt_surface_copy(
                    destination.as_mut_ptr(),
                    destination_layout,
                    source.as_ptr(),
                    source_layout,
                    FULL,
                    0,
                    0,
                    clip,
                    JA2_SURFACE_OPTION_COLOR_KEY,
                    1,
                    palette.as_ptr(),
                    palette.len(),
                ),
                JA2_SURFACE_STATUS_OK
            );
            assert_eq!(u16::from_ne_bytes([destination[0], destination[1]]), 0x1000);
            assert_eq!(u16::from_ne_bytes([destination[2], destination[3]]), 0x2345);

            let scaled = Ja2SurfaceRect {
                right: 2,
                bottom: 2,
                ..FULL
            };
            assert_eq!(
                ja2_blt_surface_scale(
                    destination.as_mut_ptr(),
                    destination_layout,
                    source.as_ptr(),
                    source_layout,
                    scaled,
                    FULL,
                    clip,
                    0,
                    0,
                    palette.as_ptr(),
                    palette.len(),
                ),
                JA2_SURFACE_STATUS_OK
            );

            let mut table = [0u16; 65_536];
            for (index, value) in table.iter_mut().enumerate() {
                *value = (index as u16).wrapping_add(1);
            }
            assert_eq!(
                ja2_blt_surface_shadow_rect(
                    destination.as_mut_ptr(),
                    destination_layout,
                    Ja2SurfaceRect {
                        left: 0,
                        top: 0,
                        right: 2,
                        bottom: 1,
                    },
                    clip,
                    table.as_ptr(),
                    table.len(),
                ),
                JA2_SURFACE_STATUS_OK
            );
            assert_eq!(
                ja2_blt_surface_shadow_image(
                    destination.as_mut_ptr(),
                    destination_layout,
                    -3,
                    -3,
                    3,
                    2,
                    clip,
                    table.as_ptr(),
                    table.len(),
                ),
                JA2_SURFACE_STATUS_OK
            );

            destination.fill(0x5a);
            assert_eq!(
                ja2_blt_surface_indexed(
                    destination.as_mut_ptr(),
                    destination_layout,
                    source.as_ptr(),
                    source_layout,
                    FULL,
                    0,
                    0,
                    1,
                    palette.as_ptr(),
                    palette.len(),
                ),
                JA2_SURFACE_STATUS_OK
            );
            assert_eq!(u16::from_ne_bytes([destination[4], destination[5]]), 0x1002);
            assert_eq!(&destination[6..8], &[0x5a, 0x5a]);
        }
    }

    #[test]
    fn status_classes_are_distinct_and_atomic() {
        let mut bytes = [0x5au8; 16];
        let before = bytes;
        let valid = rgb565(bytes.len(), 3, 2, 8);
        let invalid_format = Ja2SurfaceLayout {
            format: 99,
            ..valid
        };
        let mut short_table = [0u16; 255];
        // SAFETY: checked rejection cases still describe live storage whenever
        // a pointer is non-null.
        unsafe {
            assert_eq!(
                ja2_blt_surface_fill(bytes.as_mut_ptr(), valid, FULL, FULL, 0x80, 0,),
                JA2_SURFACE_STATUS_INVALID_VALUE
            );
            assert_eq!(
                ja2_blt_surface_fill(ptr::null_mut(), valid, FULL, FULL, 0, 0,),
                JA2_SURFACE_STATUS_INVALID_LAYOUT
            );
            assert_eq!(
                ja2_blt_surface_fill(bytes.as_mut_ptr(), invalid_format, FULL, FULL, 0, 0),
                JA2_SURFACE_STATUS_UNSUPPORTED_FORMAT
            );
            assert_eq!(
                ja2_blt_surface_shadow_rect(
                    bytes.as_mut_ptr(),
                    valid,
                    FULL,
                    FULL,
                    short_table.as_mut_ptr(),
                    short_table.len(),
                ),
                JA2_SURFACE_STATUS_MISSING_TABLE
            );
            assert_eq!(
                ja2_blt_surface_copy(
                    bytes.as_mut_ptr(),
                    valid,
                    bytes.as_ptr(),
                    valid,
                    FULL,
                    0,
                    0,
                    FULL,
                    0,
                    0,
                    ptr::null(),
                    0,
                ),
                JA2_SURFACE_STATUS_OVERLAP
            );
        }
        assert_eq!(bytes, before);
    }

    #[test]
    fn ffi_borrows_only_required_ranges_and_validates_used_inputs() {
        let mut shared = [0u8; 8];
        shared[4..6].copy_from_slice(&0x1234u16.to_ne_bytes());
        let destination_layout = rgb565(8, 1, 1, 2);
        let source_layout = rgb565(4, 1, 1, 2);
        let one = Ja2SurfaceRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        // SAFETY: the actually borrowed two-byte prefixes within `shared` are
        // disjoint. The deliberately misaligned palette is unused for RGB565.
        unsafe {
            assert_eq!(
                ja2_blt_surface_copy(
                    shared.as_mut_ptr(),
                    destination_layout,
                    shared.as_ptr().add(4),
                    source_layout,
                    one,
                    0,
                    0,
                    one,
                    0,
                    0,
                    shared.as_ptr().add(1).cast(),
                    256,
                ),
                JA2_SURFACE_STATUS_OK
            );
        }
        assert_eq!(&shared[..2], &0x1234u16.to_ne_bytes());

        let source = [7u8];
        let mut indexed_destination = [0u8];
        let indexed_layout = indexed(1, 1, 1, 1);
        // SAFETY: both one-byte arrays are live and disjoint; no palette is
        // needed for Indexed8-to-Indexed8.
        unsafe {
            assert_eq!(
                ja2_blt_surface_copy(
                    indexed_destination.as_mut_ptr(),
                    indexed_layout,
                    source.as_ptr(),
                    indexed_layout,
                    one,
                    0,
                    0,
                    one,
                    JA2_SURFACE_OPTION_COLOR_KEY,
                    256,
                    ptr::null(),
                    0,
                ),
                JA2_SURFACE_STATUS_INVALID_VALUE
            );
            assert_eq!(indexed_destination, [0]);
            assert_eq!(
                ja2_blt_surface_copy(
                    indexed_destination.as_mut_ptr(),
                    indexed_layout,
                    source.as_ptr(),
                    indexed_layout,
                    one,
                    0,
                    0,
                    one,
                    0,
                    256,
                    ptr::null(),
                    0,
                ),
                JA2_SURFACE_STATUS_OK
            );
        }
        assert_eq!(indexed_destination, [7]);

        let mut rgb_destination = [0u8; 2];
        let mut misaligned_palette = vec![0u8; 513];
        // SAFETY: all byte allocations are live and disjoint. The palette
        // address is intentionally misaligned and must be rejected before use.
        unsafe {
            assert_eq!(
                ja2_blt_surface_copy(
                    rgb_destination.as_mut_ptr(),
                    rgb565(2, 1, 1, 2),
                    source.as_ptr(),
                    indexed_layout,
                    one,
                    0,
                    0,
                    one,
                    0,
                    0,
                    misaligned_palette.as_mut_ptr().add(1).cast(),
                    256,
                ),
                JA2_SURFACE_STATUS_MISSING_TABLE
            );
        }
        assert_eq!(rgb_destination, [0, 0]);

        let mut misaligned_table = vec![0u8; 131_073];
        // SAFETY: the table address is intentionally misaligned and is checked
        // before any reference is formed.
        unsafe {
            assert_eq!(
                ja2_blt_surface_shadow_rect(
                    rgb_destination.as_mut_ptr(),
                    rgb565(2, 1, 1, 2),
                    one,
                    one,
                    misaligned_table.as_mut_ptr().add(1).cast(),
                    65_536,
                ),
                JA2_SURFACE_STATUS_MISSING_TABLE
            );
        }

        assert_eq!(
            checked_surface(shared.as_ptr(), indexed(isize::MAX as usize + 1, 1, 1, 1)),
            Err(JA2_SURFACE_STATUS_INVALID_LAYOUT)
        );
        assert_eq!(
            checked_surface(shared.as_ptr(), indexed(1, 0, 1, 1)),
            Err(JA2_SURFACE_STATUS_INVALID_LAYOUT)
        );
        assert_eq!(
            checked_surface(shared.as_ptr(), indexed(1, 65_536, 1, 65_536)),
            Err(JA2_SURFACE_STATUS_INVALID_LAYOUT)
        );
        assert_eq!(
            checked_surface(ptr::without_provenance(usize::MAX), indexed(1, 1, 1, 1)),
            Err(JA2_SURFACE_STATUS_INVALID_LAYOUT)
        );
    }
}
