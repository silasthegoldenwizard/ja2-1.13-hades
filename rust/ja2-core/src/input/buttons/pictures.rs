use std::ops::RangeInclusive;

pub const GENERIC: u32 = 32;
pub const HOT_SPOT: u32 = 64;
pub const SELFDELETE_IMAGE: u32 = 128;
pub const DELETION_PENDING: u32 = 256;
use super::DIRTY;

const SLOTS: usize = 256;
const MAX_CLIENTS: u32 = 400;
const EXTENT: RangeInclusive<i32> = 1..=i16::MAX as i32;

pub type Mask = [u64; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    pub owned: [u64; 4],
    pub pending: [u64; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Owned = 0,
    Alias = 1,
    Borrowed = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub width: u16,
    pub height: u16,
    pub x: i16,
    pub y: i16,
}

impl Frame {
    fn has_area(self) -> bool {
        self.width != 0 && self.height != 0
    }

    fn extent(self) -> Option<(u32, u32)> {
        let right = i32::from(self.width) + i32::from(self.x);
        let bottom = i32::from(self.height) + i32::from(self.y);
        (self.has_area() && EXTENT.contains(&right) && EXTENT.contains(&bottom))
            .then_some((right as u32, bottom as u32))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddRequest {
    pub occupied: Mask,
    pub frames: [i32; 5],
    pub count: u16,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Added {
    pub ledger: Ledger,
    pub slot: u8,
    pub width: u32,
    pub height: u32,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Client {
    pub flags: u32,
    pub image: u32,
    pub present: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropAction {
    Keep,
    Defer,
    Release,
    Transfer { successor: u8 },
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dropped {
    pub ledger: Ledger,
    pub action: DropAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swap {
    pub flags: u32,
    pub image: u32,
    pub accepted: bool,
    pub release: bool,
}

fn bit(index: usize) -> u64 {
    1u64 << (index % 64)
}

fn first_slot(mask: Mask) -> Option<usize> {
    mask.into_iter()
        .enumerate()
        .find_map(|(i, word)| (word != 0).then(|| i * 64 + word.trailing_zeros() as usize))
}

fn contains(mask: &Mask, index: usize) -> bool {
    mask[index / 64] & bit(index) != 0
}

fn set(mask: &mut Mask, index: usize, value: bool) {
    if value {
        mask[index / 64] |= bit(index);
    } else {
        mask[index / 64] &= !bit(index);
    }
}

pub fn add(
    mut ledger: Ledger,
    request: AddRequest,
    mut read: impl FnMut(u16) -> Frame,
) -> Option<Added> {
    if request.count == 0 {
        return None;
    }

    let mut width = 0;
    let mut height = 0;
    for state in request.frames {
        if state == -1 {
            continue;
        }
        let index = u16::try_from(state).ok()?;
        if index >= request.count {
            return None;
        }
        let (right, bottom) = read(index).extent()?;
        width = width.max(right);
        height = height.max(bottom);
    }

    if width == 0 || !read(0).has_area() {
        return None;
    }
    let slot = first_slot(request.occupied.map(|word| !word))?;
    set(&mut ledger.owned, slot, request.kind == Kind::Owned);

    Some(Added {
        ledger,
        slot: slot as u8,
        width,
        height,
        kind: request.kind,
    })
}

pub fn drop_picture(
    mut ledger: Ledger,
    image: u32,
    related: Mask,
    clients: u32,
    read: Option<impl FnMut(u32) -> Client>,
) -> Dropped {
    let keep = Dropped {
        ledger,
        action: DropAction::Keep,
    };
    let index = image as usize;
    if index >= SLOTS
        || !contains(&related, index)
        || clients > MAX_CLIENTS
        || (clients != 0 && read.is_none())
    {
        return keep;
    }

    let mut pending = false;
    if let Some(mut read) = read {
        for client_index in 0..clients {
            let client = read(client_index);
            if !client.present || client.flags & (GENERIC | HOT_SPOT) != 0 || client.image != image
            {
                continue;
            }
            if client.flags & DELETION_PENDING == 0 {
                return keep;
            }
            pending = true;
        }
    }

    if pending {
        set(&mut ledger.pending, index, true);
        return Dropped {
            ledger,
            action: DropAction::Defer,
        };
    }

    let owned = contains(&ledger.owned, index);
    let mut others = related;
    set(&mut others, index, false);
    set(&mut ledger.pending, index, false);
    set(&mut ledger.owned, index, false);
    let action = if !owned {
        DropAction::Release
    } else if let Some(next) = first_slot(others) {
        set(&mut ledger.owned, next, true);
        DropAction::Transfer {
            successor: next as u8,
        }
    } else {
        DropAction::Delete
    };
    Dropped { ledger, action }
}

pub fn swap(flags: u32, old: u32, image: u32, valid: bool) -> Swap {
    if !valid || flags & (GENERIC | HOT_SPOT) != 0 {
        return Swap {
            flags,
            image: old,
            accepted: false,
            release: false,
        };
    }

    let release = old != image && flags & SELFDELETE_IMAGE != 0;
    let flags = (flags | DIRTY) & !(if release { SELFDELETE_IMAGE } else { 0 });
    Swap {
        flags,
        image,
        accepted: true,
        release,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Frame = Frame {
        width: 5,
        height: 7,
        x: 0,
        y: 0,
    };

    fn mask(indices: &[usize]) -> Mask {
        let mut mask = [0; 4];
        for &index in indices {
            set(&mut mask, index, true);
        }
        mask
    }

    fn request() -> AddRequest {
        AddRequest {
            occupied: [0; 4],
            frames: [1, -1, 2, 1, 0],
            count: 3,
            kind: Kind::Owned,
        }
    }

    #[test]
    fn add_uses_state_order_and_independent_extents() {
        let mut calls = Vec::new();
        let added = add(Ledger::default(), request(), |index| {
            calls.push(index);
            match (index, calls.len()) {
                (1, _) => Frame { x: 20, ..FRAME },
                (2, _) => Frame { y: 30, ..FRAME },
                (0, 5) => Frame {
                    x: i16::MIN,
                    y: i16::MIN,
                    ..FRAME
                },
                _ => FRAME,
            }
        })
        .unwrap();

        assert_eq!(calls, [1, 2, 1, 0, 0]);
        assert_eq!((added.slot, added.width, added.height), (0, 25, 37));
        assert_eq!(added.ledger.owned, mask(&[0]));
    }

    #[test]
    fn allocation_crosses_words_and_preserves_other_bits() {
        for slot in [63, 64, 127, 255] {
            let occupied = std::array::from_fn(|word| !mask(&[slot])[word]);
            let ledger = Ledger {
                owned: [u64::MAX; 4],
                pending: mask(&[1, slot]),
            };
            for kind in [Kind::Owned, Kind::Alias, Kind::Borrowed] {
                let result = add(
                    ledger,
                    AddRequest {
                        occupied,
                        kind,
                        ..request()
                    },
                    |_| FRAME,
                )
                .unwrap();
                assert_eq!(usize::from(result.slot), slot);
                assert_eq!(result.kind, kind);
                assert_eq!(result.ledger.pending, ledger.pending);
                assert_eq!(
                    result.ledger.owned,
                    if kind == Kind::Owned {
                        ledger.owned
                    } else {
                        occupied
                    }
                );
            }
        }

        let mut calls = Vec::new();
        assert!(add(
            Ledger::default(),
            AddRequest {
                occupied: [u64::MAX; 4],
                ..request()
            },
            |index| {
                calls.push(index);
                FRAME
            }
        )
        .is_none());
        assert_eq!(calls, [1, 2, 1, 0, 0]);
    }

    #[test]
    fn invalid_states_and_frames_stop_at_first_failure() {
        for bad in [-2, 3, 65_536] {
            let mut calls = Vec::new();
            let req = AddRequest {
                frames: [1, bad, 2, 0, 1],
                ..request()
            };
            assert!(add(Ledger::default(), req, |index| {
                calls.push(index);
                FRAME
            })
            .is_none());
            assert_eq!(calls, [1]);
        }

        for bad in [
            Frame {
                width: 0,
                x: 1,
                ..FRAME
            },
            Frame {
                height: 0,
                y: 1,
                ..FRAME
            },
            Frame { x: -5, ..FRAME },
            Frame { y: -7, ..FRAME },
            Frame {
                x: i16::MAX,
                ..FRAME
            },
            Frame {
                y: i16::MAX,
                ..FRAME
            },
        ] {
            let mut calls = Vec::new();
            assert!(add(Ledger::default(), request(), |index| {
                calls.push(index);
                if index == 2 {
                    bad
                } else {
                    FRAME
                }
            })
            .is_none());
            assert_eq!(calls, [1, 2]);
        }

        for req in [
            AddRequest {
                count: 0,
                ..request()
            },
            AddRequest {
                frames: [-1; 5],
                ..request()
            },
        ] {
            assert!(add(Ledger::default(), req, |_| panic!("unexpected read")).is_none());
        }

        let mut calls = Vec::new();
        assert!(add(Ledger::default(), request(), |index| {
            calls.push(index);
            if calls.len() == 5 {
                Frame { height: 0, ..FRAME }
            } else {
                FRAME
            }
        })
        .is_none());
        assert_eq!(calls, [1, 2, 1, 0, 0]);

        let result = add(Ledger::default(), request(), |_| Frame {
            width: 32_767,
            height: 1,
            ..FRAME
        })
        .unwrap();
        assert_eq!((result.width, result.height), (32_767, 1));
    }

    #[test]
    fn drop_filters_and_stops_at_first_live_match() {
        let ledger = Ledger {
            owned: mask(&[64]),
            pending: mask(&[63]),
        };
        let related = mask(&[64]);
        let client = Client {
            flags: 0,
            image: 64,
            present: true,
        };
        let entries = [
            Client {
                present: false,
                ..client
            },
            Client {
                flags: GENERIC,
                ..client
            },
            Client {
                flags: HOT_SPOT | DELETION_PENDING,
                ..client
            },
            Client {
                image: 63,
                ..client
            },
            Client {
                flags: DELETION_PENDING,
                ..client
            },
            client,
        ];
        let mut calls = Vec::new();
        let result = drop_picture(
            ledger,
            64,
            related,
            400,
            Some(|index: u32| {
                calls.push(index);
                entries[index as usize]
            }),
        );
        assert_eq!(calls, [0, 1, 2, 3, 4, 5]);
        assert_eq!(
            result,
            Dropped {
                ledger,
                action: DropAction::Keep
            }
        );
    }

    #[test]
    fn drop_defers_transfers_releases_and_proposes_deletion() {
        let ledger = Ledger {
            owned: mask(&[64, 255]),
            pending: mask(&[1, 63, 127]),
        };
        let related = mask(&[63, 64, 127]);
        let no_read = None::<fn(u32) -> Client>;
        let deferred = drop_picture(
            ledger,
            64,
            related,
            2,
            Some(|_| Client {
                flags: DELETION_PENDING,
                image: 64,
                present: true,
            }),
        );
        assert_eq!(deferred.action, DropAction::Defer);
        assert_eq!(deferred.ledger.owned, ledger.owned);
        assert_eq!(deferred.ledger.pending, mask(&[1, 63, 64, 127]));

        let transfer = drop_picture(deferred.ledger, 64, related, 0, no_read);
        assert_eq!(transfer.action, DropAction::Transfer { successor: 63 });
        assert_eq!(transfer.ledger.owned, mask(&[63, 255]));
        assert_eq!(transfer.ledger.pending, ledger.pending);

        let release = drop_picture(transfer.ledger, 127, mask(&[63, 127]), 0, no_read);
        assert_eq!(release.action, DropAction::Release);
        assert_eq!(release.ledger.owned, transfer.ledger.owned);
        assert_eq!(release.ledger.pending, mask(&[1, 63]));

        let delete = drop_picture(release.ledger, 63, mask(&[63]), 0, no_read);
        assert_eq!(delete.action, DropAction::Delete);
        assert_eq!(delete.ledger.owned, mask(&[255]));
        assert_eq!(delete.ledger.pending, mask(&[1]));
        assert_eq!(
            drop_picture(release.ledger, 63, mask(&[63]), 0, no_read),
            delete
        );
    }

    #[test]
    fn invalid_drop_does_not_read_or_change_the_ledger() {
        let ledger = Ledger {
            owned: mask(&[255]),
            pending: mask(&[255]),
        };
        let keep = Dropped {
            ledger,
            action: DropAction::Keep,
        };
        for (image, clients) in [(256, 1), (254, 1), (255, 401)] {
            assert_eq!(
                drop_picture(
                    ledger,
                    image,
                    mask(&[255]),
                    clients,
                    Some(|_| panic!("unexpected read"))
                ),
                keep
            );
        }
        assert_eq!(
            drop_picture(ledger, 255, mask(&[255]), 1, None::<fn(u32) -> Client>),
            keep
        );
    }

    #[test]
    fn swap_preserves_unrelated_flags_and_releases_only_on_change() {
        let flags = SELFDELETE_IMAGE | DELETION_PENDING | (1 << 31);
        for (extra, valid) in [(GENERIC, true), (HOT_SPOT, true), (0, false)] {
            assert_eq!(
                swap(flags | extra, 7, 9, valid),
                Swap {
                    flags: flags | extra,
                    image: 7,
                    accepted: false,
                    release: false
                }
            );
        }
        assert_eq!(
            swap(flags, 7, 7, true),
            Swap {
                flags: flags | DIRTY,
                image: 7,
                accepted: true,
                release: false
            }
        );
        let changed = swap(flags, 7, 9, true);
        assert_eq!(
            changed,
            Swap {
                flags: (flags | DIRTY) & !SELFDELETE_IMAGE,
                image: 9,
                accepted: true,
                release: true,
            }
        );
        assert!(!swap(changed.flags, 9, 7, true).release);
    }
}
