#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Abort;

pub trait Host {
    fn clip(&mut self, rect: Rect) -> Result<(), Abort>;
    fn setup_font(&mut self) -> Result<(u8, u16), Abort>;
    fn bounds(&mut self, printed: u8) -> Result<(i32, u8), Abort>;
    fn color(&mut self, index: u8) -> Result<Option<u16>, Abort>;
    fn draw(&mut self, index: u8, x: i32, y: i32, color: u8) -> Result<(), Abort>;
    fn reset_clip(&mut self, rect: Rect) -> Result<(), Abort>;
}

/// Liefert den 8-Bit-Zeilenzähler der Anzeige. Die Sprachlayouts begrenzen ihn
/// auf sechs oder neun. Bei höheren Grenzen muss der Host ein erreichbares Ende liefern.
pub fn display(
    width: u16,
    height: u16,
    interface_width: i32,
    wide: bool,
    host: &mut impl Host,
) -> Result<u8, Abort> {
    let (start_x, end_x) = if wide {
        (0, 705)
    } else {
        // Die Division rundet vor der Umwandlung in UINT16 gegen null.
        let start = (i32::from(width).wrapping_sub(interface_width) / 2) as u16;
        let end = start.wrapping_add(interface_width.wrapping_sub(330) as u16);
        (start, end)
    };

    let top = i32::from(height) - 114;
    let start_x = i32::from(start_x);
    host.clip(Rect {
        left: start_x + 17,
        top,
        right: i32::from(end_x),
        bottom: top + 101,
    })?;

    let (mut index, spacing) = host.setup_font()?;
    let mut y = (i32::from(height) - 103) as i16;
    let mut printed = 0u8;

    loop {
        let (limit, end) = host.bounds(printed)?;
        if i32::from(printed) >= limit || index == end {
            break;
        }
        let Some(color) = host.color(index)? else {
            break;
        };
        host.draw(index, start_x + 20, i32::from(y), color as u8)?;
        y = y.wrapping_add(spacing as i16);
        index = index.wrapping_add(1);
        printed = printed.wrapping_add(1);
    }

    host.reset_clip(Rect {
        left: 0,
        top: 0,
        right: i32::from(width),
        bottom: i32::from(height),
    })?;
    Ok(printed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Call {
        Clip(Rect),
        Setup,
        Bounds(u8),
        Color(u8),
        Draw(u8, i32, i32, u8),
        Reset(Rect),
    }

    struct Mock {
        calls: Vec<Call>,
        rows: [Option<u16>; 256],
        start: u8,
        spacing: u16,
        bounds: (i32, u8),
        live_bounds: VecDeque<(i32, u8)>,
        fail: Option<Call>,
    }

    impl Mock {
        fn new(start: u8, end: u8, limit: i32) -> Self {
            Self {
                calls: Vec::new(),
                rows: [None; 256],
                start,
                spacing: 10,
                bounds: (limit, end),
                live_bounds: VecDeque::new(),
                fail: None,
            }
        }

        fn record(&mut self, call: Call) -> Result<(), Abort> {
            self.calls.push(call);
            if self.fail == Some(call) {
                Err(Abort)
            } else {
                Ok(())
            }
        }
    }

    impl Host for Mock {
        fn clip(&mut self, rect: Rect) -> Result<(), Abort> {
            self.record(Call::Clip(rect))
        }

        fn setup_font(&mut self) -> Result<(u8, u16), Abort> {
            self.record(Call::Setup)?;
            Ok((self.start, self.spacing))
        }

        fn bounds(&mut self, printed: u8) -> Result<(i32, u8), Abort> {
            self.record(Call::Bounds(printed))?;
            Ok(self.live_bounds.pop_front().unwrap_or(self.bounds))
        }

        fn color(&mut self, index: u8) -> Result<Option<u16>, Abort> {
            self.record(Call::Color(index))?;
            Ok(self.rows[usize::from(index)])
        }

        fn draw(&mut self, index: u8, x: i32, y: i32, color: u8) -> Result<(), Abort> {
            self.record(Call::Draw(index, x, y, color))
        }

        fn reset_clip(&mut self, rect: Rect) -> Result<(), Abort> {
            self.record(Call::Reset(rect))
        }
    }

    use Call::*;

    fn small_frame() -> Rect {
        Rect {
            left: 0,
            top: 0,
            right: 640,
            bottom: 100,
        }
    }

    #[test]
    fn leere_liste_und_nichtpositive_grenzen() {
        for (limit, end) in [(6, 7), (0, 8), (i32::MIN, 8)] {
            let mut host = Mock::new(7, end, limit);
            assert_eq!(display(640, 100, 640, false, &mut host), Ok(0));
            assert_eq!(
                host.calls,
                [
                    Clip(Rect {
                        left: 17,
                        top: -14,
                        right: 310,
                        bottom: 87
                    }),
                    Setup,
                    Bounds(0),
                    Reset(small_frame()),
                ]
            );
        }
    }

    #[test]
    fn erste_luecke_beendet_auch_eine_kurze_liste() {
        for has_first in [false, true] {
            let mut host = Mock::new(40, 49, 9);
            host.rows[40] = has_first.then_some(0x1234);
            host.rows[42] = Some(9);
            assert_eq!(
                display(640, 100, 640, false, &mut host),
                Ok(u8::from(has_first))
            );
            let tail = if has_first {
                vec![
                    Bounds(0),
                    Color(40),
                    Draw(40, 20, -3, 0x34),
                    Bounds(1),
                    Color(41),
                    Reset(small_frame()),
                ]
            } else {
                vec![Bounds(0), Color(40), Reset(small_frame())]
            };
            assert_eq!(&host.calls[2..], tail.as_slice());
        }
    }

    #[test]
    fn ringueberlauf_und_aktuelle_grenze_und_aktuelles_ende() {
        for last in [(2, 23), (9, 1)] {
            let mut host = Mock::new(255, 23, 9);
            host.rows[255] = Some(1);
            host.rows[0] = Some(2);
            host.rows[1] = Some(3);
            host.live_bounds = [(6, 0), (9, 23), last].into_iter().collect();

            assert_eq!(display(640, 100, 640, false, &mut host), Ok(2));
            assert_eq!(
                &host.calls[2..],
                &[
                    Bounds(0),
                    Color(255),
                    Draw(255, 20, -3, 1),
                    Bounds(1),
                    Color(0),
                    Draw(0, 20, 7, 2),
                    Bounds(2),
                    Reset(small_frame()),
                ]
            );
        }
    }

    #[test]
    fn ringende_nach_255_zeilen() {
        let mut host = Mock::new(1, 0, i32::MAX);
        host.rows.fill(Some(0xffff));
        assert_eq!(display(640, 100, 640, false, &mut host), Ok(255));
        let drawn: Vec<_> = host
            .calls
            .iter()
            .filter_map(|call| match *call {
                Draw(index, _, _, 255) => Some(index),
                _ => None,
            })
            .collect();
        assert!(drawn.into_iter().eq(1u8..=255));
        assert!(!host.calls.contains(&Color(0)));
        assert!(host.calls.ends_with(&[Bounds(255), Reset(small_frame())]));
    }

    #[test]
    fn zaehlerumlauf_bei_wanderndem_ende() {
        let mut host = Mock::new(0, 0, 256);
        host.rows.fill(Some(0xffff));
        host.live_bounds
            .extend(std::iter::repeat_n((256, 255), 255));
        host.live_bounds.push_back((256, 1));
        assert_eq!(display(640, 100, 640, false, &mut host), Ok(0));
        assert_eq!(
            host.calls.iter().filter(|c| matches!(c, Draw(..))).count(),
            256
        );
        assert!(host.calls.ends_with(&[Bounds(0), Reset(small_frame())]));
    }

    #[test]
    fn negative_ungerade_zentrierung_und_breite_randwerte() {
        for (width, interface, left, right, x) in [
            (639, 640, 17, 310, 20),
            (637, 640, 65_552, 309, 65_555),
            (u16::MAX, i32::MIN + 100_000, 48_320, 16_901, 48_323),
            (u16::MAX, i32::MAX - 100_000, 17_249, 47_973, 17_252),
        ] {
            let mut host = Mock::new(1, 2, 6);
            host.rows[1] = Some(0);
            assert_eq!(display(width, 100, interface, false, &mut host), Ok(1));
            assert_eq!(
                host.calls[0],
                Clip(Rect {
                    left,
                    top: -14,
                    right,
                    bottom: 87
                })
            );
            assert_eq!(host.calls[4], Draw(1, x, -3, 0));
        }
    }

    #[test]
    fn breitbild_hohe_aufloesung_und_variable_schrifthoehe() {
        for (spacing, next_y) in [(0, 32_767), (2, -32_767), (u16::MAX, 32_766)] {
            let mut host = Mock::new(3, 5, 9);
            host.spacing = spacing;
            host.rows[3] = Some(1);
            host.rows[4] = Some(2);
            assert_eq!(display(800, 32_870, 640, true, &mut host), Ok(2));
            assert_eq!(
                host.calls[0],
                Clip(Rect {
                    left: 17,
                    top: 32_756,
                    right: 705,
                    bottom: 32_857,
                })
            );
            assert_eq!(host.calls[4], Draw(3, 20, 32_767, 1));
            assert_eq!(host.calls[7], Draw(4, 20, next_y, 2));
            assert_eq!(
                host.calls.last(),
                Some(&Reset(Rect {
                    left: 0,
                    top: 0,
                    right: 800,
                    bottom: 32_870,
                }))
            );
        }
    }

    #[test]
    fn abbruch_ohne_rueckstellung_oder_weitere_zeile() {
        let mut host = Mock::new(1, 3, 9);
        host.rows[1] = Some(2);
        let failed = Draw(1, 20, -3, 2);
        host.fail = Some(failed);
        assert_eq!(display(640, 100, 640, false, &mut host), Err(Abort));
        assert_eq!(&host.calls[2..], &[Bounds(0), Color(1), failed]);
    }
}
