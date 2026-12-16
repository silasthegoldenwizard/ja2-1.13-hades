use ja2_core::events::forecast::{forecast_day_events, EventKind, Host, Options, WeatherKind};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2ForecastOptions {
    pub chance: u32,
    pub minimum: u32,
    pub maximum: u32,
    pub attempts: u16,
    pub enabled: u8,
    pub lightning: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2ForecastMap {
    pub wet: [u8; 255],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Ja2ForecastHost {
    pub world_day: Option<extern "C" fn() -> u32>,
    pub env_day: Option<extern "C" fn() -> u32>,
    pub begin: Option<extern "C" fn(u32)>,
    pub options: Option<extern "C" fn(u8) -> Ja2ForecastOptions>,
    pub minute: Option<extern "C" fn() -> u32>,
    pub draw: Option<extern "C" fn(u32) -> u32>,
    pub localize: Option<extern "C" fn(u8) -> Ja2ForecastMap>,
    pub post: Option<extern "C" fn(u8, u32, u8) -> u8>,
}

struct Callbacks {
    world_day: extern "C" fn() -> u32,
    env_day: extern "C" fn() -> u32,
    begin: extern "C" fn(u32),
    options: extern "C" fn(u8) -> Ja2ForecastOptions,
    minute: extern "C" fn() -> u32,
    draw: extern "C" fn(u32) -> u32,
    localize: extern "C" fn(u8) -> Ja2ForecastMap,
    post: extern "C" fn(u8, u32, u8) -> u8,
}

impl Ja2ForecastHost {
    fn callbacks(self) -> Option<Callbacks> {
        Some(Callbacks {
            world_day: self.world_day?,
            env_day: self.env_day?,
            begin: self.begin?,
            options: self.options?,
            minute: self.minute?,
            draw: self.draw?,
            localize: self.localize?,
            post: self.post?,
        })
    }
}

impl Host for Callbacks {
    fn world_day(&mut self) -> u32 {
        (self.world_day)()
    }

    fn env_day(&mut self) -> u32 {
        (self.env_day)()
    }

    fn begin(&mut self, day: u32) {
        (self.begin)(day);
    }

    fn options(&mut self, kind: WeatherKind) -> Options {
        let snapshot = (self.options)(kind as u8);
        Options {
            chance: snapshot.chance,
            minimum: snapshot.minimum,
            maximum: snapshot.maximum,
            attempts: snapshot.attempts,
            enabled: snapshot.enabled != 0,
            lightning: snapshot.lightning != 0,
        }
    }

    fn minute(&mut self) -> u32 {
        (self.minute)()
    }

    fn draw(&mut self, range: u32) -> u32 {
        (self.draw)(range)
    }

    fn localize(&mut self, kind: WeatherKind) -> [u8; 255] {
        (self.localize)(kind as u8).wet
    }

    fn post(&mut self, kind: EventKind, minute: u32, sector: u8) -> bool {
        (self.post)(kind as u8, minute, sector) != 0
    }
}

/// 0 nach vollständiger Verarbeitung, 1 vor dem ersten Zugriff bei fehlendem Rückruf.
/// Alle Rückrufe müssen bis zur Rückkehr synchron gültig bleiben und dürfen
/// keine Ausnahme über die ABI tragen. `localize` darf die Wetterverteilung
/// mit eigener Tabelle aufrufen. Es wird kein Rückruf gespeichert.
#[no_mangle]
pub extern "C" fn ja2_event_forecast_day(host: Ja2ForecastHost) -> u8 {
    let Some(mut callbacks) = host.callbacks() else {
        return 1;
    };

    forecast_day_events(&mut callbacks);
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::mem::{align_of, offset_of, size_of};

    std::thread_local! {
        static CALLS: Cell<u32> = const { Cell::new(0) };
        static ENV_DAY: Cell<u32> = const { Cell::new(1) };
        static MAP_KINDS: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static POSTS: RefCell<Vec<(u8, u32, u8)>> = const { RefCell::new(Vec::new()) };
    }

    fn called() {
        CALLS.set(CALLS.get() + 1);
    }

    extern "C" fn world_day() -> u32 {
        called();
        2
    }

    extern "C" fn env_day() -> u32 {
        called();
        ENV_DAY.get()
    }

    extern "C" fn begin(day: u32) {
        called();
        ENV_DAY.set(day);
    }

    extern "C" fn options(kind: u8) -> Ja2ForecastOptions {
        called();
        Ja2ForecastOptions {
            chance: 100,
            minimum: 5,
            maximum: 5,
            attempts: 1,
            enabled: if kind == 1 { 2 } else { 0 },
            lightning: 0,
        }
    }

    extern "C" fn minute() -> u32 {
        called();
        100
    }

    extern "C" fn draw(_: u32) -> u32 {
        called();
        0
    }

    extern "C" fn localize(kind: u8) -> Ja2ForecastMap {
        called();
        MAP_KINDS.with_borrow_mut(|kinds| kinds.push(kind));
        let mut wet = [0; 255];
        wet[3] = 2;
        wet[254] = 255;
        Ja2ForecastMap { wet }
    }

    extern "C" fn post(kind: u8, minute: u32, sector: u8) -> u8 {
        called();
        POSTS.with_borrow_mut(|posts| posts.push((kind, minute, sector)));
        0
    }

    fn complete() -> Ja2ForecastHost {
        Ja2ForecastHost {
            world_day: Some(world_day),
            env_day: Some(env_day),
            begin: Some(begin),
            options: Some(options),
            minute: Some(minute),
            draw: Some(draw),
            localize: Some(localize),
            post: Some(post),
        }
    }

    #[test]
    fn c_layout() {
        assert_eq!(size_of::<Ja2ForecastOptions>(), 16);
        assert_eq!(align_of::<Ja2ForecastOptions>(), align_of::<u32>());
        assert_eq!(
            [
                offset_of!(Ja2ForecastOptions, chance),
                offset_of!(Ja2ForecastOptions, minimum),
                offset_of!(Ja2ForecastOptions, maximum),
                offset_of!(Ja2ForecastOptions, attempts),
                offset_of!(Ja2ForecastOptions, enabled),
                offset_of!(Ja2ForecastOptions, lightning),
            ],
            [0, 4, 8, 12, 14, 15],
        );

        assert_eq!(size_of::<Ja2ForecastMap>(), 255);
        assert_eq!(align_of::<Ja2ForecastMap>(), 1);
        assert_eq!(offset_of!(Ja2ForecastMap, wet), 0);

        type FnPtr = extern "C" fn();
        let slot = size_of::<FnPtr>();
        assert_eq!(size_of::<Ja2ForecastHost>(), 8 * slot);
        assert_eq!(align_of::<Ja2ForecastHost>(), align_of::<FnPtr>());
        assert_eq!(
            [
                offset_of!(Ja2ForecastHost, world_day),
                offset_of!(Ja2ForecastHost, env_day),
                offset_of!(Ja2ForecastHost, begin),
                offset_of!(Ja2ForecastHost, options),
                offset_of!(Ja2ForecastHost, minute),
                offset_of!(Ja2ForecastHost, draw),
                offset_of!(Ja2ForecastHost, localize),
                offset_of!(Ja2ForecastHost, post),
            ],
            [
                0,
                slot,
                2 * slot,
                3 * slot,
                4 * slot,
                5 * slot,
                6 * slot,
                7 * slot
            ],
        );
    }

    #[test]
    fn each_missing_field_is_rejected_before_any_callback() {
        CALLS.set(0);
        let host = complete();

        for incomplete in [
            Ja2ForecastHost {
                world_day: None,
                ..host
            },
            Ja2ForecastHost {
                env_day: None,
                ..host
            },
            Ja2ForecastHost {
                begin: None,
                ..host
            },
            Ja2ForecastHost {
                options: None,
                ..host
            },
            Ja2ForecastHost {
                minute: None,
                ..host
            },
            Ja2ForecastHost { draw: None, ..host },
            Ja2ForecastHost {
                localize: None,
                ..host
            },
            Ja2ForecastHost { post: None, ..host },
        ] {
            assert_eq!(ja2_event_forecast_day(incomplete), 1);
            assert_eq!(CALLS.get(), 0);
        }
    }

    #[test]
    fn complete_host_returns_success_even_when_all_posts_are_rejected() {
        CALLS.set(0);
        ENV_DAY.set(1);
        MAP_KINDS.with_borrow_mut(Vec::clear);
        POSTS.with_borrow_mut(Vec::clear);

        assert_eq!(ja2_event_forecast_day(complete()), 0);
        assert_eq!(ENV_DAY.get(), 2);
        MAP_KINDS.with_borrow(|kinds| assert_eq!(kinds.as_slice(), &[1]));
        POSTS.with_borrow(|posts| {
            assert_eq!(
                posts.as_slice(),
                &[(1, 100, 3), (0, 105, 3), (1, 100, 254), (0, 105, 254)],
            );
        });

        CALLS.set(0);
        assert_eq!(ja2_event_forecast_day(complete()), 0);
        assert_eq!(CALLS.get(), 2);
    }
}
