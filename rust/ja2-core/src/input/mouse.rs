//! Mouse input decisions. The caller owns state changes and queue insertion.

pub const CAPACITY: usize = 256;

const KEY_UP: u16 = 2;
const MOUSE_POS: u16 = 0x400;
const WHEEL_UP: u16 = 0x800;
const WHEEL_DOWN: u16 = 0x1000;

// Reset-mask order. Each row is (SDL button, [down, up, repeat]).
const BUTTONS: [(u8, [u16; 3]); 5] = [
    (1, [8, 16, 64]),
    (3, [0x80, 0x100, 0x200]),
    (2, [0x2000, 0x4000, 0x8000]),
    (4, [0x8010, 0x8020, 0x8030]),
    (5, [0x8040, 0x8050, 0x8060]),
];

/// Returns the accepted pressed state and event. Event zero means no enqueue.
pub fn button(id: u8, down: bool, was: bool, inside: bool) -> Option<(bool, u16)> {
    let &(_, [press, release, _]) = BUTTONS.iter().find(|row| row.0 == id)?;
    if !inside && (down || !was) {
        return None;
    }
    let event = if down {
        press
    } else if was {
        release
    } else {
        0
    };
    Some((down, event))
}

/// Returns the clamped delta and an event based on the sign before truncation.
pub fn wheel(y: f32, flipped: bool) -> Option<(i32, u16)> {
    if !y.is_finite() {
        return None;
    }
    let y = f64::from(y);
    let delta = if flipped { -y } else { y };
    let event = if delta > 0.0 {
        WHEEL_UP
    } else if delta < 0.0 {
        WHEEL_DOWN
    } else {
        0
    };
    Some((delta.clamp(-32768.0, 32767.0) as i32, event))
}

/// Tests exact native mouse event membership.
pub fn is_mouse(event: u16) -> bool {
    matches!(event, MOUSE_POS | WHEEL_UP | WHEEL_DOWN)
        || BUTTONS.iter().any(|(_, events)| events.contains(&event))
}

/// Pending FIFO entries supplied for a flush.
pub struct Pending<'a> {
    pub events: &'a [u16; CAPACITY],
    pub params: &'a [u32; CAPACITY],
    pub count: u32,
}

/// Normalized releases in enqueue order.
pub struct Releases {
    pairs: [(u16, u32); CAPACITY],
    len: usize,
}

impl Releases {
    pub fn as_slice(&self) -> &[(u16, u32)] {
        &self.pairs[..self.len]
    }

    fn push(&mut self, pair: (u16, u32), unique: bool) {
        if self.len < CAPACITY && (!unique || !self.as_slice().contains(&pair)) {
            self.pairs[self.len] = pair;
            self.len += 1;
        }
    }
}

/// Emits held keys, held buttons, then pending releases. `Some` enables
/// flush deduplication. An oversized count rejects the whole reset.
pub fn release(
    keys: &[u8; CAPACITY],
    translation: &[u16; CAPACITY],
    buttons: u8,
    pending: Option<Pending<'_>>,
) -> Releases {
    let mut out = Releases {
        pairs: [(0, 0); CAPACITY],
        len: 0,
    };
    let count = pending.as_ref().map_or(0, |p| p.count as usize);
    if count > CAPACITY {
        return out;
    }

    let flush = pending.is_some();
    for (key, (&held, &param)) in keys.iter().zip(translation).enumerate() {
        if held != 0 && !matches!(key, 16..=18) {
            out.push((KEY_UP, u32::from(param)), flush);
        }
    }
    for (bit, &(_, [_, up, _])) in BUTTONS.iter().enumerate() {
        if buttons & (1 << bit) != 0 {
            out.push((up, 0), flush);
        }
    }
    if let Some(pending) = pending {
        for (&event, &param) in pending.events[..count].iter().zip(&pending.params[..count]) {
            if event == KEY_UP || BUTTONS.iter().any(|(_, events)| event == events[1]) {
                out.push((event, param), true);
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Action {
    pub mask: u16,
    pub direction: i16,
    pub reason: i32,
    pub extended: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub x: i16,
    pub y: i16,
    pub buttons: u16,
    pub wheel: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Motion {
    pub pointer: Pointer,
    pub moved: bool,
    pub update: bool,
    pub release_anchor: bool,
}

/// Decodes by equality because several button codes share bits.
pub fn action(event: u16) -> Action {
    match event {
        MOUSE_POS => return Action::default(),
        WHEEL_UP | WHEEL_DOWN => {
            return Action {
                extended: true,
                ..Action::default()
            };
        }
        _ => {}
    }

    for (index, (_, codes)) in BUTTONS.iter().enumerate() {
        if let Some(kind) = codes.iter().position(|&code| code == event) {
            return Action {
                mask: 1 << index,
                direction: [1, -1, 0][kind],
                reason: match index {
                    0 => [4, 8, 256][kind],
                    1 => [16, 32, 512][kind],
                    _ => 0,
                },
                extended: index > 2 || (index == 2 && kind != 2),
            };
        }
    }
    Action::default()
}

fn apply_buttons(buttons: u16, action: Action) -> u16 {
    match action.direction {
        1 => buttons | action.mask,
        -1 => buttons & !action.mask,
        _ => buttons,
    }
}

/// Suppresses only releases of buttons that were not held.
pub fn replay(event: u16, buttons: u16) -> Option<u16> {
    let action = action(event);
    if action.direction == -1 && buttons & action.mask == 0 {
        None
    } else {
        Some(apply_buttons(buttons, action))
    }
}

/// Applies every event, then lets the sampled left and right state override it.
pub fn motion(
    event: u16,
    prior: Pointer,
    x: u16,
    y: u16,
    left: bool,
    right: bool,
    refresh: bool,
) -> Motion {
    let (x, y) = (x as i16, y as i16);
    let moved = (x, y) != (prior.x, prior.y) || (event == MOUSE_POS && refresh);
    let buttons = (apply_buttons(prior.buttons, action(event)) & !3)
        | u16::from(left)
        | (u16::from(right) << 1);
    let wheel = match event {
        WHEEL_UP => prior.wheel.saturating_add(1),
        WHEEL_DOWN => prior.wheel.saturating_sub(1),
        _ => prior.wheel,
    };
    Motion {
        pointer: Pointer {
            x,
            y,
            buttons,
            wheel,
        },
        moved,
        update: event != MOUSE_POS || moved,
        release_anchor: event == BUTTONS[0].1[1],
    }
}

#[cfg(test)]
mod transition_tests {
    use super::*;

    const ORIGIN: Pointer = Pointer {
        x: 0,
        y: 0,
        buttons: 0,
        wheel: 0,
    };

    #[test]
    fn overlapping_codes_are_exact() {
        assert_eq!(
            action(0x8010),
            Action {
                mask: 8,
                direction: 1,
                reason: 0,
                extended: true
            }
        );
        assert_eq!(action(0x8000).mask, 4);
        assert!(!action(0x8000).extended);
        assert!(action(0x4000).extended);
        assert_eq!(action(0x8011), Action::default());
    }

    #[test]
    fn reasons_include_repeats() {
        assert_eq!(action(64).reason, 256);
        assert_eq!(action(0x100).reason, 32);
        assert_eq!(action(0x200).reason, 512);
    }

    #[test]
    fn replay_drops_only_unheld_releases() {
        assert_eq!(replay(0x8020, 4), None);
        assert_eq!(replay(0x8020, 12), Some(4));
        assert_eq!(replay(0x8010, 4), Some(12));
        assert_eq!(replay(0x8030, 4), Some(4));
        assert_eq!(replay(u16::MAX, 4), Some(4));
    }

    #[test]
    fn direct_release_uses_sampled_buttons() {
        let m = motion(16, ORIGIN, 0, 0, true, true, false);
        assert_eq!(m.pointer.buttons, 3);
        assert!(m.release_anchor && m.update && !m.moved);
        assert_eq!(
            motion(8, ORIGIN, 0, 0, false, false, false).pointer.buttons,
            0
        );
    }

    #[test]
    fn coordinates_are_signed_and_refresh_is_position_only() {
        let m = motion(MOUSE_POS, ORIGIN, u16::MAX, 0x8000, false, false, false);
        assert_eq!((m.pointer.x, m.pointer.y), (-1, i16::MIN));
        assert!(m.moved && m.update);
        assert!(!motion(MOUSE_POS, ORIGIN, 0, 0, false, false, false).update);
        assert!(motion(MOUSE_POS, ORIGIN, 0, 0, false, false, true).moved);
        assert!(!motion(KEY_UP, ORIGIN, 0, 0, false, false, true).moved);
    }

    #[test]
    fn wheels_saturate() {
        for (event, limit) in [(WHEEL_UP, i16::MAX), (WHEEL_DOWN, i16::MIN)] {
            let prior = Pointer {
                wheel: limit,
                ..ORIGIN
            };
            let m = motion(event, prior, 0, 0, false, false, false);
            assert_eq!(m.pointer.wheel, limit);
            assert!(action(event).extended && m.update && !m.release_anchor);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_edges() {
        assert_eq!(button(0, true, false, true), None);
        assert_eq!(button(1, true, true, false), None);
        assert_eq!(button(1, false, false, false), None);
        assert_eq!(button(1, false, false, true), Some((false, 0)));
        assert_eq!(button(2, false, true, false), Some((false, 0x4000)));
        assert_eq!(button(3, true, false, true), Some((true, 0x80)));
    }

    #[test]
    fn wheel_and_membership() {
        assert_eq!(wheel(f32::INFINITY, false), None);
        assert_eq!(wheel(0.25, true), Some((0, WHEEL_DOWN)));
        assert_eq!(wheel(-0.0, true), Some((0, 0)));
        assert_eq!(wheel(f32::MAX, false), Some((32767, WHEEL_UP)));
        assert_eq!(wheel(f32::MAX, true), Some((-32768, WHEEL_DOWN)));
        assert!(is_mouse(0x8030));
        assert!(!is_mouse(0x20));
        assert!(!is_mouse(8 | 16));
    }

    #[test]
    fn flush_filters_and_deduplicates_in_order() {
        let mut keys = [0; CAPACITY];
        keys[..2].fill(1);
        keys[16..=18].fill(1);
        let translation = [7; CAPACITY];
        let mut events = [0; CAPACITY];
        let mut params = [0; CAPACITY];
        events[..5].copy_from_slice(&[8, KEY_UP, 16, 0x4020, KEY_UP]);
        params[..5].copy_from_slice(&[0, 8, 0, 0, 7]);
        let pending = Pending {
            events: &events,
            params: &params,
            count: 5,
        };
        assert_eq!(
            release(&keys, &translation, 1, Some(pending)).as_slice(),
            &[(KEY_UP, 7), (16, 0), (KEY_UP, 8)]
        );
        let invalid = Pending {
            events: &events,
            params: &params,
            count: 257,
        };
        assert!(release(&keys, &translation, 1, Some(invalid))
            .as_slice()
            .is_empty());
    }

    #[test]
    fn no_flush_keeps_duplicates_and_caps_output() {
        let out = release(&[1; CAPACITY], &[7; CAPACITY], 0b1_1111, None);
        let pairs = out.as_slice();
        assert_eq!(pairs.len(), CAPACITY);
        assert!(pairs[..253].iter().all(|&pair| pair == (KEY_UP, 7)));
        assert_eq!(&pairs[253..], &[(16, 0), (0x100, 0), (0x4000, 0)]);
    }
}
