use ja2_core::events::lightning::{self, Effect, Host, LightningState, Snapshot};

/// Zustand als C-Wert. Zustandsbytes bleiben erhalten. `padding` ist bei
/// der Ausgabe immer null und wird bei der Eingabe ignoriert.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2LightningState {
    pub count: u32,
    pub index: u32,
    pub strike: u32,
    pub next_frame: u32,
    pub last_update: u32,
    pub visibility_until: u32,
    pub sounds: [u32; 10],
    pub level: u8,
    pub previous_level: u8,
    pub progress: u8,
    pub seen: u8,
    pub real_ambient: u8,
    pub requested: u8,
    pub turn_end: u8,
    pub was_turn_based: u8,
    pub last_team: u8,
    pub padding: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LightningSnapshot {
    pub state: Ja2LightningState,
    pub now: u32,
    pub min_interval: u32,
    pub max_interval: u32,
    pub min_delay: u32,
    pub max_delay: u32,
    pub prolong: u32,
    pub chance: u32,
    pub paused: u8,
    pub turn_based: u8,
    pub ambient: u8,
    pub padding: u8,
}

/// Zehn aufeinanderfolgende Paare `[frame, brightness]`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2LightningPattern {
    pub cells: [u8; 20],
}

/// Alle vier Rückrufe sind Pflicht. Sie werden synchron aufgerufen, nicht
/// gespeichert und tauschen nur Werte aus. Keine Ausnahme darf die ABI kreuzen.
/// `pattern` erhält ausschließlich Strike-Indizes von 0 bis 2.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2LightningHost {
    pub read: Option<extern "C" fn() -> Ja2LightningSnapshot>,
    pub write: Option<extern "C" fn(Ja2LightningState)>,
    pub invoke: Option<extern "C" fn(u8, u32) -> u32>,
    pub pattern: Option<extern "C" fn(u32) -> Ja2LightningPattern>,
}

impl From<LightningState> for Ja2LightningState {
    fn from(s: LightningState) -> Self {
        Self {
            count: s.count,
            index: s.index,
            strike: s.strike,
            next_frame: s.next_frame,
            last_update: s.last_update,
            visibility_until: s.visibility_until,
            sounds: s.sounds,
            level: s.level,
            previous_level: s.previous_level,
            progress: s.progress,
            seen: s.seen,
            real_ambient: s.real_ambient,
            requested: s.requested,
            turn_end: s.turn_end,
            was_turn_based: s.was_turn_based,
            last_team: s.last_team,
            padding: [0; 3],
        }
    }
}

impl From<Ja2LightningState> for LightningState {
    fn from(s: Ja2LightningState) -> Self {
        Self {
            count: s.count,
            index: s.index,
            strike: s.strike,
            next_frame: s.next_frame,
            last_update: s.last_update,
            visibility_until: s.visibility_until,
            sounds: s.sounds,
            level: s.level,
            previous_level: s.previous_level,
            progress: s.progress,
            seen: s.seen,
            real_ambient: s.real_ambient,
            requested: s.requested,
            turn_end: s.turn_end,
            was_turn_based: s.was_turn_based,
            last_team: s.last_team,
        }
    }
}

impl From<Ja2LightningSnapshot> for Snapshot {
    fn from(s: Ja2LightningSnapshot) -> Self {
        Self {
            state: s.state.into(),
            now: s.now,
            min_interval: s.min_interval,
            max_interval: s.max_interval,
            min_delay: s.min_delay,
            max_delay: s.max_delay,
            prolong: s.prolong,
            chance: s.chance,
            paused: s.paused != 0,
            turn_based: s.turn_based != 0,
            ambient: s.ambient,
        }
    }
}

struct Callbacks {
    read: extern "C" fn() -> Ja2LightningSnapshot,
    write: extern "C" fn(Ja2LightningState),
    invoke: extern "C" fn(u8, u32) -> u32,
    pattern: extern "C" fn(u32) -> Ja2LightningPattern,
}

impl Ja2LightningHost {
    fn callbacks(self) -> Option<Callbacks> {
        Some(Callbacks {
            read: self.read?,
            write: self.write?,
            invoke: self.invoke?,
            pattern: self.pattern?,
        })
    }
}

impl Host for Callbacks {
    fn read(&self) -> Snapshot {
        (self.read)().into()
    }

    fn write(&mut self, state: LightningState) {
        (self.write)(state.into());
    }

    fn invoke(&mut self, effect: Effect) -> u32 {
        let (code, arg) = match effect {
            Effect::Draw(range) => (0, range),
            Effect::Look => (1, 0),
            Effect::BeginTurn(team) => (2, u32::from(team)),
            Effect::PlayThunder(offset) => (3, offset),
            Effect::AddLight(delta) => (4, u32::from(delta)),
            Effect::SetLight(level) => (5, u32::from(level)),
            Effect::Shadows => (6, 0),
            Effect::Render => (7, 0),
        };
        (self.invoke)(code, arg)
    }

    fn pattern(&self, strike: u32) -> [[u8; 2]; 10] {
        let cells = (self.pattern)(strike).cells;
        core::array::from_fn(|i| [cells[2 * i], cells[2 * i + 1]])
    }
}

/// Liefert den Kern-Initialzustand ohne Rückrufe.
#[no_mangle]
pub extern "C" fn ja2_event_lightning_initial() -> Ja2LightningState {
    LightningState::default().into()
}

/// 0 nach Verarbeitung, 1 bei einem fehlenden Rückruf, noch vor jedem Zugriff.
#[no_mangle]
pub extern "C" fn ja2_event_lightning_tick(host: Ja2LightningHost) -> u8 {
    let Some(mut callbacks) = host.callbacks() else {
        return 1;
    };

    lightning::tick(&mut callbacks);
    0
}

/// 0 oder 1 gemäß Kernentscheidung. Status 2 bei fehlendem Rückruf, auch ohne
/// Gewitter und noch vor jedem Zugriff.
#[no_mangle]
pub extern "C" fn ja2_event_lightning_turn(host: Ja2LightningHost, weather: u32, team: u8) -> u8 {
    let Some(mut callbacks) = host.callbacks() else {
        return 2;
    };

    u8::from(lightning::end_of_turn(&mut callbacks, weather, team))
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, offset_of, size_of};
    use core::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn layout() {
        assert_eq!(size_of::<Ja2LightningState>(), 76);
        assert_eq!(align_of::<Ja2LightningState>(), align_of::<u32>());
        assert_eq!(offset_of!(Ja2LightningState, sounds), 24);
        assert_eq!(offset_of!(Ja2LightningState, level), 64);
        assert_eq!(offset_of!(Ja2LightningState, last_team), 72);
        assert_eq!(offset_of!(Ja2LightningState, padding), 73);

        assert_eq!(size_of::<Ja2LightningSnapshot>(), 108);
        assert_eq!(offset_of!(Ja2LightningSnapshot, state), 0);
        assert_eq!(offset_of!(Ja2LightningSnapshot, now), 76);
        assert_eq!(offset_of!(Ja2LightningSnapshot, chance), 100);
        assert_eq!(offset_of!(Ja2LightningSnapshot, paused), 104);
        assert_eq!(offset_of!(Ja2LightningSnapshot, turn_based), 105);
        assert_eq!(offset_of!(Ja2LightningSnapshot, ambient), 106);
        assert_eq!(offset_of!(Ja2LightningSnapshot, padding), 107);

        assert_eq!(size_of::<Ja2LightningPattern>(), 20);
        assert_eq!(align_of::<Ja2LightningPattern>(), 1);
        assert_eq!(
            size_of::<Ja2LightningHost>(),
            4 * size_of::<extern "C" fn()>()
        );
    }

    #[test]
    fn state_roundtrip() {
        let state = Ja2LightningState {
            count: 1,
            index: 2,
            strike: 3,
            next_frame: 4,
            last_update: 5,
            visibility_until: 6,
            sounds: core::array::from_fn(|i| 10 + i as u32),
            level: 21,
            previous_level: 22,
            progress: 23,
            seen: 24,
            real_ambient: 25,
            requested: 26,
            turn_end: 27,
            was_turn_based: 28,
            last_team: 255,
            padding: [1, 2, 3],
        };
        let roundtrip = Ja2LightningState::from(LightningState::from(state));
        assert_eq!(
            roundtrip,
            Ja2LightningState {
                padding: [0; 3],
                ..state
            }
        );
        assert_eq!(ja2_event_lightning_initial().padding, [0; 3]);
    }

    #[test]
    fn missing_callback_before_any_access() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);

        extern "C" fn read() -> Ja2LightningSnapshot {
            CALLS.fetch_add(1, Ordering::Relaxed);
            Ja2LightningSnapshot {
                state: ja2_event_lightning_initial(),
                now: 0,
                min_interval: 0,
                max_interval: 0,
                min_delay: 0,
                max_delay: 0,
                prolong: 0,
                chance: 0,
                paused: 0,
                turn_based: 0,
                ambient: 0,
                padding: 0,
            }
        }

        extern "C" fn write(_: Ja2LightningState) {
            CALLS.fetch_add(1, Ordering::Relaxed);
        }

        extern "C" fn invoke(_: u8, _: u32) -> u32 {
            CALLS.fetch_add(1, Ordering::Relaxed);
            0
        }

        extern "C" fn pattern(_: u32) -> Ja2LightningPattern {
            CALLS.fetch_add(1, Ordering::Relaxed);
            Ja2LightningPattern { cells: [0; 20] }
        }

        let full = Ja2LightningHost {
            read: Some(read),
            write: Some(write),
            invoke: Some(invoke),
            pattern: Some(pattern),
        };

        for host in [
            Ja2LightningHost { read: None, ..full },
            Ja2LightningHost {
                write: None,
                ..full
            },
            Ja2LightningHost {
                invoke: None,
                ..full
            },
            Ja2LightningHost {
                pattern: None,
                ..full
            },
        ] {
            assert_eq!(ja2_event_lightning_tick(host), 1);
            assert_eq!(ja2_event_lightning_turn(host, 0, 0), 2);
            assert_eq!(CALLS.load(Ordering::Relaxed), 0);
        }
    }
}
