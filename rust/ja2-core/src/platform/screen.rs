const ERROR: u32 = 3;
const GAME: u32 = 5;
const MAP: u32 = 9;
const LAPTOP: u32 = 10;
const MSG_BOX: u32 = 14;
const MP_CHAT: u32 = 28;
const NO_PENDING: u32 = 65_535;
const NO_SAMPLE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ScreenAction {
    Invalid = 0,
    Dispatch,
    Pending,
    EndMap,
    ExitLaptop,
    Keep,
    Notify,
    ResetHelp,
    StopRain,
    StartSteady,
    StopSteadyAndFire,
    StopFire,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FrameFlags {
    pub error: bool,
    pub message: bool,
    pub chat: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FramePlan {
    pub action: ScreenAction,
    pub writes: FrameFlags,
}

/// Die Schreibaufträge gelten in der Reihenfolge Fehler, Nachricht, Chat.
/// Die Aktion richtet sich nach den Werten nach diesen Schreibvorgängen.
pub fn plan_frame(current: u32, pending: u32, flags: FrameFlags) -> FramePlan {
    let current = if flags.error { ERROR } else { current };
    let pending = if flags.chat {
        MP_CHAT
    } else if flags.message {
        MSG_BOX
    } else {
        pending
    };

    let action = match (current, pending) {
        (_, NO_PENDING) => ScreenAction::Dispatch,
        (current, pending) if current == pending => ScreenAction::Pending,
        (MAP, target) if !is_overlay(target) => ScreenAction::EndMap,
        (LAPTOP, _) => ScreenAction::ExitLaptop,
        _ => ScreenAction::Pending,
    };

    FramePlan {
        action,
        writes: flags,
    }
}

/// Vergleicht den Framebeginn mit dem nach dem Aufräumen gelesenen Ziel.
/// Auch ein im Rückruf gelöschtes Ziel wird verglichen.
pub fn pending_notification(frame_old: u32, pending: u32) -> ScreenAction {
    notification(frame_old, pending)
}

/// Vergleicht die Rückgabe mit dem nach dem Handler gelesenen aktuellen Wert.
pub fn handler_notification(handler_return: u32, current: u32) -> ScreenAction {
    notification(handler_return, current)
}

fn notification(first: u32, second: u32) -> ScreenAction {
    if first == second {
        ScreenAction::Keep
    } else {
        ScreenAction::Notify
    }
}

fn is_overlay(screen: u32) -> bool {
    matches!(screen, MSG_BOX | MP_CHAT)
}

pub fn transition_help(new: u32, old: u32) -> ScreenAction {
    if is_overlay(new) || is_overlay(old) {
        ScreenAction::Keep
    } else {
        ScreenAction::ResetHelp
    }
}

/// Die Kennung des Regengeräuschs wird erst nach dem Hilfeaufruf gelesen.
pub fn transition_rain(new: u32, rain: u32) -> ScreenAction {
    if new == MAP && rain != NO_SAMPLE {
        ScreenAction::StopRain
    } else {
        ScreenAction::Keep
    }
}

/// Die Kennung des Umgebungstons wird erst nach einem möglichen Regenstopp gelesen.
pub fn transition_steady(new: u32, steady: u32) -> ScreenAction {
    match (new, steady) {
        (GAME, NO_SAMPLE) => ScreenAction::StartSteady,
        (GAME | MSG_BOX, _) => ScreenAction::Keep,
        (_, NO_SAMPLE) => ScreenAction::StopFire,
        _ => ScreenAction::StopSteadyAndFire,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_flags() -> FrameFlags {
        FrameFlags {
            error: false,
            message: false,
            chat: false,
        }
    }

    #[test]
    fn frame_routes_pending_by_source_and_target() {
        for (current, pending, expected) in [
            (MAP, NO_PENDING, ScreenAction::Dispatch),
            (NO_PENDING, NO_PENDING, ScreenAction::Dispatch),
            (MAP, MAP, ScreenAction::Pending),
            (MAP, MSG_BOX, ScreenAction::Pending),
            (MAP, MP_CHAT, ScreenAction::Pending),
            (MAP, LAPTOP, ScreenAction::EndMap),
            (LAPTOP, MAP, ScreenAction::ExitLaptop),
            (LAPTOP, MSG_BOX, ScreenAction::ExitLaptop),
            (LAPTOP, MP_CHAT, ScreenAction::ExitLaptop),
            (LAPTOP, LAPTOP, ScreenAction::Pending),
            (u32::MAX, 0, ScreenAction::Pending),
            (MAP, u32::MAX, ScreenAction::EndMap),
        ] {
            assert_eq!(plan_frame(current, pending, no_flags()).action, expected);
        }
    }

    #[test]
    fn frame_keeps_all_writes_and_uses_the_last_pending_override() {
        let plan = plan_frame(
            LAPTOP,
            MAP,
            FrameFlags {
                error: true,
                message: true,
                chat: true,
            },
        );
        assert_eq!(plan.action, ScreenAction::Pending);
        assert!(plan.writes.error && plan.writes.message && plan.writes.chat);

        let plan = plan_frame(
            MP_CHAT,
            NO_PENDING,
            FrameFlags {
                error: false,
                message: true,
                chat: true,
            },
        );
        assert_eq!(plan.action, ScreenAction::Pending);
        assert!(!plan.writes.error && plan.writes.message && plan.writes.chat);
    }

    #[test]
    fn notifications_compare_the_values_of_their_own_stage() {
        assert_eq!(pending_notification(MAP, MAP), ScreenAction::Keep);
        assert_eq!(pending_notification(MAP, NO_PENDING), ScreenAction::Notify);
        assert_eq!(
            pending_notification(NO_PENDING, NO_PENDING),
            ScreenAction::Keep
        );
        assert_eq!(handler_notification(MAP, MAP), ScreenAction::Keep);
        assert_eq!(handler_notification(MAP, LAPTOP), ScreenAction::Notify);
        assert_eq!(handler_notification(NO_PENDING, MAP), ScreenAction::Notify);
        assert_eq!(handler_notification(u32::MAX, u32::MAX), ScreenAction::Keep);
    }

    #[test]
    fn help_is_suppressed_by_either_overlay_in_either_role() {
        for overlay in [MSG_BOX, MP_CHAT] {
            assert_eq!(transition_help(overlay, MAP), ScreenAction::Keep);
            assert_eq!(transition_help(MAP, overlay), ScreenAction::Keep);
        }
        assert_eq!(transition_help(MSG_BOX, MP_CHAT), ScreenAction::Keep);
        assert_eq!(transition_help(MAP, LAPTOP), ScreenAction::ResetHelp);
        assert_eq!(
            transition_help(NO_PENDING, u32::MAX),
            ScreenAction::ResetHelp
        );
    }

    #[test]
    fn rain_uses_the_sample_sentinel_only_on_entry_to_map() {
        assert_eq!(transition_rain(MAP, NO_SAMPLE), ScreenAction::Keep);
        assert_eq!(transition_rain(MAP, 0), ScreenAction::StopRain);
        assert_eq!(transition_rain(MAP, NO_PENDING), ScreenAction::StopRain);
        assert_eq!(transition_rain(GAME, 0), ScreenAction::Keep);
    }

    #[test]
    fn chat_suppresses_help_but_stops_ambient_sound() {
        for (new, handle, expected) in [
            (GAME, NO_SAMPLE, ScreenAction::StartSteady),
            (GAME, 0, ScreenAction::Keep),
            (MSG_BOX, NO_SAMPLE, ScreenAction::Keep),
            (MSG_BOX, 0, ScreenAction::Keep),
            (MP_CHAT, NO_SAMPLE, ScreenAction::StopFire),
            (MP_CHAT, NO_PENDING, ScreenAction::StopSteadyAndFire),
            (MAP, 0, ScreenAction::StopSteadyAndFire),
            (NO_PENDING, NO_SAMPLE, ScreenAction::StopFire),
        ] {
            assert_eq!(transition_steady(new, handle), expected);
        }
    }
}
