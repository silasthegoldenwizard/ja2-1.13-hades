#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Book {
    History,
    Finance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub offset: u32,
    pub write_offset: u32,
    pub last_index: u32,
    pub allowed: bool,
}

impl Book {
    pub fn count(self, size: i32) -> u32 {
        match self {
            Self::History => ((size as u64) / 12) as u32,
            Self::Finance => ((size.wrapping_sub(1) as u64) / 14) as u32,
        }
    }

    pub fn last(self, count: u32) -> u32 {
        match self {
            Self::History => count / 22,
            Self::Finance => count.wrapping_sub(1) / 17,
        }
    }

    pub fn page(self, size: u32, page: u32) -> Page {
        let index = page.wrapping_sub(1);
        match self {
            Self::History => {
                let last_index = size.wrapping_sub(1) / (22 * 12);
                let offset = (u64::from(index.wrapping_mul(22)) * 12) as u32;
                Page {
                    offset,
                    write_offset: offset.wrapping_add(4),
                    last_index,
                    allowed: page <= last_index + 1,
                }
            }
            Self::Finance => {
                let wide_last = u64::from(size).wrapping_sub(4).wrapping_sub(1) / (17 * 14);
                let offset = (4 + u64::from(index.wrapping_mul(17)) * 14) as u32;
                Page {
                    offset,
                    write_offset: offset,
                    last_index: wide_last as u32,
                    allowed: u64::from(page) <= wide_last + 1,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Book::{Finance, History};

    #[test]
    fn counts_and_indicators() {
        assert_eq!([11, 12, 13].map(|n| History.count(n)), [0, 1, 1]);
        assert_eq!([14, 15, 16].map(|n| Finance.count(n)), [0, 1, 1]);
        assert_eq!([21, 22, 23].map(|n| History.last(n)), [0, 1, 1]);
        assert_eq!([17, 18, 19].map(|n| Finance.last(n)), [0, 1, 1]);
        assert_eq!(History.last(0), 0);
        assert_eq!(Finance.last(0), 252_645_135);
        assert_eq!(History.count(i32::MIN), 1_252_698_794);
        assert_eq!(Finance.count(0), 1_227_133_513);
        assert_eq!(Finance.count(-2), 1_227_133_512);
        assert_eq!(Finance.count(i32::MIN), 153_391_689);
    }

    #[test]
    fn page_boundaries_and_wrapping() {
        for (book, sizes) in [(History, [263, 264, 265]), (Finance, [241, 242, 243])] {
            assert_eq!(
                sizes.map(|size| {
                    let p = book.page(size, 2);
                    (p.last_index, p.allowed)
                }),
                [(0, false), (0, false), (1, true)]
            );
        }

        let h = History.page(0, 0);
        assert_eq!((h.offset, h.write_offset), (4_294_967_032, 4_294_967_036));
        assert_eq!(h.last_index, 16_268_815);
        assert!(h.allowed);

        for size in 0..=4 {
            let f = Finance.page(size, u32::MAX);
            assert_eq!((f.offset, f.write_offset), (4_294_966_824, 4_294_966_824));
            assert_eq!(f.last_index, 324_829_459);
            assert!(f.allowed);
        }
        assert!(!Finance.page(5, u32::MAX).allowed);
        assert_eq!(Finance.page(5, 1).offset, 4);

        let h = History.page(u32::MAX, u32::MAX);
        assert_eq!((h.offset, h.write_offset), (4_294_966_768, 4_294_966_772));
        assert!(!h.allowed);
    }
}
