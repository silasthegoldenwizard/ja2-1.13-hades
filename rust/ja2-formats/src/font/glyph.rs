//! ETRLE bitmap text. Character widths for layout and signed pen advances
//! are deliberately different when the glyph has a negative bearing.
use crate::stci::{walk_runs, Error};

#[derive(Clone, Copy)]
pub struct Frame {
    pub start: usize,
    pub size: usize,
    pub dx: i16,
    pub dy: i16,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Copy)]
pub struct Layout {
    pub origin: [i32; 2],
    pub clip: [i32; 4],
    pub wrap: bool,
}

#[derive(Clone, Copy)]
pub struct Ink {
    pub mono: bool,
    pub foreground: u16,
    pub background: u16,
    pub shadow: u16,
}

impl Ink {
    pub fn color(self, pixel: Option<u8>, palette: impl FnOnce(u8) -> u16) -> Option<u16> {
        if !self.mono {
            return pixel.map(palette);
        }
        match pixel {
            None | Some(0) => (self.background != 0).then_some(self.background),
            Some(1) => (self.shadow != 0).then_some(self.shadow),
            _ => Some(self.foreground),
        }
    }
}

impl Frame {
    fn checked(self, bytes: usize) -> Result<(), Error> {
        if self.width == 0
            || self.height == 0
            || self.start > bytes
            || self.size > bytes - self.start
        {
            return Err(Error::SubimageBounds);
        }
        Ok(())
    }

    pub fn validate(self, bytes: usize, read: impl Fn(usize) -> u8) -> Result<(), Error> {
        self.checked(bytes)?;
        walk_runs(
            self.width,
            self.height,
            self.size,
            |n| read(self.start + n),
            |_, _, _, _| {},
        )?;
        Ok(())
    }
}

pub struct Pen {
    layout: Layout,
    x: i64,
    y: i64,
}

impl Pen {
    pub fn new(layout: Layout) -> Self {
        let [x, y] = layout.origin.map(i64::from);
        Self { layout, x, y }
    }

    /// The caller validates every frame before emitting the first pixel.
    pub fn draw(
        &mut self,
        frame: Frame,
        bytes: usize,
        read: impl Fn(usize) -> u8,
        mut pixel: impl FnMut(u32, u32, Option<u8>),
    ) -> Result<(), Error> {
        frame.checked(bytes)?;
        let [left, top, right, bottom] = self.layout.clip.map(i64::from);
        let dx = i64::from(frame.dx);
        let dy = i64::from(frame.dy);
        let advance = dx + i64::from(frame.width);
        let line = dy + i64::from(frame.height);
        if self.layout.wrap
            && (self.x.saturating_add(dx) < left
                || self.y.saturating_add(dy) < top
                || self.x.saturating_add(advance) > right
                || self.y.saturating_add(line) > bottom)
        {
            self.x = i64::from(self.layout.origin[0]);
            self.y = self.y.saturating_add(line);
        }
        let x = self.x.saturating_add(dx);
        let y = self.y.saturating_add(dy);
        walk_runs(
            frame.width,
            frame.height,
            frame.size,
            |n| read(frame.start + n),
            |row, col, len, literal| {
                let py = y.saturating_add(i64::from(row));
                if py < top || py >= bottom {
                    return;
                }
                let px = x.saturating_add(i64::from(col));
                let begin = left.saturating_sub(px).max(0);
                let end = right.saturating_sub(px).min(i64::from(len));
                for k in begin..end {
                    let p = literal.map(|n| read(frame.start + n + k as usize));
                    pixel((px + k) as u32, py as u32, p);
                }
            },
        )?;
        self.x = self.x.saturating_add(advance);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FONT: [u8; 12] = [9, 0x80, 0x81, 3, 0, 1, 2, 0, 0x84, 0, 77, 88];
    const GLYPH: Frame = Frame {
        start: 1,
        size: 11,
        dx: -1,
        dy: 1,
        width: 4,
        height: 2,
    };

    #[test]
    fn short_streams_fail_but_trailing_bytes_are_ignored() {
        for size in 0..=11 {
            let frame = Frame { size, ..GLYPH };
            let mut visits = Vec::new();
            let result = frame.validate(FONT.len(), |n| FONT[n]);
            assert_eq!(result.is_ok(), size >= 9);
            let mut pen = Pen::new(Layout {
                origin: [0, 0],
                clip: [0, 0, 4, 4],
                wrap: false,
            });
            if result.is_ok() {
                pen.draw(
                    frame,
                    FONT.len(),
                    |i| FONT[i],
                    |x, y, p| visits.push((x, y, p)),
                )
                .unwrap();
                assert_eq!(
                    visits,
                    [
                        (0, 1, Some(0)),
                        (1, 1, Some(1)),
                        (2, 1, Some(2)),
                        (0, 2, None),
                        (1, 2, None),
                        (2, 2, None)
                    ]
                );
            }
        }
        for f in [
            Frame {
                start: usize::MAX,
                ..GLYPH
            },
            Frame { height: 0, ..GLYPH },
            Frame { width: 3, ..GLYPH },
        ] {
            assert!(f.validate(FONT.len(), |i| FONT[i]).is_err());
        }
    }

    #[test]
    fn literal_zero_and_transparency_have_distinct_palette_semantics() {
        let mut ink = Ink {
            mono: false,
            foreground: 0,
            background: 13,
            shadow: 0,
        };
        assert_eq!(ink.color(None, |_| panic!()), None);
        assert_eq!(ink.color(Some(0), |i| u16::from(i) + 20), Some(20));
        ink.mono = true;
        for (p, value) in [
            (None, Some(13)),
            (Some(0), Some(13)),
            (Some(1), None),
            (Some(2), Some(0)),
        ] {
            assert_eq!(ink.color(p, |_| panic!()), value);
        }
    }

    #[test]
    fn wrap_uses_current_glyph_height_and_original_x() {
        let mut pen = Pen::new(Layout {
            origin: [1, 0],
            clip: [0, 0, 5, 8],
            wrap: true,
        });
        let mut all = Vec::new();
        for _ in 0..2 {
            pen.draw(
                GLYPH,
                FONT.len(),
                |i| FONT[i],
                |x, y, p| all.push((x, y, p)),
            )
            .unwrap();
        }
        assert_eq!(all[0], (0, 1, None));
        assert_eq!(all[8], (0, 4, None));
        assert_eq!(all.len(), 16);
    }
}
