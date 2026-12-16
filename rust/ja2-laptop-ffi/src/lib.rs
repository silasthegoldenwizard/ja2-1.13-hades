#![deny(unsafe_op_in_unsafe_fn)]

mod archive;
mod availability;
mod catalog;
mod conference;
mod consent;
mod controls;
mod device;
mod document;
mod due;
mod employment;
mod envelope;
mod flow;
mod folio;
mod hiring;
mod inbox;
mod letter;
mod mail;
mod member;
mod navigation;
mod noise;
mod origin;
mod paint;
mod paper;
mod post;
mod reader;
mod roster;
mod shelf;
mod terms;
mod trim;
mod web;
mod wrap;

use ja2_core::laptop::{self, Bookmarks, Focus, ProgramQueue, TabDirection};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2LaptopBookmarks {
    pub ids: [i32; 20],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2LaptopEdit {
    pub list: Ja2LaptopBookmarks,
    pub found: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2LaptopQueue {
    pub ranks: [i32; 6],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ja2LaptopFocus {
    pub mode: u32,
    pub flag: u32,
}

impl From<Focus> for Ja2LaptopFocus {
    fn from(focus: Focus) -> Self {
        Self {
            mode: focus.mode,
            flag: u32::from(focus.flag),
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_bookmarks(
    mode: u8,
    list: Ja2LaptopBookmarks,
    id: i32,
) -> Ja2LaptopEdit {
    let mut bookmarks = Bookmarks::from_ids(list.ids);
    let found = match mode {
        0 => {
            bookmarks = Bookmarks::initialized();
            false
        }
        1 => {
            bookmarks.set(id);
            false
        }
        2 => bookmarks.is_set(id),
        3 => bookmarks.remove_first_exact(id),
        4 => {
            bookmarks.remove_from_prefix(id);
            false
        }
        _ => false,
    };
    Ja2LaptopEdit {
        list: Ja2LaptopBookmarks {
            ids: bookmarks.ids(),
        },
        found: u32::from(found),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_queue_init() -> Ja2LaptopQueue {
    Ja2LaptopQueue {
        ranks: ProgramQueue::initialized().ranks(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_queue_open(queue: Ja2LaptopQueue, program: i32) -> Ja2LaptopQueue {
    let mut queue = ProgramQueue::from_ranks(queue.ranks);
    queue.open(program);
    Ja2LaptopQueue {
        ranks: queue.ranks(),
    }
}

#[no_mangle]
pub extern "C" fn ja2_laptop_queue_last(queue: Ja2LaptopQueue, states: Ja2LaptopQueue) -> i32 {
    ProgramQueue::from_ranks(queue.ranks).last(ProgramQueue::from_ranks(states.ranks))
}

#[no_mangle]
pub extern "C" fn ja2_laptop_restore(program: i32, bookmark: u8) -> Ja2LaptopFocus {
    laptop::restore(program, bookmark).into()
}

#[no_mangle]
pub extern "C" fn ja2_laptop_tab(
    mode: u32,
    reverse: u8,
    maximizing: u8,
    redraw: u8,
) -> Ja2LaptopFocus {
    let direction = if reverse == 0 {
        TabDirection::Forward
    } else {
        TabDirection::Reverse
    };
    laptop::tab(mode, direction, maximizing == 1, redraw).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, offset_of, size_of};

    const _: extern "C" fn(u8, Ja2LaptopBookmarks, i32) -> Ja2LaptopEdit = ja2_laptop_bookmarks;
    const _: extern "C" fn() -> Ja2LaptopQueue = ja2_laptop_queue_init;
    const _: extern "C" fn(Ja2LaptopQueue, i32) -> Ja2LaptopQueue = ja2_laptop_queue_open;
    const _: extern "C" fn(Ja2LaptopQueue, Ja2LaptopQueue) -> i32 = ja2_laptop_queue_last;
    const _: extern "C" fn(i32, u8) -> Ja2LaptopFocus = ja2_laptop_restore;
    const _: extern "C" fn(u32, u8, u8, u8) -> Ja2LaptopFocus = ja2_laptop_tab;

    #[test]
    fn c_layout() {
        assert_eq!(size_of::<Ja2LaptopBookmarks>(), 80);
        assert_eq!(size_of::<Ja2LaptopEdit>(), 84);
        assert_eq!(size_of::<Ja2LaptopQueue>(), 24);
        assert_eq!(size_of::<Ja2LaptopFocus>(), 8);
        assert_eq!(align_of::<Ja2LaptopBookmarks>(), align_of::<i32>());
        assert_eq!(
            align_of::<Ja2LaptopEdit>(),
            align_of::<i32>().max(align_of::<u32>())
        );
        assert_eq!(align_of::<Ja2LaptopQueue>(), align_of::<i32>());
        assert_eq!(align_of::<Ja2LaptopFocus>(), align_of::<u32>());
        assert_eq!(offset_of!(Ja2LaptopBookmarks, ids), 0);
        assert_eq!(offset_of!(Ja2LaptopEdit, list), 0);
        assert_eq!(offset_of!(Ja2LaptopEdit, found), 80);
        assert_eq!(offset_of!(Ja2LaptopQueue, ranks), 0);
        assert_eq!(offset_of!(Ja2LaptopFocus, mode), 0);
        assert_eq!(offset_of!(Ja2LaptopFocus, flag), 4);
    }

    #[test]
    fn bookmark_tags_and_stale_tail() {
        let list = Ja2LaptopBookmarks {
            ids: [1, -2, -1, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9],
        };
        assert_eq!(
            ja2_laptop_bookmarks(0, list, 5),
            Ja2LaptopEdit {
                list: Ja2LaptopBookmarks { ids: [-1; 20] },
                found: 0
            }
        );
        for (mode, id, found) in [(2, 5, 0), (2, -2, 1), (3, -1, 1), (4, 5, 0), (255, 1, 0)] {
            assert_eq!(
                ja2_laptop_bookmarks(mode, list, id),
                Ja2LaptopEdit { list, found }
            );
        }

        let mut inserted = list;
        inserted.ids[2] = 5;
        assert_eq!(
            ja2_laptop_bookmarks(1, list, 5),
            Ja2LaptopEdit {
                list: inserted,
                found: 0
            }
        );
        let mut removed = list;
        removed.ids[3] = -1;
        assert_eq!(
            ja2_laptop_bookmarks(3, list, 5),
            Ja2LaptopEdit {
                list: removed,
                found: 1
            }
        );
        assert_eq!(
            ja2_laptop_bookmarks(4, list, 1),
            Ja2LaptopEdit {
                list: Ja2LaptopBookmarks {
                    ids: [-2, -1, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 9],
                },
                found: 0,
            }
        );
    }

    #[test]
    fn queue_adapters() {
        assert_eq!(ja2_laptop_queue_init().ranks, [1; 6]);
        let queue = Ja2LaptopQueue {
            ranks: [i32::MAX, -2, -2, 5, 6, 7],
        };
        assert_eq!(ja2_laptop_queue_open(queue, i32::MIN), queue);
        assert_eq!(ja2_laptop_queue_open(queue, 6), queue);
        assert_eq!(
            ja2_laptop_queue_open(queue, 5).ranks,
            [i32::MIN, -1, -1, 6, 7, 1]
        );
        assert_eq!(
            ja2_laptop_queue_last(
                queue,
                Ja2LaptopQueue {
                    ranks: [1, -1, 2, 0, 1, 1]
                }
            ),
            1
        );
        assert_eq!(
            ja2_laptop_queue_last(
                queue,
                Ja2LaptopQueue {
                    ranks: [1, 0, 0, 0, 1, 1]
                }
            ),
            6
        );
    }

    #[test]
    fn focus_tag_and_flag_widths() {
        assert_eq!(
            ja2_laptop_restore(1, 255),
            Ja2LaptopFocus { mode: 10, flag: 1 }
        );
        assert_eq!(
            ja2_laptop_restore(6, 255),
            Ja2LaptopFocus { mode: 0, flag: 255 }
        );
        assert_eq!(
            ja2_laptop_tab(u32::MAX, 2, 1, 255),
            Ja2LaptopFocus {
                mode: u32::MAX,
                flag: 255
            }
        );
        assert_eq!(
            ja2_laptop_tab(10, 0, 2, 255),
            Ja2LaptopFocus { mode: 4, flag: 1 }
        );
        assert_eq!(
            ja2_laptop_tab(10, 2, 2, 255),
            Ja2LaptopFocus { mode: 7, flag: 1 }
        );
    }
}
