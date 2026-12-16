pub const PAGE_SIZE: usize = 18;
pub const EMPTY_ID: i32 = -1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AddError {
    IndexOutOfRange,
    ReserveFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Step {
    Clamp,
    Next,
    Previous,
    Stay,
}

#[derive(Default)]
pub struct Inbox {
    pages: Vec<[i32; PAGE_SIZE]>,
}

impl Inbox {
    pub const fn new() -> Self {
        Self { pages: Vec::new() }
    }

    pub fn clear(&mut self) {
        self.pages = Vec::new();
    }

    pub fn last_index(&self) -> Option<i32> {
        self.pages
            .len()
            .checked_sub(1)
            .and_then(|index| i32::try_from(index).ok())
    }

    pub fn add(&mut self, id: i32) -> Result<i32, AddError> {
        let last = self.last_index();
        let slot = self
            .pages
            .last_mut()
            .and_then(|page| page.iter_mut().find(|slot| **slot == EMPTY_ID));

        if let (Some(index), Some(slot)) = (last, slot) {
            *slot = id;
            return Ok(index);
        }

        let index = i32::try_from(self.pages.len()).map_err(|_| AddError::IndexOutOfRange)?;
        self.pages
            .try_reserve(1)
            .map_err(|_| AddError::ReserveFailed)?;
        let mut page = [EMPTY_ID; PAGE_SIZE];
        page[0] = id;
        self.pages.push(page);
        Ok(index)
    }

    pub fn page(&self, current: i32, hit: bool) -> Option<(i32, [i32; PAGE_SIZE])> {
        let last = self.last_index()?;
        let index = if (0..=last).contains(&current) {
            current
        } else if hit {
            last
        } else {
            0
        };
        let offset = usize::try_from(index).ok()?;
        self.pages.get(offset).map(|page| (index, *page))
    }

    pub fn step(&self, current: i32, op: Step) -> i32 {
        let last = self.last_index().unwrap_or(-1);
        match op {
            Step::Clamp => current.min(last),
            Step::Next if current < last => current + 1,
            Step::Previous if current > 0 => current - 1,
            _ => current,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Inbox, Step, EMPTY_ID, PAGE_SIZE};

    #[test]
    fn add_fills_only_the_last_page_and_sentinel_never_consumes_a_slot() {
        let mut inbox = Inbox::new();
        let empty = [EMPTY_ID; PAGE_SIZE];

        assert_eq!(inbox.last_index(), None);
        assert_eq!(inbox.page(0, false), None);
        assert_eq!(inbox.page(i32::MAX, true), None);
        assert_eq!(inbox.add(EMPTY_ID), Ok(0));
        assert_eq!(inbox.add(EMPTY_ID), Ok(0));
        assert_eq!(inbox.page(0, false), Some((0, empty)));

        for id in [i32::MIN, -2, i32::MAX, -2] {
            assert_eq!(inbox.add(id), Ok(0));
        }
        assert_eq!(inbox.add(EMPTY_ID), Ok(0));
        for id in 0..14 {
            assert_eq!(inbox.add(id), Ok(0));
        }
        let first = [
            i32::MIN,
            -2,
            i32::MAX,
            -2,
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
        ];
        assert_eq!(inbox.page(0, true), Some((0, first)));

        assert_eq!(inbox.add(EMPTY_ID), Ok(1));
        assert_eq!(inbox.add(EMPTY_ID), Ok(1));
        assert_eq!(inbox.page(1, false), Some((1, empty)));
        for id in 20..38 {
            assert_eq!(inbox.add(id), Ok(1));
        }
        assert_eq!(inbox.add(99), Ok(2));

        let second = [
            20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37,
        ];
        let mut third = empty;
        third[0] = 99;
        assert_eq!(inbox.last_index(), Some(2));
        assert_eq!(inbox.page(0, true), Some((0, first)));
        assert_eq!(inbox.page(1, false), Some((1, second)));
        assert_eq!(inbox.page(1, true), Some((1, second)));
        assert_eq!(inbox.page(2, false), Some((2, third)));
        for stale in [i32::MIN, -1, 3, i32::MAX] {
            assert_eq!(inbox.page(stale, false), Some((0, first)));
            assert_eq!(inbox.page(stale, true), Some((2, third)));
        }
    }

    #[test]
    fn step_handles_empty_stale_and_extreme_indices_without_mutation() {
        let mut inbox = Inbox::new();
        assert_eq!(inbox.step(i32::MAX, Step::Clamp), -1);
        assert_eq!(inbox.step(i32::MIN, Step::Clamp), i32::MIN);
        assert_eq!(inbox.step(-2, Step::Next), -1);
        assert_eq!(inbox.step(-1, Step::Next), -1);
        assert_eq!(inbox.step(1, Step::Previous), 0);
        assert_eq!(inbox.step(i32::MIN, Step::Previous), i32::MIN);

        for id in 0..37 {
            assert_eq!(inbox.add(id), Ok(id / 18));
        }
        let cases = [
            (i32::MIN, i32::MIN, i32::MIN + 1, i32::MIN),
            (-1, -1, 0, -1),
            (0, 0, 1, 0),
            (1, 1, 2, 0),
            (2, 2, 2, 1),
            (3, 2, 3, 2),
            (i32::MAX, 2, i32::MAX, i32::MAX - 1),
        ];
        for (current, clamp, next, previous) in cases {
            assert_eq!(inbox.step(current, Step::Clamp), clamp);
            assert_eq!(inbox.step(current, Step::Next), next);
            assert_eq!(inbox.step(current, Step::Previous), previous);
            assert_eq!(inbox.step(current, Step::Stay), current);
        }
        assert_eq!(inbox.last_index(), Some(2));
        let mut last = [EMPTY_ID; PAGE_SIZE];
        last[0] = 36;
        assert_eq!(inbox.page(2, false), Some((2, last)));
    }

    #[test]
    fn clear_releases_capacity_and_snapshots_survive_reuse() {
        let mut inbox = Inbox::new();
        for id in 0..19 {
            assert_eq!(inbox.add(id), Ok(id / 18));
        }
        let snapshot = inbox.page(1, false);
        inbox.clear();
        assert_eq!(inbox.pages.capacity(), 0);
        assert_eq!(inbox.last_index(), None);
        assert_eq!(inbox.page(1, true), None);
        inbox.clear();
        assert_eq!(inbox.pages.capacity(), 0);
        assert_eq!(inbox.add(-7), Ok(0));

        let mut expected = [EMPTY_ID; PAGE_SIZE];
        expected[0] = -7;
        assert_eq!(inbox.page(1, true), Some((0, expected)));
        expected[0] = 18;
        assert_eq!(snapshot, Some((1, expected)));
    }
}
