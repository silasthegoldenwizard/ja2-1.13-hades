use ja2_core::platform::fade;

const FADE_IN_REALFADE: i8 = 12;
const FADE_OUT_REALFADE: i8 = 5;

#[repr(C)]
#[derive(Default)]
pub struct Ja2FadeRequest {
    pub kind: i8,
    pub value: i8,
    pub delay: u8,
    pub begin: u8,
}

#[repr(C)]
pub struct Ja2FadeCallback {
    pub consume: u8,
    pub invoke: u8,
    pub clear: u8,
    pub success: u8,
}

#[repr(C)]
#[derive(Default)]
pub struct Ja2FadeSetup {
    pub limit: i16,
    pub shown: i16,
    pub active: u8,
    pub prepare: u8,
}

#[repr(C)]
pub struct Ja2FadeStep {
    pub count: i16,
    pub finish: u8,
    pub black: u8,
}

fn direction(incoming: u8) -> fade::Direction {
    if incoming != 0 {
        fade::Direction::In
    } else {
        fade::Direction::Out
    }
}

fn decode_kind(kind: i8) -> Option<fade::Direction> {
    match kind {
        FADE_IN_REALFADE => Some(fade::Direction::In),
        FADE_OUT_REALFADE => Some(fade::Direction::Out),
        _ => None,
    }
}

fn encode_kind(direction: fade::Direction) -> i8 {
    match direction {
        fade::Direction::In => FADE_IN_REALFADE,
        fade::Direction::Out => FADE_OUT_REALFADE,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_fade_request(incoming: u8, requested: u8) -> Ja2FadeRequest {
    let Some(request) = fade::request(direction(incoming), requested != 0) else {
        return Ja2FadeRequest::default();
    };
    Ja2FadeRequest {
        kind: encode_kind(request.direction),
        value: request.value,
        delay: request.delay,
        begin: 1,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_fade_callback(incoming: u8, done: u8, hook: u8) -> Ja2FadeCallback {
    let result = fade::callback(direction(incoming), done != 0, hook != 0);
    Ja2FadeCallback {
        consume: u8::from(result.consume),
        invoke: u8::from(result.invoke),
        clear: u8::from(result.clear),
        success: u8::from(result.success),
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_fade_setup(kind: i8) -> Ja2FadeSetup {
    let Some(direction) = decode_kind(kind) else {
        return Ja2FadeSetup::default();
    };
    let setup = fade::setup(direction);
    Ja2FadeSetup {
        limit: setup.limit,
        shown: setup.shown,
        active: 1,
        prepare: u8::from(setup.prepare),
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_fade_due(now: u32, base: u32, delay: u32) -> u8 {
    u8::from(fade::due(now, base, delay))
}

#[no_mangle]
pub extern "C" fn ja2_platform_fade_step(count: i16, limit: i16, kind: i8) -> Ja2FadeStep {
    let step = fade::step(count, limit, decode_kind(kind));
    Ja2FadeStep {
        count: step.count,
        finish: u8::from(step.finish),
        black: u8::from(step.black),
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_fade_shade(shown: i16, count: i16, limit: i16, pass: i32) -> u8 {
    let check = if pass == -1 {
        fade::ShadeCheck::NewFrame { shown }
    } else {
        fade::ShadeCheck::Pass(pass)
    };
    u8::from(fade::shade(count, limit, check))
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::size_of;

    #[test]
    fn record_sizes() {
        assert_eq!(size_of::<Ja2FadeRequest>(), 4);
        assert_eq!(size_of::<Ja2FadeCallback>(), 4);
        assert_eq!(size_of::<Ja2FadeSetup>(), 6);
        assert_eq!(size_of::<Ja2FadeStep>(), 4);
    }

    #[test]
    fn request_and_setup_encoding() {
        for (incoming, requested, expected) in [
            (255, 0, (0, 0, 0, 0)),
            (255, 2, (12, 35, 5, 1)),
            (0, 255, (5, 35, 5, 1)),
        ] {
            let r = ja2_platform_fade_request(incoming, requested);
            assert_eq!((r.kind, r.value, r.delay, r.begin), expected);
        }

        for kind in i8::MIN..=i8::MAX {
            let expected = match kind {
                12 => (8, -1, 1, 1),
                5 => (10, -1, 1, 0),
                _ => (0, 0, 0, 0),
            };
            let s = ja2_platform_fade_setup(kind);
            assert_eq!((s.limit, s.shown, s.active, s.prepare), expected);
        }
    }

    #[test]
    fn callback_and_shade_encoding() {
        for (incoming, done, hook, expected) in [
            (255, 0, 2, (0, 0, 0, 0)),
            (0, 2, 0, (1, 0, 0, 0)),
            (2, 255, 0, (1, 0, 1, 1)),
            (0, 255, 2, (1, 1, 1, 1)),
        ] {
            let c = ja2_platform_fade_callback(incoming, done, hook);
            assert_eq!((c.consume, c.invoke, c.clear, c.success), expected);
        }

        assert_eq!(ja2_platform_fade_shade(0, 1, 0, -1), 1);
        assert_eq!(ja2_platform_fade_shade(1, 1, 8, -1), 0);
        assert_eq!(ja2_platform_fade_shade(1, 1, 8, 0), 1);
        assert_eq!(ja2_platform_fade_shade(0, 1, 8, 7), 0);
        assert_eq!(ja2_platform_fade_shade(0, 1, 8, -2), 0);
    }
}
