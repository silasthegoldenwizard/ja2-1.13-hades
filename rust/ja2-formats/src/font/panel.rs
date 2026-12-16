//! Native fast-help placement, border order and conditional restoration.

pub fn place(
    screen: [u32; 2],
    anchor: [i32; 2],
    text: [i64; 2],
    extra: [i32; 2],
) -> Option<[i32; 4]> {
    if screen.iter().any(|&v| !(12..=65535).contains(&v)) || extra.iter().any(|&v| v < 0) {
        return None;
    }
    let [screen_w, screen_h] = screen.map(i64::from);
    let [x, y] = anchor.map(i64::from);
    let [pad_x, pad_y] = extra.map(i64::from);
    let width = text[0].saturating_add(pad_x).clamp(4, screen_w);
    let height = text[1].saturating_add(pad_y).clamp(4, screen_h);
    let mut left = (x + pad_x).max(0);
    if left + width >= screen_w {
        left = (screen_w - width - 4).max(0);
    }
    let mut top = (y - height).max(0);
    if top + height >= screen_h {
        top = (screen_h - height - 10).max(0);
    }
    Some([left as i32, top as i32, width as i32, height as i32])
}

pub fn frame(
    pixels: &mut [u16],
    width: usize,
    height: usize,
    shades: &[u16],
    dark: u16,
    light: u16,
) -> bool {
    if width < 4
        || height < 4
        || width.checked_mul(height) != Some(pixels.len())
        || shades.len() != 65536
    {
        return false;
    }
    // Draw the inset dark rectangle first. The lighter border overwrites
    // both crossings, then the interior receives two shade lookups.
    for (offset, color) in [(1, dark), (0, light)] {
        let right = width - 2 + offset;
        let bottom = height - 2 + offset;
        for x in offset..=right {
            pixels[offset * width + x] = color;
            pixels[bottom * width + x] = color;
        }
        for y in offset..=bottom {
            pixels[y * width + offset] = color;
            pixels[y * width + right] = color;
        }
    }
    for y in 2..height - 2 {
        for x in 2..width - 2 {
            let p = &mut pixels[y * width + x];
            *p = shades[usize::from(shades[usize::from(*p)])];
        }
    }
    true
}

pub fn restore(
    before: &[u16],
    drawn: &[u16],
    width: usize,
    pitch: usize,
    mut read: impl FnMut(usize) -> u16,
    mut write: impl FnMut(usize, u16),
) -> bool {
    if width == 0 || before.is_empty() || before.len() != drawn.len() || before.len() % width != 0 {
        return false;
    }
    let Some(row) = width.checked_mul(2) else {
        return false;
    };
    let height = before.len() / width;
    if pitch < row
        || (height - 1)
            .checked_mul(pitch)
            .and_then(|v| v.checked_add(row))
            .is_none()
    {
        return false;
    }
    for (y, (old, visible)) in before
        .chunks_exact(width)
        .zip(drawn.chunks_exact(width))
        .enumerate()
    {
        for (x, (&prior, &painted)) in old.iter().zip(visible).enumerate() {
            let offset = y * pitch + x * 2;
            if read(offset) == painted {
                write(offset, prior);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_edges_trigger_inset() {
        assert_eq!(
            place([64, 48], [38, 48], [6, 8], [10, 8]),
            Some([44, 22, 16, 16])
        );
        assert_eq!(
            place([64, 48], [37, 47], [6, 8], [10, 8]),
            Some([47, 31, 16, 16])
        );
        assert_eq!(
            place([64, 48], [-2, 1], [i64::MAX; 2], [10, 8]),
            Some([0, 0, 64, 48])
        );
        assert!(place([11, 48], [0, 0], [1, 1], [10, 8]).is_none());
    }
    #[test]
    fn border_crossings_interior_and_untouched_corners() {
        let shades: Vec<_> = (0..=u16::MAX).map(|p| p / 2).collect();
        let mut pixels = [40; 25];
        assert!(!frame(&mut pixels, 5, 4, &shades, 1, 2));
        assert_eq!(pixels, [40; 25]);
        assert!(frame(&mut pixels, 5, 5, &shades, 1, 2));
        assert_eq!(
            pixels,
            [2, 2, 2, 2, 40, 2, 1, 1, 2, 1, 2, 1, 10, 2, 1, 2, 2, 2, 2, 1, 40, 1, 1, 1, 1]
        );
    }
    #[test]
    fn only_unchanged_pixels_are_restored() {
        let mut writes = Vec::new();
        assert!(restore(
            &[1, 2, 3, 4],
            &[7, 8, 9, 10],
            2,
            5,
            |i| if i == 0 { 7 } else { 10 },
            |i, v| writes.push((i, v))
        ));
        assert_eq!(writes, [(0, 1), (7, 4)]);
        assert!(!restore(
            &[1, 2],
            &[3, 4],
            1,
            usize::MAX,
            |_| panic!(),
            |_, _| panic!()
        ));
    }
}
