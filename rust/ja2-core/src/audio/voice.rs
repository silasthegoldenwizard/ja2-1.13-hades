//! Laufende Stimmen, Rückrufauswahl und Ergebnisse beendeter Streams.

use super::channels::{CHANNEL_COUNT, NO_SAMPLE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Playing,
    Stop,
    SetVolume(u32),
    SetPan(u32),
    GetVolume,
    DefaultVolume(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Control {
    pub volume: u32,
    pub pan: u32,
    pub result: u32,
}

/// Der Standardwert wird unskaliert gespeichert. Nur SetVolume verdoppelt.
pub fn control(command: Command, active: bool, volume: u32, pan: u32) -> Control {
    let mut state = Control {
        volume,
        pan,
        result: u32::from(active),
    };
    match command {
        Command::DefaultVolume(value) => state.result = value.min(127),
        Command::GetVolume => state.result = if active { volume / 2 } else { NO_SAMPLE },
        Command::SetVolume(value) if active => state.volume = value.min(127) * 2,
        Command::SetPan(value) if active => state.pan = value.min(255),
        _ => {}
    }
    state
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selection {
    All,
    Done,
    Random,
    Active,
}

const PRESENT: u8 = 1;
const DONE: u8 = 2;
const RANDOM_SAMPLE: u8 = 4;

pub fn select(flags: &[u8; CHANNEL_COUNT], selection: Selection) -> (u64, u64, u32) {
    positions(flags, |f| {
        f & PRESENT != 0
            && match selection {
                Selection::All => true,
                Selection::Done => f & DONE != 0,
                Selection::Random => f & RANDOM_SAMPLE != 0,
                Selection::Active => f & DONE == 0,
            }
    })
}

fn positions<F>(bytes: &[u8; CHANNEL_COUNT], mut include: F) -> (u64, u64, u32)
where
    F: FnMut(u8) -> bool,
{
    let mut words = [0u64; 2];
    let mut count = 0;
    for (index, &byte) in bytes.iter().enumerate() {
        if include(byte) {
            words[index / 64] |= 1u64 << (index % 64);
            count += 1;
        }
    }
    (words[0], words[1], count)
}

pub const HISTORY: usize = 256;

/// Die Position zählt alle Schreibvorgänge, auch bei Lücken und nach einem Neustart.
pub struct History<'a> {
    pub ids: &'a mut [u32; HISTORY],
    pub results: &'a mut [u32; HISTORY],
    pub next: &'a mut u32,
}

impl History<'_> {
    pub fn lookup(&self, id: u32) -> u32 {
        if id == NO_SAMPLE {
            return 0;
        }
        self.ids
            .iter()
            .position(|&old| old == id)
            .map_or(0, |i| self.results[i])
    }

    pub fn forget(&mut self, id: u32) -> u32 {
        let mut removed = 0;
        for (old, result) in self.ids.iter_mut().zip(self.results.iter_mut()) {
            if *old == id {
                *old = NO_SAMPLE;
                *result = 0;
                removed += 1;
            }
        }
        removed
    }

    pub fn save(&mut self, id: u32, result: u32) -> u32 {
        let index = *self.next as usize % HISTORY;
        *self.next = self.next.wrapping_add(1);
        self.ids[index] = id;
        self.results[index] = result;
        index as u32
    }
}

#[cfg(test)]
mod position_tests {
    use super::positions;

    fn indices() -> [u8; 128] {
        std::array::from_fn(|i| i as u8)
    }

    #[test]
    fn einzelbits() {
        let bytes = indices();
        for i in 0..64 {
            let bit = 1u64 << i;
            assert_eq!(positions(&bytes, |b| b == i), (bit, 0, 1));
            assert_eq!(positions(&bytes, |b| b == i + 64), (0, bit, 1));
        }
    }

    #[test]
    fn doppelbits() {
        let bytes = indices();
        assert_eq!(positions(&bytes, |b| b == 0 || b == 5), (0x21, 0, 2));
        assert_eq!(positions(&bytes, |b| b == 64 || b == 69), (0, 0x21, 2));
    }

    #[test]
    fn leer_und_voll() {
        let bytes = [255; 128];
        assert_eq!(positions(&bytes, |_| false), (0, 0, 0));
        assert_eq!(positions(&bytes, |_| true), (u64::MAX, u64::MAX, 128));
    }

    #[test]
    fn grenzuebertritt() {
        assert_eq!(
            positions(&indices(), |b| b == 63 || b == 64),
            (1u64 << 63, 1, 2)
        );
    }

    #[test]
    fn zaehlung() {
        let (low, high, count) = positions(&indices(), |b| b % 3 == 0);
        assert_eq!(count, 43);
        assert_eq!(count, low.count_ones() + high.count_ones());
    }

    #[test]
    fn aufrufreihenfolge() {
        let bytes = std::array::from_fn(|i| 255 - (i / 2) as u8);
        let mut seen = Vec::new();
        let result = positions(&bytes, |b| {
            seen.push(b);
            seen.len() == 65
        });
        assert_eq!(seen.as_slice(), &bytes[..]);
        assert_eq!(result, (0, 1, 1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn controls_keep_odd_defaults_and_ignore_completed_voices() {
        let v = control(Command::GetVolume, true, 93, 127);
        assert_eq!(v.result, 46);
        assert_eq!(
            control(Command::DefaultVolume(u32::MAX), false, 0, 0).result,
            127
        );
        assert_eq!(control(Command::SetVolume(999), true, 93, 127).volume, 254);
        assert_eq!(control(Command::SetPan(256), true, 93, 127).pan, 255);
        for command in [
            Command::Playing,
            Command::Stop,
            Command::SetVolume(8),
            Command::SetPan(17),
        ] {
            assert_eq!(
                control(command, false, 93, 127),
                Control {
                    volume: 93,
                    pan: 127,
                    result: 0
                }
            );
        }
        assert_eq!(
            control(Command::GetVolume, false, 93, 127).result,
            NO_SAMPLE
        );
    }

    #[test]
    fn flags_separate_done_random_and_active() {
        for f in 0..=u8::MAX {
            let flags = [f; CHANNEL_COUNT];
            for (selection, expected) in [
                (Selection::All, f & 1 == 1),
                (Selection::Done, f & 3 == 3),
                (Selection::Random, f & 5 == 5),
                (Selection::Active, f & 3 == 1),
            ] {
                assert_eq!(
                    select(&flags, selection),
                    if expected {
                        (u64::MAX, u64::MAX, 128)
                    } else {
                        (0, 0, 0)
                    }
                );
            }
        }
    }

    #[test]
    fn history_matches_chronology_across_holes_duplicates_and_wrap() {
        let mut history = History {
            ids: &mut [NO_SAMPLE; HISTORY],
            results: &mut [0; HISTORY],
            next: &mut 0,
        };
        let mut log = VecDeque::new();
        let mut writes = 0usize;
        let mut x = 0x9e37_79b9_u32;
        for i in 0..6000 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let key = if i <= HISTORY { 0 } else { x & 7 };
            if i > HISTORY && x >> 29 == 0 {
                let mut count = 0;
                for entry in &mut log {
                    if matches!(*entry, Some((k, _)) if k == key) {
                        *entry = None;
                        count += 1;
                    }
                }
                assert_eq!(history.forget(key), count);
            } else {
                if log.len() == HISTORY {
                    log.pop_front();
                }
                let datum = 2 + i as u32 % 3;
                log.push_back(Some((key, datum)));
                assert_eq!(history.save(key, datum), (writes % HISTORY) as u32);
                writes += 1;
            }
            let mut expected = [None; HISTORY];
            for (offset, &entry) in log.iter().enumerate() {
                expected[(writes - log.len() + offset) % HISTORY] = entry;
            }
            for (slot, &entry) in expected.iter().enumerate() {
                assert_eq!(
                    (history.ids[slot], history.results[slot]),
                    entry.unwrap_or((NO_SAMPLE, 0))
                );
            }
            for k in 0..=8 {
                let want = expected
                    .iter()
                    .flatten()
                    .find(|e| e.0 == k)
                    .map_or(0, |e| e.1);
                assert_eq!(history.lookup(k), want);
            }
            assert_eq!(*history.next, writes as u32);
        }
        *history.next = u32::MAX;
        assert_eq!(history.save(40, 4), 255);
        assert_eq!(history.save(41, 2), 0);
        assert_eq!(*history.next, 1);
    }
}
