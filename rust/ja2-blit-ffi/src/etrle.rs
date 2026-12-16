#[cfg(test)]
use ja2_formats::stci::Subimage;
use std::convert::Infallible;
use std::mem::{self, MaybeUninit};
use std::ops::Range;
use std::slice;

const PALETTE_ENTRIES: usize = 256;
const SHADE_TABLE_ENTRIES: usize = 65_536;
const LAND_SHADE_TABLES: usize = 48;
const LAND_GRADIENT_PATCH_ENTRIES: usize = 16;

#[derive(Clone, Copy)]
enum DrawMode {
    Palette,
    Outline { color: u16, draw: bool },
}

#[derive(Clone, Copy)]
struct BlitRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
}

#[derive(Clone, Copy)]
struct ShadowRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
}

#[derive(Clone, Copy)]
struct PaletteZRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: bool,
    mode: PaletteZMode,
}

#[derive(Clone, Copy)]
struct OutlineObscuredZRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    outline_color: u16,
    draw_outline: bool,
    clipped: bool,
}

#[derive(Clone, Copy)]
struct TransShadowRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    alpha: Option<ExternalAlpha>,
    palette: *const u16,
    palette_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    policy: TransShadowPolicy,
    ignore_shadows: bool,
}

#[derive(Clone, Copy)]
struct ExternalAlpha {
    data: *const u8,
    len: usize,
}

#[derive(Clone, Copy)]
enum PaletteZMode {
    Copy,
    Outline { color: u16, draw: bool },
    Translucent { mask: u32 },
    Pixelate,
    Obscured,
}

#[derive(Clone, Copy)]
enum TransShadowPolicy {
    Plain,
    WriteZ,
    NoWriteZ,
    Obscured,
    ObscuredTest,
}

#[derive(Clone, Copy)]
struct TableZRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    table: *const u16,
    table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: bool,
}

#[derive(Clone, Copy)]
struct LandGradientRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    shade_tables: *const *const u16,
    gradient_patch: *const i16,
    gradient_offset_x: i16,
    gradient_offset_y: i16,
    tint: u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: bool,
}

#[derive(Clone, Copy)]
enum TileZPolicy {
    Inc,
    Same,
    Obscure,
    Shadow,
    ShadowObscure,
    Alpha,
    AlphaObscure,
}

#[derive(Clone, Copy)]
struct TileZRequest {
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    alpha: Option<ExternalAlpha>,
    palette: *const u16,
    palette_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    z_changes: *const i8,
    z_change_len: usize,
    first_z_strip_width: u8,
    initial_z_change: i8,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    policy: TileZPolicy,
    ignore_shadows: bool,
}

#[derive(Clone, Copy)]
struct TileDepthPlan {
    level: u16,
    remaining: usize,
    next: usize,
    width: usize,
    delta: u16,
}

struct TileDepthCursor {
    plan: TileDepthPlan,
    row: Option<i64>,
    column: usize,
    level: u16,
    remaining: usize,
    next: usize,
}

impl DrawMode {
    fn palette_index(self, index: u8) -> Option<usize> {
        match self {
            Self::Palette => Some(usize::from(index)),
            Self::Outline { .. } if index == 254 => None,
            Self::Outline { .. } => Some(usize::from(index)),
        }
    }

    fn pixel(self, index: u8, palette: &[u16; PALETTE_ENTRIES]) -> Option<u16> {
        match self {
            Self::Palette => Some(palette[usize::from(index)]),
            Self::Outline { color, draw } if index == 254 => draw.then_some(color),
            Self::Outline { .. } => Some(palette[usize::from(index)]),
        }
    }
}

impl PaletteZMode {
    fn palette_index(self, index: u8) -> Option<usize> {
        match self {
            Self::Outline { .. } if index == 254 => None,
            _ => Some(usize::from(index)),
        }
    }

    fn decision(
        self,
        destination_address: usize,
        y: i64,
        frame: Ja2EtrleFrame,
        clip: Ja2ClipRect,
        old_depth: u16,
        depth_value: u16,
    ) -> Option<bool> {
        if matches!(self, Self::Obscured) {
            if old_depth < depth_value {
                return Some(true);
            }
            return ((destination_address & 2 != 0) == (y & 1 != 0)).then_some(false);
        }
        if old_depth > depth_value {
            return None;
        }
        if matches!(self, Self::Pixelate) {
            let visible_top = frame.y.max(i64::from(clip.top));
            let visible_row = y.checked_sub(visible_top)?;
            // P710 keys the checker to the physical target address and starts
            // the first visible clipped row with the original frame phase.
            let address_phase = destination_address & 2 != 0;
            let row_phase = (frame.y & 1 != 0) ^ (visible_row & 1 != 0);
            if address_phase != row_phase {
                return None;
            }
        }
        Some(true)
    }

    fn pixel(self, index: u8, source: u16, target: u16) -> Option<u16> {
        match self {
            Self::Outline { color, draw } if index == 254 => draw.then_some(color),
            Self::Copy | Self::Outline { .. } | Self::Pixelate | Self::Obscured => Some(source),
            Self::Translucent { mask } => {
                Some((((u32::from(source) >> 1) & mask) + ((u32::from(target) >> 1) & mask)) as u16)
            }
        }
    }

    fn written_depth(
        self,
        index: u8,
        depth_value: u16,
        write_depth: bool,
        selected_writes_depth: bool,
    ) -> Option<u16> {
        if !write_depth || !selected_writes_depth {
            return None;
        }
        match self {
            Self::Outline { .. } if index == 254 => None,
            Self::Outline { .. } => Some((depth_value & 0xff00) | u16::from(index)),
            _ => Some(depth_value),
        }
    }
}

impl TransShadowPolicy {
    fn uses_depth(self) -> bool {
        !matches!(self, Self::Plain)
    }

    fn selected(
        self,
        destination_address: usize,
        y: i64,
        index: u8,
        old_depth: u16,
        depth_value: u16,
    ) -> bool {
        match self {
            Self::Plain => true,
            Self::WriteZ => old_depth < depth_value,
            Self::NoWriteZ => old_depth <= depth_value,
            Self::Obscured | Self::ObscuredTest => {
                old_depth <= depth_value
                    || (index != 254 && (destination_address & 2 != 0) == (y & 1 != 0))
            }
        }
    }

    fn writes_depth(self) -> bool {
        matches!(self, Self::WriteZ)
    }

    fn blends_with_fixed_alpha(self) -> bool {
        matches!(self, Self::ObscuredTest)
    }

    fn shades_marker(self, old_depth: u16, depth_value: u16, ignore_shadows: bool) -> bool {
        !ignore_shadows && (matches!(self, Self::Plain | Self::WriteZ) || old_depth < depth_value)
    }
}

impl TileZPolicy {
    fn is_shadow(self) -> bool {
        matches!(
            self,
            Self::Shadow | Self::ShadowObscure | Self::Alpha | Self::AlphaObscure
        )
    }

    fn uses_alpha(self) -> bool {
        matches!(self, Self::Alpha | Self::AlphaObscure)
    }

    fn delta(self) -> u16 {
        if self.is_shadow() {
            8
        } else {
            80
        }
    }

    fn is_marker(self, index: u8) -> bool {
        self.is_shadow() && index == 254
    }

    fn selected(self, destination_address: usize, y: i64, old_depth: u16, level: u16) -> bool {
        let obscured = match self {
            Self::Inc | Self::Obscure | Self::AlphaObscure => old_depth >= level,
            Self::Same | Self::Shadow | Self::ShadowObscure | Self::Alpha => old_depth > level,
        };
        if !obscured {
            return true;
        }
        matches!(
            self,
            Self::Obscure | Self::ShadowObscure | Self::AlphaObscure
        ) && (destination_address & 2 != 0) == (y & 1 != 0)
    }
}

fn apply_tile_depth_change(level: u16, change: i8, delta: u16) -> u16 {
    if change < 0 {
        level.wrapping_sub(delta)
    } else if change > 0 {
        level.wrapping_add(delta)
    } else {
        level
    }
}

impl TileDepthCursor {
    fn new(plan: TileDepthPlan) -> Self {
        Self {
            plan,
            row: None,
            column: 0,
            level: plan.level,
            remaining: plan.remaining,
            next: plan.next,
        }
    }

    fn reset(&mut self, row: i64) {
        self.row = Some(row);
        self.column = 0;
        self.level = self.plan.level;
        self.remaining = self.plan.remaining;
        self.next = self.plan.next;
    }

    fn advance(&mut self, changes: &[i8]) -> Result<(), DrawError> {
        if self.column >= self.plan.width || self.remaining == 0 {
            return Err(DrawError::Encoding);
        }
        self.column += 1;
        self.remaining -= 1;
        if self.remaining == 0 && self.column < self.plan.width {
            let change = *changes.get(self.next).ok_or(DrawError::Encoding)?;
            self.next += 1;
            self.level = apply_tile_depth_change(self.level, change, self.plan.delta);
            self.remaining = 20;
        }
        Ok(())
    }

    fn level_at(
        &mut self,
        row: i64,
        x: i64,
        clip_left: i32,
        changes: &[i8],
    ) -> Result<u16, DrawError> {
        if self.row != Some(row) {
            self.reset(row);
        }
        let target = x
            .checked_sub(i64::from(clip_left))
            .and_then(|column| usize::try_from(column).ok())
            .filter(|&column| column < self.plan.width)
            .ok_or(DrawError::Encoding)?;
        if target < self.column {
            return Err(DrawError::Encoding);
        }
        while self.column < target {
            self.advance(changes)?;
        }
        let level = self.level;
        self.advance(changes)?;
        Ok(level)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2Rgb565Surface {
    pub bytes: usize,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2EtrleFrame {
    pub x: i64,
    pub y: i64,
    pub width: u16,
    pub height: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2ClipRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, PartialEq, Eq)]
enum DrawError {
    Surface,
    Clip,
    #[cfg(test)]
    FrameOverflow,
    Encoding,
    DestinationBounds,
}

fn address_span(address: usize, length: usize, alignment: usize) -> Option<Range<usize>> {
    if address == 0 || address % alignment != 0 || length > isize::MAX as usize {
        return None;
    }
    Some(address..address.checked_add(length)?)
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < a.end && b.start < b.end && a.start < b.end && b.start < a.end
}

unsafe fn validate_etrle(
    encoded: &[MaybeUninit<u8>],
    frame: Ja2EtrleFrame,
) -> Result<usize, DrawError> {
    if frame.width == 0 || frame.height == 0 {
        return Ok(0);
    }
    let width = usize::from(frame.width);
    let mut cursor = 0usize;
    for _ in 0..frame.height {
        let mut column = 0usize;
        loop {
            let control = encoded.get(cursor).ok_or(DrawError::Encoding)?;
            // SAFETY: The FFI contract requires every byte inspected while
            // locating the last row terminator to be initialized.
            let control = unsafe { control.assume_init() };
            cursor += 1;
            if control == 0 {
                if column != width {
                    return Err(DrawError::Encoding);
                }
                break;
            }
            let run = usize::from(control & 0x7f);
            if run > width - column {
                return Err(DrawError::Encoding);
            }
            column += run;
            if control & 0x80 == 0 {
                cursor = cursor
                    .checked_add(run)
                    .filter(|&end| end <= encoded.len())
                    .ok_or(DrawError::Encoding)?;
            }
        }
    }
    Ok(cursor)
}

unsafe fn for_each_visible_literal<E>(
    encoded: &[MaybeUninit<u8>],
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    mut visit: impl FnMut(i64, i64, u8) -> Result<(), E>,
) -> Result<(), E> {
    if frame.width == 0 || frame.height == 0 {
        return Ok(());
    }
    let mut cursor = 0usize;
    for row in 0..frame.height {
        let mut column = 0usize;
        loop {
            // SAFETY: validate_etrle has already proved the complete structure,
            // and the caller forbids mutation between validation and this pass.
            let control = unsafe { encoded.get_unchecked(cursor).assume_init() };
            cursor += 1;
            if control == 0 {
                break;
            }
            let run = usize::from(control & 0x7f);
            let run_start = column;
            column += run;
            if control & 0x80 != 0 {
                continue;
            }

            let literal_start = cursor;
            cursor += run;
            let y = frame.y + i64::from(row);
            if y < i64::from(clip.top) || y >= i64::from(clip.bottom) {
                continue;
            }
            let run_x = frame.x + run_start as i64;
            let first = run_x.max(i64::from(clip.left));
            let last = (run_x + run as i64).min(i64::from(clip.right));
            if first >= last {
                continue;
            }
            let first_index = (first - run_x) as usize;
            for delta in 0..(last - first) as usize {
                // SAFETY: The FFI contract requires visible literal bytes to be
                // initialized after structural validation succeeds.
                let palette_index = unsafe {
                    encoded
                        .get_unchecked(literal_start + first_index + delta)
                        .assume_init()
                };
                visit(y, first + delta as i64, palette_index)?;
            }
        }
    }
    Ok(())
}

unsafe fn for_each_visible_literal_offset<E>(
    encoded: &[MaybeUninit<u8>],
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    mut visit: impl FnMut(i64, i64, u8, usize) -> Result<(), E>,
) -> Result<(), E> {
    if frame.width == 0 || frame.height == 0 {
        return Ok(());
    }
    let mut cursor = 0usize;
    for row in 0..frame.height {
        let mut column = 0usize;
        loop {
            // SAFETY: validate_etrle has already proved the complete structure,
            // and the caller forbids mutation between validation and this pass.
            let control = unsafe { encoded.get_unchecked(cursor).assume_init() };
            cursor += 1;
            if control == 0 {
                break;
            }
            let run = usize::from(control & 0x7f);
            let run_start = column;
            column += run;
            if control & 0x80 != 0 {
                continue;
            }

            let literal_start = cursor;
            cursor += run;
            let y = frame.y + i64::from(row);
            if y < i64::from(clip.top) || y >= i64::from(clip.bottom) {
                continue;
            }
            let run_x = frame.x + run_start as i64;
            let first = run_x.max(i64::from(clip.left));
            let last = (run_x + run as i64).min(i64::from(clip.right));
            if first >= last {
                continue;
            }
            let first_index = (first - run_x) as usize;
            for delta in 0..(last - first) as usize {
                let source_offset = literal_start + first_index + delta;
                // SAFETY: The FFI contract requires visible literal bytes to be
                // initialized after structural validation succeeds.
                let palette_index = unsafe { encoded.get_unchecked(source_offset).assume_init() };
                visit(y, first + delta as i64, palette_index, source_offset)?;
            }
        }
    }
    Ok(())
}

unsafe fn validate_trans_shadow_alpha_alignment(
    encoded: &[MaybeUninit<u8>],
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    alpha_len: usize,
) -> Result<(), DrawError> {
    let mut cursor = 0usize;
    let mut shift = 0usize;
    for row in 0..frame.height {
        let y = frame.y + i64::from(row);
        let visible = y >= i64::from(clip.top) && y < i64::from(clip.bottom);
        let skip = if visible {
            i64::from(clip.left)
                .checked_sub(frame.x)
                .ok_or(DrawError::Encoding)?
        } else {
            0
        };
        let mut column = 0usize;
        loop {
            // SAFETY: validate_etrle has already proved the complete structure.
            let control = unsafe { encoded.get_unchecked(cursor).assume_init() };
            cursor += 1;
            if control == 0 {
                break;
            }
            let run = usize::from(control & 0x7f);
            if (column as i64) < skip {
                shift += 1;
            }
            column += run;
            if control & 0x80 == 0 {
                cursor += run;
            }
        }
        if cursor.checked_sub(shift).is_none_or(|end| end > alpha_len) {
            return Err(DrawError::Encoding);
        }
    }
    Ok(())
}

unsafe fn for_each_visible_trans_shadow_alpha(
    encoded: &[MaybeUninit<u8>],
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    mut visit: impl FnMut(i64, i64, u8, usize) -> Result<(), DrawError>,
) -> Result<(), DrawError> {
    let mut cursor = 0usize;
    let mut shift = 0usize;
    for row in 0..frame.height {
        let y = frame.y + i64::from(row);
        let visible = y >= i64::from(clip.top) && y < i64::from(clip.bottom);
        let skip = if visible {
            i64::from(clip.left)
                .checked_sub(frame.x)
                .ok_or(DrawError::Encoding)?
        } else {
            0
        };
        let mut column = 0usize;
        loop {
            // SAFETY: validate_etrle has already proved the complete structure.
            let control = unsafe { encoded.get_unchecked(cursor).assume_init() };
            cursor += 1;
            if control == 0 {
                break;
            }
            let run = usize::from(control & 0x7f);
            let run_start = column;
            if (run_start as i64) < skip {
                shift += 1;
            }
            column += run;
            if control & 0x80 != 0 {
                continue;
            }

            let literal_start = cursor;
            cursor += run;
            if !visible {
                continue;
            }
            let run_x = frame.x + run_start as i64;
            let first = run_x.max(i64::from(clip.left));
            let last = (run_x + run as i64).min(i64::from(clip.right));
            if first >= last {
                continue;
            }
            let first_index = (first - run_x) as usize;
            for delta in 0..(last - first) as usize {
                let source_offset = literal_start + first_index + delta;
                let alpha_offset = source_offset
                    .checked_sub(shift)
                    .ok_or(DrawError::Encoding)?;
                // SAFETY: Structural validation proved this visible literal byte.
                let palette_index = unsafe { encoded.get_unchecked(source_offset).assume_init() };
                visit(y, first + delta as i64, palette_index, alpha_offset)?;
            }
        }
    }
    Ok(())
}

fn validate_surface(surface: Ja2Rgb565Surface, destination_len: usize) -> Result<(), DrawError> {
    let row_bytes = usize::try_from(surface.width)
        .ok()
        .and_then(|width| width.checked_mul(mem::size_of::<u16>()))
        .ok_or(DrawError::Surface)?;
    let pitch = surface.pitch as usize;
    if row_bytes > pitch || surface.bytes != destination_len {
        return Err(DrawError::Surface);
    }
    let required = if surface.height == 0 {
        0
    } else {
        usize::try_from(surface.height - 1)
            .ok()
            .and_then(|rows| rows.checked_mul(pitch))
            .and_then(|offset| offset.checked_add(row_bytes))
            .ok_or(DrawError::Surface)?
    };
    if required > surface.bytes {
        return Err(DrawError::Surface);
    }
    Ok(())
}

fn validate_registered_surface(surface: Ja2Rgb565Surface) -> Result<(), DrawError> {
    if surface.width == 0 || surface.height == 0 || surface.pitch & 1 != 0 {
        return Err(DrawError::Surface);
    }
    validate_surface(surface, surface.bytes)
}

fn validate_clip(surface: Ja2Rgb565Surface, clip: Ja2ClipRect) -> Result<(), DrawError> {
    if clip.left < 0
        || clip.top < 0
        || clip.left > clip.right
        || clip.top > clip.bottom
        || u32::try_from(clip.right)
            .ok()
            .is_none_or(|right| right > surface.width)
        || u32::try_from(clip.bottom)
            .ok()
            .is_none_or(|bottom| bottom > surface.height)
    {
        return Err(DrawError::Clip);
    }
    Ok(())
}

fn pixel_offset(surface: Ja2Rgb565Surface, y: i64, x: i64) -> Result<usize, DrawError> {
    let offset = usize::try_from(y)
        .ok()
        .and_then(|y| y.checked_mul(surface.pitch as usize))
        .and_then(|row| {
            usize::try_from(x)
                .ok()
                .and_then(|x| x.checked_mul(mem::size_of::<u16>()))
                .and_then(|x| row.checked_add(x))
        })
        .ok_or(DrawError::DestinationBounds)?;
    if offset
        .checked_add(mem::size_of::<u16>())
        .is_none_or(|end| end > surface.bytes)
    {
        return Err(DrawError::DestinationBounds);
    }
    Ok(offset)
}

fn land_gradient_bank(
    patch: &[i16; LAND_GRADIENT_PATCH_ENTRIES],
    dx: i64,
    dy: i64,
    flat: bool,
) -> Option<usize> {
    if flat {
        return usize::try_from(patch[5]).ok();
    }

    let lattice_a = dx.checked_add(dy.checked_mul(2)?)?.checked_sub(40)?;
    let lattice_b = dy.checked_mul(2)?.checked_sub(dx)?;
    let cell_x = if lattice_a >= 0 {
        lattice_a / 40
    } else {
        lattice_a.checked_sub(39)? / 40
    }
    .clamp(-1, 2);
    let cell_y = if lattice_b >= 0 {
        lattice_b / 40
    } else {
        lattice_b.checked_sub(39)? / 40
    }
    .clamp(-1, 2);
    let u = lattice_a.checked_sub(40 * cell_x)?.clamp(0, 40);
    let v = lattice_b.checked_sub(40 * cell_y)?.clamp(0, 40);
    let corner = usize::try_from((cell_x + 1) * 4 + cell_y + 1).ok()?;
    if corner.checked_add(5)? >= patch.len() {
        return None;
    }

    let blend = (40 - u) * (40 - v) * i64::from(patch[corner])
        + u * (40 - v) * i64::from(patch[corner + 4])
        + (40 - u) * v * i64::from(patch[corner + 1])
        + u * v * i64::from(patch[corner + 5]);
    usize::try_from(((blend + 800) / 1600).clamp(0, 15)).ok()
}

fn prepare_tile_depth_plan(
    changes: &[i8],
    first_z_strip_width: u8,
    initial_z_change: i8,
    depth_value: u16,
    delta: u16,
    frame_x: i64,
    clip: Ja2ClipRect,
) -> Result<TileDepthPlan, DrawError> {
    if first_z_strip_width > 20 || changes.is_empty() {
        return Err(DrawError::Encoding);
    }
    let left_skip = i64::from(clip.left)
        .checked_sub(frame_x)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or(DrawError::Encoding)?;
    let first = usize::from(first_z_strip_width);
    let initial_delta = i32::from(initial_z_change) * 80;
    let mut level = (i32::from(depth_value) + initial_delta) as u16;
    let (next, remaining) = if left_skip >= first {
        let next = 1usize
            .checked_add((left_skip - first) / 20)
            .ok_or(DrawError::Encoding)?;
        if next > changes.len() {
            return Err(DrawError::Encoding);
        }
        for &change in &changes[..next] {
            if change == -1 {
                level = level.wrapping_sub(delta);
            } else if change == 1 {
                level = level.wrapping_add(delta);
            }
        }
        (next, 20 - (left_skip - first) % 20)
    } else {
        (0, first - left_skip)
    };
    let width = i64::from(clip.right)
        .checked_sub(i64::from(clip.left))
        .and_then(|value| usize::try_from(value).ok())
        .ok_or(DrawError::Encoding)?;
    let plan = TileDepthPlan {
        level,
        remaining,
        next,
        width,
        delta,
    };
    let mut validation = TileDepthCursor::new(plan);
    validation.reset(i64::from(clip.top));
    for _ in 0..width {
        validation.advance(changes)?;
    }
    Ok(plan)
}

#[cfg(test)]
fn draw_etrle(
    destination: &mut [u8],
    surface: Ja2Rgb565Surface,
    encoded: &[u8],
    palette: &[u16; PALETTE_ENTRIES],
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
) -> Result<(), DrawError> {
    validate_surface(surface, destination.len())?;
    validate_clip(surface, clip)?;
    frame
        .x
        .checked_add(i64::from(frame.width))
        .ok_or(DrawError::FrameOverflow)?;
    frame
        .y
        .checked_add(i64::from(frame.height))
        .ok_or(DrawError::FrameOverflow)?;

    let subimage = Subimage {
        data_offset: 0,
        data: encoded,
        offset_x: 0,
        offset_y: 0,
        width: frame.width,
        height: frame.height,
    };
    subimage
        .visit_literals(|_, _, _| {})
        .map_err(|_| DrawError::Encoding)?;

    let left = i64::from(clip.left);
    let top = i64::from(clip.top);
    let right = i64::from(clip.right);
    let bottom = i64::from(clip.bottom);
    let pitch = surface.pitch as usize;
    let mut bounds_error = false;
    subimage
        .visit_literals(|row, column, indices| {
            let Some(y) = frame.y.checked_add(i64::from(row)) else {
                bounds_error = true;
                return;
            };
            if y < top || y >= bottom {
                return;
            }
            let Some(run_x) = frame.x.checked_add(i64::from(column)) else {
                bounds_error = true;
                return;
            };
            for (delta, &index) in indices.iter().enumerate() {
                let Some(x) = i64::try_from(delta)
                    .ok()
                    .and_then(|delta| run_x.checked_add(delta))
                else {
                    bounds_error = true;
                    return;
                };
                if x < left || x >= right {
                    continue;
                }
                let offset = usize::try_from(y)
                    .ok()
                    .and_then(|y| y.checked_mul(pitch))
                    .and_then(|row| {
                        usize::try_from(x)
                            .ok()
                            .and_then(|x| x.checked_mul(2))
                            .and_then(|x| row.checked_add(x))
                    });
                let Some(pixel) = offset
                    .and_then(|start| start.checked_add(2).map(|end| (start, end)))
                    .and_then(|(start, end)| destination.get_mut(start..end))
                else {
                    bounds_error = true;
                    return;
                };
                pixel.copy_from_slice(&palette[usize::from(index)].to_ne_bytes());
            }
        })
        .map_err(|_| DrawError::Encoding)?;
    if bounds_error {
        return Err(DrawError::DestinationBounds);
    }
    Ok(())
}

unsafe fn blit_etrle_to_16(request: BlitRequest, mode: DrawMode) -> u8 {
    let BlitRequest {
        destination,
        surface,
        encoded,
        encoded_len,
        palette,
        frame,
        clip,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(_) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if validate_surface(surface, surface.bytes).is_err()
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let consumed_len = {
        // SAFETY: MaybeUninit permits literal and trailing bytes to remain
        // uninitialized while the structural pass reads only control bytes.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        // SAFETY: The caller guarantees every control byte inspected by the
        // bounded structural pass is initialized.
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(encoded_span) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &encoded_span) {
        return 0;
    }

    let mut referenced = [false; PALETTE_ENTRIES];
    {
        // SAFETY: The consumed prefix has a validated structure. This pass reads
        // only visible literals, which the caller guarantees are initialized.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                pixel_offset(surface, y, x)?;
                if let Some(index) = mode.palette_index(index) {
                    referenced[index] = true;
                }
                Ok(())
            })
        };
        if preflight.is_err() {
            return 0;
        }
    }

    let mut palette_values = [0u16; PALETTE_ENTRIES];
    if referenced.iter().any(|&entry| entry)
        && (palette.addr() == 0 || palette.addr() % mem::align_of::<u16>() != 0)
    {
        return 0;
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        let Some(address) = palette.addr().checked_add(index * mem::size_of::<u16>()) else {
            return 0;
        };
        let Some(entry_span) = address_span(address, mem::size_of::<u16>(), mem::align_of::<u16>())
        else {
            return 0;
        };
        if overlaps(&destination_span, &entry_span) {
            return 0;
        }
        // SAFETY: The contract requires each referenced entry to be live,
        // initialized and aligned. No palette reference spans unused entries.
        palette_values[index] = unsafe { palette.add(index).read() };
    }

    // SAFETY: The destination is live and writable for its declared length. The
    // consumed source prefix is disjoint, and the surface and clip checks prove
    // every visited pixel lies inside the destination.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    // SAFETY: Structural validation and the first visible-literal pass completed
    // before any write. The contract forbids input mutation between passes.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let drawn: Result<(), Infallible> = unsafe {
        for_each_visible_literal(encoded_storage, frame, clip, |y, x, palette_index| {
            let Some(pixel) = mode.pixel(palette_index, &palette_values) else {
                return Ok(());
            };
            // The identical preflight checked these offsets before the
            // destination borrow; concurrent input mutation is forbidden.
            let offset = y as usize * surface.pitch as usize + x as usize * mem::size_of::<u16>();
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&pixel.to_ne_bytes());
            Ok(())
        })
    };
    match drawn {
        Ok(()) => {}
        Err(never) => match never {},
    }
    1
}

unsafe fn blit_etrle_shadow_to_16(request: ShadowRequest, shade_marker: bool) -> u8 {
    let ShadowRequest {
        destination,
        surface,
        encoded,
        encoded_len,
        shade_table,
        shade_table_len,
        frame,
        clip,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &encoded_span) {
        return 0;
    }
    if validate_surface(surface, surface.bytes).is_err()
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let consumed_len = {
        // SAFETY: The FFI contract initializes every control byte inspected by
        // the bounded structural pass; literal payload may remain uninitialized.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };

    let mut needs_table = false;
    {
        // SAFETY: Structural validation proved the consumed prefix. The caller
        // initializes every visible literal and forbids concurrent mutation.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                pixel_offset(surface, y, x)?;
                needs_table |= index != 254 || shade_marker;
                Ok(())
            })
        };
        if preflight.is_err() {
            return 0;
        }
    }

    if !needs_table {
        return 1;
    }
    if shade_table_len < SHADE_TABLE_ENTRIES {
        return 0;
    }
    let Some(shade_table_span) = address_span(
        shade_table.addr(),
        SHADE_TABLE_ENTRIES * mem::size_of::<u16>(),
        mem::align_of::<u16>(),
    ) else {
        return 0;
    };
    if overlaps(&destination_span, &shade_table_span) {
        return 0;
    }

    // SAFETY: The complete stream and all target offsets were checked before
    // this exclusive borrow. The consumed source prefix is disjoint.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    // SAFETY: A shaded pixel requires an aligned, initialized 65,536-entry table
    // disjoint from the destination for the duration of this call.
    let shade_table = unsafe { slice::from_raw_parts(shade_table, SHADE_TABLE_ENTRIES) };
    // SAFETY: Validation and preflight completed before the destination borrow;
    // the caller forbids mutation between passes.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let drawn: Result<(), Infallible> = unsafe {
        for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
            if index == 254 && !shade_marker {
                return Ok(());
            }
            // The identical preflight checked these offsets before the exclusive
            // destination borrow; concurrent input mutation is forbidden.
            let offset = y as usize * surface.pitch as usize + x as usize * mem::size_of::<u16>();
            let current = u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
            let pixel = shade_table[usize::from(current)];
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&pixel.to_ne_bytes());
            Ok(())
        })
    };
    match drawn {
        Ok(()) => {}
        Err(never) => match never {},
    }
    1
}

unsafe fn blit_etrle_palette_z_to_16(request: PaletteZRequest) -> u8 {
    let PaletteZRequest {
        destination,
        surface,
        depth,
        depth_surface,
        encoded,
        encoded_len,
        palette,
        frame,
        clip,
        depth_value,
        write_depth,
        mode,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(depth_span) = address_span(depth.addr(), depth_surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &depth_span)
        || overlaps(&destination_span, &encoded_span)
        || overlaps(&depth_span, &encoded_span)
        || validate_registered_surface(surface).is_err()
        || validate_registered_surface(depth_surface).is_err()
        || surface.width != depth_surface.width
        || surface.height != depth_surface.height
        || surface.pitch != depth_surface.pitch
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let consumed_len = {
        // SAFETY: Literal payload can remain uninitialized while the validated
        // control-byte walk stays within the declared source range.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };

    let mut referenced = [false; PALETTE_ENTRIES];
    {
        // SAFETY: Preflight only reads initialized depth words in the validated
        // target range before either target is mutably borrowed.
        let depth_storage = unsafe { slice::from_raw_parts(depth, depth_surface.bytes) };
        // SAFETY: Structural validation proved the control stream. The caller
        // initializes visible literals and prevents mutation between passes.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                let destination_offset = pixel_offset(surface, y, x)?;
                let offset = pixel_offset(depth_surface, y, x)?;
                let old_depth =
                    u16::from_ne_bytes([depth_storage[offset], depth_storage[offset + 1]]);
                if mode
                    .decision(
                        destination_span.start + destination_offset,
                        y,
                        frame,
                        clip,
                        old_depth,
                        depth_value,
                    )
                    .is_some()
                {
                    if let Some(index) = mode.palette_index(index) {
                        referenced[index] = true;
                    }
                }
                Ok(())
            })
        };
        if preflight.is_err() {
            return 0;
        }
    }

    let mut palette_values = [0u16; PALETTE_ENTRIES];
    if referenced.iter().any(|&entry| entry)
        && (palette.addr() == 0 || palette.addr() % mem::align_of::<u16>() != 0)
    {
        return 0;
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        let Some(address) = palette.addr().checked_add(index * mem::size_of::<u16>()) else {
            return 0;
        };
        let Some(entry_span) = address_span(address, mem::size_of::<u16>(), mem::align_of::<u16>())
        else {
            return 0;
        };
        if overlaps(&destination_span, &entry_span) || overlaps(&depth_span, &entry_span) {
            return 0;
        }
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        // SAFETY: Only depth-eligible visible indices are read. The contract
        // requires those entries to be live, initialized and immutable.
        palette_values[index] = unsafe { palette.add(index).read() };
    }

    // SAFETY: Both complete ranges are initialized, writable, exclusive and
    // disjoint. Preflight proved every visited pixel lies in both ranges.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    let depth = unsafe { slice::from_raw_parts_mut(depth, depth_surface.bytes) };
    // SAFETY: No target write can mutate the validated, disjoint source range.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let drawn: Result<(), Infallible> = unsafe {
        for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
            let offset = y as usize * surface.pitch as usize + x as usize * mem::size_of::<u16>();
            let old_depth = u16::from_ne_bytes([depth[offset], depth[offset + 1]]);
            let Some(mode_writes_depth) = mode.decision(
                destination_span.start + offset,
                y,
                frame,
                clip,
                old_depth,
                depth_value,
            ) else {
                return Ok(());
            };
            if let Some(value) =
                mode.written_depth(index, depth_value, write_depth, mode_writes_depth)
            {
                depth[offset..offset + mem::size_of::<u16>()].copy_from_slice(&value.to_ne_bytes());
            }
            let source = palette_values[usize::from(index)];
            let target = u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
            if let Some(pixel) = mode.pixel(index, source, target) {
                destination[offset..offset + mem::size_of::<u16>()]
                    .copy_from_slice(&pixel.to_ne_bytes());
            }
            Ok(())
        })
    };
    match drawn {
        Ok(()) => {}
        Err(never) => match never {},
    }
    1
}

unsafe fn blit_etrle_land_gradient_to_16(request: LandGradientRequest) -> u8 {
    let LandGradientRequest {
        destination,
        surface,
        depth,
        depth_surface,
        encoded,
        encoded_len,
        shade_tables,
        gradient_patch,
        gradient_offset_x,
        gradient_offset_y,
        tint,
        frame,
        clip,
        depth_value,
        write_depth,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &encoded_span)
        || validate_registered_surface(surface).is_err()
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let depth_span = if depth.is_null() {
        None
    } else {
        let Some(span) = address_span(depth.addr(), depth_surface.bytes, 1) else {
            return 0;
        };
        if overlaps(&destination_span, &span)
            || overlaps(&encoded_span, &span)
            || validate_registered_surface(depth_surface).is_err()
            || surface.width != depth_surface.width
            || surface.height != depth_surface.height
            || surface.pitch != depth_surface.pitch
        {
            return 0;
        }
        Some(span)
    };

    let consumed_len = {
        // SAFETY: Literal payload can remain uninitialized while the bounded
        // structural pass reads only initialized ETRLE control bytes.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };

    let Some(patch_span) = address_span(
        gradient_patch.addr(),
        LAND_GRADIENT_PATCH_ENTRIES * mem::size_of::<i16>(),
        mem::align_of::<i16>(),
    ) else {
        return 0;
    };
    if overlaps(&destination_span, &patch_span)
        || depth_span
            .as_ref()
            .is_some_and(|depth_span| overlaps(depth_span, &patch_span))
    {
        return 0;
    }
    let patch: [i16; LAND_GRADIENT_PATCH_ENTRIES] =
        std::array::from_fn(|index| unsafe { gradient_patch.add(index).read() });
    let flat = patch[1..].iter().all(|&entry| entry == patch[0]);

    let mut referenced = [[false; PALETTE_ENTRIES]; LAND_SHADE_TABLES];
    {
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                pixel_offset(surface, y, x)?;
                if depth_span.is_some() {
                    pixel_offset(depth_surface, y, x)?;
                }
                let dx = x
                    .checked_sub(frame.x)
                    .and_then(|column| column.checked_add(i64::from(gradient_offset_x)))
                    .ok_or(DrawError::Encoding)?;
                let dy = y
                    .checked_sub(frame.y)
                    .and_then(|row| row.checked_add(i64::from(gradient_offset_y)))
                    .ok_or(DrawError::Encoding)?;
                let bank = land_gradient_bank(&patch, dx, dy, flat)
                    .map(|bank| bank | usize::from(tint))
                    .filter(|&bank| bank < LAND_SHADE_TABLES)
                    .ok_or(DrawError::Encoding)?;
                referenced[bank][usize::from(index)] = true;
                Ok(())
            })
        };
        if preflight.is_err() {
            return 0;
        }
    }

    let mut palette_values = [[0u16; PALETTE_ENTRIES]; LAND_SHADE_TABLES];
    if referenced
        .iter()
        .any(|bank| bank.iter().any(|&entry| entry))
    {
        let Some(pointer_bytes) = LAND_SHADE_TABLES.checked_mul(mem::size_of::<*const u16>())
        else {
            return 0;
        };
        let Some(pointer_span) = address_span(
            shade_tables.addr(),
            pointer_bytes,
            mem::align_of::<*const u16>(),
        ) else {
            return 0;
        };
        if overlaps(&destination_span, &pointer_span)
            || depth_span
                .as_ref()
                .is_some_and(|depth_span| overlaps(depth_span, &pointer_span))
        {
            return 0;
        }

        for (bank, entries) in referenced.iter().enumerate() {
            if !entries.iter().any(|&entry| entry) {
                continue;
            }
            // SAFETY: The FFI contract provides all 48 initialized palette
            // pointers whenever at least one visible literal references a bank.
            let palette = unsafe { shade_tables.add(bank).read() };
            let Some(palette_span) = address_span(
                palette.addr(),
                PALETTE_ENTRIES * mem::size_of::<u16>(),
                mem::align_of::<u16>(),
            ) else {
                return 0;
            };
            if overlaps(&destination_span, &palette_span)
                || depth_span
                    .as_ref()
                    .is_some_and(|depth_span| overlaps(depth_span, &palette_span))
            {
                return 0;
            }
            for (index, &is_referenced) in entries.iter().enumerate() {
                if is_referenced {
                    // SAFETY: The selected table contains 256 initialized words
                    // and remains immutable for the duration of this call.
                    palette_values[bank][index] = unsafe { palette.add(index).read() };
                }
            }
        }
    }

    // SAFETY: The target ranges are initialized, writable, exclusive and
    // pairwise disjoint. Preflight proved every visited offset is in range.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    let mut depth_storage =
        depth_span.map(|_| unsafe { slice::from_raw_parts_mut(depth, depth_surface.bytes) });
    // SAFETY: Structural validation completed before either exclusive target
    // borrow, and the complete declared source is disjoint from both targets.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let drawn: Result<(), DrawError> = unsafe {
        for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
            let dx = x
                .checked_sub(frame.x)
                .and_then(|column| column.checked_add(i64::from(gradient_offset_x)))
                .ok_or(DrawError::Encoding)?;
            let dy = y
                .checked_sub(frame.y)
                .and_then(|row| row.checked_add(i64::from(gradient_offset_y)))
                .ok_or(DrawError::Encoding)?;
            let bank = land_gradient_bank(&patch, dx, dy, flat)
                .map(|bank| bank | usize::from(tint))
                .filter(|&bank| bank < LAND_SHADE_TABLES)
                .ok_or(DrawError::Encoding)?;
            let offset = pixel_offset(surface, y, x)?;
            if let Some(depth) = depth_storage.as_deref_mut() {
                let old_depth = u16::from_ne_bytes([depth[offset], depth[offset + 1]]);
                if old_depth > depth_value {
                    return Ok(());
                }
                if write_depth {
                    depth[offset..offset + mem::size_of::<u16>()]
                        .copy_from_slice(&depth_value.to_ne_bytes());
                }
            }
            let pixel = palette_values[bank][usize::from(index)];
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&pixel.to_ne_bytes());
            Ok(())
        })
    };
    if drawn.is_err() {
        return 0;
    }
    1
}

unsafe fn blit_etrle_tile_z_to_16(request: TileZRequest) -> u8 {
    let TileZRequest {
        destination,
        surface,
        depth,
        depth_surface,
        encoded,
        encoded_len,
        alpha,
        palette,
        palette_len,
        shade_table,
        shade_table_len,
        z_changes,
        z_change_len,
        first_z_strip_width,
        initial_z_change,
        frame,
        clip,
        depth_value,
        policy,
        ignore_shadows,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(depth_span) = address_span(depth.addr(), depth_surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    let Some(frame_right) = frame.x.checked_add(i64::from(frame.width)) else {
        return 0;
    };
    let Some(frame_bottom) = frame.y.checked_add(i64::from(frame.height)) else {
        return 0;
    };
    if overlaps(&destination_span, &depth_span)
        || overlaps(&destination_span, &encoded_span)
        || overlaps(&depth_span, &encoded_span)
        || validate_registered_surface(surface).is_err()
        || validate_registered_surface(depth_surface).is_err()
        || surface.width != depth_surface.width
        || surface.height != depth_surface.height
        || surface.pitch != depth_surface.pitch
        || validate_clip(surface, clip).is_err()
        || i64::from(clip.left) < frame.x
        || i64::from(clip.top) < frame.y
        || i64::from(clip.right) > frame_right
        || i64::from(clip.bottom) > frame_bottom
        || (!policy.is_shadow() && ignore_shadows)
    {
        return 0;
    }

    let alpha_span = match (policy.uses_alpha(), alpha) {
        (true, Some(external)) if external.len >= encoded_len => {
            let Some(span) = address_span(external.data.addr(), external.len, 1) else {
                return 0;
            };
            if overlaps(&destination_span, &span) || overlaps(&depth_span, &span) {
                return 0;
            }
            Some(span)
        }
        (false, None) => None,
        _ => return 0,
    };

    let Some(change_bytes) = z_change_len.checked_mul(mem::size_of::<i8>()) else {
        return 0;
    };
    let Some(changes_span) = address_span(z_changes.addr(), change_bytes, mem::align_of::<i8>())
    else {
        return 0;
    };
    if overlaps(&destination_span, &changes_span) || overlaps(&depth_span, &changes_span) {
        return 0;
    }

    let consumed_len = {
        // SAFETY: Structural validation reads only initialized ETRLE control
        // bytes before visible literal payload is inspected.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };

    // SAFETY: The FFI contract initializes every declared strip-change byte.
    let changes = unsafe { slice::from_raw_parts(z_changes, z_change_len) };
    let Ok(plan) = prepare_tile_depth_plan(
        changes,
        first_z_strip_width,
        initial_z_change,
        depth_value,
        policy.delta(),
        frame.x,
        clip,
    ) else {
        return 0;
    };

    let mut referenced = [false; PALETTE_ENTRIES];
    let mut shade_referenced = false;
    {
        // SAFETY: The complete depth target is initialized and remains
        // immutable until preflight ends.
        let depth_read = unsafe { slice::from_raw_parts(depth, depth_surface.bytes) };
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let mut cursor = TileDepthCursor::new(plan);
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal_offset(
                encoded_storage,
                frame,
                clip,
                |y, x, index, source_offset| {
                    let offset = pixel_offset(surface, y, x)?;
                    pixel_offset(depth_surface, y, x)?;
                    let level = cursor.level_at(y, x, clip.left, changes)?;
                    let old_depth =
                        u16::from_ne_bytes([depth_read[offset], depth_read[offset + 1]]);
                    if !policy.selected(destination_span.start + offset, y, old_depth, level) {
                        return Ok(());
                    }
                    if policy.is_marker(index) {
                        shade_referenced |= !ignore_shadows;
                    } else {
                        referenced[usize::from(index)] = true;
                        if policy.uses_alpha()
                            && alpha.is_none_or(|external| source_offset >= external.len)
                        {
                            return Err(DrawError::Encoding);
                        }
                    }
                    Ok(())
                },
            )
        };
        if preflight.is_err() {
            return 0;
        }
    }

    let mut palette_values = [0u16; PALETTE_ENTRIES];
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        if index >= palette_len {
            return 0;
        }
        let Some(byte_offset) = index.checked_mul(mem::size_of::<u16>()) else {
            return 0;
        };
        let Some(address) = palette.addr().checked_add(byte_offset) else {
            return 0;
        };
        let Some(entry_span) = address_span(address, mem::size_of::<u16>(), mem::align_of::<u16>())
        else {
            return 0;
        };
        if overlaps(&destination_span, &entry_span) || overlaps(&depth_span, &entry_span) {
            return 0;
        }
        // SAFETY: This selected entry is aligned, initialized and disjoint
        // from both writable targets for the duration of the call.
        palette_values[index] = unsafe { palette.add(index).read() };
    }

    let shade_span = if shade_referenced {
        if shade_table_len < SHADE_TABLE_ENTRIES {
            return 0;
        }
        let Some(span) = address_span(
            shade_table.addr(),
            SHADE_TABLE_ENTRIES * mem::size_of::<u16>(),
            mem::align_of::<u16>(),
        ) else {
            return 0;
        };
        if overlaps(&destination_span, &span) || overlaps(&depth_span, &span) {
            return 0;
        }
        Some(span)
    } else {
        None
    };

    // SAFETY: Preflight proved every visited target offset and all read
    // sources are disjoint from these complete exclusive target ranges.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    let depth = unsafe { slice::from_raw_parts_mut(depth, depth_surface.bytes) };
    let shade_table = shade_span.map(|_| {
        // SAFETY: A selected marker can only reach this branch after the full
        // initialized table was validated as disjoint from both targets.
        unsafe { slice::from_raw_parts(shade_table, SHADE_TABLE_ENTRIES) }
    });
    let alpha_storage = match (alpha_span, alpha) {
        (Some(_), Some(external)) => {
            // SAFETY: Selected alpha bytes are initialized by contract and the
            // complete immutable range is disjoint from both targets.
            Some(unsafe {
                slice::from_raw_parts(external.data.cast::<MaybeUninit<u8>>(), external.len)
            })
        }
        _ => None,
    };
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let mut cursor = TileDepthCursor::new(plan);
    let drawn: Result<(), DrawError> = unsafe {
        for_each_visible_literal_offset(
            encoded_storage,
            frame,
            clip,
            |y, x, index, source_offset| {
                let offset = pixel_offset(surface, y, x)?;
                let level = cursor.level_at(y, x, clip.left, changes)?;
                let old_depth = u16::from_ne_bytes([depth[offset], depth[offset + 1]]);
                if !policy.selected(destination_span.start + offset, y, old_depth, level) {
                    return Ok(());
                }
                depth[offset..offset + mem::size_of::<u16>()].copy_from_slice(&level.to_ne_bytes());
                if policy.is_marker(index) {
                    if !ignore_shadows {
                        let Some(shade_table) = shade_table else {
                            return Err(DrawError::Encoding);
                        };
                        let current =
                            u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
                        destination[offset..offset + mem::size_of::<u16>()]
                            .copy_from_slice(&shade_table[usize::from(current)].to_ne_bytes());
                    }
                    return Ok(());
                }

                let mut pixel = palette_values[usize::from(index)];
                if policy.uses_alpha() {
                    let Some(alpha) = alpha_storage.and_then(|storage| storage.get(source_offset))
                    else {
                        return Err(DrawError::Encoding);
                    };
                    // SAFETY: Preflight selected this initialized raw sidecar byte.
                    let alpha = alpha.assume_init();
                    let current =
                        u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
                    pixel = blend_trans_shadow_alpha(pixel, current, alpha);
                }
                destination[offset..offset + mem::size_of::<u16>()]
                    .copy_from_slice(&pixel.to_ne_bytes());
                Ok(())
            },
        )
    };
    if drawn.is_err() {
        return 0;
    }
    1
}

fn outline_obscured_decision(
    destination_address: usize,
    y: i64,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    old_depth: u16,
    depth_value: u16,
    clipped: bool,
) -> Option<bool> {
    let ordinary = if clipped {
        old_depth <= depth_value
    } else {
        old_depth < depth_value
    };
    if ordinary {
        return Some(true);
    }
    let row_phase = if clipped {
        let visible_top = frame.y.max(i64::from(clip.top));
        let visible_row = y.checked_sub(visible_top)?;
        (frame.y & 1 != 0) ^ (visible_row & 1 != 0)
    } else {
        y & 1 != 0
    };
    ((destination_address & 2 != 0) == row_phase).then_some(false)
}

unsafe fn blit_etrle_outline_obscured_z_to_16(request: OutlineObscuredZRequest) -> u8 {
    let OutlineObscuredZRequest {
        destination,
        surface,
        depth,
        depth_surface,
        encoded,
        encoded_len,
        palette,
        frame,
        clip,
        depth_value,
        outline_color,
        draw_outline,
        clipped,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(depth_span) = address_span(depth.addr(), depth_surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &depth_span)
        || overlaps(&destination_span, &encoded_span)
        || overlaps(&depth_span, &encoded_span)
        || validate_registered_surface(surface).is_err()
        || validate_registered_surface(depth_surface).is_err()
        || surface.width != depth_surface.width
        || surface.height != depth_surface.height
        || surface.pitch != depth_surface.pitch
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let consumed_len = {
        // SAFETY: Literal payload can remain uninitialized while the validated
        // control-byte walk stays within the declared source range.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };

    let mut referenced = [false; PALETTE_ENTRIES];
    {
        // SAFETY: Preflight only reads initialized depth words in the validated
        // target range before either target is mutably borrowed.
        let depth_storage = unsafe { slice::from_raw_parts(depth, depth_surface.bytes) };
        // SAFETY: Structural validation proved the control stream. The caller
        // initializes visible literals and prevents mutation between passes.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                let destination_offset = pixel_offset(surface, y, x)?;
                let depth_offset = pixel_offset(depth_surface, y, x)?;
                let old_depth = u16::from_ne_bytes([
                    depth_storage[depth_offset],
                    depth_storage[depth_offset + 1],
                ]);
                if index != 254
                    && outline_obscured_decision(
                        destination_span.start + destination_offset,
                        y,
                        frame,
                        clip,
                        old_depth,
                        depth_value,
                        clipped,
                    )
                    .is_some()
                {
                    referenced[usize::from(index)] = true;
                }
                Ok(())
            })
        };
        if preflight.is_err() {
            return 0;
        }
    }

    let mut palette_values = [0u16; PALETTE_ENTRIES];
    if referenced.iter().any(|&entry| entry)
        && (palette.addr() == 0 || palette.addr() % mem::align_of::<u16>() != 0)
    {
        return 0;
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        let Some(address) = palette.addr().checked_add(index * mem::size_of::<u16>()) else {
            return 0;
        };
        let Some(entry_span) = address_span(address, mem::size_of::<u16>(), mem::align_of::<u16>())
        else {
            return 0;
        };
        if overlaps(&destination_span, &entry_span) || overlaps(&depth_span, &entry_span) {
            return 0;
        }
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        // SAFETY: Only selected visible non-marker entries are read. The
        // contract requires those entries to be live, initialized and immutable.
        palette_values[index] = unsafe { palette.add(index).read() };
    }

    // SAFETY: Both complete ranges are initialized, writable, exclusive and
    // disjoint. Preflight proved every visited pixel lies in both ranges.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    let depth = unsafe { slice::from_raw_parts_mut(depth, depth_surface.bytes) };
    // SAFETY: No target write can mutate the validated, disjoint source range.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let drawn: Result<(), Infallible> = unsafe {
        for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
            let offset = y as usize * surface.pitch as usize + x as usize * mem::size_of::<u16>();
            let old_depth = u16::from_ne_bytes([depth[offset], depth[offset + 1]]);
            let Some(ordinary) = outline_obscured_decision(
                destination_span.start + offset,
                y,
                frame,
                clip,
                old_depth,
                depth_value,
                clipped,
            ) else {
                return Ok(());
            };

            if index == 254 {
                if ordinary {
                    depth[offset..offset + mem::size_of::<u16>()]
                        .copy_from_slice(&depth_value.to_ne_bytes());
                }
                if draw_outline {
                    destination[offset..offset + mem::size_of::<u16>()]
                        .copy_from_slice(&outline_color.to_ne_bytes());
                }
                return Ok(());
            }

            let written_depth = if clipped {
                Some((depth_value & 0xff00) | u16::from(index))
            } else {
                ordinary.then_some(depth_value)
            };
            if let Some(value) = written_depth {
                depth[offset..offset + mem::size_of::<u16>()].copy_from_slice(&value.to_ne_bytes());
            }
            let pixel = palette_values[usize::from(index)];
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&pixel.to_ne_bytes());
            Ok(())
        })
    };
    match drawn {
        Ok(()) => {}
        Err(never) => match never {},
    }
    1
}

fn blend_trans_shadow_alpha(fresh: u16, old: u16, alpha: u8) -> u16 {
    // P710's asymmetric long-double/float path reduces to this expression for
    // every byte alpha and independent RGB565 channel pair at default rounding.
    let alpha = u32::from(alpha);
    let channel = |shift: u32, mask: u32| {
        let fresh = (u32::from(fresh) >> shift) & mask;
        let old = (u32::from(old) >> shift) & mask;
        (alpha * fresh + (255 - alpha) * old + 127) / 255
    };
    (channel(0, 31) | (channel(5, 63) << 5) | (channel(11, 31) << 11)) as u16
}

fn blend_trans_shadow_127(fresh: u16, old: u16) -> u16 {
    blend_trans_shadow_alpha(fresh, old, 127)
}

unsafe fn blit_etrle_trans_shadow_to_16(request: TransShadowRequest) -> u8 {
    let TransShadowRequest {
        destination,
        surface,
        depth,
        depth_surface,
        encoded,
        encoded_len,
        alpha,
        palette,
        palette_len,
        shade_table,
        shade_table_len,
        frame,
        clip,
        depth_value,
        policy,
        ignore_shadows,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &encoded_span)
        || validate_registered_surface(surface).is_err()
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let depth_span = if policy.uses_depth() {
        let Some(span) = address_span(depth.addr(), depth_surface.bytes, 1) else {
            return 0;
        };
        if validate_registered_surface(depth_surface).is_err()
            || surface.width != depth_surface.width
            || surface.height != depth_surface.height
            || surface.pitch != depth_surface.pitch
            || overlaps(&destination_span, &span)
            || overlaps(&encoded_span, &span)
        {
            return 0;
        }
        Some(span)
    } else {
        if !depth.is_null()
            || depth_surface.bytes != 0
            || depth_surface.pitch != 0
            || depth_surface.width != 0
            || depth_surface.height != 0
        {
            return 0;
        }
        None
    };

    let alpha_span = if let Some(external) = alpha {
        let Some(span) = address_span(external.data.addr(), external.len, 1) else {
            return 0;
        };
        if overlaps(&destination_span, &span)
            || depth_span
                .as_ref()
                .is_some_and(|depth_span| overlaps(depth_span, &span))
        {
            return 0;
        }
        Some(span)
    } else {
        None
    };

    let consumed_len = {
        // SAFETY: Literal payload can remain uninitialized while the validated
        // control-byte walk stays within the declared source range.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };
    if let Some(external) = alpha {
        // SAFETY: Structural validation proved every inspected source control
        // byte before the historical alpha-cursor alignment is evaluated.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        if unsafe {
            validate_trans_shadow_alpha_alignment(encoded_storage, frame, clip, external.len)
        }
        .is_err()
        {
            return 0;
        }
    }

    let mut referenced = [false; PALETTE_ENTRIES];
    let mut shade_referenced = false;
    {
        let depth_storage = if policy.uses_depth() {
            // SAFETY: Depth is read-only during preflight and its complete
            // initialized range was validated as disjoint from other targets.
            Some(unsafe { slice::from_raw_parts(depth, depth_surface.bytes) })
        } else {
            None
        };
        // SAFETY: Structural validation proved the control stream. The caller
        // initializes visible literals and prevents mutation between passes.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let mut inspect = |y, x, index| {
            let destination_offset = pixel_offset(surface, y, x)?;
            let old_depth = if let Some(depth_storage) = depth_storage {
                let offset = pixel_offset(depth_surface, y, x)?;
                u16::from_ne_bytes([depth_storage[offset], depth_storage[offset + 1]])
            } else {
                0
            };
            if !policy.selected(
                destination_span.start + destination_offset,
                y,
                index,
                old_depth,
                depth_value,
            ) {
                return Ok(());
            }
            if index == 254 {
                shade_referenced |= policy.shades_marker(old_depth, depth_value, ignore_shadows);
            } else {
                referenced[usize::from(index)] = true;
            }
            Ok(())
        };
        let preflight: Result<(), DrawError> = if alpha.is_some() {
            unsafe {
                for_each_visible_trans_shadow_alpha(
                    encoded_storage,
                    frame,
                    clip,
                    |y, x, index, _| inspect(y, x, index),
                )
            }
        } else {
            unsafe {
                for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                    inspect(y, x, index)
                })
            }
        };
        if preflight.is_err() {
            return 0;
        }
    }

    let mut palette_values = [0u16; PALETTE_ENTRIES];
    if referenced.iter().any(|&entry| entry)
        && (palette.is_null() || palette.addr() % mem::align_of::<u16>() != 0)
    {
        return 0;
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if !is_referenced {
            continue;
        }
        if index >= palette_len {
            return 0;
        }
        let Some(address) = palette.addr().checked_add(index * mem::size_of::<u16>()) else {
            return 0;
        };
        let Some(entry_span) = address_span(address, mem::size_of::<u16>(), mem::align_of::<u16>())
        else {
            return 0;
        };
        if overlaps(&destination_span, &entry_span)
            || depth_span
                .as_ref()
                .is_some_and(|depth_span| overlaps(depth_span, &entry_span))
        {
            return 0;
        }
    }
    for (index, is_referenced) in referenced.into_iter().enumerate() {
        if is_referenced {
            // SAFETY: Only selected non-marker entries are copied, after their
            // individual live spans were validated against both writable targets.
            palette_values[index] = unsafe { palette.add(index).read() };
        }
    }

    let shade_table_span = if shade_referenced {
        if shade_table_len < SHADE_TABLE_ENTRIES {
            return 0;
        }
        let Some(span) = address_span(
            shade_table.addr(),
            SHADE_TABLE_ENTRIES * mem::size_of::<u16>(),
            mem::align_of::<u16>(),
        ) else {
            return 0;
        };
        if overlaps(&destination_span, &span)
            || depth_span
                .as_ref()
                .is_some_and(|depth_span| overlaps(depth_span, &span))
        {
            return 0;
        }
        Some(span)
    } else {
        None
    };

    // SAFETY: Preflight proved all visited offsets and every live read source
    // is disjoint from the complete exclusive target ranges.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    let mut depth_storage = if policy.uses_depth() {
        Some(unsafe { slice::from_raw_parts_mut(depth, depth_surface.bytes) })
    } else {
        None
    };
    let shade_table = shade_table_span.map(|_| {
        // SAFETY: The full table is aligned, initialized, immutable and disjoint
        // from both targets whenever a selected marker can read it.
        unsafe { slice::from_raw_parts(shade_table, SHADE_TABLE_ENTRIES) }
    });
    let alpha_storage: Option<&[MaybeUninit<u8>]> = match (alpha_span, alpha) {
        (Some(_), Some(external)) => {
            // SAFETY: The declared raw sidecar is live and disjoint from both
            // targets. Only selected bytes are assumed initialized below.
            Some(unsafe {
                slice::from_raw_parts(external.data.cast::<MaybeUninit<u8>>(), external.len)
            })
        }
        _ => None,
    };
    // SAFETY: No target write can mutate the validated, disjoint source range.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let mut draw_pixel =
        |y: i64, x: i64, index: u8, alpha_offset: Option<usize>| -> Result<(), DrawError> {
            let offset = pixel_offset(surface, y, x)?;
            let old_depth = depth_storage.as_deref().map_or(0, |depth| {
                u16::from_ne_bytes([depth[offset], depth[offset + 1]])
            });
            if !policy.selected(
                destination_span.start + offset,
                y,
                index,
                old_depth,
                depth_value,
            ) {
                return Ok(());
            }
            if policy.writes_depth() {
                let Some(depth) = depth_storage.as_deref_mut() else {
                    return Err(DrawError::Surface);
                };
                depth[offset..offset + mem::size_of::<u16>()]
                    .copy_from_slice(&depth_value.to_ne_bytes());
            }
            if index == 254 {
                if policy.shades_marker(old_depth, depth_value, ignore_shadows) {
                    let Some(shade_table) = shade_table else {
                        return Err(DrawError::Encoding);
                    };
                    let current =
                        u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
                    let pixel = shade_table[usize::from(current)];
                    destination[offset..offset + mem::size_of::<u16>()]
                        .copy_from_slice(&pixel.to_ne_bytes());
                }
                return Ok(());
            }

            let mut pixel = palette_values[usize::from(index)];
            if let Some(alpha_storage) = alpha_storage {
                let Some(alpha_offset) = alpha_offset else {
                    return Err(DrawError::Encoding);
                };
                let Some(alpha) = alpha_storage.get(alpha_offset) else {
                    return Err(DrawError::Encoding);
                };
                // SAFETY: The external-alpha contract initializes every byte
                // selected for a visible non-marker literal.
                let alpha = unsafe { alpha.assume_init() };
                let current = u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
                pixel = blend_trans_shadow_alpha(pixel, current, alpha);
            } else if policy.blends_with_fixed_alpha() {
                let current = u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
                pixel = blend_trans_shadow_127(pixel, current);
            }
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&pixel.to_ne_bytes());
            Ok(())
        };
    let drawn = if alpha.is_some() {
        unsafe {
            for_each_visible_trans_shadow_alpha(
                encoded_storage,
                frame,
                clip,
                |y, x, index, alpha_offset| draw_pixel(y, x, index, Some(alpha_offset)),
            )
        }
    } else {
        unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, index| {
                draw_pixel(y, x, index, None)
            })
        }
    };
    if drawn.is_err() {
        return 0;
    }
    1
}

unsafe fn blit_etrle_table_z_to_16(request: TableZRequest) -> u8 {
    let TableZRequest {
        destination,
        surface,
        depth,
        depth_surface,
        encoded,
        encoded_len,
        table,
        table_len,
        frame,
        clip,
        depth_value,
        write_depth,
    } = request;
    let Some(destination_span) = address_span(destination.addr(), surface.bytes, 1) else {
        return 0;
    };
    let Some(depth_span) = address_span(depth.addr(), depth_surface.bytes, 1) else {
        return 0;
    };
    let Some(encoded_span) = address_span(encoded.addr(), encoded_len, 1) else {
        return 0;
    };
    if overlaps(&destination_span, &depth_span)
        || overlaps(&destination_span, &encoded_span)
        || overlaps(&depth_span, &encoded_span)
        || validate_registered_surface(surface).is_err()
        || validate_registered_surface(depth_surface).is_err()
        || surface.width != depth_surface.width
        || surface.height != depth_surface.height
        || surface.pitch != depth_surface.pitch
        || validate_clip(surface, clip).is_err()
        || frame.x.checked_add(i64::from(frame.width)).is_none()
        || frame.y.checked_add(i64::from(frame.height)).is_none()
    {
        return 0;
    }

    let consumed_len = {
        // SAFETY: Literal payload can remain uninitialized while the validated
        // control-byte walk stays within the declared source range.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), encoded_len) };
        let Ok(consumed) = (unsafe { validate_etrle(encoded_storage, frame) }) else {
            return 0;
        };
        consumed
    };
    let Some(_) = address_span(encoded.addr(), consumed_len, 1) else {
        return 0;
    };
    if table_len < SHADE_TABLE_ENTRIES {
        return 0;
    }
    let Some(table_span) = address_span(
        table.addr(),
        SHADE_TABLE_ENTRIES * mem::size_of::<u16>(),
        mem::align_of::<u16>(),
    ) else {
        return 0;
    };
    if overlaps(&destination_span, &table_span) || overlaps(&depth_span, &table_span) {
        return 0;
    }

    {
        // SAFETY: Structural validation proved the control stream. The caller
        // initializes visible literals and prevents mutation between passes.
        let encoded_storage =
            unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
        let preflight: Result<(), DrawError> = unsafe {
            for_each_visible_literal(encoded_storage, frame, clip, |y, x, _| {
                pixel_offset(surface, y, x)?;
                pixel_offset(depth_surface, y, x)?;
                Ok(())
            })
        };
        if preflight.is_err() {
            return 0;
        }
    }

    // SAFETY: Both complete ranges are initialized, writable, exclusive and
    // disjoint. Preflight proved every visited pixel lies in both ranges.
    let destination = unsafe { slice::from_raw_parts_mut(destination, surface.bytes) };
    let depth = unsafe { slice::from_raw_parts_mut(depth, depth_surface.bytes) };
    // SAFETY: The full table is aligned, initialized, immutable and disjoint
    // from both exclusive target ranges for the duration of this call.
    let table = unsafe { slice::from_raw_parts(table, SHADE_TABLE_ENTRIES) };
    // SAFETY: No target write can mutate the validated, disjoint source range.
    let encoded_storage =
        unsafe { slice::from_raw_parts(encoded.cast::<MaybeUninit<u8>>(), consumed_len) };
    let drawn: Result<(), Infallible> = unsafe {
        for_each_visible_literal(encoded_storage, frame, clip, |y, x, _| {
            let offset = y as usize * surface.pitch as usize + x as usize * mem::size_of::<u16>();
            let old_depth = u16::from_ne_bytes([depth[offset], depth[offset + 1]]);
            if old_depth >= depth_value {
                return Ok(());
            }
            let current = u16::from_ne_bytes([destination[offset], destination[offset + 1]]);
            let pixel = table[usize::from(current)];
            if write_depth {
                depth[offset..offset + mem::size_of::<u16>()]
                    .copy_from_slice(&depth_value.to_ne_bytes());
            }
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&pixel.to_ne_bytes());
            Ok(())
        })
    };
    match drawn {
        Ok(()) => {}
        Err(never) => match never {},
    }
    1
}

/// Shade every visible ETRLE literal through the RGB565 shade table.
///
/// Transparent ETRLE runs preserve the destination. Literal values do not select
/// a palette entry; indices 0, 254 and 255 are shaded like every other literal.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements are
/// identical to [`ja2_blt_etrle_outline_shadow_to_16`].
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_shadow_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
) -> u8 {
    unsafe {
        blit_etrle_shadow_to_16(
            ShadowRequest {
                destination,
                surface,
                encoded,
                encoded_len,
                shade_table,
                shade_table_len,
                frame,
                clip,
            },
            true,
        )
    }
}

/// Draw palette colors behind P710's inclusive unsigned Z test.
///
/// Every visible ETRLE literal draws when its depth is less than or equal to
/// `depth_value`. Transparent runs preserve both targets. A successful draw also
/// stores `depth_value` when `write_depth` is exactly 1; only 0 and 1 are valid.
///
/// # Safety
/// Every pointer and length must describe a live allocation. Both target ranges
/// are initialized and writable. On a successful call they are exclusively
/// accessible for their full declared capacities, including the depth target in
/// NB mode. Every ETRLE control byte inspected during structural validation and
/// every visible literal byte must be initialized. If the palette is non-null and
/// aligned, its allocation extends through every referenced entry and those entries
/// are initialized even when the call is later rejected for overlap; entries above
/// the highest referenced index need not exist. The palette may be null when no
/// entry is referenced. Null target or encoded pointers and overlap may be supplied
/// only as checked rejection cases. Success requires both targets and the complete
/// encoded range to be mutually disjoint. Every referenced palette entry is
/// disjoint from both targets. Target width, height and pitch must match, while
/// their capacities may differ. Inputs may not be mutated or accessed concurrently
/// during the call. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_palette_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: u8,
) -> u8 {
    let write_depth = match write_depth {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_palette_z_to_16(PaletteZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            palette,
            frame,
            clip,
            depth_value,
            write_depth,
            mode: PaletteZMode::Copy,
        })
    }
}

/// Draw land pixels through P710's per-pixel shade-bank gradient.
///
/// The 4x4 signed patch is sampled in the original diagonal cell lattice. The
/// selected bank is bitwise combined with `tint`. When `depth` is non-null,
/// visible literals draw at unsigned depth less than or equal to `depth_value`;
/// selected pixels also update depth when `write_depth` is exactly 1. A null
/// depth pointer disables both the test and write. Only 0 and 1 are valid for
/// `write_depth`.
///
/// # Safety
/// Every pointer and declared range must remain live for the call. The color
/// target is initialized, writable and exclusively accessible. A non-null depth
/// target has the same width, height and pitch and is likewise initialized,
/// writable and exclusive. The targets and complete encoded range are mutually
/// disjoint. The gradient patch contains 16 aligned, initialized entries and is
/// disjoint from both targets. Whenever a visible literal references a shade
/// bank, `shade_tables` contains 48 aligned, initialized pointers; each selected
/// palette contains 256 aligned, initialized RGB565 words and its complete range
/// is disjoint from both targets. Every inspected ETRLE control byte and visible
/// literal is initialized. Inputs are immutable and may not be accessed
/// concurrently while targets are written. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_land_gradient_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    shade_tables: *const *const u16,
    gradient_patch: *const i16,
    gradient_offset_x: i16,
    gradient_offset_y: i16,
    tint: u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: u8,
) -> u8 {
    let write_depth = match write_depth {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_land_gradient_to_16(LandGradientRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            shade_tables,
            gradient_patch,
            gradient_offset_x,
            gradient_offset_y,
            tint,
            frame,
            clip,
            depth_value,
            write_depth,
        })
    }
}

/// Draw a P710 tile through its per-strip depth sequence.
///
/// Policies 0 through 6 select Inc, Same, Obscure, Shadow,
/// ShadowObscure, Alpha and AlphaObscure. The first three policies use depth
/// steps of 80; the shadow and alpha families use steps of 8 after the initial
/// signed step of 80. Alpha bytes are indexed by the raw color-stream offset,
/// matching P710 rather than decoding a second ETRLE stream. Only the alpha
/// policies accept a non-null `alpha` range. Only the four shadow-family
/// policies accept `ignore_shadows` set to 1.
///
/// # Safety
/// Both target ranges are initialized, writable and exclusively accessible for
/// their full declared capacities. They have identical geometry and do not
/// overlap each other or any read source. The complete encoded range and every
/// declared strip-change byte are live, initialized and immutable for the call.
/// `palette_len` covers every selected non-marker entry. When a selected marker
/// can shade, `shade_table_len` covers 65,536 aligned, initialized entries. For
/// alpha policies, the complete alpha range is live and immutable and every
/// selected sidecar byte is initialized. Read-only inputs may overlap each other.
/// No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_tile_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    alpha: *const u8,
    alpha_len: usize,
    palette: *const u16,
    palette_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    z_changes: *const i8,
    z_change_len: usize,
    first_z_strip_width: u8,
    initial_z_change: i8,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    policy: u8,
    ignore_shadows: u8,
) -> u8 {
    let policy = match policy {
        0 => TileZPolicy::Inc,
        1 => TileZPolicy::Same,
        2 => TileZPolicy::Obscure,
        3 => TileZPolicy::Shadow,
        4 => TileZPolicy::ShadowObscure,
        5 => TileZPolicy::Alpha,
        6 => TileZPolicy::AlphaObscure,
        _ => return 0,
    };
    let ignore_shadows = match ignore_shadows {
        0 => false,
        1 => true,
        _ => return 0,
    };
    let alpha = if policy.uses_alpha() {
        Some(ExternalAlpha {
            data: alpha,
            len: alpha_len,
        })
    } else if alpha.addr() == 0 && alpha_len == 0 {
        None
    } else {
        return 0;
    };
    unsafe {
        blit_etrle_tile_z_to_16(TileZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            alpha,
            palette,
            palette_len,
            shade_table,
            shade_table_len,
            z_changes,
            z_change_len,
            first_z_strip_width,
            initial_z_change,
            frame,
            clip,
            depth_value,
            policy,
            ignore_shadows,
        })
    }
}

/// Draw palette colors and P710 outline markers behind an inclusive Z test.
///
/// Literal index 254 writes `outline_color` only when `draw_outline` is exactly
/// 1, never reads the palette and never changes depth. Other selected literals
/// use their palette colors. With `write_depth` set to 1, their stored depth is
/// `(depth_value & 0xff00) | index`; with 0, depth remains unchanged. Only 0 and
/// 1 are valid for `write_depth`.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements
/// are identical to [`ja2_blt_etrle_palette_z_to_16`].
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_outline_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    outline_color: u16,
    draw_outline: u8,
    write_depth: u8,
) -> u8 {
    let write_depth = match write_depth {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_palette_z_to_16(PaletteZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            palette,
            frame,
            clip,
            depth_value,
            write_depth,
            mode: PaletteZMode::Outline {
                color: outline_color,
                draw: draw_outline == 1,
            },
        })
    }
}

/// Blend palette colors behind P710's inclusive unsigned Z test.
///
/// Every visible ETRLE literal draws when its depth is less than or equal to
/// `depth_value`. The written RGB565 word is the sum of the masked half source
/// and target words. Transparent runs preserve both targets. A successful draw
/// also stores `depth_value` when `write_depth` is exactly 1; only 0 and 1 are
/// valid.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements
/// are identical to [`ja2_blt_etrle_palette_z_to_16`].
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_translucent_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: u8,
    translucent_mask: u32,
) -> u8 {
    let write_depth = match write_depth {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_palette_z_to_16(PaletteZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            palette,
            frame,
            clip,
            depth_value,
            write_depth,
            mode: PaletteZMode::Translucent {
                mask: translucent_mask,
            },
        })
    }
}

/// Copy every second palette pixel behind P710's inclusive unsigned Z test.
///
/// The checker uses bit 1 of the actual target address. Its first visible row
/// keeps `frame.y` parity, including when clipping removed earlier rows. A
/// selected literal draws when its depth is less than or equal to
/// `depth_value`. A successful draw also stores `depth_value` when
/// `write_depth` is exactly 1; only 0 and 1 are valid.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements
/// are identical to [`ja2_blt_etrle_palette_z_to_16`].
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_pixelate_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: u8,
) -> u8 {
    let write_depth = match write_depth {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_palette_z_to_16(PaletteZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            palette,
            frame,
            clip,
            depth_value,
            write_depth,
            mode: PaletteZMode::Pixelate,
        })
    }
}

/// Copy palette colors with P710's obscured Z and checker policy.
///
/// Every visible ETRLE literal with depth strictly below `depth_value` draws
/// and stores `depth_value`. At equal or greater depth, only pixels selected by
/// bit 1 of the actual target address and the actual target-row parity draw;
/// those checker-only pixels preserve their depth. Transparent runs preserve
/// both targets.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements
/// are identical to [`ja2_blt_etrle_palette_z_to_16`].
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_obscured_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
) -> u8 {
    unsafe {
        blit_etrle_palette_z_to_16(PaletteZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            palette,
            frame,
            clip,
            depth_value,
            write_depth: true,
            mode: PaletteZMode::Obscured,
        })
    }
}

/// Draw P710 OutlineObscured colors with its entry-specific Z policy.
///
/// Literal index 254 writes `outline_color` only when `draw_outline` is exactly
/// 1 and never reads the palette. Other literals use their palette colors.
/// Unclipped semantics admit `old_depth < depth_value`; checker-only pixels keep
/// their old depth. Clipped semantics admit equality, preserve the original
/// frame-row checker phase after top clipping, and stamp every selected
/// non-marker depth as `(depth_value & 0xff00) | index`. Marker pixels use the
/// ordinary depth write in both modes. Only 0 and 1 are valid for
/// `clipped_semantics`.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements
/// are identical to [`ja2_blt_etrle_palette_z_to_16`].
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_outline_obscured_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    outline_color: u16,
    draw_outline: u8,
    clipped_semantics: u8,
) -> u8 {
    let clipped = match clipped_semantics {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_outline_obscured_z_to_16(OutlineObscuredZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            palette,
            frame,
            clip,
            depth_value,
            outline_color,
            draw_outline: draw_outline == 1,
            clipped,
        })
    }
}

/// Draw the non-alpha P710 TransShadow family.
///
/// Policy 0 is plain, 1 writes Z below a strict depth boundary, 2 draws without
/// writing Z at or below the boundary, 3 adds the obscured checker, and 4 uses
/// that checker with P710's fixed alpha-127 blend. Literal 254 uses the shade
/// table instead of the palette. Only 0 and 1 are valid for `ignore_shadows`.
/// Plain policy requires a null depth pointer and an all-zero depth descriptor;
/// every other policy requires matching color and depth surfaces.
///
/// # Safety
/// Target ranges are initialized, writable and exclusively accessible for their
/// complete declared capacities. The complete encoded range is live and every
/// inspected control byte is initialized; visible literal bytes are initialized
/// after structural validation. `palette_len` covers every selected non-marker
/// entry, and `shade_table_len` covers 65,536 entries when a selected marker can
/// shade. Read sources are aligned where required, immutable for the call and
/// disjoint from both writable targets. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_trans_shadow_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    palette_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    policy: u8,
    ignore_shadows: u8,
) -> u8 {
    let policy = match policy {
        0 => TransShadowPolicy::Plain,
        1 => TransShadowPolicy::WriteZ,
        2 => TransShadowPolicy::NoWriteZ,
        3 => TransShadowPolicy::Obscured,
        4 => TransShadowPolicy::ObscuredTest,
        _ => return 0,
    };
    let ignore_shadows = match ignore_shadows {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_trans_shadow_to_16(TransShadowRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            alpha: None,
            palette,
            palette_len,
            shade_table,
            shade_table_len,
            frame,
            clip,
            depth_value,
            policy,
            ignore_shadows,
        })
    }
}

/// Draw the P710 TransShadow family with its raw external-alpha sidecar.
///
/// Policies 0 through 3 are plain, write-Z, no-write-Z and obscured. The alpha
/// bytes follow P710's source-ETRLE byte cursor, including its cumulative
/// left-clipping shift; they are not decoded as a second ETRLE image. Literal
/// 254 never reads alpha. Only 0 and 1 are valid for `ignore_shadows`.
///
/// # Safety
/// Target, source, palette and shade-table requirements match
/// [`ja2_blt_etrle_trans_shadow_to_16`]. The complete `alpha` range is live and
/// immutable for the call and disjoint from both writable targets, but it may
/// overlap other read-only sources. Every alpha byte selected for a visible
/// non-marker literal is initialized. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_trans_shadow_alpha_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    alpha: *const u8,
    alpha_len: usize,
    palette: *const u16,
    palette_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    policy: u8,
    ignore_shadows: u8,
) -> u8 {
    let policy = match policy {
        0 => TransShadowPolicy::Plain,
        1 => TransShadowPolicy::WriteZ,
        2 => TransShadowPolicy::NoWriteZ,
        3 => TransShadowPolicy::Obscured,
        _ => return 0,
    };
    let ignore_shadows = match ignore_shadows {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_trans_shadow_to_16(TransShadowRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            alpha: Some(ExternalAlpha {
                data: alpha,
                len: alpha_len,
            }),
            palette,
            palette_len,
            shade_table,
            shade_table_len,
            frame,
            clip,
            depth_value,
            policy,
            ignore_shadows,
        })
    }
}

/// Apply a 65,536-entry RGB565 table behind P710's strict Z test.
///
/// Every visible ETRLE literal draws only when its unsigned depth is less than
/// `depth_value`. Transparent runs preserve both targets. A successful draw also
/// stores `depth_value` when `write_depth` is exactly 1; only 0 and 1 are valid.
///
/// # Safety
/// Every pointer and length must describe a live allocation. Both target ranges
/// are initialized and writable. On a successful call they are exclusively
/// accessible for the full declared capacities, including the depth target in NB
/// mode. Every encoded byte inspected by the function is initialized. The first
/// 65,536 table entries are aligned, initialized and immutable for the call.
/// Overlap may be supplied only as a checked rejection case: success requires both
/// targets, the complete encoded range and the complete table to be mutually
/// disjoint wherever one range is writable. Target width, height and pitch must
/// match, while their capacities may differ. Source initialization and concurrency
/// otherwise follow [`ja2_blt_etrle_shadow_to_16`]. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_table_z_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    depth: *mut u8,
    depth_surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    table: *const u16,
    table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    depth_value: u16,
    write_depth: u8,
) -> u8 {
    let write_depth = match write_depth {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_table_z_to_16(TableZRequest {
            destination,
            surface,
            depth,
            depth_surface,
            encoded,
            encoded_len,
            table,
            table_len,
            frame,
            clip,
            depth_value,
            write_depth,
        })
    }
}

/// Return 1 on success, 0 on rejection. Validate the complete stream before writing.
///
/// # Safety
/// `destination` and `encoded` must each describe a live allocation for the
/// declared length. The destination must be initialized and writable, and no other
/// access to it is allowed during the call. Every ETRLE control byte that
/// validation can inspect must be initialized. If structural validation succeeds,
/// every visible literal byte must also be initialized. Clipped literal bytes and
/// unused trailing bytes may be uninitialized. Neither input may be mutated or
/// accessed concurrently.
/// Overlap with the consumed encoded prefix or a referenced palette entry is a
/// checked rejection. If a visible opaque ETRLE pixel references the palette, its
/// pointer is aligned and the allocation extends through every referenced entry.
/// Those referenced entries are initialized; other allocated entries need not be.
/// No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
) -> u8 {
    unsafe {
        blit_etrle_to_16(
            BlitRequest {
                destination,
                surface,
                encoded,
                encoded_len,
                palette,
                frame,
                clip,
            },
            DrawMode::Palette,
        )
    }
}

/// Draw P710 outline markers while retaining the transparent ETRLE contract.
///
/// Literal index 254 writes `outline_color` only when `draw_outline` is exactly 1;
/// otherwise it preserves the destination. Other literal indices use the palette.
///
/// # Safety
/// The pointer, initialization, concurrency, overlap and lifetime requirements are
/// identical to [`ja2_blt_etrle_to_16`]. Palette entry 254 is not referenced for an
/// outline marker.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_outline_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    palette: *const u16,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    outline_color: u16,
    draw_outline: u8,
) -> u8 {
    unsafe {
        blit_etrle_to_16(
            BlitRequest {
                destination,
                surface,
                encoded,
                encoded_len,
                palette,
                frame,
                clip,
            },
            DrawMode::Outline {
                color: outline_color,
                // P710 compares the BOOLEAN byte with TRUE instead of treating
                // every nonzero value as enabled.
                draw: draw_outline == 1,
            },
        )
    }
}

/// Shade visible P710 outline-shadow literals through the RGB565 shade table.
///
/// Literal index 254 is preserved unless `shade_marker` is exactly 1. Transparent
/// ETRLE runs always preserve the destination. Other `shade_marker` values are
/// rejected.
///
/// # Safety
/// `destination` and `encoded` have the pointer, initialization, concurrency and
/// lifetime requirements of [`ja2_blt_etrle_to_16`]. A declared overlap between
/// those ranges is a checked rejection. If the call reaches a visible shaded
/// literal, the first 65,536 entries denoted by `shade_table` and
/// `shade_table_len` must be aligned, live, initialized and immutable for the call.
/// Rust reads only that prefix and checks its disjointness from the destination
/// before borrowing either range. A short, null, misaligned or overlapping table
/// is rejected before it is read. A table is not required when clipping,
/// transparency and marker preservation produce no write. No pointer is retained.
#[no_mangle]
pub unsafe extern "C" fn ja2_blt_etrle_outline_shadow_to_16(
    destination: *mut u8,
    surface: Ja2Rgb565Surface,
    encoded: *const u8,
    encoded_len: usize,
    shade_table: *const u16,
    shade_table_len: usize,
    frame: Ja2EtrleFrame,
    clip: Ja2ClipRect,
    shade_marker: u8,
) -> u8 {
    let shade_marker = match shade_marker {
        0 => false,
        1 => true,
        _ => return 0,
    };
    unsafe {
        blit_etrle_shadow_to_16(
            ShadowRequest {
                destination,
                surface,
                encoded,
                encoded_len,
                shade_table,
                shade_table_len,
                frame,
                clip,
            },
            shade_marker,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SURFACE: Ja2Rgb565Surface = Ja2Rgb565Surface {
        bytes: 16,
        pitch: 8,
        width: 3,
        height: 2,
    };
    const FRAME: Ja2EtrleFrame = Ja2EtrleFrame {
        x: 0,
        y: 0,
        width: 2,
        height: 1,
    };
    const CLIP: Ja2ClipRect = Ja2ClipRect {
        left: 0,
        top: 0,
        right: 3,
        bottom: 2,
    };

    #[allow(clippy::too_many_arguments)]
    fn call_tile_z(
        destination: &mut [u16],
        surface: Ja2Rgb565Surface,
        depth: &mut [u16],
        depth_surface: Ja2Rgb565Surface,
        encoded: &[u8],
        alpha: Option<&[u8]>,
        palette: &[u16],
        shade_table: Option<&[u16]>,
        z_changes: &[i8],
        first_z_strip_width: u8,
        initial_z_change: i8,
        frame: Ja2EtrleFrame,
        clip: Ja2ClipRect,
        depth_value: u16,
        policy: u8,
        ignore_shadows: u8,
    ) -> u8 {
        let (alpha, alpha_len) =
            alpha.map_or((std::ptr::null(), 0), |data| (data.as_ptr(), data.len()));
        let (shade_table, shade_table_len) =
            shade_table.map_or((std::ptr::null(), 0), |table| (table.as_ptr(), table.len()));
        // SAFETY: Safe slices keep every declared range live and initialized;
        // the mutable target borrows are exclusive and mutually disjoint.
        unsafe {
            ja2_blt_etrle_tile_z_to_16(
                destination.as_mut_ptr().cast(),
                surface,
                depth.as_mut_ptr().cast(),
                depth_surface,
                encoded.as_ptr(),
                encoded.len(),
                alpha,
                alpha_len,
                palette.as_ptr(),
                palette.len(),
                shade_table,
                shade_table_len,
                z_changes.as_ptr(),
                z_changes.len(),
                first_z_strip_width,
                initial_z_change,
                frame,
                clip,
                depth_value,
                policy,
                ignore_shadows,
            )
        }
    }

    #[test]
    fn transparent_run_and_literal_zero_remain_distinct() {
        let encoded = [0x81, 1, 0, 0];
        let mut palette = [0u16; 256];
        palette[0] = 0;
        let mut destination = [0x55u8; 16];
        draw_etrle(&mut destination, SURFACE, &encoded, &palette, FRAME, CLIP).unwrap();
        assert_eq!(&destination[..4], &[0x55, 0x55, 0, 0]);
        assert_eq!(&destination[4..], &[0x55; 12]);
    }

    #[test]
    fn clipping_keeps_guards_and_odd_pitch() {
        let surface = Ja2Rgb565Surface {
            bytes: 14,
            pitch: 7,
            width: 3,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: -1,
            y: 0,
            width: 3,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 1,
            right: 2,
            bottom: 2,
        };
        let encoded = [3, 1, 2, 3, 0, 3, 4, 5, 6, 0];
        let mut palette = [0u16; 256];
        for (index, value) in palette.iter_mut().enumerate() {
            *value = index as u16 * 0x101;
        }
        let mut allocation = [0xa5u8; 18];
        draw_etrle(
            &mut allocation[2..16],
            surface,
            &encoded,
            &palette,
            frame,
            clip,
        )
        .unwrap();
        assert_eq!(&allocation[..2], &[0xa5; 2]);
        assert_eq!(&allocation[2..9], &[0xa5; 7]);
        assert_eq!(&allocation[9..13], &[0x05, 0x05, 0x06, 0x06]);
        assert_eq!(&allocation[13..], &[0xa5; 5]);
    }

    #[test]
    fn malformed_stream_is_atomic() {
        let streams: [&[u8]; 4] = [&[1], &[3, 1, 2, 3, 0], &[1, 1, 0], &[0]];
        let palette = [0xffffu16; 256];
        for encoded in streams {
            let mut destination = [0x55u8; 16];
            assert_eq!(
                draw_etrle(&mut destination, SURFACE, encoded, &palette, FRAME, CLIP),
                Err(DrawError::Encoding)
            );
            assert_eq!(destination, [0x55; 16]);
        }
    }

    #[test]
    fn structural_validation_skips_uninitialized_literal_payload() {
        let mut encoded = [MaybeUninit::<u8>::uninit(); 3];
        encoded[0].write(1);
        encoded[2].write(0);
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        // SAFETY: Both control bytes are initialized. The structural pass must
        // account for the literal payload without inspecting it.
        assert_eq!(unsafe { validate_etrle(&encoded, frame) }, Ok(3));
    }

    #[test]
    fn invalid_destination_and_clip_are_atomic() {
        let encoded = [2, 1, 2, 0];
        let palette = [0xffffu16; 256];
        for (surface, clip) in [
            (
                Ja2Rgb565Surface {
                    bytes: 16,
                    pitch: 3,
                    ..SURFACE
                },
                CLIP,
            ),
            (SURFACE, Ja2ClipRect { right: 4, ..CLIP }),
            (
                SURFACE,
                Ja2ClipRect {
                    left: 2,
                    right: 1,
                    ..CLIP
                },
            ),
        ] {
            let mut destination = [0x55u8; 16];
            assert!(
                draw_etrle(&mut destination, surface, &encoded, &palette, FRAME, clip).is_err()
            );
            assert_eq!(destination, [0x55; 16]);
        }
    }

    #[test]
    fn writes_every_rgb565_palette_value() {
        let encoded = [1, 0, 0];
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        let mut palette = [0u16; 256];
        for value in 0..=u16::MAX {
            let mut destination = [0x55u8; 16];
            palette[0] = value;
            draw_etrle(&mut destination, SURFACE, &encoded, &palette, frame, CLIP).unwrap();
            assert_eq!(&destination[..2], &value.to_ne_bytes());
        }
    }

    #[test]
    fn ffi_rejects_aliasing_and_short_capacity() {
        let mut allocation = [0u8; 512];
        allocation[..3].copy_from_slice(&[1, 0, 0]);
        let palette = [0u16; 256];
        let encoded = [1, 0, 0];
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        // SAFETY: Each call's declared regions are within live arrays. The first
        // intentionally aliases input and output so the function must reject it.
        unsafe {
            assert_eq!(
                ja2_blt_etrle_to_16(
                    allocation.as_mut_ptr(),
                    Ja2Rgb565Surface {
                        bytes: allocation.len(),
                        pitch: 8,
                        width: 3,
                        height: 2,
                    },
                    allocation.as_ptr(),
                    3,
                    palette.as_ptr(),
                    frame,
                    CLIP,
                ),
                0
            );
            assert_eq!(
                ja2_blt_etrle_to_16(
                    allocation.as_mut_ptr(),
                    Ja2Rgb565Surface {
                        bytes: 3,
                        pitch: 8,
                        width: 3,
                        height: 2,
                    },
                    encoded.as_ptr(),
                    encoded.len(),
                    palette.as_ptr(),
                    frame,
                    CLIP,
                ),
                0
            );
        }
    }

    #[test]
    fn ffi_reads_only_referenced_palette_entries() {
        let encoded = [1, 0, 0];
        let palette = [0x5aa5u16];
        let mut destination = [0x55u8; 16];
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        // SAFETY: The stream references only palette entry zero, which is the
        // single live entry supplied here. All three allocations are disjoint.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                encoded.as_ptr(),
                encoded.len(),
                palette.as_ptr(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(&destination[..2], &palette[0].to_ne_bytes());
        assert_eq!(&destination[2..], &[0x55; 14]);
    }

    #[test]
    fn ffi_does_not_require_alignment_for_an_unused_palette() {
        let encoded = [0x81, 0];
        let mut destination = [0x55u8; 16];
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        let before = destination;
        // SAFETY: The transparent stream references no palette entry. The
        // deliberately misaligned pointer remains unused throughout the call.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                encoded.as_ptr(),
                encoded.len(),
                destination.as_ptr().add(1).cast(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(destination, before);
    }

    #[test]
    fn ffi_ignores_uninitialized_tail_after_last_row() {
        let mut encoded = [MaybeUninit::<u8>::uninit(); 6];
        encoded[0].write(1);
        encoded[1].write(0);
        encoded[2].write(0);
        let palette = [0x5aa5u16];
        let mut destination = [0x55u8; 16];
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        // SAFETY: The first three bytes contain the complete frame. Its declared
        // tail is live but deliberately uninitialized and must remain unread.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                encoded.as_ptr().cast(),
                encoded.len(),
                palette.as_ptr(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(&destination[..2], &palette[0].to_ne_bytes());
        assert_eq!(&destination[2..], &[0x55; 14]);
    }

    #[test]
    fn ffi_rejects_a_later_bad_row_before_reading_literal() {
        let mut encoded = [MaybeUninit::<u8>::uninit(); 4];
        encoded[0].write(1);
        encoded[2].write(0);
        encoded[3].write(0);
        let palette = [0x5aa5u16];
        let mut destination = [0x55u8; 16];
        let frame = Ja2EtrleFrame {
            width: 1,
            height: 2,
            ..FRAME
        };
        // SAFETY: Every control byte is initialized. Structural validation must
        // reject the short second row before the first row's literal is inspected.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                encoded.as_ptr().cast(),
                encoded.len(),
                palette.as_ptr(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(destination, [0x55; 16]);
    }

    #[test]
    fn ffi_does_not_read_a_clipped_uninitialized_literal() {
        let mut encoded = [MaybeUninit::<u8>::uninit(); 4];
        encoded[0].write(2);
        encoded[2].write(0);
        encoded[3].write(0);
        let palette = [0x5aa5u16];
        let mut destination = [0x55u8; 16];
        let frame = Ja2EtrleFrame {
            x: -1,
            width: 2,
            ..FRAME
        };
        // SAFETY: Both control bytes and the only visible literal are initialized.
        // The clipped first literal deliberately remains uninitialized.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                encoded.as_ptr().cast(),
                encoded.len(),
                palette.as_ptr(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(&destination[..2], &palette[0].to_ne_bytes());
        assert_eq!(&destination[2..], &[0x55; 14]);
    }

    #[test]
    fn ffi_allows_only_the_unused_tail_to_alias_the_destination() {
        let mut allocation = [0x55u8; 20];
        allocation[..6].copy_from_slice(&[1, 0, 0, 0xa5, 0xa5, 0xa5]);
        let palette = [0x5aa5u16];
        let frame = Ja2EtrleFrame { width: 1, ..FRAME };
        // SAFETY: Both declared regions are live. Only unused tail bytes overlap
        // the destination; the initialized three-byte consumed prefix is disjoint.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                allocation.as_mut_ptr().add(4),
                SURFACE,
                allocation.as_ptr(),
                6,
                palette.as_ptr(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(&allocation[..4], &[1, 0, 0, 0xa5]);
        assert_eq!(&allocation[4..6], &palette[0].to_ne_bytes());
        assert_eq!(&allocation[6..], &[0x55; 14]);
    }

    #[test]
    fn ffi_does_not_read_a_clipped_high_palette_index() {
        let encoded = [2, 0, u8::MAX, 0];
        let palette = [0x5aa5u16];
        let mut destination = [0x55u8; 16];
        let frame = Ja2EtrleFrame { width: 2, ..FRAME };
        let clip = Ja2ClipRect { right: 1, ..CLIP };
        // SAFETY: Only index zero is visible. The allocation intentionally ends
        // before the clipped index 255 and therefore catches an unnecessary read.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                encoded.as_ptr(),
                encoded.len(),
                palette.as_ptr(),
                frame,
                clip,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(&destination[..2], &palette[0].to_ne_bytes());
        assert_eq!(&destination[2..], &[0x55; 14]);
    }

    #[test]
    fn ffi_outline_distinguishes_marker_palette_zero_and_transparency() {
        let surface = Ja2Rgb565Surface {
            bytes: 10,
            pitch: 10,
            width: 5,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 5,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 5,
            bottom: 1,
        };
        let encoded = [3, 0, 254, 1, 0x81, 1, 254, 0];
        let palette = [0u16, 0x1357];

        for (draw_outline, expected) in [
            (0, [0, 0x5555, 0x1357, 0x5555, 0x5555]),
            (2, [0, 0x5555, 0x1357, 0x5555, 0x5555]),
            (u8::MAX, [0, 0x5555, 0x1357, 0x5555, 0x5555]),
            (1, [0, 0xbeef, 0x1357, 0x5555, 0xbeef]),
        ] {
            let mut destination = [0x5555u16; 5];
            // SAFETY: The three live allocations are disjoint. Only palette
            // entries zero and one are referenced by this outline stream.
            let result = unsafe {
                ja2_blt_etrle_outline_to_16(
                    destination.as_mut_ptr().cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    palette.as_ptr(),
                    frame,
                    clip,
                    0xbeef,
                    draw_outline,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(destination, expected);
        }
    }

    #[test]
    fn ffi_outline_paths_write_every_rgb565_color_without_a_palette() {
        let surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        let encoded = [1, 254, 0];

        for color in u16::MIN..=u16::MAX {
            let mut destination = !color;
            // SAFETY: The marker-only stream never references its null palette.
            // The destination and encoded allocations are live and disjoint.
            let result = unsafe {
                ja2_blt_etrle_outline_to_16(
                    (&mut destination as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    std::ptr::null(),
                    frame,
                    clip,
                    color,
                    1,
                )
            };
            assert_eq!(result, 1, "outline color {color:#06x}");
            assert_eq!(destination, color, "outline color {color:#06x}");

            let mut obscured_destination = !color;
            let mut depth = 0u16;
            // SAFETY: The marker-only stream never references its null palette.
            // Both initialized targets and the encoded allocation are disjoint.
            let result = unsafe {
                ja2_blt_etrle_outline_obscured_z_to_16(
                    (&mut obscured_destination as *mut u16).cast(),
                    surface,
                    (&mut depth as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    std::ptr::null(),
                    frame,
                    clip,
                    1,
                    color,
                    1,
                    0,
                )
            };
            assert_eq!(result, 1, "outline obscured color {color:#06x}");
            assert_eq!(
                obscured_destination, color,
                "outline obscured color {color:#06x}"
            );
            assert_eq!(depth, 1, "outline obscured depth {color:#06x}");

            let mut outline_z_destination = !color;
            let mut outline_z_depth = color;
            // SAFETY: The selected marker never reads its null palette. Both
            // initialized targets and the encoded allocation are disjoint.
            let result = unsafe {
                ja2_blt_etrle_outline_z_to_16(
                    (&mut outline_z_destination as *mut u16).cast(),
                    surface,
                    (&mut outline_z_depth as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    std::ptr::null(),
                    frame,
                    clip,
                    u16::MAX,
                    color,
                    1,
                    1,
                )
            };
            assert_eq!(result, 1, "outline Z color {color:#06x}");
            assert_eq!(outline_z_destination, color, "outline Z color {color:#06x}");
            assert_eq!(outline_z_depth, color, "outline Z depth {color:#06x}");
        }
    }

    #[test]
    fn ffi_outline_rejects_a_later_bad_row_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let encoded = [1, 254, 0, 0];
        let mut destination = [0x5555u16; 2];
        // SAFETY: All declared storage is live and initialized. The malformed
        // second row must be rejected before the first marker can be drawn.
        let result = unsafe {
            ja2_blt_etrle_outline_to_16(
                destination.as_mut_ptr().cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                std::ptr::null(),
                frame,
                clip,
                0xbeef,
                1,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(destination, [0x5555; 2]);
    }

    #[test]
    fn ffi_outline_shadow_distinguishes_marker_transparency_and_literals() {
        let surface = Ja2Rgb565Surface {
            bytes: 13,
            pitch: 13,
            width: 6,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 1,
        };
        let encoded = [4, 0, 254, 1, 255, 0x81, 1, 2, 0];
        let shade_table: Vec<u16> = (u16::MIN..=u16::MAX).map(|value| !value).collect();
        let initial = [0x0000u16, 0x1111, 0x2222, 0x3333, 0x4444, 0x5555];

        for (shade_marker, expected) in [
            (Some(0), [0xffffu16, 0x1111, 0xdddd, 0xcccc, 0x4444, 0xaaaa]),
            (Some(1), [0xffffu16, 0xeeee, 0xdddd, 0xcccc, 0x4444, 0xaaaa]),
            (None, [0xffffu16, 0xeeee, 0xdddd, 0xcccc, 0x4444, 0xaaaa]),
        ] {
            let mut allocation = [0xa5u8; 20];
            for (index, value) in initial.into_iter().enumerate() {
                allocation[2 + index * 2..4 + index * 2].copy_from_slice(&value.to_ne_bytes());
            }
            // SAFETY: The target subrange, encoded stream and complete shade
            // table are live, initialized, disjoint and exclusively accessed.
            let result = unsafe {
                match shade_marker {
                    Some(shade_marker) => ja2_blt_etrle_outline_shadow_to_16(
                        allocation.as_mut_ptr().add(2),
                        surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        shade_table.as_ptr(),
                        shade_table.len(),
                        frame,
                        clip,
                        shade_marker,
                    ),
                    None => ja2_blt_etrle_shadow_to_16(
                        allocation.as_mut_ptr().add(2),
                        surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        shade_table.as_ptr(),
                        shade_table.len(),
                        frame,
                        clip,
                    ),
                }
            };
            assert_eq!(result, 1);
            assert_eq!(&allocation[..2], &[0xa5; 2]);
            for (index, value) in expected.into_iter().enumerate() {
                assert_eq!(
                    &allocation[2 + index * 2..4 + index * 2],
                    &value.to_ne_bytes()
                );
            }
            assert_eq!(&allocation[14..], &[0xa5; 6]);
        }
    }

    #[test]
    fn ffi_palette_z_uses_inclusive_unsigned_depth_and_write_policy() {
        let surface = Ja2Rgb565Surface {
            bytes: 14,
            pitch: 14,
            width: 6,
            height: 1,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 16,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 1,
        };
        let encoded = [4, 0, 254, 255, 1, 0x81, 1, 2, 0];
        let mut palette = [0u16; PALETTE_ENTRIES];
        for (index, entry) in palette.iter_mut().enumerate() {
            *entry = 0x4000 | index as u16;
        }
        let colors = [0x0000u16, 0x1111, 0x2222, 0x3333, 0x4444, 0x5555];
        let depths = [0x7fffu16, 0x8000, 0x8001, 0, 0, 0x7fff];

        for write_depth in [0, 1] {
            let mut color_storage = [0xa5u8; 18];
            let mut depth_storage = [0x5au8; 21];
            for (index, value) in colors.into_iter().enumerate() {
                color_storage[2 + index * 2..4 + index * 2].copy_from_slice(&value.to_ne_bytes());
            }
            for (index, value) in depths.into_iter().enumerate() {
                depth_storage[3 + index * 2..5 + index * 2].copy_from_slice(&value.to_ne_bytes());
            }

            // SAFETY: Both inner spans and all referenced inputs are initialized,
            // live, exclusive and pairwise disjoint for the call.
            let result = unsafe {
                ja2_blt_etrle_palette_z_to_16(
                    color_storage.as_mut_ptr().add(2),
                    surface,
                    depth_storage.as_mut_ptr().add(3),
                    depth_surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    palette.as_ptr(),
                    frame,
                    clip,
                    0x8000,
                    write_depth,
                )
            };
            assert_eq!(result, 1);
            let expected_colors = [0x4000u16, 0x40fe, 0x2222, 0x4001, 0x4444, 0x4002];
            let expected_depths = if write_depth == 1 {
                [0x8000u16, 0x8000, 0x8001, 0x8000, 0, 0x8000]
            } else {
                depths
            };
            for (index, value) in expected_colors.into_iter().enumerate() {
                assert_eq!(
                    &color_storage[2 + index * 2..4 + index * 2],
                    &value.to_ne_bytes()
                );
            }
            for (index, value) in expected_depths.into_iter().enumerate() {
                assert_eq!(
                    &depth_storage[3 + index * 2..5 + index * 2],
                    &value.to_ne_bytes()
                );
            }
            assert_eq!(&color_storage[..2], &[0xa5; 2]);
            assert_eq!(&color_storage[14..], &[0xa5; 4]);
            assert_eq!(&depth_storage[..3], &[0x5a; 3]);
            assert_eq!(&depth_storage[15..], &[0x5a; 6]);
        }

        let pixel_surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let pixel_frame = Ja2EtrleFrame {
            width: 1,
            height: 1,
            ..frame
        };
        let pixel_clip = Ja2ClipRect {
            right: 1,
            bottom: 1,
            ..clip
        };
        let pixel_encoded = [1, 0, 0];
        for (old_depth, threshold, drawn) in [
            (0u16, 0u16, true),
            (1, 0, false),
            (0x7fff, 0x8000, true),
            (0x8001, 0x8000, false),
            (0xffff, 0xffff, true),
        ] {
            let mut color = 0x1234u16;
            let mut depth = old_depth;
            // SAFETY: The one-pixel targets and palette entry zero are complete,
            // initialized, exclusive and disjoint.
            let result = unsafe {
                ja2_blt_etrle_palette_z_to_16(
                    (&mut color as *mut u16).cast(),
                    pixel_surface,
                    (&mut depth as *mut u16).cast(),
                    pixel_surface,
                    pixel_encoded.as_ptr(),
                    pixel_encoded.len(),
                    palette.as_ptr(),
                    pixel_frame,
                    pixel_clip,
                    threshold,
                    1,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(color, if drawn { 0x4000 } else { 0x1234 });
            assert_eq!(depth, if drawn { threshold } else { old_depth });
        }
    }

    #[test]
    fn ffi_palette_z_reads_only_depth_eligible_entries() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 4,
            width: 2,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 1,
        };
        let encoded = [2, 0, 255, 0];
        let palette_entry_zero = 0x2468u16;
        let mut colors = [0x1111u16, 0x2222];
        let mut depths = [0u16, 2];

        // SAFETY: Index zero is the only depth-eligible palette reference. The
        // index-255 literal is rejected by Z before any palette access.
        let result = unsafe {
            ja2_blt_etrle_palette_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                &palette_entry_zero,
                frame,
                clip,
                1,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(colors, [0x2468, 0x2222]);
        assert_eq!(depths, [0, 2]);
    }

    #[test]
    fn ffi_palette_z_preserves_every_rgb565_value() {
        let surface = Ja2Rgb565Surface {
            bytes: 512,
            pitch: 512,
            width: 256,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 256,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 256,
            bottom: 1,
        };
        let mut encoded = Vec::with_capacity(260);
        encoded.push(127);
        encoded.extend(0u8..=126);
        encoded.push(127);
        encoded.extend(127u8..=253);
        encoded.extend([2, 254, 255, 0]);
        let mut palette = [0u16; PALETTE_ENTRIES];
        let mut colors = [0u16; PALETTE_ENTRIES];
        let mut depths = [0u16; PALETTE_ENTRIES];

        for upper in 0u16..=255 {
            for (index, entry) in palette.iter_mut().enumerate() {
                *entry = (upper << 8) | index as u16;
            }
            colors.fill(0xa5a5);
            depths.fill(0x7fff);
            let write_depth = (upper & 1) as u8;
            // SAFETY: All complete arrays are initialized, exclusive and
            // pairwise disjoint for each call.
            let result = unsafe {
                ja2_blt_etrle_palette_z_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    depths.as_mut_ptr().cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    palette.as_ptr(),
                    frame,
                    clip,
                    0x8000,
                    write_depth,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(colors, palette);
            assert!(depths
                .iter()
                .all(|&value| value == if write_depth == 1 { 0x8000 } else { 0x7fff }));
        }
    }

    #[test]
    fn ffi_palette_z_rejects_invalid_inputs_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 6,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let valid = [1, 1, 0, 1, 2, 0];
        let malformed = [1, 1, 0, 1];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let mut color = [0x11u8; 4];
        let mut depth = [0x22u8; 6];
        let original_color = color;
        let original_depth = depth;

        let call = |color: *mut u8,
                    color_surface: Ja2Rgb565Surface,
                    depth: *mut u8,
                    depth_surface: Ja2Rgb565Surface,
                    encoded: *const u8,
                    encoded_len: usize,
                    palette: *const u16,
                    write_depth: u8| {
            // SAFETY: Every non-null pointer describes a live allocation.
            // Malformed structure, overlap, null palette and flags are checked.
            unsafe {
                ja2_blt_etrle_palette_z_to_16(
                    color,
                    color_surface,
                    depth,
                    depth_surface,
                    encoded,
                    encoded_len,
                    palette,
                    frame,
                    clip,
                    0x8000,
                    write_depth,
                )
            }
        };

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                depth_surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                1,
            ),
            0
        );
        assert_eq!(color, original_color);
        assert_eq!(depth, original_depth);

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                depth_surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                2,
            ),
            0
        );

        let mut overlapping_targets = [0x33u8; 9];
        let original_overlapping_targets = overlapping_targets;
        assert_eq!(
            call(
                overlapping_targets.as_mut_ptr(),
                surface,
                overlapping_targets.as_mut_ptr().wrapping_add(3),
                depth_surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                0,
            ),
            0
        );
        assert_eq!(overlapping_targets, original_overlapping_targets);

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                depth_surface,
                color.as_ptr(),
                color.len(),
                palette.as_ptr(),
                0,
            ),
            0
        );

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                depth_surface,
                valid.as_ptr(),
                valid.len(),
                std::ptr::null(),
                0,
            ),
            0
        );

        let mut aliased_color = [0x4444u16; PALETTE_ENTRIES];
        let original_aliased_color = aliased_color;
        assert_eq!(
            call(
                aliased_color.as_mut_ptr().wrapping_add(2).cast(),
                surface,
                depth.as_mut_ptr(),
                depth_surface,
                valid.as_ptr(),
                valid.len(),
                aliased_color.as_ptr(),
                0,
            ),
            0
        );
        assert_eq!(aliased_color, original_aliased_color);

        let odd_surface = Ja2Rgb565Surface {
            bytes: 6,
            pitch: 3,
            width: 1,
            height: 2,
        };
        let mut odd_color = [0x55u8; 6];
        let mut odd_depth = [0x66u8; 6];
        let original_odd_color = odd_color;
        let original_odd_depth = odd_depth;
        assert_eq!(
            call(
                odd_color.as_mut_ptr(),
                odd_surface,
                odd_depth.as_mut_ptr(),
                odd_surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                0,
            ),
            0
        );
        assert_eq!(odd_color, original_odd_color);
        assert_eq!(odd_depth, original_odd_depth);

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    width: 2,
                    ..depth_surface
                },
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                0,
            ),
            0
        );
        assert_eq!(color, original_color);
        assert_eq!(depth, original_depth);
    }

    #[test]
    fn ffi_land_gradient_matches_flat_tint_optional_depth_and_guards() {
        let surface = Ja2Rgb565Surface {
            bytes: 14,
            pitch: 14,
            width: 6,
            height: 1,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 16,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 1,
        };
        let encoded = [4, 0, 254, 255, 1, 0x81, 1, 2, 0];
        let palettes: [[u16; PALETTE_ENTRIES]; LAND_SHADE_TABLES] = std::array::from_fn(|bank| {
            std::array::from_fn(|index| 0x1000 + bank as u16 * 0x100 + index as u16)
        });
        let shade_tables: [*const u16; LAND_SHADE_TABLES] =
            std::array::from_fn(|bank| palettes[bank].as_ptr());
        let patch = [4i16; LAND_GRADIENT_PATCH_ENTRIES];
        let initial_colors = [0x1111u16; 6];
        let initial_depths = [0x7fffu16, 0x8000, 0x8001, 0, 0, 0x7fff];

        for write_depth in [0, 1] {
            let mut color_storage = [0xa5a5u16; 9];
            let mut depth_storage = [0x5a5au16; 10];
            color_storage[1..7].copy_from_slice(&initial_colors);
            depth_storage[1..7].copy_from_slice(&initial_depths);
            // SAFETY: Targets, source, patch, pointer table and every selected
            // palette are initialized, live, exclusive where required and disjoint.
            let result = unsafe {
                ja2_blt_etrle_land_gradient_to_16(
                    color_storage.as_mut_ptr().add(1).cast(),
                    surface,
                    depth_storage.as_mut_ptr().add(1).cast(),
                    depth_surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    shade_tables.as_ptr(),
                    patch.as_ptr(),
                    0,
                    0,
                    16,
                    frame,
                    clip,
                    0x8000,
                    write_depth,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(
                &color_storage[1..7],
                &[0x2400, 0x24fe, 0x1111, 0x2401, 0x1111, 0x2402]
            );
            let expected_depths = if write_depth == 1 {
                [0x8000, 0x8000, 0x8001, 0x8000, 0, 0x8000]
            } else {
                initial_depths
            };
            assert_eq!(&depth_storage[1..7], &expected_depths);
            assert_eq!(color_storage[0], 0xa5a5);
            assert_eq!(&color_storage[7..], &[0xa5a5; 2]);
            assert_eq!(depth_storage[0], 0x5a5a);
            assert_eq!(&depth_storage[7..], &[0x5a5a; 3]);
        }

        let mut colors = initial_colors;
        // SAFETY: A null depth pointer intentionally disables Z handling. All
        // remaining inputs and the complete color target satisfy the contract.
        let result = unsafe {
            ja2_blt_etrle_land_gradient_to_16(
                colors.as_mut_ptr().cast(),
                Ja2Rgb565Surface {
                    bytes: mem::size_of_val(&colors),
                    pitch: 12,
                    ..surface
                },
                std::ptr::null_mut(),
                Ja2Rgb565Surface {
                    bytes: 0,
                    pitch: 0,
                    width: 0,
                    height: 0,
                },
                encoded.as_ptr(),
                encoded.len(),
                shade_tables.as_ptr(),
                patch.as_ptr(),
                0,
                0,
                16,
                frame,
                clip,
                0x8000,
                1,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(colors, [0x2400, 0x24fe, 0x24ff, 0x2401, 0x1111, 0x2402]);
    }

    #[test]
    fn ffi_land_gradient_matches_lattice_and_object_offsets() {
        let surface = Ja2Rgb565Surface {
            bytes: 6,
            pitch: 6,
            width: 3,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 3,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 3,
            bottom: 1,
        };
        let encoded = [3, 0, 1, 2, 0];
        let palettes: [[u16; PALETTE_ENTRIES]; LAND_SHADE_TABLES] = std::array::from_fn(|bank| {
            std::array::from_fn(|index| 0x1000 + bank as u16 * 0x100 + index as u16)
        });
        let shade_tables: [*const u16; LAND_SHADE_TABLES] =
            std::array::from_fn(|bank| palettes[bank].as_ptr());
        let mut patch = [0i16; LAND_GRADIENT_PATCH_ENTRIES];
        patch[1] = 8;
        patch[4] = 8;
        patch[5] = 12;

        for (offset_x, offset_y, expected) in [
            (0, 0, [0x1800u16, 0x1801, 0x1802]),
            (20, 10, [0x1c00u16, 0x1c01, 0x1b02]),
        ] {
            let mut colors = [0x1111u16; 3];
            // SAFETY: All inputs and the color target are live, initialized,
            // disjoint and exclusively accessible where required.
            let result = unsafe {
                ja2_blt_etrle_land_gradient_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    std::ptr::null_mut(),
                    Ja2Rgb565Surface {
                        bytes: 0,
                        pitch: 0,
                        width: 0,
                        height: 0,
                    },
                    encoded.as_ptr(),
                    encoded.len(),
                    shade_tables.as_ptr(),
                    patch.as_ptr(),
                    offset_x,
                    offset_y,
                    0,
                    frame,
                    clip,
                    0,
                    0,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(colors, expected);
        }
    }

    #[test]
    fn ffi_land_gradient_preserves_every_rgb565_palette_value() {
        let surface = Ja2Rgb565Surface {
            bytes: 512,
            pitch: 512,
            width: 256,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 256,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 256,
            bottom: 1,
        };
        let mut encoded = Vec::with_capacity(260);
        encoded.push(127);
        encoded.extend(0u8..=126);
        encoded.push(127);
        encoded.extend(127u8..=253);
        encoded.extend([2, 254, 255, 0]);
        let mut palette = [0u16; PALETTE_ENTRIES];
        let mut shade_tables = [std::ptr::null(); LAND_SHADE_TABLES];
        shade_tables[4] = palette.as_ptr();
        let patch = [4i16; LAND_GRADIENT_PATCH_ENTRIES];
        let mut colors = [0u16; PALETTE_ENTRIES];

        for upper in 0u16..=255 {
            for (index, entry) in palette.iter_mut().enumerate() {
                *entry = upper << 8 | index as u16;
            }
            colors.fill(0xa5a5);
            // SAFETY: Bank four is the only selected table and points to the
            // complete initialized palette. All other inputs are disjoint.
            let result = unsafe {
                ja2_blt_etrle_land_gradient_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    std::ptr::null_mut(),
                    Ja2Rgb565Surface {
                        bytes: 0,
                        pitch: 0,
                        width: 0,
                        height: 0,
                    },
                    encoded.as_ptr(),
                    encoded.len(),
                    shade_tables.as_ptr(),
                    patch.as_ptr(),
                    0,
                    0,
                    0,
                    frame,
                    clip,
                    0,
                    0,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(colors, palette);
        }
    }

    #[test]
    fn ffi_land_gradient_rejects_invalid_inputs_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let valid = [1, 0, 0, 1, 1, 0];
        let malformed = [1, 0, 0, 1];
        let palettes = [[0x4321u16; PALETTE_ENTRIES]; LAND_SHADE_TABLES];
        let mut shade_tables: [*const u16; LAND_SHADE_TABLES] =
            std::array::from_fn(|bank| palettes[bank].as_ptr());
        let mut colors = [0x1111u16; 2];
        let mut depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;
        let flat = [4i16; LAND_GRADIENT_PATCH_ENTRIES];

        let call = |colors: &mut [u16; 2],
                    depths: &mut [u16; 2],
                    encoded: &[u8],
                    tables: *const *const u16,
                    patch: *const i16,
                    offset_x: i16,
                    tint: u16,
                    write_depth: u8| {
            // SAFETY: Every pointer is live for its declared range. Individual
            // malformed values are intentional checked rejection cases.
            unsafe {
                ja2_blt_etrle_land_gradient_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    depths.as_mut_ptr().cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    tables,
                    patch,
                    offset_x,
                    0,
                    tint,
                    frame,
                    clip,
                    0xffff,
                    write_depth,
                )
            }
        };

        assert_eq!(
            call(
                &mut colors,
                &mut depths,
                &malformed,
                shade_tables.as_ptr(),
                flat.as_ptr(),
                0,
                0,
                1,
            ),
            0
        );
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let invalid_bank = [47i16; LAND_GRADIENT_PATCH_ENTRIES];
        assert_eq!(
            call(
                &mut colors,
                &mut depths,
                &valid,
                shade_tables.as_ptr(),
                invalid_bank.as_ptr(),
                0,
                16,
                1,
            ),
            0
        );

        let mut unsafe_corner = [0i16; LAND_GRADIENT_PATCH_ENTRIES];
        unsafe_corner[0] = 1;
        assert_eq!(
            call(
                &mut colors,
                &mut depths,
                &valid,
                shade_tables.as_ptr(),
                unsafe_corner.as_ptr(),
                200,
                0,
                1,
            ),
            0
        );

        shade_tables[4] = std::ptr::null();
        assert_eq!(
            call(
                &mut colors,
                &mut depths,
                &valid,
                shade_tables.as_ptr(),
                flat.as_ptr(),
                0,
                0,
                1,
            ),
            0
        );
        shade_tables[4] = palettes[4].as_ptr();
        assert_eq!(
            call(
                &mut colors,
                &mut depths,
                &valid,
                shade_tables.as_ptr(),
                flat.as_ptr(),
                0,
                0,
                2,
            ),
            0
        );
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);
    }

    #[test]
    fn ffi_translucent_z_preserves_depth_transparency_and_guards() {
        let surface = Ja2Rgb565Surface {
            bytes: 14,
            pitch: 14,
            width: 6,
            height: 1,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 16,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 1,
        };
        let encoded = [4, 0, 254, 255, 1, 0x81, 1, 2, 0];
        let mut palette = [0u16; PALETTE_ENTRIES];
        for (index, entry) in palette.iter_mut().enumerate() {
            *entry = 0x9c00 ^ (index as u16).wrapping_mul(0x101);
        }
        let initial_colors = [0x0001u16, 0x1234, 0x4567, 0x89ab, 0xcdef, 0xffff];
        let initial_depths = [0x7fffu16, 0x8000, 0x8001, 0, 0, 0x7fff];
        let blend = |source: u16, target: u16, mask: u32| {
            (((u32::from(source) >> 1) & mask) + ((u32::from(target) >> 1) & mask)) as u16
        };

        for mask in [0x3def, 0x7bef, u32::MAX] {
            for write_depth in [0, 1] {
                let mut color_storage = [0xa5u8; 18];
                let mut depth_storage = [0x5au8; 21];
                for (index, value) in initial_colors.into_iter().enumerate() {
                    color_storage[2 + index * 2..4 + index * 2]
                        .copy_from_slice(&value.to_ne_bytes());
                }
                for (index, value) in initial_depths.into_iter().enumerate() {
                    depth_storage[3 + index * 2..5 + index * 2]
                        .copy_from_slice(&value.to_ne_bytes());
                }

                let result = unsafe {
                    ja2_blt_etrle_translucent_z_to_16(
                        color_storage.as_mut_ptr().add(2),
                        surface,
                        depth_storage.as_mut_ptr().add(3),
                        depth_surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        palette.as_ptr(),
                        frame,
                        clip,
                        0x8000,
                        write_depth,
                        mask,
                    )
                };
                assert_eq!(result, 1);
                let indices = [Some(0usize), Some(254), None, Some(1), None, Some(2)];
                for (index, palette_index) in indices.into_iter().enumerate() {
                    let eligible = initial_depths[index] <= 0x8000;
                    let expected = if eligible {
                        palette_index
                            .map(|palette_index| {
                                blend(palette[palette_index], initial_colors[index], mask)
                            })
                            .unwrap_or(initial_colors[index])
                    } else {
                        initial_colors[index]
                    };
                    assert_eq!(
                        &color_storage[2 + index * 2..4 + index * 2],
                        &expected.to_ne_bytes()
                    );
                    let expected_depth = if eligible && palette_index.is_some() && write_depth == 1
                    {
                        0x8000
                    } else {
                        initial_depths[index]
                    };
                    assert_eq!(
                        &depth_storage[3 + index * 2..5 + index * 2],
                        &expected_depth.to_ne_bytes()
                    );
                }
                assert_eq!(&color_storage[..2], &[0xa5; 2]);
                assert_eq!(&color_storage[14..], &[0xa5; 4]);
                assert_eq!(&depth_storage[..3], &[0x5a; 3]);
                assert_eq!(&depth_storage[15..], &[0x5a; 6]);
            }
        }
    }

    #[test]
    fn ffi_translucent_z_checks_every_rgb565_operand() {
        let surface = Ja2Rgb565Surface {
            bytes: 512,
            pitch: 512,
            width: 256,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 256,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 256,
            bottom: 1,
        };
        let mut encoded = Vec::with_capacity(260);
        encoded.push(127);
        encoded.extend(0u8..=126);
        encoded.push(127);
        encoded.extend(127u8..=253);
        encoded.extend([2, 254, 255, 0]);
        let mut palette = [0u16; PALETTE_ENTRIES];
        let mut colors = [0u16; PALETTE_ENTRIES];
        let mut depths = [0u16; PALETTE_ENTRIES];
        let blend = |source: u16, target: u16, mask: u32| {
            (((u32::from(source) >> 1) & mask) + ((u32::from(target) >> 1) & mask)) as u16
        };

        for mask in [0x3def, 0x7bef] {
            for upper in 0u16..=255 {
                for (index, entry) in palette.iter_mut().enumerate() {
                    *entry = (upper << 8) | index as u16;
                    colors[index] = 0xa55a ^ (index as u16).rotate_left(5);
                }
                let expected =
                    std::array::from_fn(|index| blend(palette[index], colors[index], mask));
                let result = unsafe {
                    ja2_blt_etrle_translucent_z_to_16(
                        colors.as_mut_ptr().cast(),
                        surface,
                        depths.as_mut_ptr().cast(),
                        surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        palette.as_ptr(),
                        frame,
                        clip,
                        0,
                        0,
                        mask,
                    )
                };
                assert_eq!(result, 1);
                assert_eq!(colors, expected);

                for (index, color) in colors.iter_mut().enumerate() {
                    *color = (upper << 8) | index as u16;
                    palette[index] = 0x5aa5 ^ (index as u16).rotate_right(3);
                }
                let expected =
                    std::array::from_fn(|index| blend(palette[index], colors[index], mask));
                let result = unsafe {
                    ja2_blt_etrle_translucent_z_to_16(
                        colors.as_mut_ptr().cast(),
                        surface,
                        depths.as_mut_ptr().cast(),
                        surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        palette.as_ptr(),
                        frame,
                        clip,
                        0,
                        0,
                        mask,
                    )
                };
                assert_eq!(result, 1);
                assert_eq!(colors, expected);
                assert!(depths.iter().all(|&value| value == 0));
            }
        }
    }

    #[test]
    fn ffi_translucent_z_rejects_before_writing() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let malformed = [1, 1, 0, 1];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let mut color = [0x1111u16; 2];
        let mut depth = [0x2222u16; 2];
        let original_color = color;
        let original_depth = depth;

        let result = unsafe {
            ja2_blt_etrle_translucent_z_to_16(
                color.as_mut_ptr().cast(),
                surface,
                depth.as_mut_ptr().cast(),
                surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                1,
                0x3def,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(color, original_color);
        assert_eq!(depth, original_depth);

        let result = unsafe {
            ja2_blt_etrle_translucent_z_to_16(
                color.as_mut_ptr().cast(),
                surface,
                depth.as_mut_ptr().cast(),
                surface,
                [1, 1, 0, 1, 1, 0].as_ptr(),
                6,
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                2,
                0x3def,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(color, original_color);
        assert_eq!(depth, original_depth);
    }

    #[test]
    fn ffi_pixelate_z_uses_address_clip_phase_depth_and_write_policy() {
        let surface = Ja2Rgb565Surface {
            bytes: 20,
            pitch: 10,
            width: 4,
            height: 2,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 22,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: -1,
            width: 4,
            height: 3,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 4,
            bottom: 2,
        };
        let encoded = [4, 9, 9, 9, 9, 0, 4, 0, 254, 255, 1, 0, 0x81, 3, 2, 3, 4, 0];
        let palette: [u16; PALETTE_ENTRIES] = std::array::from_fn(|index| 0x4000 | index as u16);
        let indices = [
            [Some(0usize), Some(254), Some(255), Some(1)],
            [None, Some(2), Some(3), Some(4)],
        ];
        let initial_depths = [
            [0x7fffu16, 0x8000, 0x7fff, 0xffff],
            [0x8000, 0x8001, 0x8001, 0x8000],
        ];
        let mut phases = [false; 2];

        for (phase_shift, phase) in phases.iter_mut().enumerate() {
            for write_depth in [0, 1] {
                let color_prefix = 1 + phase_shift;
                let depth_prefix = 1;
                let mut color_storage = [0xa5a5u16; 14];
                let mut depth_storage = [0x5a5au16; 14];
                color_storage[color_prefix..color_prefix + 10].fill(0x1111);
                for y in 0..2 {
                    for x in 0..4 {
                        depth_storage[depth_prefix + y * 5 + x] = initial_depths[y][x];
                    }
                }
                let destination = unsafe { color_storage.as_mut_ptr().add(color_prefix) };
                let depth = unsafe { depth_storage.as_mut_ptr().add(depth_prefix) };
                *phase = destination.addr() & 2 != 0;
                let mut expected_color = color_storage[color_prefix..color_prefix + 10].to_vec();
                let mut expected_depth = depth_storage[depth_prefix..depth_prefix + 11].to_vec();
                let visible_top = frame.y.max(i64::from(clip.top));
                for y in 0..2 {
                    for x in 0..4 {
                        let Some(index) = indices[y][x] else {
                            continue;
                        };
                        let word_offset = y * 5 + x;
                        let address_phase = (destination.addr() + word_offset * 2) & 2 != 0;
                        let visible_row = y as i64 - visible_top;
                        let row_phase = (frame.y & 1 != 0) ^ (visible_row & 1 != 0);
                        if address_phase == row_phase && initial_depths[y][x] <= 0x8000 {
                            expected_color[word_offset] = palette[index];
                            if write_depth == 1 {
                                expected_depth[word_offset] = 0x8000;
                            }
                        }
                    }
                }

                // SAFETY: Both guarded target spans and all referenced source
                // entries are live, initialized, exclusive and disjoint.
                let result = unsafe {
                    ja2_blt_etrle_pixelate_z_to_16(
                        destination.cast(),
                        surface,
                        depth.cast(),
                        depth_surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        palette.as_ptr(),
                        frame,
                        clip,
                        0x8000,
                        write_depth,
                    )
                };
                assert_eq!(result, 1);
                assert_eq!(
                    &color_storage[color_prefix..color_prefix + 10],
                    expected_color
                );
                assert_eq!(
                    &depth_storage[depth_prefix..depth_prefix + 11],
                    expected_depth
                );
                assert!(color_storage[..color_prefix]
                    .iter()
                    .all(|&value| value == 0xa5a5));
                assert!(color_storage[color_prefix + 10..]
                    .iter()
                    .all(|&value| value == 0xa5a5));
                assert!(depth_storage[..depth_prefix]
                    .iter()
                    .all(|&value| value == 0x5a5a));
                assert!(depth_storage[depth_prefix + 11..]
                    .iter()
                    .all(|&value| value == 0x5a5a));
            }
        }
        assert_ne!(phases[0], phases[1]);
    }

    #[test]
    fn ffi_pixelate_z_reads_only_checker_selected_palette_entries() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 4,
            width: 2,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 1,
        };
        let encoded = [2, 0, 255, 0];
        let palette_entry_zero = 0x2468u16;
        let mut color_storage = [0x1111u16; 4];
        let prefix = usize::from(color_storage.as_ptr().addr() & 2 != 0);
        let destination = unsafe { color_storage.as_mut_ptr().add(prefix) };
        let mut depths = [0u16; 2];

        // SAFETY: The address phase selects only index zero. The unselected
        // index-255 literal does not require a corresponding palette entry.
        let result = unsafe {
            ja2_blt_etrle_pixelate_z_to_16(
                destination.cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                &palette_entry_zero,
                frame,
                clip,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(color_storage[prefix], 0x2468);
        assert_eq!(color_storage[prefix + 1], 0x1111);
        assert_eq!(depths, [0, 0]);
    }

    #[test]
    fn ffi_pixelate_z_preserves_every_rgb565_palette_value() {
        let surface = Ja2Rgb565Surface {
            bytes: 1024,
            pitch: 512,
            width: 256,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 256,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 256,
            bottom: 2,
        };
        let mut encoded = Vec::with_capacity(520);
        for _ in 0..2 {
            encoded.push(127);
            encoded.extend(0u8..=126);
            encoded.push(127);
            encoded.extend(127u8..=253);
            encoded.extend([2, 254, 255, 0]);
        }
        let mut palette = [0u16; PALETTE_ENTRIES];
        let mut colors = [0xa5a5u16; PALETTE_ENTRIES * 2];
        let mut depths = [0u16; PALETTE_ENTRIES * 2];

        for upper in 0u16..=255 {
            for (index, entry) in palette.iter_mut().enumerate() {
                *entry = (upper << 8) | index as u16;
            }
            colors.fill(0xa5a5);
            depths.fill(0);
            let mut expected_colors = colors;
            let mut expected_depths = depths;
            let write_depth = (upper & 1) as u8;
            let destination_address = colors.as_ptr().addr();
            for y in 0..2 {
                for (x, &source) in palette.iter().enumerate() {
                    let offset = y * PALETTE_ENTRIES + x;
                    let address_phase = (destination_address + offset * 2) & 2 != 0;
                    if address_phase == (y & 1 != 0) {
                        expected_colors[offset] = source;
                        if write_depth == 1 {
                            expected_depths[offset] = 1;
                        }
                    }
                }
            }

            // SAFETY: Both complete arrays and the encoded source are
            // initialized, exclusive and pairwise disjoint for each call.
            let result = unsafe {
                ja2_blt_etrle_pixelate_z_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    depths.as_mut_ptr().cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    palette.as_ptr(),
                    frame,
                    clip,
                    1,
                    write_depth,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(colors, expected_colors);
            assert_eq!(depths, expected_depths);
        }
    }

    #[test]
    fn ffi_pixelate_z_rejects_before_writing() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let malformed = [1, 1, 0, 1];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let mut colors = [0x1111u16; 2];
        let mut depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;

        let result = unsafe {
            ja2_blt_etrle_pixelate_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                1,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let result = unsafe {
            ja2_blt_etrle_pixelate_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                [1, 1, 0, 1, 1, 0].as_ptr(),
                6,
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                2,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);
    }

    #[test]
    fn ffi_obscured_z_uses_actual_row_phase_and_preserves_checker_depth() {
        let surface = Ja2Rgb565Surface {
            bytes: 20,
            pitch: 10,
            width: 4,
            height: 2,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 22,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: -1,
            width: 4,
            height: 3,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 4,
            bottom: 2,
        };
        let encoded = [4, 9, 9, 9, 9, 0, 4, 0, 254, 255, 1, 0, 0x81, 3, 2, 3, 4, 0];
        let palette: [u16; PALETTE_ENTRIES] = std::array::from_fn(|index| 0x4000 | index as u16);
        let indices = [
            [Some(0usize), Some(254), Some(255), Some(1)],
            [None, Some(2), Some(3), Some(4)],
        ];
        let initial_depths = [
            [0x7fffu16, 0x8000, 0x8001, 0xffff],
            [0x8000, 0x7fff, 0x8000, 0x8001],
        ];
        let mut phases = [false; 2];

        for (phase_shift, phase) in phases.iter_mut().enumerate() {
            let color_prefix = 1 + phase_shift;
            let depth_prefix = 1;
            let mut color_storage = [0xa5a5u16; 14];
            let mut depth_storage = [0x5a5au16; 14];
            color_storage[color_prefix..color_prefix + 10].fill(0x1111);
            for y in 0..2 {
                for x in 0..4 {
                    depth_storage[depth_prefix + y * 5 + x] = initial_depths[y][x];
                }
            }
            let destination = unsafe { color_storage.as_mut_ptr().add(color_prefix) };
            let depth = unsafe { depth_storage.as_mut_ptr().add(depth_prefix) };
            *phase = destination.addr() & 2 != 0;
            let mut expected_color = color_storage[color_prefix..color_prefix + 10].to_vec();
            let mut expected_depth = depth_storage[depth_prefix..depth_prefix + 11].to_vec();
            for y in 0..2 {
                for x in 0..4 {
                    let Some(index) = indices[y][x] else {
                        continue;
                    };
                    let word_offset = y * 5 + x;
                    let ordinary = initial_depths[y][x] < 0x8000;
                    let address_phase = (destination.addr() + word_offset * 2) & 2 != 0;
                    let checker = address_phase == (y & 1 != 0);
                    if ordinary || checker {
                        expected_color[word_offset] = palette[index];
                    }
                    if ordinary {
                        expected_depth[word_offset] = 0x8000;
                    }
                }
            }

            // SAFETY: Both guarded target spans and all referenced source
            // entries are live, initialized, exclusive and disjoint.
            let result = unsafe {
                ja2_blt_etrle_obscured_z_to_16(
                    destination.cast(),
                    surface,
                    depth.cast(),
                    depth_surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    palette.as_ptr(),
                    frame,
                    clip,
                    0x8000,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(
                &color_storage[color_prefix..color_prefix + 10],
                expected_color
            );
            assert_eq!(
                &depth_storage[depth_prefix..depth_prefix + 11],
                expected_depth
            );
            assert!(color_storage[..color_prefix]
                .iter()
                .all(|&value| value == 0xa5a5));
            assert!(color_storage[color_prefix + 10..]
                .iter()
                .all(|&value| value == 0xa5a5));
            assert!(depth_storage[..depth_prefix]
                .iter()
                .all(|&value| value == 0x5a5a));
            assert!(depth_storage[depth_prefix + 11..]
                .iter()
                .all(|&value| value == 0x5a5a));
        }
        assert_ne!(phases[0], phases[1]);
    }

    #[test]
    fn ffi_obscured_z_reads_only_drawn_palette_entries() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 4,
            width: 2,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 1,
        };
        let encoded = [2, 0, 255, 0];
        let palette_entry_zero = 0x2468u16;
        let mut color_storage = [0x1111u16; 4];
        let prefix = usize::from(color_storage.as_ptr().addr() & 2 != 0);
        let destination = unsafe { color_storage.as_mut_ptr().add(prefix) };
        let mut depths = [0u16, 1];

        // SAFETY: The first pixel is depth-eligible. The second is neither
        // depth-eligible nor checker-selected, so index 255 is not referenced.
        let result = unsafe {
            ja2_blt_etrle_obscured_z_to_16(
                destination.cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                &palette_entry_zero,
                frame,
                clip,
                1,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(color_storage[prefix], 0x2468);
        assert_eq!(color_storage[prefix + 1], 0x1111);
        assert_eq!(depths, [1, 1]);
    }

    #[test]
    fn ffi_obscured_z_rejects_before_writing() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let malformed = [1, 1, 0, 1];
        let valid = [1, 1, 0, 1, 1, 0];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let mut colors = [0x1111u16; 2];
        let mut depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;

        let result = unsafe {
            ja2_blt_etrle_obscured_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let result = unsafe {
            ja2_blt_etrle_obscured_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                colors.as_mut_ptr().cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(colors, original_colors);
    }

    #[test]
    fn ffi_outline_z_matches_marker_depth_and_flags() {
        let surface = Ja2Rgb565Surface {
            bytes: 12,
            pitch: 12,
            width: 6,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 1,
        };
        let encoded = [4, 0, 254, 255, 1, 0x82, 0];
        let palette: [u16; PALETTE_ENTRIES] = std::array::from_fn(|index| 0x4000 | index as u16);
        let initial_depths: [u16; 6] = [0x8000, 0x8000, 0, 0x8001, 0xffff, 0xffff];

        for write_depth in [0u8, 1] {
            for draw_outline in [0u8, 1, 2, 255] {
                let mut colors = [0x1111u16; 6];
                let mut depths = initial_depths;
                let mut expected_colors = colors;
                let mut expected_depths = depths;
                expected_colors[0] = palette[0];
                expected_colors[1] = if draw_outline == 1 { 0xbeef } else { 0x1111 };
                expected_colors[2] = palette[255];
                if write_depth == 1 {
                    expected_depths[0] = 0x8000;
                    expected_depths[2] = 0x80ff;
                }

                // SAFETY: Both complete initialized targets and all source
                // allocations are live, exclusive where writable and disjoint.
                let result = unsafe {
                    ja2_blt_etrle_outline_z_to_16(
                        colors.as_mut_ptr().cast(),
                        surface,
                        depths.as_mut_ptr().cast(),
                        surface,
                        encoded.as_ptr(),
                        encoded.len(),
                        palette.as_ptr(),
                        frame,
                        clip,
                        0x8000,
                        0xbeef,
                        draw_outline,
                        write_depth,
                    )
                };
                assert_eq!(result, 1);
                assert_eq!(
                    colors, expected_colors,
                    "write_depth={write_depth}, draw_outline={draw_outline}"
                );
                assert_eq!(
                    depths, expected_depths,
                    "write_depth={write_depth}, draw_outline={draw_outline}"
                );
            }
        }
    }

    #[test]
    fn ffi_outline_z_reads_only_selected_nonmarkers() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 4,
            width: 2,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 1,
        };

        for draw_outline in [0u8, 1] {
            let mut colors = [0x1111u16; 2];
            let mut depths = [0u16, 2];
            // SAFETY: The selected marker never reads a palette and index 255
            // is depth-occluded, so a null palette is valid for this call.
            let result = unsafe {
                ja2_blt_etrle_outline_z_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    depths.as_mut_ptr().cast(),
                    surface,
                    [2, 254, 255, 0].as_ptr(),
                    4,
                    std::ptr::null(),
                    frame,
                    clip,
                    1,
                    0xbeef,
                    draw_outline,
                    1,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(
                colors,
                [if draw_outline == 1 { 0xbeef } else { 0x1111 }, 0x1111]
            );
            assert_eq!(depths, [0, 2]);
        }

        let mut occluded_colors = [0x1111u16; 2];
        let mut occluded_depths = [2u16; 2];
        // SAFETY: Both literals are depth-occluded, so the null palette is not
        // read; all declared source and target storage remains live.
        let result = unsafe {
            ja2_blt_etrle_outline_z_to_16(
                occluded_colors.as_mut_ptr().cast(),
                surface,
                occluded_depths.as_mut_ptr().cast(),
                surface,
                [2, 254, 255, 0].as_ptr(),
                4,
                std::ptr::null(),
                frame,
                clip,
                1,
                0xbeef,
                1,
                1,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(occluded_colors, [0x1111, 0x1111]);
        assert_eq!(occluded_depths, [2, 2]);

        let mut colors = [0x1111u16; 2];
        let mut depths = [0u16, 2];
        let palette_zero = 0x2468u16;
        // SAFETY: Only palette entry zero is selected; the allocation may end
        // before the occluded index 255 without being read past its extent.
        let result = unsafe {
            ja2_blt_etrle_outline_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                [2, 0, 255, 0].as_ptr(),
                4,
                &palette_zero,
                frame,
                clip,
                1,
                0xbeef,
                0,
                1,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(colors, [palette_zero, 0x1111]);
        assert_eq!(depths, [0, 2]);
    }

    #[test]
    fn ffi_outline_z_rejects_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let malformed = [1, 254, 0, 1];
        let valid = [1, 254, 0, 1, 1, 0];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let mut colors = [0x1111u16; 2];
        let mut depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;

        // SAFETY: All declared storage is live and initialized. The malformed
        // second row and invalid write flag are intentional checked rejections.
        let malformed_result = unsafe {
            ja2_blt_etrle_outline_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                0xbeef,
                1,
                1,
            )
        };
        assert_eq!(malformed_result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let invalid_flag_result = unsafe {
            ja2_blt_etrle_outline_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                0xbeef,
                1,
                2,
            )
        };
        assert_eq!(invalid_flag_result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let mut overlapping = [0x3333u16; 3];
        let original_overlapping = overlapping;
        // SAFETY: The overlapping initialized target ranges are an intentional
        // checked rejection and remain live for their full declared lengths.
        let overlap_result = unsafe {
            ja2_blt_etrle_outline_z_to_16(
                overlapping.as_mut_ptr().cast(),
                surface,
                overlapping.as_mut_ptr().add(1).cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                0xbeef,
                1,
                1,
            )
        };
        assert_eq!(overlap_result, 0);
        assert_eq!(overlapping, original_overlapping);
    }

    #[test]
    fn ffi_outline_obscured_z_matches_both_entry_contracts() {
        let surface = Ja2Rgb565Surface {
            bytes: 42,
            pitch: 14,
            width: 6,
            height: 3,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 3,
        };
        let encoded = [
            6, 9, 9, 9, 9, 9, 9, 0, 6, 0, 254, 255, 1, 254, 2, 0, 6, 254, 0, 3, 255, 4, 254, 0,
        ];
        let indices = [
            [9u8, 9, 9, 9, 9, 9],
            [0, 254, 255, 1, 254, 2],
            [254, 0, 3, 255, 4, 254],
        ];
        let palette: [u16; PALETTE_ENTRIES] = std::array::from_fn(|index| 0x4000 | index as u16);
        let initial_depths = [0x7fffu16, 0x8000, 0x8001, 0xffff];
        let mut phases = [false; 2];

        for (phase_shift, phase) in phases.iter_mut().enumerate() {
            let color_prefix = 1 + phase_shift;
            let depth_prefix = 1;
            for clipped in [0u8, 1] {
                let clip = Ja2ClipRect {
                    left: 0,
                    top: i32::from(clipped),
                    right: 6,
                    bottom: 3,
                };
                for draw_outline in [0u8, 1, 2, 255] {
                    let mut colors = [0xa5a5u16; 25];
                    let mut depths = [0x5a5au16; 25];
                    colors[color_prefix..color_prefix + 21].fill(0x1111);
                    depths[depth_prefix..depth_prefix + 21].fill(0x3333);
                    for y in 0..3 {
                        for x in 0..6 {
                            depths[depth_prefix + y * 7 + x] =
                                initial_depths[(x + 2 * y) % initial_depths.len()];
                        }
                    }
                    let destination = unsafe { colors.as_mut_ptr().add(color_prefix) };
                    let depth = unsafe { depths.as_mut_ptr().add(depth_prefix) };
                    *phase = destination.addr() & 2 != 0;
                    let mut expected_colors = colors;
                    let mut expected_depths = depths;

                    for y in usize::from(clipped)..3 {
                        for x in 0..6 {
                            let index = indices[y][x];
                            let word_offset = y * 7 + x;
                            let old_depth = initial_depths[(x + 2 * y) % initial_depths.len()];
                            let ordinary = if clipped == 1 {
                                old_depth <= 0x8000
                            } else {
                                old_depth < 0x8000
                            };
                            let row_phase = if clipped == 1 {
                                (y - 1) & 1 != 0
                            } else {
                                y & 1 != 0
                            };
                            let address_phase = (destination.addr() + word_offset * 2) & 2 != 0;
                            if !ordinary && address_phase != row_phase {
                                continue;
                            }

                            if index == 254 {
                                if ordinary {
                                    expected_depths[depth_prefix + word_offset] = 0x8000;
                                }
                                if draw_outline == 1 {
                                    expected_colors[color_prefix + word_offset] = 0xbeef;
                                }
                            } else {
                                expected_colors[color_prefix + word_offset] =
                                    palette[usize::from(index)];
                                if clipped == 1 {
                                    expected_depths[depth_prefix + word_offset] =
                                        0x8000 | u16::from(index);
                                } else if ordinary {
                                    expected_depths[depth_prefix + word_offset] = 0x8000;
                                }
                            }
                        }
                    }

                    // SAFETY: Both guarded target spans and all referenced
                    // source entries are live, initialized, exclusive and disjoint.
                    let result = unsafe {
                        ja2_blt_etrle_outline_obscured_z_to_16(
                            destination.cast(),
                            surface,
                            depth.cast(),
                            surface,
                            encoded.as_ptr(),
                            encoded.len(),
                            palette.as_ptr(),
                            frame,
                            clip,
                            0x8000,
                            0xbeef,
                            draw_outline,
                            clipped,
                        )
                    };
                    assert_eq!(result, 1);
                    assert_eq!(colors, expected_colors);
                    assert_eq!(depths, expected_depths);
                }
            }
        }
        assert_ne!(phases[0], phases[1]);
    }

    #[test]
    fn ffi_outline_obscured_z_reads_only_selected_nonmarkers() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 4,
            width: 2,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 1,
        };
        let mut color_storage = [0x1111u16; 4];
        let prefix = usize::from(color_storage.as_ptr().addr() & 2 != 0);
        let destination = unsafe { color_storage.as_mut_ptr().add(prefix) };
        let mut depths = [0u16, 2];
        let palette_zero = 0x2468u16;

        // SAFETY: Only palette entry zero is selected. Index 255 is behind Z
        // and on the unselected checker phase.
        let result = unsafe {
            ja2_blt_etrle_outline_obscured_z_to_16(
                destination.cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                [2, 0, 255, 0].as_ptr(),
                4,
                &palette_zero,
                frame,
                clip,
                1,
                0xbeef,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(color_storage[prefix], palette_zero);
        assert_eq!(color_storage[prefix + 1], 0x1111);
        assert_eq!(depths, [1, 2]);

        color_storage[prefix..prefix + 2].fill(0x1111);
        depths = [0, 2];
        // SAFETY: The selected marker never reads a palette and index 255 is
        // unselected, so a null palette is valid for this call.
        let result = unsafe {
            ja2_blt_etrle_outline_obscured_z_to_16(
                destination.cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                [2, 254, 255, 0].as_ptr(),
                4,
                std::ptr::null(),
                frame,
                clip,
                1,
                0xbeef,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(&color_storage[prefix..prefix + 2], &[0x1111; 2]);
        assert_eq!(depths, [1, 2]);
    }

    #[test]
    fn ffi_outline_obscured_z_rejects_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let malformed = [1, 254, 0, 1];
        let valid = [1, 254, 0, 1, 1, 0];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let mut colors = [0x1111u16; 2];
        let mut depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;

        // SAFETY: All declared storage is live and initialized. The malformed
        // second row and invalid mode are intentional checked rejections.
        let malformed_result = unsafe {
            ja2_blt_etrle_outline_obscured_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                0xbeef,
                1,
                0,
            )
        };
        assert_eq!(malformed_result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let invalid_mode_result = unsafe {
            ja2_blt_etrle_outline_obscured_z_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                0xbeef,
                1,
                2,
            )
        };
        assert_eq!(invalid_mode_result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let mut overlapping = [0x3333u16; 3];
        let original_overlapping = overlapping;
        // SAFETY: The one-allocation target overlap is an intentional checked
        // rejection; every declared byte is live and initialized.
        let overlap_result = unsafe {
            ja2_blt_etrle_outline_obscured_z_to_16(
                overlapping.as_mut_ptr().cast(),
                surface,
                overlapping.as_mut_ptr().add(1).cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                frame,
                clip,
                0xffff,
                0xbeef,
                1,
                0,
            )
        };
        assert_eq!(overlap_result, 0);
        assert_eq!(overlapping, original_overlapping);
    }

    #[test]
    fn ffi_trans_shadow_matches_all_non_alpha_policies() {
        let surface = Ja2Rgb565Surface {
            bytes: 42,
            pitch: 14,
            width: 6,
            height: 3,
        };
        let zero_surface = Ja2Rgb565Surface {
            bytes: 0,
            pitch: 0,
            width: 0,
            height: 0,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 3,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 3,
        };
        let encoded = [
            3, 0, 254, 255, 0x81, 2, 1, 254, 0, 3, 0, 254, 255, 0x81, 2, 1, 254, 0, 3, 0, 254, 255,
            0x81, 2, 1, 254, 0,
        ];
        let indices = [Some(0u8), Some(254), Some(255), None, Some(1), Some(254)];
        let palette: [u16; PALETTE_ENTRIES] = std::array::from_fn(|index| 0x4000 | index as u16);
        let table: Vec<u16> = (u16::MIN..=u16::MAX)
            .map(|value| value.rotate_left(5) ^ 0x5a5a)
            .collect();
        let initial_depths = [0x7fffu16, 0x8000, 0x8001, 0xffff];
        let mut phases = [false; 2];

        for (phase_shift, phase) in phases.iter_mut().enumerate() {
            let color_prefix = 1 + phase_shift;
            let depth_prefix = 1;
            for policy in 0u8..=4 {
                for ignore_shadows in [0u8, 1] {
                    let mut colors = [0xa5a5u16; 25];
                    let mut depths = [0x5a5au16; 23];
                    for y in 0..3 {
                        for x in 0..6 {
                            colors[color_prefix + y * 7 + x] =
                                0x1000 | u16::try_from(y * 6 + x).unwrap();
                            depths[depth_prefix + y * 7 + x] =
                                initial_depths[(x + 2 * y) % initial_depths.len()];
                        }
                    }
                    let destination = unsafe { colors.as_mut_ptr().add(color_prefix) };
                    let depth = unsafe { depths.as_mut_ptr().add(depth_prefix) };
                    *phase = destination.addr() & 2 != 0;
                    let mut expected_colors = colors;
                    let mut expected_depths = depths;

                    for y in 0..3 {
                        for (x, index) in indices.into_iter().enumerate() {
                            let Some(index) = index else {
                                continue;
                            };
                            let word_offset = y * 7 + x;
                            let old_depth = initial_depths[(x + 2 * y) % initial_depths.len()];
                            let checker =
                                ((destination.addr() + word_offset * 2) & 2 != 0) == (y & 1 != 0);
                            let selected = match policy {
                                0 => true,
                                1 => old_depth < 0x8000,
                                2 => old_depth <= 0x8000,
                                3 | 4 => old_depth <= 0x8000 || (index != 254 && checker),
                                _ => unreachable!(),
                            };
                            if !selected {
                                continue;
                            }
                            if policy == 1 {
                                expected_depths[depth_prefix + word_offset] = 0x8000;
                            }
                            if index == 254 {
                                let shades = ignore_shadows == 0
                                    && (policy == 0 || policy == 1 || old_depth < 0x8000);
                                if shades {
                                    let old = expected_colors[color_prefix + word_offset];
                                    expected_colors[color_prefix + word_offset] =
                                        table[usize::from(old)];
                                }
                            } else {
                                let source = palette[usize::from(index)];
                                expected_colors[color_prefix + word_offset] = if policy == 4 {
                                    blend_trans_shadow_127(
                                        source,
                                        expected_colors[color_prefix + word_offset],
                                    )
                                } else {
                                    source
                                };
                            }
                        }
                    }

                    let (depth_pointer, described_depth) = if policy == 0 {
                        (std::ptr::null_mut(), zero_surface)
                    } else {
                        (depth.cast(), surface)
                    };
                    // SAFETY: Complete guarded targets and all selected source
                    // entries are live, initialized, exclusive and disjoint.
                    let result = unsafe {
                        ja2_blt_etrle_trans_shadow_to_16(
                            destination.cast(),
                            surface,
                            depth_pointer,
                            described_depth,
                            encoded.as_ptr(),
                            encoded.len(),
                            palette.as_ptr(),
                            palette.len(),
                            table.as_ptr(),
                            table.len(),
                            frame,
                            clip,
                            0x8000,
                            policy,
                            ignore_shadows,
                        )
                    };
                    assert_eq!(result, 1);
                    assert_eq!(colors, expected_colors);
                    assert_eq!(depths, expected_depths);
                }
            }
        }
        assert_ne!(phases[0], phases[1]);
    }

    #[test]
    fn external_trans_shadow_alpha_matches_every_channel_pair() {
        for alpha in u8::MIN..=u8::MAX {
            let alpha_value = u32::from(alpha);
            for (shift, limit) in [(0u32, 32u32), (5, 64), (11, 32)] {
                let mask = limit - 1;
                for fresh in 0..limit {
                    for old in 0..limit {
                        let result = blend_trans_shadow_alpha(
                            (fresh << shift) as u16,
                            (old << shift) as u16,
                            alpha,
                        );
                        let actual = (u32::from(result) >> shift) & mask;
                        let expected =
                            (alpha_value * fresh + (255 - alpha_value) * old + 127) / 255;
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn ffi_trans_shadow_external_alpha_uses_historical_cursor() {
        let surface = Ja2Rgb565Surface {
            bytes: 20,
            pitch: 10,
            width: 5,
            height: 2,
        };
        let zero_surface = Ja2Rgb565Surface {
            bytes: 0,
            pitch: 0,
            width: 0,
            height: 0,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 5,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 3,
            top: 0,
            right: 5,
            bottom: 2,
        };
        let encoded = [0x81, 1, 1, 1, 2, 2, 3, 4, 0, 0x81, 1, 1, 1, 2, 2, 3, 4, 0];
        let alpha = [99, 11, 22, 0, 255, 33, 44, 55, 66, 0, 255, 77];
        let palette = [0xf800u16; PALETTE_ENTRIES];
        let mut colors = [0xffffu16; 10];
        let mut expected = colors;
        expected[4] = 0xf800;
        expected[9] = 0xf800;

        // SAFETY: Both raw sources and the complete target are initialized,
        // live and disjoint. The alpha bytes intentionally are not ETRLE.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                encoded.as_ptr(),
                encoded.len(),
                alpha.as_ptr(),
                alpha.len(),
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                frame,
                clip,
                0,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(colors, expected);

        colors.fill(0xffff);
        let original = colors;
        // SAFETY: The declared eleven-byte sidecar is live. Its intentional
        // one-byte shortage is rejected before either target can be written.
        let short = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                encoded.as_ptr(),
                encoded.len(),
                alpha.as_ptr(),
                alpha.len() - 1,
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                frame,
                clip,
                0,
                0,
                0,
            )
        };
        assert_eq!(short, 0);
        assert_eq!(colors, original);

        let transparent_surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 4,
            width: 2,
            height: 1,
        };
        let transparent_frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let transparent_clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 2,
            bottom: 1,
        };
        let transparent_then_zero = [0x81u8, 1, 0, 0];
        let opaque_zero = [0u8, 0, 255, 0];
        let mut transparent_colors = [0x1234u16, 0xffff];
        // SAFETY: The complete one-row inputs and target are initialized,
        // live and disjoint.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                transparent_colors.as_mut_ptr().cast(),
                transparent_surface,
                std::ptr::null_mut(),
                zero_surface,
                transparent_then_zero.as_ptr(),
                transparent_then_zero.len(),
                opaque_zero.as_ptr(),
                opaque_zero.len(),
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                transparent_frame,
                transparent_clip,
                0,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(transparent_colors, [0x1234, 0xf800]);
    }

    #[test]
    fn ffi_trans_shadow_external_alpha_rejects_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let zero_surface = Ja2Rgb565Surface {
            bytes: 0,
            pitch: 0,
            width: 0,
            height: 0,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let valid = [1u8, 0, 0, 1, 1, 0];
        let malformed = [1u8, 0, 0, 1];
        let alpha = [0u8, 200, 0, 0, 200, 0];
        let mut palette = [0x4321u16; PALETTE_ENTRIES];
        palette[200] = 0xf800;
        let mut colors = [0x1111u16; 2];
        let depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;

        for (source, source_len, alpha_pointer, alpha_len, policy, ignore) in [
            (
                valid.as_ptr(),
                valid.len(),
                alpha.as_ptr(),
                alpha.len() - 1,
                0,
                0,
            ),
            (
                malformed.as_ptr(),
                malformed.len(),
                alpha.as_ptr(),
                alpha.len(),
                0,
                0,
            ),
            (
                valid.as_ptr(),
                valid.len(),
                alpha.as_ptr(),
                alpha.len(),
                4,
                0,
            ),
            (
                valid.as_ptr(),
                valid.len(),
                alpha.as_ptr(),
                alpha.len(),
                0,
                2,
            ),
            (
                valid.as_ptr(),
                valid.len(),
                std::ptr::null(),
                alpha.len(),
                0,
                0,
            ),
        ] {
            // SAFETY: Every non-null declared range is initialized and live.
            // Null alpha and malformed lengths are intentional checked inputs.
            let result = unsafe {
                ja2_blt_etrle_trans_shadow_alpha_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    std::ptr::null_mut(),
                    zero_surface,
                    source,
                    source_len,
                    alpha_pointer,
                    alpha_len,
                    palette.as_ptr(),
                    palette.len(),
                    std::ptr::null(),
                    0,
                    frame,
                    clip,
                    0xffff,
                    policy,
                    ignore,
                )
            };
            assert_eq!(result, 0);
            assert_eq!(colors, original_colors);
            assert_eq!(depths, original_depths);
        }

        let overflow_frame = Ja2EtrleFrame {
            x: i64::MIN,
            ..frame
        };
        // SAFETY: All declared ranges are initialized, live and disjoint. The
        // extreme coordinate is an intentional checked arithmetic rejection.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                valid.as_ptr(),
                valid.len(),
                alpha.as_ptr(),
                alpha.len(),
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                overflow_frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let mut color_alpha_alias = [0xa5u8; 8];
        let original_alias = color_alpha_alias;
        // SAFETY: The complete shared allocation is live and initialized. The
        // overlapping declared read/write ranges are intentionally rejected.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                color_alpha_alias.as_mut_ptr(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                valid.as_ptr(),
                valid.len(),
                color_alpha_alias.as_ptr(),
                alpha.len(),
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(color_alpha_alias, original_alias);

        let mut color_bytes = [0x11u8; 4];
        let mut depth_alpha_alias = [0x22u8; 8];
        let original_color_bytes = color_bytes;
        let original_depth_alpha_alias = depth_alpha_alias;
        // SAFETY: Both complete allocations are live and initialized. The
        // alpha range intentionally overlaps the writable depth target.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                color_bytes.as_mut_ptr(),
                surface,
                depth_alpha_alias.as_mut_ptr(),
                surface,
                valid.as_ptr(),
                valid.len(),
                depth_alpha_alias.as_ptr(),
                alpha.len(),
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                frame,
                clip,
                0xffff,
                1,
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(color_bytes, original_color_bytes);
        assert_eq!(depth_alpha_alias, original_depth_alpha_alias);

        let read_alias = [1u8, 200, 0, 1, 200, 0];
        let original_read_alias = read_alias;
        colors.fill(0x1111);
        // SAFETY: Source and alpha intentionally share one immutable live
        // range; the exclusive target is initialized and disjoint.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_alpha_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                read_alias.as_ptr(),
                read_alias.len(),
                read_alias.as_ptr(),
                read_alias.len(),
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(colors, [blend_trans_shadow_alpha(0xf800, 0x1111, 200); 2]);
        assert_eq!(read_alias, original_read_alias);
    }

    #[test]
    fn ffi_trans_shadow_shades_every_rgb565_value() {
        let width = 256usize;
        let height = 256usize;
        let mut encoded = Vec::new();
        for _ in 0..height {
            for run in [127u8, 127, 2] {
                encoded.push(run);
                encoded.extend(std::iter::repeat_n(254, usize::from(run)));
            }
            encoded.push(0);
        }
        let table: Vec<u16> = (u16::MIN..=u16::MAX)
            .map(|value| value.rotate_left(7) ^ 0xa55a)
            .collect();
        let mut colors = vec![0x1357u16; width * height + 2];
        for (index, color) in colors[1..=width * height].iter_mut().enumerate() {
            *color = index as u16;
        }
        let surface = Ja2Rgb565Surface {
            bytes: width * height * mem::size_of::<u16>(),
            pitch: (width * mem::size_of::<u16>()) as u32,
            width: width as u32,
            height: height as u32,
        };
        let zero_surface = Ja2Rgb565Surface {
            bytes: 0,
            pitch: 0,
            width: 0,
            height: 0,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: width as u16,
            height: height as u16,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: height as i32,
        };

        // SAFETY: The guarded target, marker-only ETRLE stream and complete
        // shade table are initialized, live, exclusive and disjoint.
        let result = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().add(1).cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                encoded.as_ptr(),
                encoded.len(),
                std::ptr::null(),
                0,
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0,
                0,
                0,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(colors[0], 0x1357);
        assert_eq!(colors[width * height + 1], 0x1357);
        assert_eq!(&colors[1..=width * height], table.as_slice());
    }

    #[test]
    fn ffi_trans_shadow_preserves_every_palette_color() {
        let surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let zero_surface = Ja2Rgb565Surface {
            bytes: 0,
            pitch: 0,
            width: 0,
            height: 0,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        let encoded = [1u8, 0, 0];
        for palette_color in u16::MIN..=u16::MAX {
            let mut destination = 0xa5a5u16;
            // SAFETY: The one-pixel target, stream and palette entry are live,
            // initialized, exclusive and disjoint.
            let result = unsafe {
                ja2_blt_etrle_trans_shadow_to_16(
                    (&mut destination as *mut u16).cast(),
                    surface,
                    std::ptr::null_mut(),
                    zero_surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    &palette_color,
                    1,
                    std::ptr::null(),
                    0,
                    frame,
                    clip,
                    0,
                    0,
                    0,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(destination, palette_color);
        }
    }

    #[test]
    fn ffi_trans_shadow_rejects_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let zero_surface = Ja2Rgb565Surface {
            bytes: 0,
            pitch: 0,
            width: 0,
            height: 0,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let valid = [1u8, 0, 0, 1, 254, 0];
        let malformed = [1u8, 0, 0, 1];
        let high_index = [1u8, 255, 0, 1, 254, 0];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let table = vec![0x6789u16; SHADE_TABLE_ENTRIES];
        let mut colors = [0x1111u16; 2];
        let mut depths = [0x2222u16; 2];
        let original_colors = colors;
        let original_depths = depths;

        let reject = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                malformed.as_ptr(),
                malformed.len(),
                palette.as_ptr(),
                palette.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                1,
                0,
            )
        };
        assert_eq!(reject, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        for (policy, ignore) in [(5u8, 0u8), (0, 2)] {
            let reject = unsafe {
                ja2_blt_etrle_trans_shadow_to_16(
                    colors.as_mut_ptr().cast(),
                    surface,
                    std::ptr::null_mut(),
                    zero_surface,
                    valid.as_ptr(),
                    valid.len(),
                    palette.as_ptr(),
                    palette.len(),
                    table.as_ptr(),
                    table.len(),
                    frame,
                    clip,
                    0xffff,
                    policy,
                    ignore,
                )
            };
            assert_eq!(reject, 0);
            assert_eq!(colors, original_colors);
            assert_eq!(depths, original_depths);
        }

        let plain_with_depth = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                depths.as_mut_ptr().cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                palette.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(plain_with_depth, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let missing_depth = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                palette.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                1,
                0,
            )
        };
        assert_eq!(missing_depth, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let short_palette = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                high_index.as_ptr(),
                high_index.len(),
                palette.as_ptr(),
                1,
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(short_palette, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let short_table = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                palette.len(),
                table.as_ptr(),
                1,
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(short_table, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let palette_alias = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                colors.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                valid.as_ptr(),
                valid.len(),
                colors.as_ptr(),
                colors.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(palette_alias, 0);
        assert_eq!(colors, original_colors);
        assert_eq!(depths, original_depths);

        let mut table_alias = vec![0x789au16; SHADE_TABLE_ENTRIES];
        let original_table_alias = table_alias.clone();
        let table_alias_result = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                table_alias.as_mut_ptr().cast(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                palette.len(),
                table_alias.as_ptr(),
                table_alias.len(),
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(table_alias_result, 0);
        assert_eq!(table_alias, original_table_alias);

        let mut overlapping = [0x3333u16; 3];
        let original_overlapping = overlapping;
        let overlap = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                overlapping.as_mut_ptr().cast(),
                surface,
                overlapping.as_mut_ptr().add(1).cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                palette.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                1,
                0,
            )
        };
        assert_eq!(overlap, 0);
        assert_eq!(overlapping, original_overlapping);

        let mut aliased = [0xa5u8; 8];
        let original_aliased = aliased;
        let encoded_alias = unsafe {
            ja2_blt_etrle_trans_shadow_to_16(
                aliased.as_mut_ptr(),
                surface,
                std::ptr::null_mut(),
                zero_surface,
                aliased.as_ptr(),
                valid.len(),
                palette.as_ptr(),
                palette.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0xffff,
                0,
                0,
            )
        };
        assert_eq!(encoded_alias, 0);
        assert_eq!(aliased, original_aliased);
    }

    #[test]
    fn ffi_table_z_uses_strict_unsigned_depth_and_write_policy() {
        let surface = Ja2Rgb565Surface {
            bytes: 14,
            pitch: 14,
            width: 6,
            height: 1,
        };
        let depth_surface = Ja2Rgb565Surface {
            bytes: 16,
            ..surface
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 6,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 6,
            bottom: 1,
        };
        let encoded = [4, 0, 254, 255, 1, 0x81, 1, 2, 0];
        let table: Vec<u16> = (u16::MIN..=u16::MAX).map(|value| !value).collect();
        let colors = [0x0000u16, 0x1111, 0x2222, 0x3333, 0x4444, 0x5555];
        let depths = [0x7fffu16, 0x8000, 0x8001, 0, 0, 0x7fff];

        for write_depth in [0, 1] {
            let mut color_storage = [0xa5u8; 18];
            let mut depth_storage = [0x5au8; 21];
            for (index, value) in colors.into_iter().enumerate() {
                color_storage[2 + index * 2..4 + index * 2].copy_from_slice(&value.to_ne_bytes());
            }
            for (index, value) in depths.into_iter().enumerate() {
                depth_storage[3 + index * 2..5 + index * 2].copy_from_slice(&value.to_ne_bytes());
            }

            // SAFETY: Both inner spans and all inputs are initialized, live,
            // exclusive and pairwise disjoint for the call.
            let result = unsafe {
                ja2_blt_etrle_table_z_to_16(
                    color_storage.as_mut_ptr().add(2),
                    surface,
                    depth_storage.as_mut_ptr().add(3),
                    depth_surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    table.as_ptr(),
                    table.len(),
                    frame,
                    clip,
                    0x8000,
                    write_depth,
                )
            };
            assert_eq!(result, 1);
            let expected_colors = [0xffffu16, 0x1111, 0x2222, 0xcccc, 0x4444, 0xaaaa];
            let expected_depths = if write_depth == 1 {
                [0x8000u16, 0x8000, 0x8001, 0x8000, 0, 0x8000]
            } else {
                depths
            };
            for (index, value) in expected_colors.into_iter().enumerate() {
                assert_eq!(
                    &color_storage[2 + index * 2..4 + index * 2],
                    &value.to_ne_bytes()
                );
            }
            for (index, value) in expected_depths.into_iter().enumerate() {
                assert_eq!(
                    &depth_storage[3 + index * 2..5 + index * 2],
                    &value.to_ne_bytes()
                );
            }
            assert_eq!(&color_storage[..2], &[0xa5; 2]);
            assert_eq!(&color_storage[14..], &[0xa5; 4]);
            assert_eq!(&depth_storage[..3], &[0x5a; 3]);
            assert_eq!(&depth_storage[15..], &[0x5a; 6]);
        }

        let partial_surface = Ja2Rgb565Surface {
            bytes: 12,
            pitch: 12,
            width: 6,
            height: 1,
        };
        let partial_clip = Ja2ClipRect {
            left: 1,
            top: 0,
            right: 5,
            bottom: 1,
        };
        let mut partial_colors = colors;
        let mut partial_depths = [0u16; 6];
        // SAFETY: Both complete arrays and immutable inputs are initialized,
        // live, exclusive and pairwise disjoint for the call.
        let result = unsafe {
            ja2_blt_etrle_table_z_to_16(
                partial_colors.as_mut_ptr().cast(),
                partial_surface,
                partial_depths.as_mut_ptr().cast(),
                partial_surface,
                encoded.as_ptr(),
                encoded.len(),
                table.as_ptr(),
                table.len(),
                frame,
                partial_clip,
                1,
                1,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(
            partial_colors,
            [0x0000, 0xeeee, 0xdddd, 0xcccc, 0x4444, 0x5555]
        );
        assert_eq!(partial_depths, [0, 1, 1, 1, 0, 0]);

        let pixel_surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let pixel_frame = Ja2EtrleFrame {
            width: 1,
            height: 1,
            ..frame
        };
        let pixel_clip = Ja2ClipRect {
            right: 1,
            bottom: 1,
            ..clip
        };
        let pixel_encoded = [1, 1, 0];
        for (old_depth, threshold, drawn) in [
            (0u16, 0u16, false),
            (0, 1, true),
            (0xfffe, 0xffff, true),
            (0xffff, 0xffff, false),
        ] {
            let mut color = 0x1234u16;
            let mut depth = old_depth;
            // SAFETY: The one-pixel targets and immutable inputs are complete,
            // initialized, exclusive and disjoint.
            let result = unsafe {
                ja2_blt_etrle_table_z_to_16(
                    (&mut color as *mut u16).cast(),
                    pixel_surface,
                    (&mut depth as *mut u16).cast(),
                    pixel_surface,
                    pixel_encoded.as_ptr(),
                    pixel_encoded.len(),
                    table.as_ptr(),
                    table.len(),
                    pixel_frame,
                    pixel_clip,
                    threshold,
                    1,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(color, if drawn { !0x1234u16 } else { 0x1234 });
            assert_eq!(depth, if drawn { threshold } else { old_depth });
        }
    }

    #[test]
    fn ffi_table_z_rejects_invalid_inputs_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 2,
        };
        let valid = [1, 1, 0, 1, 1, 0];
        let malformed = [1, 1, 0, 1];
        let table = vec![0x4321u16; SHADE_TABLE_ENTRIES];
        let mut color = [0x11u8; 4];
        let mut depth = [0x22u8; 6];
        let original_color = color;
        let original_depth = depth;

        let call = |color: *mut u8,
                    color_surface: Ja2Rgb565Surface,
                    depth: *mut u8,
                    depth_surface: Ja2Rgb565Surface,
                    encoded: &[u8],
                    table_len: usize,
                    write_depth: u8| {
            // SAFETY: Every case supplies live allocations. Invalid geometry,
            // overlap, lengths and flags are intentional checked rejections.
            unsafe {
                ja2_blt_etrle_table_z_to_16(
                    color,
                    color_surface,
                    depth,
                    depth_surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    table.as_ptr(),
                    table_len,
                    frame,
                    clip,
                    0x8000,
                    write_depth,
                )
            }
        };

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    bytes: 6,
                    ..surface
                },
                &malformed,
                table.len(),
                1,
            ),
            0
        );
        assert_eq!(color, original_color);
        assert_eq!(depth, original_depth);

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    bytes: 6,
                    ..surface
                },
                &valid,
                table.len(),
                2,
            ),
            0
        );

        let mut overlapping_targets = [0x33u8; 9];
        let original_overlapping_targets = overlapping_targets;
        assert_eq!(
            call(
                overlapping_targets.as_mut_ptr(),
                surface,
                overlapping_targets.as_mut_ptr().wrapping_add(3),
                Ja2Rgb565Surface {
                    bytes: 6,
                    ..surface
                },
                &valid,
                table.len(),
                0,
            ),
            0
        );
        assert_eq!(overlapping_targets, original_overlapping_targets);

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                color.as_mut_ptr(),
                surface,
                &valid,
                table.len(),
                0,
            ),
            0
        );
        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    width: 1,
                    height: 1,
                    pitch: 2,
                    bytes: 6,
                },
                &valid,
                table.len(),
                0,
            ),
            0
        );
        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    width: 1,
                    height: 2,
                    pitch: 4,
                    bytes: 6,
                },
                &valid,
                table.len(),
                0,
            ),
            0
        );

        let odd_surface = Ja2Rgb565Surface {
            width: 1,
            height: 2,
            pitch: 3,
            bytes: 6,
        };
        let mut odd_color = [0x44u8; 6];
        let mut odd_depth = [0x55u8; 6];
        assert_eq!(
            call(
                odd_color.as_mut_ptr(),
                odd_surface,
                odd_depth.as_mut_ptr(),
                odd_surface,
                &valid,
                table.len(),
                0,
            ),
            0
        );
        assert_eq!(odd_color, [0x44; 6]);
        assert_eq!(odd_depth, [0x55; 6]);

        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    width: 0,
                    bytes: 6,
                    ..surface
                },
                &valid,
                table.len(),
                0,
            ),
            0
        );
        assert_eq!(
            call(
                color.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    bytes: 6,
                    ..surface
                },
                &valid,
                SHADE_TABLE_ENTRIES - 1,
                0,
            ),
            0
        );

        let mut encoded_tail_alias = [0x66u8; 16];
        encoded_tail_alias[..valid.len()].copy_from_slice(&valid);
        let original_encoded_tail_alias = encoded_tail_alias;
        let encoded_pointer = encoded_tail_alias.as_ptr();
        let target_pointer = encoded_tail_alias.as_mut_ptr().wrapping_add(8);
        // SAFETY: Every declared range lies in a live initialized allocation.
        // The source tail overlaps the target and is intentionally rejected.
        let result = unsafe {
            ja2_blt_etrle_table_z_to_16(
                target_pointer,
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    bytes: 6,
                    ..surface
                },
                encoded_pointer,
                12,
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0x8000,
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(encoded_tail_alias, original_encoded_tail_alias);

        let mut table_alias = vec![0x4321u16; SHADE_TABLE_ENTRIES];
        let original_table_alias = table_alias.clone();
        let table_alias_pointer = table_alias.as_mut_ptr();
        // SAFETY: The aliased table and target share one complete live,
        // initialized allocation and are intentionally rejected before access.
        let result = unsafe {
            ja2_blt_etrle_table_z_to_16(
                table_alias_pointer.cast(),
                surface,
                depth.as_mut_ptr(),
                Ja2Rgb565Surface {
                    bytes: 6,
                    ..surface
                },
                valid.as_ptr(),
                valid.len(),
                table_alias_pointer,
                table_alias.len(),
                frame,
                clip,
                0x8000,
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(table_alias, original_table_alias);
        assert_eq!(color, original_color);
        assert_eq!(depth, original_depth);
    }

    #[test]
    fn ffi_table_blitters_read_every_rgb565_entry() {
        const WIDTH: usize = 256;
        const HEIGHT: usize = 256;
        const PITCH: usize = WIDTH * mem::size_of::<u16>() + 4;
        let surface = Ja2Rgb565Surface {
            bytes: PITCH * HEIGHT,
            pitch: PITCH as u32,
            width: WIDTH as u32,
            height: HEIGHT as u32,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: WIDTH as u16,
            height: HEIGHT as u16,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: WIDTH as i32,
            bottom: HEIGHT as i32,
        };
        let mut encoded = Vec::with_capacity(HEIGHT * (WIDTH + 4));
        for _ in 0..HEIGHT {
            encoded.push(127);
            encoded.extend(std::iter::repeat_n(1, 127));
            encoded.push(127);
            encoded.extend(std::iter::repeat_n(1, 127));
            encoded.extend([2, 1, 1, 0]);
        }
        let shade_table: Vec<u16> = (u16::MIN..=u16::MAX)
            .map(|value| value.rotate_left(5) ^ 0x5a5a)
            .collect();
        let mut destination = vec![0xa5u8; surface.bytes];
        for value in u16::MIN..=u16::MAX {
            let index = usize::from(value);
            let row = index / WIDTH;
            let column = index % WIDTH;
            let offset = row * PITCH + column * mem::size_of::<u16>();
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&value.to_ne_bytes());
        }

        // SAFETY: All three allocations are complete, initialized, disjoint and
        // remain exclusively accessible for the duration of the call.
        let result = unsafe {
            ja2_blt_etrle_shadow_to_16(
                destination.as_mut_ptr(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                shade_table.as_ptr(),
                shade_table.len(),
                frame,
                clip,
            )
        };
        assert_eq!(result, 1);
        for value in u16::MIN..=u16::MAX {
            let index = usize::from(value);
            let row = index / WIDTH;
            let column = index % WIDTH;
            let offset = row * PITCH + column * mem::size_of::<u16>();
            assert_eq!(
                &destination[offset..offset + mem::size_of::<u16>()],
                &shade_table[index].to_ne_bytes(),
                "RGB565 table index {value:#06x}"
            );
        }
        for row in 0..HEIGHT {
            assert_eq!(
                &destination[row * PITCH + WIDTH * 2..(row + 1) * PITCH],
                &[0xa5; 4]
            );
        }

        for value in u16::MIN..=u16::MAX {
            let index = usize::from(value);
            let row = index / WIDTH;
            let column = index % WIDTH;
            let offset = row * PITCH + column * mem::size_of::<u16>();
            destination[offset..offset + mem::size_of::<u16>()]
                .copy_from_slice(&value.to_ne_bytes());
        }
        let depth_surface = Ja2Rgb565Surface {
            bytes: surface.bytes + 7,
            ..surface
        };
        let mut depth = vec![0x5au8; depth_surface.bytes];
        for row in 0..HEIGHT {
            for column in 0..WIDTH {
                let offset = row * PITCH + column * mem::size_of::<u16>();
                depth[offset..offset + mem::size_of::<u16>()].copy_from_slice(&0u16.to_ne_bytes());
            }
        }
        // SAFETY: Both complete targets and immutable inputs are initialized,
        // live, exclusive and pairwise disjoint for the call.
        let result = unsafe {
            ja2_blt_etrle_table_z_to_16(
                destination.as_mut_ptr(),
                surface,
                depth.as_mut_ptr(),
                depth_surface,
                encoded.as_ptr(),
                encoded.len(),
                shade_table.as_ptr(),
                shade_table.len(),
                frame,
                clip,
                1,
                1,
            )
        };
        assert_eq!(result, 1);
        for value in u16::MIN..=u16::MAX {
            let index = usize::from(value);
            let row = index / WIDTH;
            let column = index % WIDTH;
            let offset = row * PITCH + column * mem::size_of::<u16>();
            assert_eq!(
                &destination[offset..offset + mem::size_of::<u16>()],
                &shade_table[index].to_ne_bytes(),
                "Z RGB565 table index {value:#06x}"
            );
            assert_eq!(
                &depth[offset..offset + mem::size_of::<u16>()],
                &1u16.to_ne_bytes(),
                "Z RGB565 depth index {value:#06x}"
            );
        }
        for row in 0..HEIGHT {
            assert_eq!(
                &destination[row * PITCH + WIDTH * 2..(row + 1) * PITCH],
                &[0xa5; 4]
            );
            assert_eq!(
                &depth[row * PITCH + WIDTH * 2..(row + 1) * PITCH],
                &[0x5a; 4]
            );
        }
        assert_eq!(&depth[surface.bytes..], &[0x5a; 7]);
    }

    #[test]
    fn ffi_outline_shadow_marker_covers_every_rgb565_value() {
        let surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        let encoded = [1, 254, 0];
        let shade_table: Vec<u16> = (u16::MIN..=u16::MAX)
            .map(|value| value.rotate_right(3) ^ 0xa55a)
            .collect();
        for value in u16::MIN..=u16::MAX {
            let mut skipped = value;
            // SAFETY: A preserved marker never reads the null table. The live
            // source and destination allocations are initialized and disjoint.
            let skip_result = unsafe {
                ja2_blt_etrle_outline_shadow_to_16(
                    (&mut skipped as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    std::ptr::null(),
                    0,
                    frame,
                    clip,
                    0,
                )
            };
            assert_eq!(skip_result, 1);
            assert_eq!(skipped, value);

            let mut shaded = value;
            // SAFETY: The target, source and complete table are initialized,
            // disjoint and exclusively accessed for this call.
            let shade_result = unsafe {
                ja2_blt_etrle_outline_shadow_to_16(
                    (&mut shaded as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    shade_table.as_ptr(),
                    shade_table.len(),
                    frame,
                    clip,
                    1,
                )
            };
            assert_eq!(shade_result, 1);
            assert_eq!(shaded, shade_table[usize::from(value)]);
        }
    }

    #[test]
    fn ffi_outline_shadow_rejects_malformed_streams_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 4,
            pitch: 2,
            width: 1,
            height: 2,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        };
        let encoded = [1, 1, 0, 0];
        let shade_table = vec![0x1111u16; SHADE_TABLE_ENTRIES];
        for clip in [
            Ja2ClipRect {
                left: 0,
                top: 0,
                right: 1,
                bottom: 2,
            },
            Ja2ClipRect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
        ] {
            let mut destination = [0x5555u16; 2];
            // SAFETY: The three allocations are initialized and disjoint. The
            // complete control stream is available for an atomic rejection.
            let result = unsafe {
                ja2_blt_etrle_outline_shadow_to_16(
                    destination.as_mut_ptr().cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    shade_table.as_ptr(),
                    shade_table.len(),
                    frame,
                    clip,
                    0,
                )
            };
            assert_eq!(result, 0);
            assert_eq!(destination, [0x5555; 2]);
        }
    }

    #[test]
    fn ffi_outline_shadow_requires_only_a_table_that_can_be_read() {
        let surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 1,
            bottom: 1,
        };
        let mut destination = 0x5555u16;
        for (encoded, marker) in [(&[0x81, 0][..], 1), (&[1, 254, 0][..], 0)] {
            // SAFETY: Neither stream performs a table lookup, so the null table
            // is outside the set of accessed inputs.
            let result = unsafe {
                ja2_blt_etrle_outline_shadow_to_16(
                    (&mut destination as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    std::ptr::null(),
                    0,
                    frame,
                    clip,
                    marker,
                )
            };
            assert_eq!(result, 1);
            assert_eq!(destination, 0x5555);
        }

        let encoded = [1, 1, 0];
        let mut table = vec![0x1111u16; SHADE_TABLE_ENTRIES];
        table[0x1111] = 0x2222;
        // SAFETY: The single allocation covers both declared ranges; overlap is
        // intentional and must be rejected before either range is borrowed mutably.
        let aliased = unsafe {
            ja2_blt_etrle_outline_shadow_to_16(
                table.as_mut_ptr().cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                table.as_ptr(),
                table.len(),
                frame,
                clip,
                0,
            )
        };
        assert_eq!(aliased, 0);
        assert_eq!(table[0], 0x1111);

        let shade_table = vec![0x1111u16; SHADE_TABLE_ENTRIES];
        // SAFETY: The allocation is complete and disjoint; the deliberately short
        // declared table length is rejected before the table is borrowed.
        let short = unsafe {
            ja2_blt_etrle_outline_shadow_to_16(
                (&mut destination as *mut u16).cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                shade_table.as_ptr(),
                shade_table.len() - 1,
                frame,
                clip,
                0,
            )
        };
        assert_eq!(short, 0);
        assert_eq!(destination, 0x5555);

        // SAFETY: The null pointer is deliberately rejected by the address
        // check before the table is read.
        let null_table = unsafe {
            ja2_blt_etrle_outline_shadow_to_16(
                (&mut destination as *mut u16).cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                std::ptr::null(),
                SHADE_TABLE_ENTRIES,
                frame,
                clip,
                0,
            )
        };
        assert_eq!(null_table, 0);
        assert_eq!(destination, 0x5555);

        let misaligned_storage = vec![0x11u8; SHADE_TABLE_ENTRIES * mem::size_of::<u16>() + 1];
        let misaligned_offset =
            usize::from(misaligned_storage.as_ptr().addr() % mem::align_of::<u16>() == 0);
        // SAFETY: The live range is deliberately misaligned and is rejected
        // before any table entry is read.
        let misaligned = unsafe {
            ja2_blt_etrle_outline_shadow_to_16(
                (&mut destination as *mut u16).cast(),
                surface,
                encoded.as_ptr(),
                encoded.len(),
                misaligned_storage.as_ptr().add(misaligned_offset).cast(),
                SHADE_TABLE_ENTRIES,
                frame,
                clip,
                0,
            )
        };
        assert_eq!(misaligned, 0);
        assert_eq!(destination, 0x5555);

        let mut tail_alias = [0x55u8; 20];
        tail_alias[..6].copy_from_slice(&[1, 1, 0, 0xa5, 0xa5, 0xa5]);
        let before = tail_alias;
        // SAFETY: Both declared ranges belong to the same live allocation. Only
        // unused ETRLE tail bytes overlap the target, which is a checked rejection.
        let tail_result = unsafe {
            ja2_blt_etrle_outline_shadow_to_16(
                tail_alias.as_mut_ptr().add(4),
                surface,
                tail_alias.as_ptr(),
                6,
                shade_table.as_ptr(),
                shade_table.len(),
                frame,
                clip,
                0,
            )
        };
        assert_eq!(tail_result, 0);
        assert_eq!(tail_alias, before);

        for invalid_marker in [2, u8::MAX] {
            // SAFETY: All declared storage is complete, initialized and disjoint;
            // only the scalar mode value is deliberately outside its contract.
            let result = unsafe {
                ja2_blt_etrle_outline_shadow_to_16(
                    (&mut destination as *mut u16).cast(),
                    surface,
                    encoded.as_ptr(),
                    encoded.len(),
                    shade_table.as_ptr(),
                    shade_table.len(),
                    frame,
                    clip,
                    invalid_marker,
                )
            };
            assert_eq!(result, 0);
            assert_eq!(destination, 0x5555);
        }
    }

    #[test]
    fn ffi_tile_z_matches_strip_boundaries_clipping_and_wrap() {
        const WIDTH: usize = 48;
        const HEIGHT: usize = 2;
        let surface = Ja2Rgb565Surface {
            bytes: WIDTH * HEIGHT * mem::size_of::<u16>(),
            pitch: (WIDTH * mem::size_of::<u16>()) as u32,
            width: WIDTH as u32,
            height: HEIGHT as u32,
        };
        let frame = Ja2EtrleFrame {
            x: 1,
            y: 0,
            width: 43,
            height: 2,
        };
        let full = Ja2ClipRect {
            left: 1,
            top: 0,
            right: 44,
            bottom: 2,
        };
        let mut encoded = Vec::new();
        for _ in 0..frame.height {
            encoded.push(frame.width as u8);
            encoded.extend((0..frame.width).map(|x| (x % 10 + 1) as u8));
            encoded.push(0);
        }
        let palette: [u16; PALETTE_ENTRIES] = std::array::from_fn(|index| 0x4000 + index as u16);
        let changes = [1, -1, 0, 1, 0, -1, 0, 0];
        let at = |x: usize, y: usize| y * WIDTH + x;

        let mut colors = [0x5a5au16; WIDTH * HEIGHT];
        let mut depths = [0u16; WIDTH * HEIGHT];
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                3,
                0,
                frame,
                full,
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(depths[at(1, 0)], 100);
        assert_eq!(depths[at(3, 0)], 100);
        assert_eq!(depths[at(4, 0)], 180);
        assert_eq!(depths[at(23, 0)], 180);
        assert_eq!(depths[at(24, 0)], 100);
        assert_eq!(depths[at(4, 1)], 180);
        assert_eq!(depths[at(24, 1)], 100);

        colors.fill(0x5a5a);
        depths.fill(100);
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                3,
                0,
                frame,
                full,
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(colors[at(1, 0)], 0x5a5a);
        assert_eq!(colors[at(4, 0)], 0x4004);
        assert_eq!(colors[at(24, 0)], 0x5a5a);

        colors.fill(0x5a5a);
        depths.fill(100);
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                3,
                0,
                frame,
                full,
                100,
                1,
                0,
            ),
            1
        );
        assert_eq!(colors[at(1, 0)], 0x4001);
        assert_eq!(colors[at(24, 0)], 0x4004);

        let clipped = Ja2ClipRect {
            left: 4,
            top: 0,
            right: 25,
            bottom: 1,
        };
        colors.fill(0x5a5a);
        depths.fill(0);
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                3,
                0,
                frame,
                clipped,
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(depths[at(3, 0)], 0);
        assert_eq!(depths[at(4, 0)], 180);
        assert_eq!(depths[at(23, 0)], 180);
        assert_eq!(depths[at(24, 0)], 100);
        assert_eq!(depths[at(25, 0)], 0);

        colors.fill(0x5a5a);
        depths.fill(0);
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                3,
                -1,
                frame,
                full,
                10,
                0,
                0,
            ),
            1
        );
        assert_eq!(depths[at(1, 0)], 65_466);
        assert_eq!(depths[at(4, 0)], 10);
        assert_eq!(depths[at(24, 0)], 65_466);

        let small_surface = Ja2Rgb565Surface {
            bytes: 8,
            pitch: 8,
            width: 4,
            height: 1,
        };
        let small_frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 4,
            height: 1,
        };
        let small_full = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 4,
            bottom: 1,
        };
        let small_encoded = [4, 1, 2, 3, 4, 0];
        let noncanonical = [2];
        let mut small_colors = [0x5a5au16; 4];
        let mut small_depths = [0u16; 4];
        assert_eq!(
            call_tile_z(
                &mut small_colors,
                small_surface,
                &mut small_depths,
                small_surface,
                &small_encoded,
                None,
                &palette,
                None,
                &noncanonical,
                3,
                0,
                small_frame,
                small_full,
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(small_depths, [100, 100, 100, 180]);

        small_colors.fill(0x5a5a);
        small_depths.fill(0);
        assert_eq!(
            call_tile_z(
                &mut small_colors,
                small_surface,
                &mut small_depths,
                small_surface,
                &small_encoded,
                None,
                &palette,
                None,
                &noncanonical,
                3,
                0,
                small_frame,
                Ja2ClipRect {
                    left: 3,
                    top: 0,
                    right: 4,
                    bottom: 1,
                },
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(small_depths, [0, 0, 0, 100]);

        let transparent = [0x84, 3, 1, 2, 3, 0];
        let transparent_frame = Ja2EtrleFrame {
            width: 7,
            ..small_frame
        };
        let transparent_surface = Ja2Rgb565Surface {
            bytes: 14,
            pitch: 14,
            width: 7,
            height: 1,
        };
        let mut transparent_colors = [0x5a5au16; 7];
        let mut transparent_depths = [0u16; 7];
        assert_eq!(
            call_tile_z(
                &mut transparent_colors,
                transparent_surface,
                &mut transparent_depths,
                transparent_surface,
                &transparent,
                None,
                &palette,
                None,
                &changes,
                3,
                0,
                transparent_frame,
                Ja2ClipRect {
                    left: 0,
                    top: 0,
                    right: 7,
                    bottom: 1,
                },
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(transparent_depths, [0, 0, 0, 0, 180, 180, 180]);
        assert_eq!(transparent_colors[4], 0x4001);

        let exact_encoded = [3, 1, 2, 3, 0];
        let exact_frame = Ja2EtrleFrame {
            width: 3,
            ..small_frame
        };
        let exact_surface = Ja2Rgb565Surface {
            bytes: 6,
            pitch: 6,
            width: 3,
            height: 1,
        };
        let mut exact_colors = [0x5a5au16; 3];
        let mut exact_depths = [0u16; 3];
        assert_eq!(
            call_tile_z(
                &mut exact_colors,
                exact_surface,
                &mut exact_depths,
                exact_surface,
                &exact_encoded,
                None,
                &palette,
                None,
                &[0],
                3,
                0,
                exact_frame,
                Ja2ClipRect {
                    left: 0,
                    top: 0,
                    right: 3,
                    bottom: 1,
                },
                100,
                0,
                0,
            ),
            1
        );

        let wide_encoded: Vec<u8> = std::iter::once(24)
            .chain(std::iter::repeat_n(1, 24))
            .chain(std::iter::once(0))
            .collect();
        let wide_frame = Ja2EtrleFrame {
            width: 24,
            ..small_frame
        };
        let wide_surface = Ja2Rgb565Surface {
            bytes: 48,
            pitch: 48,
            width: 24,
            height: 1,
        };
        let mut wide_colors = [0x5a5au16; 24];
        let mut wide_depths = [0u16; 24];
        assert_eq!(
            call_tile_z(
                &mut wide_colors,
                wide_surface,
                &mut wide_depths,
                wide_surface,
                &wide_encoded,
                None,
                &palette,
                None,
                &[0],
                3,
                0,
                wide_frame,
                Ja2ClipRect {
                    left: 0,
                    top: 0,
                    right: 24,
                    bottom: 1,
                },
                100,
                0,
                0,
            ),
            0
        );
        assert_eq!(wide_colors, [0x5a5a; 24]);
        assert_eq!(wide_depths, [0; 24]);
    }

    #[test]
    fn ffi_tile_z_matches_policies_markers_alpha_and_checker() {
        const WIDTH: usize = 6;
        const HEIGHT: usize = 2;
        let surface = Ja2Rgb565Surface {
            bytes: WIDTH * HEIGHT * mem::size_of::<u16>(),
            pitch: (WIDTH * mem::size_of::<u16>()) as u32,
            width: WIDTH as u32,
            height: HEIGHT as u32,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: WIDTH as u16,
            height: HEIGHT as u16,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: WIDTH as i32,
            bottom: HEIGHT as i32,
        };
        let row = [6, 1, 254, 2, 3, 254, 4, 0];
        let encoded: Vec<u8> = row.into_iter().chain(row).collect();
        let mut palette: [u16; PALETTE_ENTRIES] =
            std::array::from_fn(|index| 0x4000 + index as u16);
        let mut shade_table = vec![0u16; SHADE_TABLE_ENTRIES];
        shade_table[0xffff] = 0x1234;
        shade_table[0] = 0x2222;
        let changes = [0];
        let indexes = [1usize, 254, 2, 3, 254, 4];

        let mut colors = [0x5a5au16; WIDTH * HEIGHT];
        let mut depths = [100u16; WIDTH * HEIGHT];
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                20,
                0,
                frame,
                clip,
                100,
                0,
                0,
            ),
            1
        );
        assert_eq!(colors, [0x5a5a; WIDTH * HEIGHT]);

        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                20,
                0,
                frame,
                clip,
                100,
                1,
                0,
            ),
            1
        );
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                assert_eq!(colors[y * WIDTH + x], palette[indexes[x]]);
                assert_eq!(depths[y * WIDTH + x], 100);
            }
        }

        colors.fill(0xffff);
        depths.fill(0);
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                Some(&shade_table),
                &changes,
                20,
                0,
                frame,
                clip,
                100,
                3,
                0,
            ),
            1
        );
        assert_eq!(
            &colors[..WIDTH],
            &[0x4001, 0x1234, 0x4002, 0x4003, 0x1234, 0x4004]
        );
        assert_eq!(depths, [100; WIDTH * HEIGHT]);

        colors.fill(0xffff);
        depths.fill(0);
        assert_eq!(
            call_tile_z(
                &mut colors,
                surface,
                &mut depths,
                surface,
                &encoded,
                None,
                &palette,
                None,
                &changes,
                20,
                0,
                frame,
                clip,
                100,
                3,
                1,
            ),
            1
        );
        assert_eq!(
            &colors[..WIDTH],
            &[0x4001, 0xffff, 0x4002, 0x4003, 0xffff, 0x4004]
        );
        assert_eq!(depths, [100; WIDTH * HEIGHT]);

        for policy in [2, 4] {
            colors.fill(0x5a5a);
            depths.fill(101);
            let base = colors.as_ptr().addr();
            assert_eq!(
                call_tile_z(
                    &mut colors,
                    surface,
                    &mut depths,
                    surface,
                    &encoded,
                    None,
                    &palette,
                    Some(&shade_table),
                    &changes,
                    20,
                    0,
                    frame,
                    clip,
                    100,
                    policy,
                    0,
                ),
                1
            );
            for y in 0..HEIGHT {
                for x in 0..WIDTH {
                    let offset = y * WIDTH + x;
                    let selected = ((base + offset * 2) & 2 != 0) == (y & 1 != 0);
                    let expected = if selected {
                        if policy == 4 && indexes[x] == 254 {
                            0
                        } else {
                            palette[indexes[x]]
                        }
                    } else {
                        0x5a5a
                    };
                    assert_eq!(colors[offset], expected);
                    assert_eq!(depths[offset], if selected { 100 } else { 101 });
                }
            }
        }

        let alpha_frame = Ja2EtrleFrame { height: 1, ..frame };
        let alpha_clip = Ja2ClipRect { bottom: 1, ..clip };
        let alpha = [99, 0, 255, 128, 255, 0, 255, 0];
        palette[1] = 0xffff;
        palette[2] = 0xffff;
        palette[3] = 0x001f;
        palette[4] = 0xf800;
        let mut alpha_colors = [0u16; WIDTH];
        let mut alpha_depths = [0u16; WIDTH];
        assert_eq!(
            call_tile_z(
                &mut alpha_colors,
                Ja2Rgb565Surface {
                    bytes: WIDTH * 2,
                    height: 1,
                    ..surface
                },
                &mut alpha_depths,
                Ja2Rgb565Surface {
                    bytes: WIDTH * 2,
                    height: 1,
                    ..surface
                },
                &row,
                Some(&alpha),
                &palette,
                Some(&shade_table),
                &changes,
                20,
                0,
                alpha_frame,
                alpha_clip,
                100,
                5,
                0,
            ),
            1
        );
        assert_eq!(alpha_colors, [0, 0x2222, 0x8410, 0x001f, 0x2222, 0xf800]);
        assert_eq!(alpha_depths, [100; WIDTH]);

        alpha_colors.fill(0x1111);
        alpha_depths.fill(100);
        let base = alpha_colors.as_ptr().addr();
        assert_eq!(
            call_tile_z(
                &mut alpha_colors,
                Ja2Rgb565Surface {
                    bytes: WIDTH * 2,
                    height: 1,
                    ..surface
                },
                &mut alpha_depths,
                Ja2Rgb565Surface {
                    bytes: WIDTH * 2,
                    height: 1,
                    ..surface
                },
                &row,
                Some(&alpha),
                &palette,
                None,
                &changes,
                20,
                0,
                alpha_frame,
                alpha_clip,
                100,
                6,
                1,
            ),
            1
        );
        for x in 0..WIDTH {
            let selected = (base + x * 2) & 2 == 0;
            let expected = if !selected || indexes[x] == 254 {
                0x1111
            } else {
                blend_trans_shadow_alpha(palette[indexes[x]], 0x1111, alpha[x + 1])
            };
            assert_eq!(alpha_colors[x], expected);
        }

        let literal_zero = [0x81, 1, 0, 0];
        let mut zero_colors = [0x5a5au16; 2];
        let mut zero_depths = [0u16; 2];
        palette[0] = 0x1357;
        assert_eq!(
            call_tile_z(
                &mut zero_colors,
                Ja2Rgb565Surface {
                    bytes: 4,
                    pitch: 4,
                    width: 2,
                    height: 1,
                },
                &mut zero_depths,
                Ja2Rgb565Surface {
                    bytes: 4,
                    pitch: 4,
                    width: 2,
                    height: 1,
                },
                &literal_zero,
                None,
                &palette,
                None,
                &changes,
                20,
                0,
                Ja2EtrleFrame {
                    x: 0,
                    y: 0,
                    width: 2,
                    height: 1,
                },
                Ja2ClipRect {
                    left: 0,
                    top: 0,
                    right: 2,
                    bottom: 1,
                },
                100,
                1,
                0,
            ),
            1
        );
        assert_eq!(zero_colors, [0x5a5a, 0x1357]);
        assert_eq!(zero_depths, [0, 100]);
    }

    #[test]
    fn ffi_tile_z_preserves_every_rgb565_palette_value() {
        let surface = Ja2Rgb565Surface {
            bytes: 512,
            pitch: 512,
            width: 256,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 256,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 256,
            bottom: 1,
        };
        let mut encoded = Vec::with_capacity(260);
        encoded.push(127);
        encoded.extend(0u8..=126);
        encoded.push(127);
        encoded.extend(127u8..=253);
        encoded.extend([2, 254, 255, 0]);
        let mut palette = [0u16; PALETTE_ENTRIES];
        let mut colors = [0u16; PALETTE_ENTRIES];
        let mut depths = [0u16; PALETTE_ENTRIES];
        let changes = [0i8; 12];

        for upper in 0u16..=255 {
            for (index, entry) in palette.iter_mut().enumerate() {
                *entry = upper << 8 | index as u16;
            }
            colors.fill(0xa5a5);
            depths.fill(0);
            assert_eq!(
                call_tile_z(
                    &mut colors,
                    surface,
                    &mut depths,
                    surface,
                    &encoded,
                    None,
                    &palette,
                    None,
                    &changes,
                    20,
                    0,
                    frame,
                    clip,
                    100,
                    0,
                    0,
                ),
                1
            );
            assert_eq!(colors, palette);
            assert_eq!(depths, [100; PALETTE_ENTRIES]);
        }
    }

    #[test]
    fn ffi_tile_z_rejects_invalid_inputs_atomically() {
        let surface = Ja2Rgb565Surface {
            bytes: 8,
            pitch: 8,
            width: 4,
            height: 1,
        };
        let frame = Ja2EtrleFrame {
            x: 0,
            y: 0,
            width: 4,
            height: 1,
        };
        let clip = Ja2ClipRect {
            left: 0,
            top: 0,
            right: 4,
            bottom: 1,
        };
        let valid = [4, 1, 2, 3, 4, 0];
        let malformed = [4, 1, 2, 3, 4, 9];
        let palette = [0x4321u16; PALETTE_ENTRIES];
        let shade_table = vec![0u16; SHADE_TABLE_ENTRIES];
        let alpha = [0u8; 6];
        let changes = [0];
        let original_colors = [0x5a5au16; 4];
        let original_depths = [0u16; 4];

        struct InvalidCase<'a> {
            encoded: &'a [u8],
            alpha: Option<&'a [u8]>,
            palette: &'a [u16],
            changes: &'a [i8],
            policy: u8,
            ignore: u8,
            first: u8,
        }
        let cases = [
            InvalidCase {
                encoded: &malformed,
                alpha: None,
                palette: &palette,
                changes: &changes,
                policy: 0,
                ignore: 0,
                first: 20,
            },
            InvalidCase {
                encoded: &valid[..5],
                alpha: None,
                palette: &palette,
                changes: &changes,
                policy: 0,
                ignore: 0,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: None,
                palette: &palette,
                changes: &[],
                policy: 0,
                ignore: 0,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: None,
                palette: &palette[..2],
                changes: &changes,
                policy: 0,
                ignore: 0,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: Some(&alpha),
                palette: &palette,
                changes: &changes,
                policy: 0,
                ignore: 0,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: None,
                palette: &palette,
                changes: &changes,
                policy: 0,
                ignore: 1,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: None,
                palette: &palette,
                changes: &changes,
                policy: 7,
                ignore: 0,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: None,
                palette: &palette,
                changes: &changes,
                policy: 0,
                ignore: 2,
                first: 20,
            },
            InvalidCase {
                encoded: &valid,
                alpha: None,
                palette: &palette,
                changes: &changes,
                policy: 0,
                ignore: 0,
                first: 21,
            },
        ];
        for case in cases {
            let mut colors = original_colors;
            let mut depths = original_depths;
            assert_eq!(
                call_tile_z(
                    &mut colors,
                    surface,
                    &mut depths,
                    surface,
                    case.encoded,
                    case.alpha,
                    case.palette,
                    None,
                    case.changes,
                    case.first,
                    0,
                    frame,
                    clip,
                    100,
                    case.policy,
                    case.ignore,
                ),
                0
            );
            assert_eq!(colors, original_colors);
            assert_eq!(depths, original_depths);
        }

        let marker = [1, 254, 0];
        let marker_frame = Ja2EtrleFrame { width: 1, ..frame };
        let marker_clip = Ja2ClipRect { right: 1, ..clip };
        let marker_surface = Ja2Rgb565Surface {
            bytes: 2,
            pitch: 2,
            width: 1,
            height: 1,
        };
        let mut marker_color = [0x5a5au16];
        let mut marker_depth = [0u16];
        assert_eq!(
            call_tile_z(
                &mut marker_color,
                marker_surface,
                &mut marker_depth,
                marker_surface,
                &marker,
                None,
                &palette,
                Some(&shade_table[..SHADE_TABLE_ENTRIES - 1]),
                &changes,
                20,
                0,
                marker_frame,
                marker_clip,
                100,
                3,
                0,
            ),
            0
        );
        assert_eq!(marker_color, [0x5a5a]);
        assert_eq!(marker_depth, [0]);

        let mut alpha_colors = original_colors;
        let mut alpha_depths = original_depths;
        assert_eq!(
            call_tile_z(
                &mut alpha_colors,
                surface,
                &mut alpha_depths,
                surface,
                &valid,
                Some(&alpha[..5]),
                &palette,
                None,
                &changes,
                20,
                0,
                frame,
                clip,
                100,
                5,
                1,
            ),
            0
        );
        assert_eq!(alpha_colors, original_colors);
        assert_eq!(alpha_depths, original_depths);

        let mut alias_storage = [0x5au8; 16];
        let mut alias_depth = [0xa5a5u16; 4];
        let before_alias = alias_storage;
        let before_depth = alias_depth;
        // SAFETY: The deliberately overlapping change pointer belongs to the
        // live target allocation and must be rejected before either target changes.
        let result = unsafe {
            ja2_blt_etrle_tile_z_to_16(
                alias_storage.as_mut_ptr(),
                surface,
                alias_depth.as_mut_ptr().cast(),
                surface,
                valid.as_ptr(),
                valid.len(),
                std::ptr::null(),
                0,
                palette.as_ptr(),
                palette.len(),
                std::ptr::null(),
                0,
                alias_storage.as_ptr().cast(),
                1,
                20,
                0,
                frame,
                clip,
                100,
                0,
                0,
            )
        };
        assert_eq!(result, 0);
        assert_eq!(alias_storage, before_alias);
        assert_eq!(alias_depth, before_depth);
    }

    #[test]
    fn ffi_empty_frame_accepts_an_empty_encoded_alias() {
        let mut destination = [0x55u8; 16];
        let palette = [0x5aa5u16];
        let frame = Ja2EtrleFrame { width: 0, ..FRAME };
        let before = destination;
        // SAFETY: A zero-width frame inspects no encoded byte. The empty range is
        // allowed to begin inside the live destination allocation.
        let result = unsafe {
            ja2_blt_etrle_to_16(
                destination.as_mut_ptr(),
                SURFACE,
                destination.as_ptr().add(1),
                0,
                palette.as_ptr(),
                frame,
                CLIP,
            )
        };
        assert_eq!(result, 1);
        assert_eq!(destination, before);
    }
}
