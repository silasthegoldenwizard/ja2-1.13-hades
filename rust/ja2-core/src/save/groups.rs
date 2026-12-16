use core::num::NonZeroU8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GroupIds {
    words: [u32; 8],
}

impl GroupIds {
    pub const fn from_words(words: [u32; 8]) -> Self {
        Self { words }
    }

    pub const fn into_words(self) -> [u32; 8] {
        self.words
    }

    fn free_words(&self) -> impl Iterator<Item = u32> + '_ {
        self.words
            .iter()
            .enumerate()
            .map(|(index, &word)| !(word | u32::from(index == 0)))
    }

    pub fn has_capacity(&self, required: u16) -> bool {
        self.free_words()
            .map(|word| word.count_ones() as u16)
            .sum::<u16>()
            >= required
    }

    pub fn allocate(&mut self) -> Option<NonZeroU8> {
        let (index, word) = self.free_words().enumerate().find(|&(_, word)| word != 0)?;
        let id = NonZeroU8::new((index * 32 + word.trailing_zeros() as usize) as u8)?;
        self.mark(id.get(), true);
        Some(id)
    }

    pub fn mark(&mut self, id: u8, present: bool) {
        let id = usize::from(id);
        let word = &mut self.words[id / 32];
        let bit = 1 << (id % 32);
        if present {
            *word |= bit;
        } else {
            *word &= !bit;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GroupIds;

    fn contains(words: &[u32; 8], id: u8) -> bool {
        let id = usize::from(id);
        (words[id / 32] >> (id % 32)) & 1 != 0
    }

    #[test]
    fn each_only_free_slot() {
        for id in 1..=u8::MAX {
            let mut words = [u32::MAX; 8];
            words[usize::from(id / 32)] ^= 1 << (id % 32);
            let mut ids = GroupIds::from_words(words);
            assert!(ids.has_capacity(1));
            assert!(!ids.has_capacity(2));
            assert_eq!(ids.allocate().map(|id| id.get()), Some(id));
            assert_eq!(ids.into_words(), [u32::MAX; 8]);
        }
    }

    #[test]
    fn every_mark_changes_only_its_bit() {
        for id in 0..=u8::MAX {
            for present in [false, true] {
                let words = [if present { 0 } else { u32::MAX }; 8];
                let mut ids = GroupIds::from_words(words);
                ids.mark(id, present);
                let marked = ids.into_words();
                for other in 0..=u8::MAX {
                    let expected = if other == id { present } else { !present };
                    assert_eq!(contains(&marked, other), expected);
                }
                ids.mark(id, present);
                assert_eq!(ids.into_words(), marked);
            }
        }
    }

    #[test]
    fn sequential_allocation_preserves_reserved_bit_and_exhausts() {
        for reserved in [0, 1] {
            let mut words = [0; 8];
            words[0] = reserved;
            let mut ids = GroupIds::from_words(words);
            assert!(!ids.has_capacity(256));
            for id in 1..=u8::MAX {
                let remaining = 256 - u16::from(id);
                assert!(ids.has_capacity(remaining));
                assert!(!ids.has_capacity(remaining + 1));
                assert_eq!(ids.allocate().map(|id| id.get()), Some(id));
                assert_eq!(ids.into_words()[0] & 1, reserved);
            }
            let full = ids.into_words();
            assert!(ids.has_capacity(0));
            assert!(!ids.has_capacity(1));
            assert_eq!(ids.allocate(), None);
            assert_eq!(ids.into_words(), full);
        }
    }

    #[test]
    fn deterministic_masks_match_oracle() {
        let mut state = 0x9e37_79b9_u32;
        for _ in 0..256 {
            let words = core::array::from_fn(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state
            });
            let mut free = (1..=u8::MAX).filter(|&id| !contains(&words, id));
            let first = free.next();
            let count = free.count() as u16 + u16::from(first.is_some());
            let mut ids = GroupIds::from_words(words);
            for required in 0..=256 {
                assert_eq!(ids.has_capacity(required), required <= count);
            }
            assert_eq!(ids.allocate().map(|id| id.get()), first);
            let allocated = ids.into_words();
            for id in 0..=u8::MAX {
                assert_eq!(
                    contains(&allocated, id),
                    contains(&words, id) || first == Some(id)
                );
            }
        }
    }
}
