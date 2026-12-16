//! Wert-ABI für die Meldungsplanung.

use ja2_core::message_route::{
    self, After, Before, Build, Channel, Colors, Priority, TacticalFilter,
};

#[repr(C)]
pub struct Ja2MessagePlan {
    pub color: u16,
    pub before: u8,
    pub after: u8,
}

#[no_mangle]
pub extern "C" fn ja2_save_message_plan(
    channel: u8,
    priority: u8,
    disabled: u8,
    compressed: u8,
    filter: i16,
    build: u8,
    color: u16,
    debug_color: u16,
    dialogue_color: u16,
    beta_color: u16,
    test_color: u16,
) -> Ja2MessagePlan {
    let invalid = Ja2MessagePlan {
        color,
        before: 255,
        after: 0,
    };
    if compressed > 1 || build > 7 {
        return invalid;
    }
    let channel = match channel {
        0 => Channel::Screen,
        1 => Channel::Tactical,
        2 => Channel::Map,
        _ => return invalid,
    };

    let plan = message_route::plan(
        channel,
        Priority::from_raw(priority),
        disabled == 1,
        compressed == 1,
        TacticalFilter::from_raw(filter),
        Build {
            debug: build & 1 != 0,
            beta: build & 2 != 0,
            test: build & 4 != 0,
        },
        Colors {
            input: color,
            debug: debug_color,
            dialogue: dialogue_color,
            beta: beta_color,
            test: test_color,
        },
    );

    Ja2MessagePlan {
        color: plan.color,
        before: match plan.before {
            Before::Stop => 0,
            Before::Continue => 1,
            Before::FormatStop => 2,
            Before::FormatFileContinue => 3,
            Before::FormatUiStop => 4,
            Before::FormatSkullStop => 5,
            Before::FormatErrorStop => 6,
            Before::FormatMapPositionStop => 7,
        },
        after: match plan.after {
            After::Continue => 0,
            After::Stop => 1,
            After::DebugPrefix => 2,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abi(
        channel: u8,
        priority: u8,
        disabled: u8,
        compressed: u8,
        filter: i16,
        build: u8,
    ) -> (u16, u8, u8) {
        let result = ja2_save_message_plan(
            channel, priority, disabled, compressed, filter, build, 65535, 501, 502, 503, 504,
        );
        (result.color, result.before, result.after)
    }

    #[test]
    fn ungueltige_metadaten_auch_auf_nicht_taktischen_kanaelen() {
        for channel in 3..=u8::MAX {
            assert_eq!(abi(channel, 0, 0, 0, -1, 0), (65535, 255, 0));
        }
        for channel in 0..=2 {
            for compressed in 2..=u8::MAX {
                assert_eq!(abi(channel, 0, 0, compressed, -1, 0), (65535, 255, 0));
            }
            for build in 8..=u8::MAX {
                assert_eq!(abi(channel, 0, 0, 0, -1, build), (65535, 255, 0));
            }
        }
    }

    #[test]
    fn nur_eins_deaktiviert() {
        for disabled in u8::MIN..=u8::MAX {
            for channel in 0..=2 {
                let expected = if disabled == 1 {
                    (65535, 0, 0)
                } else if channel == 0 {
                    (503, 1, 0)
                } else {
                    (503, 3, 0)
                };
                assert_eq!(abi(channel, 6, disabled, 0, -1, 2), expected);
            }
        }
    }

    #[test]
    fn drahtwerte_fuer_aktionen_farben_und_filter() {
        assert_eq!(abi(0, 3, 0, 0, -1, 0), (65535, 0, 0));
        assert_eq!(abi(1, 3, 0, 0, -1, 0), (65535, 1, 1));
        assert_eq!(abi(2, 3, 0, 0, -1, 0), (65535, 1, 1));
        assert_eq!(abi(2, 3, 0, 0, -1, 1), (501, 1, 2));
        assert_eq!(abi(1, 1, 0, 0, -1, 0), (502, 1, 0));
        assert_eq!(abi(2, 7, 0, 0, -1, 2), (65535, 2, 0));
        assert_eq!(abi(2, 7, 0, 0, -1, 4), (504, 3, 0));
        for (priority, before) in [(4, 4), (11, 5), (5, 6), (8, 7), (9, 7), (10, 7)] {
            assert_eq!(abi(2, priority, 0, 1, -2, 0), (65535, before, 0));
        }
        assert_eq!(abi(1, 254, 0, 0, -2, 0), (65535, 0, 0));
        assert_eq!(abi(1, 254, 0, 0, 254, 0), (65535, 1, 0));
        assert_eq!(abi(1, 255, 0, 0, 255, 0), (65535, 1, 0));
        assert_eq!(abi(1, 255, 0, 0, -1, 0), (65535, 1, 0));
    }
}
