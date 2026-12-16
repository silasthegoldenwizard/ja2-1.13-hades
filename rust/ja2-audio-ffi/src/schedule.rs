// FFI crate: src/schedule.rs

use ja2_core::audio::schedule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ja2AudioRandom {
    pub time_min: u32,
    pub time_max: u32,
    pub volume_min: u32,
    pub volume_max: u32,
    pub pan_min: u32,
    pub pan_max: u32,
    pub priority: u32,
    pub instances: u32,
}

#[repr(C)]
pub struct Ja2AudioRandomResult {
    pub ok: u32,
    pub value: Ja2AudioRandom,
}

#[repr(C)]
pub struct Ja2AudioThrottle {
    pub until: [u64; 128],
    pub matching: [u8; 128],
}

#[repr(C)]
pub struct Ja2AudioThrottleResult {
    pub slot: u32,
    pub cursor: u32,
    pub until: u64,
}

impl From<Ja2AudioRandom> for schedule::Random {
    fn from(value: Ja2AudioRandom) -> Self {
        Self {
            time_min: value.time_min,
            time_max: value.time_max,
            volume_min: value.volume_min,
            volume_max: value.volume_max,
            pan_min: value.pan_min,
            pan_max: value.pan_max,
            priority: value.priority,
            instances: value.instances,
        }
    }
}

impl From<schedule::Random> for Ja2AudioRandom {
    fn from(value: schedule::Random) -> Self {
        Self {
            time_min: value.time_min,
            time_max: value.time_max,
            volume_min: value.volume_min,
            volume_max: value.volume_max,
            pan_min: value.pan_min,
            pan_max: value.pan_max,
            priority: value.priority,
            instances: value.instances,
        }
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_random(raw: Ja2AudioRandom, volume: u32) -> Ja2AudioRandomResult {
    match schedule::random(raw.into(), volume) {
        Some(value) => Ja2AudioRandomResult {
            ok: 1,
            value: value.into(),
        },
        None => Ja2AudioRandomResult { ok: 0, value: raw },
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_pending(
    flags: u32,
    next: u64,
    now: u64,
    count: u32,
    instances: u32,
) -> u32 {
    u32::from(schedule::pending(flags, next, now, count, instances))
}

#[no_mangle]
pub extern "C" fn ja2_audio_throttle(
    state: Ja2AudioThrottle,
    now: u64,
    cursor: u32,
) -> Ja2AudioThrottleResult {
    match schedule::throttle(&state.until, &state.matching, now, cursor) {
        schedule::Throttle::Blocked => Ja2AudioThrottleResult {
            slot: u32::MAX,
            cursor,
            until: 0,
        },
        schedule::Throttle::Scheduled {
            slot,
            cursor,
            until,
        } => Ja2AudioThrottleResult {
            slot,
            cursor,
            until,
        },
    }
}

#[no_mangle]
pub extern "C" fn ja2_audio_position(now: u64, started: u32) -> u32 {
    schedule::position(now, started)
}
