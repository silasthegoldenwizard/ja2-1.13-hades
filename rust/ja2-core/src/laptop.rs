pub mod archive;
pub mod availability;
pub mod catalog;
pub mod conference;
pub mod consent;
pub mod controls;
pub mod device;
pub mod document;
pub mod due;
pub mod employment;
pub mod envelope;
pub mod flow;
pub mod folio;
pub mod hiring;
pub mod inbox;
pub mod letter;
pub mod mail;
pub mod member;
pub mod navigation;
pub mod noise;
pub mod origin;
pub mod paint;
pub mod paper;
pub mod post;
pub mod reader;
pub mod roster;
pub mod shelf;
pub mod terms;
pub mod trim;
pub mod web;
pub mod wrap;

const EMPTY: i32 = -1;
const IGNORED: i32 = -2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bookmarks {
    ids: [i32; 20],
}

impl Bookmarks {
    pub const fn from_ids(ids: [i32; 20]) -> Self {
        Self { ids }
    }

    pub const fn initialized() -> Self {
        Self::from_ids([EMPTY; 20])
    }

    pub const fn ids(self) -> [i32; 20] {
        self.ids
    }

    fn prefix_position(&self, id: i32) -> Option<usize> {
        self.ids
            .iter()
            .take_while(|&&entry| entry != EMPTY)
            .position(|&entry| entry == id)
    }

    pub fn is_set(&self, id: i32) -> bool {
        self.prefix_position(id).is_some()
    }

    pub fn set(&mut self, id: i32) {
        if id == IGNORED {
            return;
        }
        for entry in &mut self.ids {
            if *entry == EMPTY {
                *entry = id;
                return;
            }
            if *entry == id {
                return;
            }
        }
    }

    pub fn remove_first_exact(&mut self, id: i32) -> bool {
        if let Some(entry) = self.ids.iter_mut().find(|entry| **entry == id) {
            *entry = EMPTY;
            true
        } else {
            false
        }
    }

    pub fn remove_from_prefix(&mut self, id: i32) {
        if id == IGNORED {
            return;
        }
        if let Some(index) = self.prefix_position(id) {
            self.ids.copy_within(index + 1.., index);
        }
    }
}

pub const NO_PROGRAM: i32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramQueue {
    ranks: [i32; 6],
}

impl ProgramQueue {
    pub const fn from_ranks(ranks: [i32; 6]) -> Self {
        Self { ranks }
    }

    pub const fn initialized() -> Self {
        Self::from_ranks([1; 6])
    }

    pub const fn ranks(self) -> [i32; 6] {
        self.ranks
    }

    pub fn open(&mut self, program: i32) {
        if !(0..NO_PROGRAM).contains(&program) {
            return;
        }
        for (index, rank) in (0..NO_PROGRAM).zip(&mut self.ranks) {
            *rank = if index == program {
                1
            } else {
                rank.wrapping_add(1)
            };
        }
    }

    pub fn last(self, states: Self) -> i32 {
        let mut best_program = NO_PROGRAM;
        let mut best_rank = NO_PROGRAM;
        for (index, (rank, state)) in (0..NO_PROGRAM).zip(self.ranks.into_iter().zip(states.ranks))
        {
            if state != 0 && rank < best_rank {
                best_program = index;
                best_rank = rank;
            }
        }
        best_program
    }
}

pub const NONE: u32 = 0;
pub const FINANCES: u32 = 1;
pub const PERSONNEL: u32 = 2;
pub const HISTORY: u32 = 3;
pub const FILES: u32 = 4;
pub const EMAIL: u32 = 7;
pub const WWW: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus {
    pub mode: u32,
    pub flag: u8,
}

pub const fn restore(program: i32, bookmark: u8) -> Focus {
    let mode = match program {
        0 => EMAIL,
        1 => WWW,
        2 => FILES,
        3 => PERSONNEL,
        4 => FINANCES,
        5 => HISTORY,
        _ => NONE,
    };
    let flag = if program == 1 { 1 } else { bookmark };
    Focus { mode, flag }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabDirection {
    Forward,
    Reverse,
}

pub const fn tab(mode: u32, direction: TabDirection, maximizing: bool, redraw: u8) -> Focus {
    if maximizing {
        return Focus { mode, flag: redraw };
    }
    let mode = match direction {
        TabDirection::Forward => match mode {
            FINANCES | NONE => EMAIL,
            PERSONNEL => FINANCES,
            HISTORY => PERSONNEL,
            EMAIL => WWW,
            FILES => HISTORY,
            _ => FILES,
        },
        TabDirection::Reverse => match mode {
            FINANCES => PERSONNEL,
            PERSONNEL => HISTORY,
            HISTORY => FILES,
            EMAIL | NONE => FINANCES,
            FILES => WWW,
            _ => EMAIL,
        },
    };
    Focus { mode, flag: 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookmarks_distinguish_prefix_from_exact_slots() {
        let original =
            Bookmarks::from_ids([4, -2, -1, 8, 4, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]);
        assert!(original.is_set(-2));
        assert!(!original.is_set(-1));
        assert!(!original.is_set(8));

        let mut list = original;
        list.set(-2);
        list.set(-1);
        list.set(4);
        list.remove_from_prefix(-2);
        list.remove_from_prefix(8);
        assert_eq!(list, original);
        list.set(8);
        assert_eq!(
            list.ids(),
            [4, -2, 8, 8, 4, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]
        );

        let mut exact = original;
        assert!(exact.remove_first_exact(-1));
        assert_eq!(exact, original);
        assert!(exact.remove_first_exact(8));
        assert!(!exact.remove_first_exact(99));
        assert_eq!(
            exact.ids(),
            [4, -2, -1, -1, 4, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9]
        );

        let mut shifted = original;
        shifted.remove_from_prefix(4);
        assert_eq!(
            shifted.ids(),
            [-2, -1, 8, 4, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 9]
        );
    }

    #[test]
    fn bookmarks_without_sentinel() {
        let mut list = Bookmarks::from_ids([3; 20]);
        list.set(9);
        list.remove_from_prefix(9);
        assert!(!list.remove_first_exact(-1));
        assert!(!list.is_set(9));
        assert!(list.is_set(3));
        assert_eq!(list.ids(), [3; 20]);

        let mut last =
            Bookmarks::from_ids([3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 9]);
        let original = last;
        last.remove_from_prefix(9);
        assert_eq!(last, original);
        assert_eq!(Bookmarks::initialized().ids(), [-1; 20]);
    }

    #[test]
    fn queue_open_wraps_and_ignores_invalid_programs() {
        let original = ProgramQueue::from_ranks([i32::MAX, -1, 6, 0, 1, i32::MIN]);
        let mut queue = original;
        queue.open(-1);
        queue.open(6);
        assert_eq!(queue, original);
        queue.open(2);
        assert_eq!(queue.ranks(), [i32::MIN, 0, 1, 1, 2, i32::MIN + 1]);
        assert_eq!(ProgramQueue::initialized().ranks(), [1; 6]);
    }

    #[test]
    fn queue_last_uses_signed_ranks_strict_threshold_and_first_tie() {
        let queue = ProgramQueue::from_ranks([-9, -2, -2, 5, 6, 7]);
        for (states, expected) in [
            ([0, -7, 2, 1, 1, 1], 1),
            ([0, 0, -1, 1, 1, 1], 2),
            ([0, 0, 0, 2, 1, 1], 3),
            ([0, 0, 0, 0, 1, 1], 6),
            ([0; 6], 6),
        ] {
            assert_eq!(queue.last(ProgramQueue::from_ranks(states)), expected);
        }
    }

    #[test]
    fn focus_mappings() {
        for (program, mode, flag) in [
            (-1, 0, 255),
            (0, 7, 255),
            (1, 10, 1),
            (2, 4, 255),
            (3, 2, 255),
            (4, 1, 255),
            (5, 3, 255),
            (6, 0, 255),
        ] {
            assert_eq!(restore(program, 255), Focus { mode, flag });
        }
        for (input, forward, reverse) in [
            (0, 7, 1),
            (1, 7, 2),
            (2, 1, 3),
            (3, 2, 4),
            (4, 3, 10),
            (7, 10, 1),
            (10, 4, 7),
            (99, 4, 7),
        ] {
            for (direction, mode) in [
                (TabDirection::Forward, forward),
                (TabDirection::Reverse, reverse),
            ] {
                assert_eq!(tab(input, direction, false, 255), Focus { mode, flag: 1 });
                assert_eq!(
                    tab(input, direction, true, 255),
                    Focus {
                        mode: input,
                        flag: 255
                    }
                );
            }
        }
    }
}
