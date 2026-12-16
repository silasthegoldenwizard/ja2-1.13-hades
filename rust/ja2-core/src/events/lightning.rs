const NEVER: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LightningState {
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
}

impl Default for LightningState {
    fn default() -> Self {
        Self {
            count: 10,
            index: 0,
            strike: 0,
            next_frame: 0,
            last_update: NEVER,
            visibility_until: NEVER,
            sounds: [0; 10],
            level: 0,
            previous_level: 0,
            progress: 0,
            seen: 0,
            real_ambient: 0,
            requested: 0,
            turn_end: 0,
            was_turn_based: 0,
            last_team: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
    pub state: LightningState,
    pub now: u32,
    pub paused: bool,
    pub turn_based: bool,
    pub ambient: u8,
    pub min_interval: u32,
    pub max_interval: u32,
    pub min_delay: u32,
    pub max_delay: u32,
    pub prolong: u32,
    pub chance: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    Draw(u32),
    Look,
    BeginTurn(u8),
    PlayThunder(u32),
    AddLight(u8),
    SetLight(u8),
    Shadows,
    Render,
}

pub trait Host {
    fn read(&self) -> Snapshot;
    fn write(&mut self, state: LightningState);
    fn invoke(&mut self, effect: Effect) -> u32;
    fn pattern(&self, strike: u32) -> [[u8; 2]; 10];
}

fn invoke(host: &mut impl Host, s: &mut Snapshot, effect: Effect) -> u32 {
    host.write(s.state);
    let result = host.invoke(effect);
    *s = host.read();
    result
}

pub fn tick(host: &mut impl Host) {
    let mut s = host.read();
    advance(host, &mut s);
    host.write(s.state);
}

fn advance(host: &mut impl Host, s: &mut Snapshot) {
    if s.now < s.state.last_update {
        s.state.last_update = 0;
        s.state.sounds.fill(NEVER);
    }
    if s.now < s.state.last_update.wrapping_add(1000 / 60) {
        return;
    }
    s.state.last_update = s.now;

    if s.now > s.state.visibility_until {
        invoke(host, s, Effect::Look);
        s.state.visibility_until = NEVER;
        if s.state.turn_end != 0 {
            let team = s.state.last_team;
            invoke(host, s, Effect::BeginTurn(team));
            s.state.turn_end = 0;
        }
    }

    for slot in 0..s.state.sounds.len() {
        if s.now > s.state.sounds[slot] {
            let offset = invoke(host, s, Effect::Draw(2));
            invoke(host, s, Effect::PlayThunder(offset));
            s.state.sounds[slot] = NEVER;
        }
    }

    if s.paused {
        return;
    }
    if s.turn_based && s.state.progress == 0 {
        if s.state.requested == 0 {
            return;
        }
        s.state.requested = 0;
        s.state.next_frame = 1;
        s.state.count = 0;
        s.state.turn_end = 1;
    }

    s.state.count = s.state.count.wrapping_add(1);
    if s.state.count >= s.state.next_frame.wrapping_add(10) {
        s.state.visibility_until = if s.state.seen != 0 && s.state.was_turn_based != 0 {
            s.now.wrapping_add(s.prolong.wrapping_mul(1000))
        } else {
            s.now
        };
        s.state.progress = 0;
        s.state.seen = 0;
        s.state.count = 0;
        s.state.index = 0;
        s.state.level = 0;
        s.state.previous_level = 0;

        s.state.strike = invoke(host, s, Effect::Draw(3));
        let min = s.min_interval.wrapping_mul(60);
        let range = s.max_interval.wrapping_mul(60).wrapping_sub(min);
        s.state.next_frame = min.wrapping_add(invoke(host, s, Effect::Draw(range)));
        return;
    }
    if s.state.count < s.state.next_frame {
        return;
    }

    if s.state.count == s.state.next_frame {
        if let Some(slot) = s.state.sounds.iter().position(|&due| due == NEVER) {
            // Clang hält die linken Operanden über den Wurf hinweg fest.
            let min = s.min_delay.wrapping_mul(1000);
            let base = s.now.wrapping_add(min);
            let range = s.max_delay.wrapping_mul(1000).wrapping_sub(min);
            s.state.sounds[slot] = base.wrapping_add(invoke(host, s, Effect::Draw(range)));
        }

        s.state.real_ambient = s.ambient;
        s.state.was_turn_based = u8::from(s.turn_based);
        s.state.progress = 1;
        invoke(host, s, Effect::Look);
    }

    if s.state.strike >= 3 {
        return;
    }
    let pattern = host.pattern(s.state.strike);
    let brightness = loop {
        let Some(&[frame, brightness]) = pattern.get(s.state.index as usize) else {
            return;
        };
        if s.state.count <= s.state.next_frame.wrapping_add(u32::from(frame)) {
            break brightness;
        }
        s.state.index = s.state.index.wrapping_add(1);
    };

    s.state.previous_level = s.state.level;
    // Die Referenz bildet das Minimum mit int. Bei Umgebungsstufe 0 wird -1 zu 255.
    s.state.level = (i32::from(s.state.real_ambient) - 1).min(i32::from(brightness)) as u8;

    let level = s.state.level;
    let previous = s.state.previous_level;
    if level != previous {
        let light = if level > previous {
            Effect::AddLight(level.wrapping_sub(previous))
        } else {
            Effect::SetLight(s.state.real_ambient.wrapping_sub(level))
        };
        invoke(host, s, light);
        if s.state.level > 0 {
            invoke(host, s, Effect::Shadows);
        }
        invoke(host, s, Effect::Render);
    }
}

pub fn end_of_turn(host: &mut impl Host, weather: u32, team: u8) -> bool {
    if weather != 2 {
        return true;
    }

    let mut s = host.read();
    let roll = invoke(host, &mut s, Effect::Draw(100));
    if roll >= s.chance || s.state.turn_end != 0 {
        return true;
    }

    s.state.requested = 1;
    s.state.last_team = team;
    host.write(s.state);
    tick(host);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestHost {
        s: Snapshot,
        log: Vec<Effect>,
        react: Option<fn(&mut Self, Effect) -> u32>,
    }

    impl Host for TestHost {
        fn read(&self) -> Snapshot {
            self.s
        }

        fn write(&mut self, state: LightningState) {
            self.s.state = state;
        }

        fn invoke(&mut self, effect: Effect) -> u32 {
            self.log.push(effect);
            self.react.map_or(0, |react| react(self, effect))
        }

        fn pattern(&self, strike: u32) -> [[u8; 2]; 10] {
            assert!(strike < 3);
            let mut table = [[0; 2]; 10];
            for (frame, row) in table.iter_mut().enumerate() {
                row[0] = frame as u8;
            }
            table[0][1] = 15;
            table
        }
    }

    #[test]
    fn first_max_clock_and_wrap() {
        let mut h = TestHost::default();
        h.s.now = NEVER;
        h.s.paused = true;
        tick(&mut h);
        assert_eq!(h.log, [Effect::Draw(2), Effect::PlayThunder(0)].repeat(10));
        assert_eq!(h.s.state.last_update, NEVER);

        h.log.clear();
        h.s.state.sounds[0] = 4;
        h.s.now = 15;
        tick(&mut h);
        assert_eq!(h.s.state.sounds, [NEVER; 10]);
        assert_eq!(h.s.state.last_update, 0);
        h.s.now = 16;
        tick(&mut h);
        assert_eq!(h.s.state.last_update, 16);
        assert!(h.log.is_empty());
    }

    #[test]
    fn thunder_callback_can_change_the_clock_between_slots() {
        let mut h = TestHost::default();
        h.s.now = NEVER;
        h.s.paused = true;
        h.react = Some(|h, effect| {
            if matches!(effect, Effect::PlayThunder(_)) {
                h.s.now = 0;
            }
            0
        });
        tick(&mut h);
        assert_eq!(h.log, [Effect::Draw(2), Effect::PlayThunder(0)]);
        assert_eq!(h.s.state.sounds, [NEVER, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(h.s.state.last_update, NEVER);
        assert_eq!(h.s.now, 0);
    }

    #[test]
    fn update_gate_wraps_before_the_clock_does() {
        let mut h = TestHost::default();
        h.s.paused = true;
        h.s.state.sounds = [NEVER; 10];
        h.s.state.last_update = NEVER - 4;
        h.s.now = NEVER - 3;
        tick(&mut h);
        assert_eq!(h.s.state.last_update, NEVER - 3);
    }

    #[test]
    fn exact_deadlines_and_sound_before_pause() {
        let mut h = TestHost::default();
        h.s.now = 16;
        h.s.min_interval = 1;
        h.s.max_interval = 3;
        h.s.min_delay = 1;
        h.s.max_delay = 3;
        h.s.ambient = 10;
        h.react = Some(|h, effect| match effect {
            Effect::Draw(120) => {
                h.s.min_interval = 9;
                2
            }
            Effect::Draw(2000) => 7,
            Effect::Draw(2) => 1,
            _ => 0,
        });

        tick(&mut h);
        assert_eq!(h.log, [Effect::Draw(3), Effect::Draw(120)]);
        assert_eq!(h.s.state.next_frame, 62);
        assert_eq!(h.s.state.visibility_until, 16);

        h.log.clear();
        h.s.state.count = 61;
        h.s.now = 32;
        tick(&mut h);
        assert_eq!(
            h.log,
            [
                Effect::Look,
                Effect::Draw(2000),
                Effect::Look,
                Effect::AddLight(9),
                Effect::Shadows,
                Effect::Render,
            ]
        );
        assert_eq!(h.s.state.sounds[0], 1039);

        h.log.clear();
        h.s.paused = true;
        h.s.now = 1039;
        tick(&mut h);
        h.s.now = 1054;
        tick(&mut h);
        assert!(h.log.is_empty());
        h.s.now = 1055;
        tick(&mut h);
        assert_eq!(h.log, [Effect::Draw(2), Effect::PlayThunder(1)]);
        assert_eq!(h.s.state.sounds[0], NEVER);
        assert_eq!(h.s.state.count, 62);
    }

    #[test]
    fn turn_request_and_strict_visibility_deadline() {
        let mut h = TestHost::default();
        h.s.now = 16;
        h.s.turn_based = true;
        h.s.chance = 1;
        h.s.prolong = 2;
        h.s.min_delay = 10;
        h.s.max_delay = 10;

        assert!(end_of_turn(&mut h, 1, 7));
        assert!(h.log.is_empty());
        assert!(!end_of_turn(&mut h, 2, 7));
        assert_eq!(h.s.state.requested, 0);
        assert_eq!(h.s.state.turn_end, 1);
        assert_eq!(h.s.state.progress, 1);
        assert_eq!(h.s.state.level, 255);
        assert!(end_of_turn(&mut h, 2, 8));
        assert_eq!(h.s.state.last_team, 7);

        h.s.state.count = 10;
        h.s.state.seen = 5;
        h.s.state.was_turn_based = 9;
        h.s.now = 32;
        tick(&mut h);
        assert_eq!(h.s.state.visibility_until, 2032);
        assert_eq!(h.s.state.seen, 0);

        h.log.clear();
        h.s.now = 2032;
        tick(&mut h);
        assert!(h.log.is_empty());
        h.s.now = 2048;
        tick(&mut h);
        assert_eq!(h.log, [Effect::Look, Effect::BeginTurn(7)]);
        assert_eq!(h.s.state.turn_end, 0);
        assert_eq!(h.s.state.visibility_until, NEVER);
    }

    #[test]
    fn chance_is_late_but_sound_base_is_early() {
        let mut h = TestHost::default();
        h.s.now = 16;
        h.s.turn_based = true;
        h.s.min_delay = 1;
        h.s.max_delay = 3;
        h.react = Some(|h, effect| match effect {
            Effect::Draw(100) => {
                h.s.chance = 100;
                99
            }
            Effect::Draw(2000) => {
                assert_eq!(h.s.state.turn_end, 1);
                h.s.now = 30;
                h.s.min_delay = 8;
                h.s.ambient = 6;
                h.s.state.last_team = 9;
                5
            }
            _ => 0,
        });
        assert!(!end_of_turn(&mut h, 2, 7));
        assert_eq!(h.s.state.sounds[0], 1021);
        assert_eq!(h.s.state.real_ambient, 6);
        assert_eq!(h.s.state.last_team, 9);
    }

    #[test]
    fn rereads_state_after_nested_light_effect() {
        let mut h = TestHost::default();
        h.s.now = 16;
        h.s.ambient = 10;
        h.s.min_delay = 1;
        h.s.max_delay = 1;
        h.s.state.count = 0;
        h.s.state.next_frame = 1;
        h.react = Some(|h, effect| {
            match effect {
                Effect::AddLight(9) => {
                    assert_eq!(h.s.state.level, 9);
                    h.s.state.level = 0;
                    h.s.state.requested = 9;
                    h.s.now = 32;
                    h.s.paused = true;
                    tick(h);
                }
                Effect::Render => {
                    assert_eq!(h.s.state.last_update, 32);
                    assert_eq!(h.s.state.requested, 9);
                    h.s.state.last_team = 77;
                }
                _ => {}
            }
            0
        });
        tick(&mut h);
        assert_eq!(
            h.log,
            [
                Effect::Draw(0),
                Effect::Look,
                Effect::AddLight(9),
                Effect::Render
            ]
        );
        assert_eq!(h.s.state.level, 0);
        assert_eq!(h.s.state.last_team, 77);
    }

    #[test]
    fn invalid_pattern_coordinates_do_not_access_the_table() {
        for (strike, index) in [(3, 0), (0, u32::MAX)] {
            let mut h = TestHost::default();
            h.s.now = 16;
            h.s.state.strike = strike;
            h.s.state.index = index;
            h.s.state.next_frame = 1;
            h.s.state.count = 1;
            tick(&mut h);
            assert_eq!(h.s.state.count, 2);
            assert!(h.log.is_empty());
        }
    }
}
