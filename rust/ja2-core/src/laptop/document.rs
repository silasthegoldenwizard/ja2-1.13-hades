pub const BLOCK_LEN: usize = 256;

pub struct ReadBlock {
    pub units: [i32; BLOCK_LEN],
    pub len: u32,
    pub more: u32,
}

#[derive(Default)]
pub struct Document {
    rows: Vec<Vec<i32>>,
    pending: Vec<i32>,
}

impl Document {
    pub const fn new() -> Self {
        Self {
            rows: Vec::new(),
            pending: Vec::new(),
        }
    }

    pub fn add(&mut self, units: &[i32], more: bool) -> u32 {
        if units.len() > BLOCK_LEN || (more && units.len() != BLOCK_LEN) || units.contains(&0) {
            return 0;
        }

        let Some(handle) = u32::try_from(self.rows.len())
            .ok()
            .and_then(|count| count.checked_add(1))
        else {
            return 0;
        };

        if (!more && self.rows.try_reserve(1).is_err())
            || self.pending.try_reserve(units.len()).is_err()
        {
            return 0;
        }

        self.pending.extend_from_slice(units);
        if !more {
            self.rows.push(std::mem::take(&mut self.pending));
        }
        handle
    }

    pub fn read(&self, handle: u32, offset: u64) -> Option<ReadBlock> {
        if offset % BLOCK_LEN as u64 != 0 {
            return None;
        }

        let index = usize::try_from(handle.checked_sub(1)?).ok()?;
        let start = usize::try_from(offset).ok()?;
        let rest = self.rows.get(index)?.get(start..)?;
        if rest.is_empty() && start != 0 {
            return None;
        }

        let len = rest.len().min(BLOCK_LEN);
        let mut units = [0; BLOCK_LEN];
        units[..len].copy_from_slice(&rest[..len]);
        Some(ReadBlock {
            units,
            len: len as u32,
            more: u32::from(rest.len() > BLOCK_LEN),
        })
    }

    pub fn clear(&mut self) -> u32 {
        let count = self.rows.len() as u32;
        *self = Self::new();
        count
    }

    pub fn head(&self) -> u32 {
        u32::from(!self.rows.is_empty())
    }

    pub fn next(&self, handle: u32) -> u32 {
        if handle != 0 && usize::try_from(handle).is_ok_and(|n| n < self.rows.len()) {
            handle + 1
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, BLOCK_LEN};

    #[test]
    fn row_lengths_and_block_boundaries() {
        for len in [0, 1, 255, 256, 257, 512, 6501] {
            let mut doc = Document::new();
            let row: Vec<_> = [i32::MIN, -1, 0x11_0000, i32::MAX]
                .into_iter()
                .cycle()
                .take(len)
                .collect();

            if row.is_empty() {
                assert_eq!(doc.add(&[], false), 1);
                let block = doc.read(1, 0).unwrap();
                assert_eq!((block.len, block.more), (0, 0));
                assert_eq!(block.units, [0; BLOCK_LEN]);
            }

            for (i, chunk) in row.chunks(BLOCK_LEN).enumerate() {
                assert_eq!(doc.add(chunk, (i + 1) * BLOCK_LEN < len), 1);
            }
            for (i, chunk) in row.chunks(BLOCK_LEN).enumerate() {
                let block = doc.read(1, (i * BLOCK_LEN) as u64).unwrap();
                assert_eq!(block.len as usize, chunk.len());
                assert_eq!(block.more, u32::from((i + 1) * BLOCK_LEN < len));
                assert_eq!(&block.units[..chunk.len()], chunk);
                assert!(block.units[chunk.len()..].iter().all(|&word| word == 0));
            }

            assert_eq!(doc.head(), 1);
            assert_eq!(doc.next(1), 0);
        }
    }

    #[test]
    fn invalid_blocks_do_not_modify_either_row() {
        let mut doc = Document::new();
        assert_eq!(doc.add(&[9], false), 1);
        assert_eq!(doc.add(&[-2; BLOCK_LEN], true), 2);
        assert_eq!(doc.add(&[3; BLOCK_LEN + 1], false), 0);
        assert_eq!(doc.add(&[3], true), 0);
        assert_eq!(doc.add(&[4, 0], false), 0);

        let mut invalid = [5; BLOCK_LEN];
        invalid[BLOCK_LEN - 1] = 0;
        assert_eq!(doc.add(&invalid, true), 0);
        assert_eq!(doc.next(1), 0);
        assert!(doc.read(2, 0).is_none());

        assert_eq!(doc.add(&[6], false), 2);
        assert_eq!(doc.read(1, 0).unwrap().units[0], 9);
        assert_eq!(doc.read(2, 0).unwrap().units, [-2; BLOCK_LEN]);
        let tail = doc.read(2, 256).unwrap();
        assert_eq!((tail.len, tail.more, tail.units[0]), (1, 0, 6));
    }

    #[test]
    fn missing_offsets_and_late_partial_row() {
        let mut doc = Document::new();
        assert_eq!(doc.head(), 0);
        assert_eq!(doc.add(&[1; BLOCK_LEN], false), 1);
        assert_eq!(doc.add(&[2; BLOCK_LEN], true), 2);
        for (handle, offset) in [
            (0, 0),
            (2, 0),
            (u32::MAX, 0),
            (1, 1),
            (1, 256),
            (1, 512),
            (1, u64::MAX - 255),
        ] {
            assert!(doc.read(handle, offset).is_none());
        }
        assert_eq!(doc.next(0), 0);
        assert_eq!(doc.next(2), 0);
        assert_eq!(doc.add(&[], false), 2);
        assert_eq!(doc.next(1), 2);
        assert_eq!(doc.read(2, 0).unwrap().more, 0);
        assert!(doc.read(2, 256).is_none());
    }

    #[test]
    fn duplicates_and_copied_data() {
        let mut doc = Document::new();
        let mut input = [-8];
        assert_eq!(doc.add(&input, false), 1);
        assert_eq!(doc.add(&input, false), 2);
        input[0] = 7;

        assert_eq!(doc.next(1), 2);
        let mut copy = doc.read(1, 0).unwrap();
        copy.units[0] = input[0];
        assert_eq!(doc.read(1, 0).unwrap().units[0], -8);
        assert_eq!(doc.read(2, 0).unwrap().units[0], -8);
        assert_eq!(doc.clear(), 2);
        assert_eq!(copy.units[0], 7);
    }

    #[test]
    fn clear_discards_pending_and_restarts_handles() {
        let mut doc = Document::new();
        assert_eq!(doc.add(&[], false), 1);
        assert_eq!(doc.add(&[1; BLOCK_LEN], true), 2);
        assert_eq!(doc.clear(), 1);
        assert_eq!(doc.head(), 0);
        assert!(doc.read(1, 0).is_none());

        assert_eq!(doc.add(&[2; BLOCK_LEN], true), 1);
        assert_eq!(doc.clear(), 0);
        assert_eq!(doc.add(&[], false), 1);
        assert_eq!(doc.read(1, 0).unwrap().len, 0);
        assert!(doc.read(1, 256).is_none());
    }
}
