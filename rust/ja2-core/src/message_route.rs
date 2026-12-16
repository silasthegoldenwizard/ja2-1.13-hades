//! Prioritätsregeln für Meldungen, ohne Formatierung oder Seiteneffekte.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Screen,
    Tactical,
    Map,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Priority(u8);

impl Priority {
    pub const INTERFACE: Self = Self(0);
    pub const DIALOG: Self = Self(1);
    pub const MP_SYSTEM: Self = Self(2);
    pub const DEBUG: Self = Self(3);
    pub const UI_FEEDBACK: Self = Self(4);
    pub const ERROR: Self = Self(5);
    pub const BETA: Self = Self(6);
    pub const TEST: Self = Self(7);
    pub const MAP_MIDDLE: Self = Self(8);
    pub const MAP_UPPER: Self = Self(9);
    pub const MAP_LOWER: Self = Self(10);
    pub const SKULL: Self = Self(11);
    pub const CHAT: Self = Self(12);

    pub const fn from_raw(value: u8) -> Self {
        Self(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TacticalFilter {
    Any,
    Exact(i16),
}

impl TacticalFilter {
    pub const fn from_raw(value: i16) -> Self {
        match value {
            -1 => Self::Any,
            value => Self::Exact(value),
        }
    }

    fn accepts(self, priority: Priority) -> bool {
        match self {
            Self::Any => true,
            Self::Exact(value) => value == i16::from(priority.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Build {
    pub debug: bool,
    pub beta: bool,
    pub test: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colors {
    pub input: u16,
    pub debug: u16,
    pub dialogue: u16,
    pub beta: u16,
    pub test: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Before {
    Stop,
    Continue,
    FormatStop,
    FormatFileContinue,
    FormatUiStop,
    FormatSkullStop,
    FormatErrorStop,
    FormatMapPositionStop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Continue,
    Stop,
    DebugPrefix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub color: u16,
    pub before: Before,
    pub after: After,
}

impl Plan {
    const fn before(color: u16, before: Before) -> Self {
        Self {
            color,
            before,
            after: After::Continue,
        }
    }
}

pub fn plan(
    channel: Channel,
    priority: Priority,
    disabled: bool,
    compressed: bool,
    filter: TacticalFilter,
    build: Build,
    colors: Colors,
) -> Plan {
    use Channel::{Map, Screen, Tactical};

    let input = colors.input;
    let stop = Plan::before(input, Before::Stop);

    match channel {
        Tactical => {
            if compressed
                || (disabled && !matches!(priority, Priority::ERROR | Priority::INTERFACE))
                || !filter.accepts(priority)
            {
                return stop;
            }
        }
        Screen | Map => {
            if disabled && matches!(priority, Priority::DEBUG | Priority::BETA | Priority::TEST) {
                return stop;
            }
        }
    }

    match (channel, priority) {
        (_, Priority::BETA) if !(build.beta || build.test) => stop,
        (Screen, Priority::BETA) => Plan::before(colors.beta, Before::Continue),
        (_, Priority::BETA) => Plan::before(colors.beta, Before::FormatFileContinue),

        // Auf der Karte steht der Test-Build-Check erst nach dem Formatieren.
        (Map, Priority::TEST) if !build.test => Plan::before(input, Before::FormatStop),
        (_, Priority::TEST) if !build.test => stop,
        (Screen, Priority::TEST) => Plan::before(colors.test, Before::Continue),
        (_, Priority::TEST) => Plan::before(colors.test, Before::FormatFileContinue),

        (Screen, Priority::DEBUG) if !build.debug => stop,
        // Taktik und Karte initialisieren und formatieren auch ohne Debug-Build.
        (_, Priority::DEBUG) if !build.debug => Plan {
            color: input,
            before: Before::Continue,
            after: After::Stop,
        },
        (Map, Priority::DEBUG) => Plan {
            color: colors.debug,
            before: Before::Continue,
            after: After::DebugPrefix,
        },
        (_, Priority::DEBUG) => Plan::before(colors.debug, Before::Continue),

        (Tactical | Map, Priority::DIALOG) => Plan::before(colors.dialogue, Before::Continue),
        (Map, Priority::UI_FEEDBACK) => Plan::before(input, Before::FormatUiStop),
        (Map, Priority::SKULL) => Plan::before(input, Before::FormatSkullStop),
        (Map, Priority::ERROR) => Plan::before(input, Before::FormatErrorStop),
        (Map, Priority::MAP_MIDDLE | Priority::MAP_UPPER | Priority::MAP_LOWER) => {
            Plan::before(input, Before::FormatMapPositionStop)
        }
        _ => Plan::before(input, Before::Continue),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Channel::{Map, Screen, Tactical};

    const COLORS: Colors = Colors {
        input: 60000,
        debug: 1000,
        dialogue: 2000,
        beta: 3000,
        test: 4000,
    };
    const STOP: Plan = Plan::before(COLORS.input, Before::Stop);
    const NORMAL: Plan = Plan::before(COLORS.input, Before::Continue);
    const CHANNELS: [Channel; 3] = [Screen, Tactical, Map];
    const ALL_FLAGS: Build = Build {
        debug: true,
        beta: true,
        test: true,
    };

    fn route(channel: Channel, priority: Priority, build: Build) -> Plan {
        plan(
            channel,
            priority,
            false,
            false,
            TacticalFilter::Any,
            build,
            COLORS,
        )
    }

    #[test]
    fn beta_und_test_in_allen_builds() {
        // Debug, Beta, Test, Beta erlaubt, Test erlaubt.
        let cases = [
            (false, false, false, false, false),
            (true, false, false, false, false),
            (false, true, false, true, false),
            (true, true, false, true, false),
            (false, false, true, true, true),
            (true, false, true, true, true),
            (false, true, true, true, true),
            (true, true, true, true, true),
        ];
        for (debug, beta, test, allow_beta, allow_test) in cases {
            let build = Build { debug, beta, test };
            for channel in CHANNELS {
                // Dateiaktion und regulärer Durchlauf bedeuten zwei Formatierungen.
                let enabled = if channel == Screen {
                    Before::Continue
                } else {
                    Before::FormatFileContinue
                };
                assert_eq!(
                    route(channel, Priority::BETA, build),
                    if allow_beta {
                        Plan::before(COLORS.beta, enabled)
                    } else {
                        STOP
                    },
                    "{channel:?} {build:?}"
                );
                assert_eq!(
                    route(channel, Priority::TEST, build),
                    if allow_test {
                        Plan::before(COLORS.test, enabled)
                    } else if channel == Map {
                        Plan::before(COLORS.input, Before::FormatStop)
                    } else {
                        STOP
                    },
                    "{channel:?} {build:?}"
                );
            }
        }
    }

    #[test]
    fn debug_abbruch_und_praefix_sind_kanalabhaengig() {
        for beta in [false, true] {
            for test in [false, true] {
                let release = Build {
                    debug: false,
                    beta,
                    test,
                };
                let debug = Build {
                    debug: true,
                    beta,
                    test,
                };
                assert_eq!(route(Screen, Priority::DEBUG, release), STOP);
                for channel in [Tactical, Map] {
                    assert_eq!(
                        route(channel, Priority::DEBUG, release),
                        Plan {
                            after: After::Stop,
                            ..NORMAL
                        }
                    );
                }
                let red = Plan::before(COLORS.debug, Before::Continue);
                assert_eq!(route(Screen, Priority::DEBUG, debug), red);
                assert_eq!(route(Tactical, Priority::DEBUG, debug), red);
                assert_eq!(
                    route(Map, Priority::DEBUG, debug),
                    Plan {
                        after: After::DebugPrefix,
                        ..red
                    }
                );
            }
        }
    }

    #[test]
    fn kartenaktionen_und_dialogfarbe() {
        for (priority, before) in [
            (Priority::UI_FEEDBACK, Before::FormatUiStop),
            (Priority::SKULL, Before::FormatSkullStop),
            (Priority::ERROR, Before::FormatErrorStop),
            (Priority::MAP_MIDDLE, Before::FormatMapPositionStop),
            (Priority::MAP_UPPER, Before::FormatMapPositionStop),
            (Priority::MAP_LOWER, Before::FormatMapPositionStop),
        ] {
            assert_eq!(
                route(Map, priority, Build::default()),
                Plan::before(COLORS.input, before)
            );
            for channel in [Screen, Tactical] {
                assert_eq!(route(channel, priority, Build::default()), NORMAL);
            }
        }

        assert_eq!(route(Screen, Priority::DIALOG, ALL_FLAGS), NORMAL);
        for channel in [Tactical, Map] {
            assert_eq!(
                route(channel, Priority::DIALOG, ALL_FLAGS),
                Plan::before(COLORS.dialogue, Before::Continue)
            );
        }
        for channel in CHANNELS {
            for priority in [Priority::INTERFACE, Priority::MP_SYSTEM, Priority::CHAT] {
                assert_eq!(route(channel, priority, ALL_FLAGS), NORMAL);
            }
        }
    }

    #[test]
    fn deaktivierung_filter_und_kompression_in_kombination() {
        for build in [Build::default(), ALL_FLAGS] {
            for raw in u8::MIN..=u8::MAX {
                let priority = Priority::from_raw(raw);
                for channel in CHANNELS {
                    let ungated = route(channel, priority, build);
                    for disabled in [false, true] {
                        for compressed in [false, true] {
                            for raw_filter in [-32768, -2, -1, i16::from(raw), 256, 32767] {
                                let rejected = match channel {
                                    Tactical => {
                                        compressed
                                            || (disabled
                                                && priority != Priority::INTERFACE
                                                && priority != Priority::ERROR)
                                            || (raw_filter != -1 && raw_filter != i16::from(raw))
                                    }
                                    Screen | Map => {
                                        disabled
                                            && matches!(
                                                priority,
                                                Priority::DEBUG | Priority::BETA | Priority::TEST
                                            )
                                    }
                                };
                                assert_eq!(
                                    plan(
                                        channel,
                                        priority,
                                        disabled,
                                        compressed,
                                        TacticalFilter::from_raw(raw_filter),
                                        build,
                                        COLORS,
                                    ),
                                    if rejected { STOP } else { ungated },
                                    "{channel:?} {build:?} {raw} {disabled} {compressed} {raw_filter}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn unbekannte_prioritaeten_bleiben_unsigned() {
        for raw in 13..=u8::MAX {
            let priority = Priority::from_raw(raw);
            for channel in CHANNELS {
                assert_eq!(route(channel, priority, ALL_FLAGS), NORMAL);
            }
            for (filter, expected) in [
                (-1, NORMAL),
                (i16::from(raw), NORMAL),
                (i16::from(raw) + 1, STOP),
            ] {
                assert_eq!(
                    plan(
                        Tactical,
                        priority,
                        false,
                        false,
                        TacticalFilter::from_raw(filter),
                        ALL_FLAGS,
                        COLORS,
                    ),
                    expected
                );
            }
        }

        assert_eq!(
            plan(
                Tactical,
                Priority::from_raw(254),
                false,
                false,
                TacticalFilter::from_raw(-2),
                ALL_FLAGS,
                COLORS,
            ),
            STOP
        );
    }
}
