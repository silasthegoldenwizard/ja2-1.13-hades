//! Jeder Aufruf bestimmt den nächsten Plattformschritt. Der Aufrufer führt
//! die Aktion aus und liest Bedingungen erst auf die jeweilige Abfrage hin.

mod action;
pub mod bink;
pub mod fade;
pub mod intro;
pub mod loading;
pub mod menu;
pub mod panel;
pub mod player;
pub mod progress;
pub mod runtime;
pub mod screen;
pub mod smkaudio;
pub mod smkplay;
pub mod splash;
pub mod widgets;

pub use action::PlatformAction;

use PlatformAction::*;

const ALL: &[PlatformAction] = &[
    Done,
    Boot,
    CheckArguments,
    FailArguments,
    Validate,
    Configure,
    Debug,
    Memory,
    File,
    Objects,
    Video,
    Input,
    Vfs,
    SaveDirectory,
    MultiSaveDirectory,
    CheckStructure,
    LoadStructure,
    CheckXml,
    CheckExport,
    Export,
    Import,
    Splash,
    Clock,
    Fonts,
    CheckNoSound,
    DisableSound,
    Sound,
    Music,
    GameClock,
    AttachFrame,
    Game,
    Stop,
    CheckShuttingDown,
    MarkStopped,
    ClearTimers,
    DetachFrame,
    CheckGameClock,
    StopGameClock,
    CheckStreams,
    ServiceStreams,
    CheckGame,
    StopGame,
    CheckAttempt,
    CloseLua,
    StopButtons,
    StopMouse,
    CheckSound,
    StopSound,
    CheckMusic,
    StopMusic,
    CheckFonts,
    StopFonts,
    CheckClock,
    StopClock,
    CheckInput,
    StopInput,
    CheckVideo,
    StopVideo,
    StopSurfaces,
    CheckObjects,
    StopObjects,
    CheckFile,
    StopFile,
    CheckVfs,
    FlushLog,
    StopVfs,
    ClearAllocator,
    CheckMemory,
    StopMemory,
    CheckDebug,
    StopDebug,
    Create,
    CheckClockExists,
    CreateClock,
    CreateFrame,
];

impl PlatformAction {
    pub fn from_id(id: u8) -> Option<Self> {
        ALL.get(usize::from(id)).copied()
    }
}

/// Nur auf eine Abfrage folgt `Some`. Für Effekte, bei denen der Aufrufer
/// abbricht, wird keine Fortsetzung angefordert.
pub fn next(previous: PlatformAction, answer: Option<bool>) -> PlatformAction {
    if let Some(answer) = answer {
        let (on_true, on_false) = match previous {
            CheckArguments => (FailArguments, Validate),
            CheckStructure => (LoadStructure, CheckXml),
            CheckXml => (CheckExport, Splash),
            CheckExport => (Export, Import),
            CheckNoSound => (DisableSound, Sound),
            CheckShuttingDown => (Done, MarkStopped),
            CheckGameClock => (StopGameClock, CheckStreams),
            CheckStreams => (ServiceStreams, CheckGame),
            CheckGame => (StopGame, CheckAttempt),
            CheckAttempt => (CloseLua, CheckSound),
            CheckSound => (StopSound, CheckMusic),
            CheckMusic => (StopMusic, CheckFonts),
            CheckFonts => (StopFonts, CheckClock),
            CheckClock => (StopClock, CheckInput),
            CheckInput => (StopInput, CheckVideo),
            CheckVideo => (StopVideo, StopSurfaces),
            CheckObjects => (StopObjects, CheckFile),
            CheckFile => (StopFile, CheckVfs),
            CheckVfs => (FlushLog, CheckMemory),
            CheckMemory => (StopMemory, CheckDebug),
            CheckDebug => (StopDebug, Done),
            CheckClockExists => (Done, CreateClock),
            _ => return Invalid,
        };
        return if answer { on_true } else { on_false };
    }

    match previous {
        Boot => CheckArguments,
        Validate => Configure,
        Configure => Debug,
        Debug => Memory,
        Memory => File,
        File => Objects,
        Objects => Video,
        Video => Input,
        Input => Vfs,
        Vfs => SaveDirectory,
        SaveDirectory => MultiSaveDirectory,
        MultiSaveDirectory => CheckStructure,
        LoadStructure => CheckXml,
        Export => Import,
        Import => Splash,
        Splash => Clock,
        Clock => Fonts,
        Fonts => CheckNoSound,
        DisableSound => Sound,
        Sound => Music,
        Music => GameClock,
        GameClock => AttachFrame,
        AttachFrame => Game,
        Game => Done,

        Stop => CheckShuttingDown,
        MarkStopped => ClearTimers,
        ClearTimers => DetachFrame,
        DetachFrame => CheckGameClock,
        StopGameClock => CheckStreams,
        ServiceStreams => CheckGame,
        StopGame => CheckAttempt,
        CloseLua => StopButtons,
        StopButtons => StopMouse,
        StopMouse => CheckSound,
        StopSound => CheckMusic,
        StopMusic => CheckFonts,
        StopFonts => CheckClock,
        StopClock => CheckInput,
        StopInput => CheckVideo,
        StopVideo => StopSurfaces,
        StopSurfaces => CheckObjects,
        StopObjects => CheckFile,
        StopFile => CheckVfs,
        FlushLog => StopVfs,
        StopVfs => ClearAllocator,
        ClearAllocator => CheckMemory,
        StopMemory => CheckDebug,
        StopDebug => Done,

        Create => CheckClockExists,
        CreateClock => CreateFrame,
        CreateFrame => Done,
        _ => Invalid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discriminants_and_ids() {
        assert_eq!(ALL.len(), usize::from(CreateFrame as u8) + 1);
        assert_eq!(Invalid as u8, 255);
        for (id, &action) in ALL.iter().enumerate() {
            assert_eq!(usize::from(action as u8), id);
            assert_eq!(PlatformAction::from_id(id as u8), Some(action));
        }
        for id in ALL.len()..=usize::from(u8::MAX) {
            assert_eq!(PlatformAction::from_id(id as u8), None);
        }
    }

    #[test]
    fn exact_paths() {
        let cases: &[(&[PlatformAction], &[bool])] = &[
            (
                &[
                    Boot,
                    CheckArguments,
                    Validate,
                    Configure,
                    Debug,
                    Memory,
                    File,
                    Objects,
                    Video,
                    Input,
                    Vfs,
                    SaveDirectory,
                    MultiSaveDirectory,
                    CheckStructure,
                    LoadStructure,
                    CheckXml,
                    CheckExport,
                    Export,
                    Import,
                    Splash,
                    Clock,
                    Fonts,
                    CheckNoSound,
                    Sound,
                    Music,
                    GameClock,
                    AttachFrame,
                    Game,
                    Done,
                ],
                &[false, true, true, true, false],
            ),
            (
                &[
                    Boot,
                    CheckArguments,
                    Validate,
                    Configure,
                    Debug,
                    Memory,
                    File,
                    Objects,
                    Video,
                    Input,
                    Vfs,
                    SaveDirectory,
                    MultiSaveDirectory,
                    CheckStructure,
                    CheckXml,
                    Splash,
                    Clock,
                    Fonts,
                    CheckNoSound,
                    DisableSound,
                    Sound,
                    Music,
                    GameClock,
                    AttachFrame,
                    Game,
                    Done,
                ],
                &[false, false, false, true],
            ),
            (&[Boot, CheckArguments, FailArguments], &[true]),
            (&[CheckXml, CheckExport, Import, Splash], &[true, false]),
            (
                &[
                    Stop,
                    CheckShuttingDown,
                    MarkStopped,
                    ClearTimers,
                    DetachFrame,
                    CheckGameClock,
                    StopGameClock,
                    CheckStreams,
                    ServiceStreams,
                    CheckGame,
                    StopGame,
                    CheckAttempt,
                    CloseLua,
                    StopButtons,
                    StopMouse,
                    CheckSound,
                    StopSound,
                    CheckMusic,
                    StopMusic,
                    CheckFonts,
                    StopFonts,
                    CheckClock,
                    StopClock,
                    CheckInput,
                    StopInput,
                    CheckVideo,
                    StopVideo,
                    StopSurfaces,
                    CheckObjects,
                    StopObjects,
                    CheckFile,
                    StopFile,
                    CheckVfs,
                    FlushLog,
                    StopVfs,
                    ClearAllocator,
                    CheckMemory,
                    StopMemory,
                    CheckDebug,
                    StopDebug,
                    Done,
                ],
                &[
                    false, true, true, true, true, true, true, true, true, true, true, true, true,
                    true, true, true,
                ],
            ),
            (
                &[
                    Stop,
                    CheckShuttingDown,
                    MarkStopped,
                    ClearTimers,
                    DetachFrame,
                    CheckGameClock,
                    CheckStreams,
                    CheckGame,
                    CheckAttempt,
                    CheckSound,
                    CheckMusic,
                    CheckFonts,
                    CheckClock,
                    CheckInput,
                    CheckVideo,
                    StopSurfaces,
                    CheckObjects,
                    CheckFile,
                    CheckVfs,
                    CheckMemory,
                    CheckDebug,
                    Done,
                ],
                &[false; 16],
            ),
            (&[Stop, CheckShuttingDown, Done], &[true]),
            (
                &[Create, CheckClockExists, CreateClock, CreateFrame, Done],
                &[false],
            ),
            (&[Create, CheckClockExists, Done], &[true]),
        ];

        for &(path, answers) in cases {
            let mut answers = answers.iter().copied();
            for pair in path.windows(2) {
                let previous = pair[0];
                let effect_next = next(previous, None);
                let actual = if effect_next == Invalid {
                    next(
                        previous,
                        Some(answers.next().expect("missing predicate answer")),
                    )
                } else {
                    effect_next
                };
                assert_eq!(actual, pair[1], "{previous:?}");
            }
            assert_eq!(answers.next(), None);
        }
    }

    #[test]
    fn predicate_validation() {
        let questions = [
            CheckArguments,
            CheckStructure,
            CheckXml,
            CheckExport,
            CheckNoSound,
            CheckShuttingDown,
            CheckGameClock,
            CheckStreams,
            CheckGame,
            CheckAttempt,
            CheckSound,
            CheckMusic,
            CheckFonts,
            CheckClock,
            CheckInput,
            CheckVideo,
            CheckObjects,
            CheckFile,
            CheckVfs,
            CheckMemory,
            CheckDebug,
            CheckClockExists,
        ];

        for previous in ALL.iter().copied().chain([Invalid]) {
            let question = questions.contains(&previous);
            let terminal = matches!(previous, Done | Invalid | FailArguments);
            assert_eq!(
                next(previous, None) == Invalid,
                question || terminal,
                "{previous:?}"
            );
            for answer in [false, true] {
                assert_eq!(
                    next(previous, Some(answer)) != Invalid,
                    question,
                    "{previous:?}"
                );
            }
        }
    }
}
