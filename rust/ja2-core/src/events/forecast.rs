#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeatherKind {
    Rain = 1,
    Sand = 3,
    Snow = 4,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    Normal = 0,
    Rain = 1,
    Thunder = 2,
    Sand = 3,
    Snow = 4,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Options {
    pub chance: u32,
    pub minimum: u32,
    pub maximum: u32,
    pub attempts: u16,
    pub enabled: bool,
    pub lightning: bool,
}

/// Zugriffe auf die laufende Kampagne. Ein Rückruf kann die Optionen ändern.
/// `begin` setzt den Umgebungstag und baut anschließend die Umgebungsklänge auf.
pub trait Host {
    fn world_day(&mut self) -> u32;
    fn env_day(&mut self) -> u32;
    fn begin(&mut self, day: u32);
    fn options(&mut self, kind: WeatherKind) -> Options;
    fn minute(&mut self) -> u32;
    fn draw(&mut self, range: u32) -> u32;
    fn localize(&mut self, kind: WeatherKind) -> [u8; 255];
    fn post(&mut self, kind: EventKind, minute: u32, sector: u8) -> bool;
}

/// Plant jeden zugelassenen Wetterversuch in der Reihenfolge des Originals.
/// Auch ein abgelehnter Beginn lässt das zugehörige Ende und spätere Termine zu.
pub fn forecast_day_events(host: &mut impl Host) {
    let day = host.world_day();
    if day == host.env_day() {
        return;
    }

    host.begin(day);
    if host.env_day() <= 1 {
        return;
    }

    for kind in [WeatherKind::Rain, WeatherKind::Sand, WeatherKind::Snow] {
        if !host.options(kind).enabled {
            continue;
        }
        if kind == WeatherKind::Snow && !weather_chance(host, kind) {
            continue;
        }

        let mut attempt = 0u16;
        while attempt < host.options(kind).attempts {
            attempt += 1;
            if weather_chance(host, kind) {
                forecast_attempt(host, kind);
            }
        }
    }
}

fn weather_chance(host: &mut impl Host, kind: WeatherKind) -> bool {
    let chance = host.options(kind).chance;
    host.draw(100) < chance
}

fn forecast_attempt(host: &mut impl Host, kind: WeatherKind) {
    // Rückrufe können die Optionen zwischen den Würfen ändern.
    let minute = host.minute();
    let maximum = host.options(kind).maximum;
    let start = minute.wrapping_add(host.draw(1439u32.wrapping_sub(maximum)));

    let Options {
        minimum, maximum, ..
    } = host.options(kind);
    let range = maximum.wrapping_sub(minimum).max(1);
    let end = start.wrapping_add(minimum.wrapping_add(host.draw(range)));

    let wet = host.localize(kind);
    let event = match kind {
        WeatherKind::Rain => {
            if host.options(kind).lightning && host.draw(100) < 50 {
                EventKind::Thunder
            } else {
                EventKind::Rain
            }
        }
        WeatherKind::Sand => EventKind::Sand,
        WeatherKind::Snow => EventKind::Snow,
    };

    for (sector, wet) in (0u8..255).zip(wet) {
        if wet != 0 {
            let _ = host.post(event, start, sector);
            let _ = host.post(EventKind::Normal, end, sector);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Step {
        World(u32),
        Env(u32),
        Begin(u32),
        Read(WeatherKind),
        Change(WeatherKind, Options),
        Minute(u32),
        Draw(u32, u32),
        Map(WeatherKind, &'static [u8]),
        Post(EventKind, u32, u8, bool),
    }

    struct Script {
        steps: VecDeque<Step>,
        options: [Options; 5],
    }

    impl Script {
        fn next(&mut self) -> Step {
            let step = self.steps.pop_front().expect("zusätzlicher Rückruf");
            // Änderungen wirken noch im gerade ausgeführten Rückruf.
            while let Some(Step::Change(kind, options)) = self.steps.front().copied() {
                let _ = self.steps.pop_front();
                self.options[kind as usize] = options;
            }
            step
        }
    }

    impl Host for Script {
        fn world_day(&mut self) -> u32 {
            let Step::World(day) = self.next() else {
                panic!("Welttag erwartet");
            };
            day
        }

        fn env_day(&mut self) -> u32 {
            let Step::Env(day) = self.next() else {
                panic!("Umgebungstag erwartet");
            };
            day
        }

        fn begin(&mut self, day: u32) {
            assert_eq!(self.next(), Step::Begin(day));
        }

        fn options(&mut self, kind: WeatherKind) -> Options {
            let snapshot = self.options[kind as usize];
            assert_eq!(self.next(), Step::Read(kind));
            snapshot
        }

        fn minute(&mut self) -> u32 {
            let Step::Minute(minute) = self.next() else {
                panic!("Weltminute erwartet");
            };
            minute
        }

        fn draw(&mut self, range: u32) -> u32 {
            let Step::Draw(expected, result) = self.next() else {
                panic!("Wurf erwartet");
            };
            assert_eq!(range, expected);
            result
        }

        fn localize(&mut self, kind: WeatherKind) -> [u8; 255] {
            let Step::Map(expected, sectors) = self.next() else {
                panic!("Kartenaufruf erwartet");
            };
            assert_eq!(kind, expected);
            let mut wet = [0; 255];
            for &sector in sectors {
                wet[usize::from(sector)] = 1;
            }
            wet
        }

        fn post(&mut self, kind: EventKind, minute: u32, sector: u8) -> bool {
            let Step::Post(expected, time, index, accepted) = self.next() else {
                panic!("Termin erwartet");
            };
            assert_eq!((kind, minute, sector), (expected, time, index));
            accepted
        }
    }

    fn run<const N: usize>(steps: [Step; N]) {
        let mut host = Script {
            steps: VecDeque::from(steps),
            options: [Options::default(); 5],
        };
        forecast_day_events(&mut host);
        assert!(host.steps.is_empty(), "nicht ausgeführt: {:?}", host.steps);
    }

    #[test]
    fn day_checks_suppress_followup_calls() {
        use Step::*;

        run([World(8), Env(8)]);
        run([World(8), Env(7), Begin(8), Env(1)]);
        run([
            World(1),
            Env(0),
            Begin(1),
            Env(2),
            Read(WeatherKind::Rain),
            Read(WeatherKind::Sand),
            Read(WeatherKind::Snow),
        ]);
    }

    #[test]
    fn rain_uses_fresh_options_and_posts_both_events_after_rejection() {
        use Step::*;
        use WeatherKind::{Rain, Sand, Snow};

        let initial = Options {
            maximum: 1439,
            attempts: 3,
            enabled: true,
            ..Options::default()
        };
        let certain = Options {
            chance: 100,
            ..initial
        };
        let duration = Options {
            minimum: 5,
            maximum: 4,
            ..certain
        };
        let thunder = Options {
            lightning: true,
            ..duration
        };

        run([
            World(8),
            Env(7),
            Begin(8),
            Change(Rain, initial),
            Env(8),
            Read(Rain),
            Read(Rain),
            Read(Rain),
            Draw(100, 0),
            Change(Rain, certain),
            Read(Rain),
            Read(Rain),
            Draw(100, 99),
            Minute(u32::MAX),
            Read(Rain),
            Draw(0, 0),
            Change(Rain, duration),
            Read(Rain),
            Draw(u32::MAX, u32::MAX - 1),
            Map(Rain, &[254, 0]),
            Change(Rain, thunder),
            Read(Rain),
            Draw(100, 49),
            Post(EventKind::Thunder, u32::MAX, 0, false),
            Post(EventKind::Normal, 2, 0, false),
            Post(EventKind::Thunder, u32::MAX, 254, true),
            Post(EventKind::Normal, 2, 254, false),
            Change(
                Rain,
                Options {
                    attempts: 2,
                    ..thunder
                },
            ),
            Read(Rain),
            Read(Sand),
            Read(Snow),
        ]);
    }

    #[test]
    fn empty_rain_map_still_rolls_lightning_and_sand_wraps_start() {
        use Step::*;
        use WeatherKind::{Rain, Sand, Snow};

        let options = Options {
            chance: 100,
            minimum: 1441,
            maximum: 1441,
            attempts: 1,
            enabled: true,
            lightning: true,
        };

        run([
            World(2),
            Env(1),
            Begin(2),
            Change(Rain, options),
            Change(Sand, options),
            Env(2),
            Read(Rain),
            Read(Rain),
            Read(Rain),
            Draw(100, 0),
            Minute(u32::MAX),
            Read(Rain),
            Draw(u32::MAX - 1, 2),
            Read(Rain),
            Draw(1, 0),
            Map(Rain, &[]),
            Read(Rain),
            Draw(100, 50),
            Read(Rain),
            Read(Sand),
            Read(Sand),
            Read(Sand),
            Draw(100, 0),
            Minute(u32::MAX),
            Read(Sand),
            Draw(u32::MAX - 1, 2),
            Read(Sand),
            Draw(1, 0),
            Map(Sand, &[7]),
            Post(EventKind::Sand, 1, 7, true),
            Post(EventKind::Normal, 1442, 7, true),
            Read(Sand),
            Read(Snow),
        ]);
    }

    #[test]
    fn snow_gate_rolls_even_without_attempts() {
        use Step::*;
        use WeatherKind::{Rain, Sand, Snow};

        run([
            World(2),
            Env(1),
            Begin(2),
            Change(
                Snow,
                Options {
                    chance: 100,
                    enabled: true,
                    ..Options::default()
                },
            ),
            Env(2),
            Read(Rain),
            Read(Sand),
            Read(Snow),
            Read(Snow),
            Draw(100, 99),
            Read(Snow),
        ]);
    }

    #[test]
    fn snow_gate_and_attempt_roll_separately() {
        use Step::*;
        use WeatherKind::{Rain, Sand, Snow};

        let options = Options {
            chance: 100,
            attempts: 1,
            enabled: true,
            ..Options::default()
        };
        run([
            World(2),
            Env(1),
            Begin(2),
            Change(Snow, options),
            Env(2),
            Read(Rain),
            Read(Sand),
            Read(Snow),
            Read(Snow),
            Draw(100, 99),
            Change(
                Snow,
                Options {
                    chance: 0,
                    ..options
                },
            ),
            Read(Snow),
            Read(Snow),
            Draw(100, 0),
            Read(Snow),
        ]);
    }
}
