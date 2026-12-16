//! The C++ font manager owns its symbols, inverse map and live glyphs.
use super::{overlaps, span};
use ja2_formats::font;
use std::{ffi::c_void, ops::Range, ptr, slice};

#[repr(C)]
pub struct Ja2FontPosition {
    pub x: i16,
    pub y: i16,
}

fn region<T>(data: *const T, count: usize) -> Option<Range<usize>> {
    if data.is_null() || !data.is_aligned() {
        return None;
    }
    span(data.cast(), count.checked_mul(size_of::<T>())?)
}

/// # Safety
/// Supply exclusive writable storage for 255 u16 values on success.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_english(output: *mut u16, count: usize) -> u32 {
    if count != font::ENGLISH_COUNT || region(output, count).is_none() {
        return 0;
    }
    // SAFETY: the caller owns the checked output. The constant is private.
    unsafe { ptr::copy_nonoverlapping(font::ENGLISH.as_ptr(), output, count) };
    1
}

/// # Safety
/// Supply a readable symbol array and an exclusive initialized index array
/// for the indicated element counts. Neither is retained or accessed on rejection.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_build_index(
    symbols: *const u16,
    count: usize,
    output: *mut u16,
    capacity: usize,
) -> u32 {
    if capacity != font::INDEX_COUNT || !(1..=32768).contains(&count) {
        return 0;
    }
    let (Some(a), Some(b)) = (region(symbols, count), region(output, capacity)) else {
        return 0;
    };
    if overlaps(&a, &b) {
        return 0;
    }
    // SAFETY: the validated spans are disjoint, aligned, live and initialized.
    let (codes, table) = unsafe {
        (
            slice::from_raw_parts(symbols, count),
            slice::from_raw_parts_mut(output, capacity),
        )
    };
    u32::from(font::build_index(codes, table))
}

/// # Safety
/// Supply a live immutable map produced by ja2_text_font_build_index.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_index(indices: *const u16, count: usize, code: u32) -> i16 {
    if count != font::INDEX_COUNT || region(indices, count).is_none() {
        return -1;
    }
    // SAFETY: the caller supplies the initialized map for this call.
    let table = unsafe { slice::from_raw_parts(indices, count) };
    i16::try_from(font::index(table, code)).unwrap_or(-1)
}

#[no_mangle]
pub extern "C" fn ja2_text_font_width(width: u16, offset: i16) -> u32 {
    font::width(width, offset)
}

#[no_mangle]
pub extern "C" fn ja2_text_font_height(height: u16, offset: i16) -> u16 {
    font::height(height, offset)
}

#[no_mangle]
pub extern "C" fn ja2_text_font_position(
    left: i16,
    top: i16,
    width: i16,
    height: i16,
    text_width: i16,
    font_height: u16,
    center: u32,
) -> Ja2FontPosition {
    let [x, y] = font::position(
        [left, top, width, height],
        text_width,
        font_height,
        center != 0,
    );
    Ja2FontPosition { x, y }
}

/// # Safety
/// Provide an immutable live index map, the exact initialized Linux wchar_t
/// prefix (including any requested NUL), and the native ETRLEObject array.
/// Referenced glyphs must have initialized sOffsetX and usWidth fields.
/// Each nonempty span belongs to a single allocation and remains stable.
/// A missing glyph array is represented by zero glyphs. No pointers escape.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_measure(
    indices: *const u16,
    capacity: usize,
    text: *const i32,
    count: usize,
    glyphs: *const c_void,
    glyph_count: u16,
) -> i16 {
    if count == 0 || glyph_count == 0 {
        return 0;
    }
    // Size and field offsets are also asserted in NativeFont.cpp.
    const STRIDE: usize = 16;
    let frames = glyphs.cast::<u8>();
    if capacity != font::INDEX_COUNT
        || region(indices, capacity).is_none()
        || region(text, count).is_none()
        || region(frames, usize::from(glyph_count) * STRIDE).is_none()
    {
        return -1;
    }
    // SAFETY: validated extents, immutable initialized inputs for this call.
    let (table, codes) = unsafe {
        (
            slice::from_raw_parts(indices, capacity),
            slice::from_raw_parts(text, count),
        )
    };
    font::measure(table, codes, |index| {
        if index >= glyph_count {
            return 0;
        }
        // SAFETY: read only the requested frame's two initialized fields.
        // Do not assume the rest of the C++ object has initialized bytes.
        unsafe {
            let frame = frames.add(usize::from(index) * STRIDE);
            let offset = frame.add(8).cast::<i16>().read_unaligned();
            let width = frame.add(14).cast::<u16>().read_unaligned();
            font::width(width, offset)
        }
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2FontBitmap {
    pub indices: *const u16,
    pub capacity: usize,
    pub text: *const i32,
    pub count: usize,
    pub frames: *const c_void,
    pub frame_count: u16,
    pub stream: *const u8,
    pub bytes: usize,
    pub palette: *const u16,
    pub colors: *const u16,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2FontCanvas {
    pub pixels: *mut u8,
    pub bytes: usize,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub x: i32,
    pub y: i32,
    pub foreground: u16,
    pub background: u16,
    pub shadow: u16,
    pub mono: u32,
    pub wrap: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NativeFrame {
    offset: u32,
    length: u32,
    dx: i16,
    dy: i16,
    height: u16,
    width: u16,
}
const _: () = assert!(size_of::<NativeFrame>() == 16);

impl Ja2FontCanvas {
    fn extent(self) -> Option<Range<usize>> {
        let row = (self.width as usize).checked_mul(2)?;
        let pitch = self.pitch as usize;
        let size = (self.height as usize)
            .checked_sub(1)?
            .checked_mul(pitch)?
            .checked_add(row)?;
        if row == 0
            || pitch < row
            || size > self.bytes
            || self.left < 0
            || self.top < 0
            || self.right < self.left
            || self.bottom < self.top
            || self.right as u32 > self.width
            || self.bottom as u32 > self.height
            || self.mono > 1
            || self.wrap > 1
        {
            return None;
        }
        region(self.pixels, size)
    }
}

pub const JA2_FONT_GLYPH_INVALID: u32 = 0;
pub const JA2_FONT_GLYPH_OK: u32 = 1;
pub const JA2_FONT_GLYPH_ALIAS: u32 = 2;

/// Check one glyph when a bitmap font is loaded.
///
/// # Safety
/// Keep the declared span in one live allocation and all reached control
/// bytes initialized and stable for the call. Literal bytes are skipped.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_validate(
    stream: *const u8,
    bytes: usize,
    width: u16,
    height: u16,
) -> u32 {
    if region(stream, bytes).is_none() {
        return JA2_FONT_GLYPH_INVALID;
    }
    let frame = font::glyph::Frame {
        start: 0,
        size: bytes,
        dx: 0,
        dy: 0,
        width,
        height,
    };
    // SAFETY: validate checks the remaining length before reading each control.
    u32::from(frame.validate(bytes, |i| unsafe { *stream.add(i) }).is_ok())
}

/// Validate a whole string without accessing any output or literal bytes.
///
/// # Safety
/// Keep the initialized text, complete inverse map, referenced ETRLEObject
/// records and stream control bytes live and stable. Each span must be in
/// one allocation. No pointers are retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_check(font: Ja2FontBitmap) -> u32 {
    // SAFETY: the C contract supplies the backing allocations for the checked spans.
    unsafe { glyphs(font, Ja2FontCanvas::default(), 0) }.unwrap_or(JA2_FONT_GLYPH_INVALID)
}

/// Validate and paint a whole string. A detected input/output overlap
/// requests the original alias path. Neither failure nor alias writes.
///
/// # Safety
/// Follow the input contract of ja2_text_font_check. Supply initialized
/// visible literal bytes and referenced palette entries in color mode,
/// and count initialized colors if colors is non-null. Grant exclusive
/// access to written target bytes. Nothing is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_draw(font: Ja2FontBitmap, canvas: Ja2FontCanvas) -> u32 {
    // SAFETY: the caller holds the input and destination for this operation.
    unsafe { glyphs(font, canvas, 1) }.unwrap_or(JA2_FONT_GLYPH_INVALID)
}

unsafe fn glyphs(f: Ja2FontBitmap, c: Ja2FontCanvas, draw: u32) -> Option<u32> {
    use font::glyph::{Frame, Ink, Layout, Pen};
    if f.capacity != font::INDEX_COUNT || f.palette.is_null() {
        return None;
    }
    let inputs = [
        region(f.indices, f.capacity)?,
        region(f.text, f.count)?,
        region(
            f.frames.cast::<u8>(),
            usize::from(f.frame_count) * size_of::<NativeFrame>(),
        )?,
        region(f.stream, f.bytes)?,
    ];
    if draw == 1 {
        let output = c.extent()?;
        // Only compare addresses for the possible palette extent. No full
        // palette slice is formed, even if a font has just a few entries.
        if inputs.iter().any(|r| overlaps(r, &output))
            || (!f.colors.is_null() && overlaps(&region(f.colors, f.count)?, &output))
            || (c.mono == 0 && overlaps(&region(f.palette, 256)?, &output))
        {
            return Some(JA2_FONT_GLYPH_ALIAS);
        }
    }
    // SAFETY: the two initialized, immutable ranges are checked above.
    let (indices, text) = unsafe {
        (
            slice::from_raw_parts(f.indices, f.capacity),
            slice::from_raw_parts(f.text, f.count),
        )
    };
    let frame = |code: i32| {
        let i = font::index(indices, code as u32);
        if i >= f.frame_count {
            return None;
        }
        // SAFETY: only the selected C++ record is read. NativeFont.cpp
        // verifies all field offsets and the record size.
        let g = unsafe {
            f.frames
                .cast::<NativeFrame>()
                .add(usize::from(i))
                .read_unaligned()
        };
        Some(Frame {
            start: g.offset as usize,
            size: g.length as usize,
            dx: g.dx,
            dy: g.dy,
            width: g.width,
            height: g.height,
        })
    };
    // SAFETY: both passes check each record and each run before asking for
    // a byte. Trailing storage is never read, even during validation.
    let read = |offset: usize| unsafe { *f.stream.add(offset) };
    for &code in text {
        frame(code)?.validate(f.bytes, read).ok()?;
    }
    if draw == 0 {
        return Some(JA2_FONT_GLYPH_OK);
    }

    let mut pen = Pen::new(Layout {
        origin: [c.x, c.y],
        clip: [c.left, c.top, c.right, c.bottom],
        wrap: c.wrap == 1,
    });
    let mut ink = Ink {
        mono: c.mono == 1,
        foreground: c.foreground,
        background: c.background,
        shadow: c.shadow,
    };
    // The complete immutable input passed validation, and all target
    // addresses are disjoint from it. No fallible allocation follows.
    for (i, &code) in text.iter().enumerate() {
        if !f.colors.is_null() {
            // SAFETY: i is inside the checked per-character color range.
            ink.foreground = unsafe { *f.colors.add(i) };
        }
        pen.draw(frame(code)?, f.bytes, read, |x, y, literal| {
            let paint = ink.color(literal, |key| {
                // SAFETY: the contract covers each referenced color, including zero.
                unsafe { *f.palette.add(usize::from(key)) }
            });
            if let Some(color) = paint {
                let offset = y as usize * c.pitch as usize + x as usize * 2;
                // SAFETY: the pen clips to the validated target, including
                // the possibly unpadded final row. An odd base is permitted.
                unsafe { c.pixels.add(offset).cast::<u16>().write_unaligned(color) };
            }
        })
        .ok()?;
    }
    Some(JA2_FONT_GLYPH_OK)
}

pub const JA2_FONT_ORIGINAL: u16 = 256;
const _: () = assert!(JA2_FONT_ORIGINAL == font::markup::ORIGINAL);

#[repr(C)]
pub struct Ja2FontCodes {
    pub ok: u32,
    pub count: u16,
    pub current: u16,
    pub positions: [u16; 511],
    pub colors: [u16; 511],
}

/// Decode a formatted prefix. Only an accepted result has a usable plan.
///
/// # Safety
/// Supply exactly count initialized, immutable Linux wide characters.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_codes(text: *const i32, count: usize) -> Ja2FontCodes {
    let empty = || Ja2FontCodes {
        ok: 0,
        count: 0,
        current: JA2_FONT_ORIGINAL,
        positions: [0; 511],
        colors: [0; 511],
    };
    if count >= 512 || (count != 0 && region(text, count).is_none()) {
        return empty();
    }
    let mut result = empty();
    // SAFETY: count and alignment checked above, allocation owned by caller.
    let input = if count == 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(text, count) }
    };
    let Some(current) = font::markup::coded(input, |i, color| {
        let dest = usize::from(result.count);
        result.positions[dest] = i as u16;
        result.colors[dest] = color;
        result.count += 1;
    }) else {
        return empty();
    };
    result.current = current;
    result.ok = 1;
    result
}

#[repr(C)]
pub struct Ja2FontRun {
    pub begin: u16,
    pub end: u16,
    pub y: i32,
    pub bold: u16,
    pub ellipsis: u16,
}

#[repr(C)]
#[derive(Default)]
pub struct Ja2FontHelp {
    pub ok: u32,
    pub count: u16,
    pub lines: u16,
}

/// Split fast-help text without measuring or drawing. A rejected request
/// never writes to the run array. Zero capacity permits a null pointer.
///
/// # Safety
/// Supply count initialized, immutable wide characters and exclusive
/// writable storage for capacity runs. Keep each span in one allocation.
/// No borrowed data survives the call.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_help(
    text: *const i32,
    count: usize,
    height: i32,
    screen: u32,
    output: *mut Ja2FontRun,
    capacity: usize,
) -> Ja2FontHelp {
    let invalid = Ja2FontHelp::default();
    if count >= 4096 {
        return invalid;
    }
    let input = if count == 0 {
        &[]
    } else {
        let Some(src) = region(text, count) else {
            return invalid;
        };
        if capacity != 0 {
            let Some(dest) = region(output, capacity) else {
                return invalid;
            };
            if overlaps(&src, &dest) {
                return invalid;
            }
        }
        // SAFETY: immutable source with checked length, aligned and disjoint.
        unsafe { slice::from_raw_parts(text, count) }
    };
    let mut required = 0;
    let Some(lines) = font::markup::help(input, height, screen, |_| required += 1) else {
        return invalid;
    };
    if required > capacity {
        return invalid;
    }
    let mut written = 0;
    // The second pass sees exactly the same input. It cannot fail.
    let _ = font::markup::help(input, height, screen, |r| {
        let run = Ja2FontRun {
            begin: r.begin,
            end: r.end,
            y: r.y,
            bold: u16::from(r.bold),
            ellipsis: u16::from(r.ellipsis),
        };
        // SAFETY: the first pass proved the capacity for all emitted runs.
        unsafe {
            output.add(written).write(run);
        }
        written += 1;
    });
    Ja2FontHelp {
        ok: 1,
        count: written as u16,
        lines,
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2FontPanel {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

#[no_mangle]
pub extern "C" fn ja2_text_font_panel(
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    text_width: i32,
    text_height: i64,
    extra_width: i32,
    extra_height: i32,
) -> Ja2FontPanel {
    let Some([left, top, width, height]) = font::panel::place(
        [width, height],
        [x, y],
        [text_width.into(), text_height],
        [extra_width, extra_height],
    ) else {
        return Ja2FontPanel::default();
    };
    Ja2FontPanel {
        left,
        top,
        width,
        height,
    }
}

/// # Safety
/// Supply two live initialized arrays in native u16 units: exclusive panel
/// pixels and the immutable shade table. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_frame(
    pixels: *mut u16,
    count: usize,
    width: u32,
    height: u32,
    shades: *const u16,
    shade_count: usize,
    dark: u16,
    light: u16,
) -> u32 {
    if width < 4
        || height < 4
        || (width as usize).checked_mul(height as usize) != Some(count)
        || shade_count != 65536
    {
        return 0;
    }
    let (Some(a), Some(b)) = (region(pixels, count), region(shades, shade_count)) else {
        return 0;
    };
    if overlaps(&a, &b) {
        return 0;
    }
    // SAFETY: disjoint, aligned, initialized spans, exclusive target.
    let (target, table) = unsafe {
        (
            slice::from_raw_parts_mut(pixels, count),
            slice::from_raw_parts(shades, shade_count),
        )
    };
    u32::from(font::panel::frame(
        target,
        width as usize,
        height as usize,
        table,
        dark,
        light,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2FontBacking {
    pub data: *mut u8,
    pub bytes: usize,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
}

/// # Safety
/// The caller holds the complete target through its last visible byte
/// and grants exclusive access to initialized pixels inside the rectangle.
/// Before and drawn refer to initialized immutable u16 arrays. Each live
/// span must remain within a single allocation. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_font_restore(
    target: Ja2FontBacking,
    panel: Ja2FontPanel,
    before: *const u16,
    before_count: usize,
    drawn: *const u16,
    drawn_count: usize,
) -> u32 {
    // SAFETY: the owner holds all three allocations for this operation.
    u32::from(
        unsafe { restore(target, panel, before, before_count, drawn, drawn_count) }
            .unwrap_or(false),
    )
}

unsafe fn restore(
    target: Ja2FontBacking,
    panel: Ja2FontPanel,
    before: *const u16,
    before_count: usize,
    drawn: *const u16,
    drawn_count: usize,
) -> Option<bool> {
    let x = usize::try_from(panel.left).ok()?;
    let y = usize::try_from(panel.top).ok()?;
    let w = usize::try_from(panel.width).ok()?;
    let h = usize::try_from(panel.height).ok()?;
    let pitch = target.pitch as usize;
    let row = (target.width as usize).checked_mul(2)?;
    let size = (target.height as usize)
        .checked_sub(1)?
        .checked_mul(pitch)?
        .checked_add(row)?;
    if w == 0
        || h == 0
        || x.checked_add(w)? > target.width as usize
        || y.checked_add(h)? > target.height as usize
        || w.checked_mul(h)? != before_count
        || before_count != drawn_count
        || pitch < row
        || size > target.bytes
    {
        return None;
    }
    let out = region(target.data, size)?;
    if overlaps(&out, &region(before, before_count)?)
        || overlaps(&out, &region(drawn, drawn_count)?)
    {
        return None;
    }
    // SAFETY: verified dimensions, extents and disjointness. Snapshots can
    // overlap each other. Only initialized rectangle pixels are accessed.
    let (original, rendered) = unsafe {
        (
            slice::from_raw_parts(before, before_count),
            slice::from_raw_parts(drawn, drawn_count),
        )
    };
    let base = y * pitch + x * 2;
    Some(font::panel::restore(
        original,
        rendered,
        w,
        pitch,
        // SAFETY: offsets select individual pixels of this checked rectangle.
        |i| unsafe { target.data.add(base + i).cast::<u16>().read_unaligned() },
        |i, v| unsafe { target.data.add(base + i).cast::<u16>().write_unaligned(v) },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::MaybeUninit;

    #[test]
    fn partial_frames_and_explicit_nul() {
        let mut table = vec![0; 65536];
        let codes = [65, 0, 66];
        let mut frames = [MaybeUninit::<u8>::uninit(); 48];
        let p = frames.as_mut_ptr().cast::<u8>();
        // SAFETY: only the two required fields in each referenced frame
        // are initialized. All arrays live for the duration of these calls.
        unsafe {
            for (i, w) in [5u16, 11].iter().enumerate() {
                p.add(i * 16 + 8).cast::<i16>().write_unaligned(-1);
                p.add(i * 16 + 14).cast::<u16>().write_unaligned(*w);
            }
            assert_eq!(
                ja2_text_font_build_index(codes.as_ptr(), 3, table.as_mut_ptr(), table.len()),
                1
            );
            let text = [65, 66, 0];
            assert_eq!(
                ja2_text_font_measure(table.as_ptr(), table.len(), text.as_ptr(), 3, p.cast(), 2),
                14
            );
            assert_eq!(
                ja2_text_font_measure(table.as_ptr(), table.len(), text.as_ptr(), 2, p.cast(), 2),
                4
            );
        }
    }

    #[test]
    fn malformed_views_fail_without_writes() {
        let mut table = vec![42; 65536];
        let p = table.as_mut_ptr();
        // SAFETY: invalid sizes and aliases fail before creating any references.
        unsafe {
            assert_eq!(ja2_text_font_build_index(p.add(2), 1, p, 65536), 0);
            assert_eq!(ja2_text_font_build_index(ptr::null(), 2, p, 65536), 0);
            assert_eq!(ja2_text_font_english(p, 254), 0);
            assert_eq!(ja2_text_font_index(p, 1, 0), -1);
            assert_eq!(
                ja2_text_font_measure(p, 65536, ptr::null(), usize::MAX, ptr::null(), 1),
                -1
            );
        }
        assert!(table.iter().all(|&v| v == 42));
    }
}
