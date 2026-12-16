use ja2_core::platform::loading;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2LoadingChoice {
    pub action: u8,
    pub id: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2LoadingSource {
    pub route: u8,
    pub fixed: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2LoadingField {
    pub id: u8,
    pub field: u8,
    pub use_format: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Ja2LoadingCandidate {
    pub suffix: [u8; 10],
    pub length: u8,
    pub format: u8,
    pub probe: u8,
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_id(
    phase: u8,
    sector: u8,
    depth: i8,
    night: u8,
    value: u8,
) -> Ja2LoadingChoice {
    use loading::{IdChoice, IdInput, Terrain};

    let input = match phase {
        0 => IdInput::Start {
            external: value != 0,
        },
        1 => IdInput::ExternalGameStart(value != 0),
        2 => IdInput::ExternalGameStartAgain(value != 0),
        3 => IdInput::FixedA9GameStart(value != 0),
        4 => IdInput::Terrain(Terrain::from_byte(value)),
        5 => IdInput::TownRandom(value != 0),
        _ => return Ja2LoadingChoice { action: 255, id: 0 },
    };

    let (action, id) = match loading::choose_id(sector, depth, night != 0, input) {
        IdChoice::Return(id) => (0, id.to_byte()),
        IdChoice::AskExternalGameStart => (1, 0),
        IdChoice::AskExternalGameStartAgain => (2, 0),
        IdChoice::AskFixedA9GameStart => (3, 0),
        IdChoice::ReadTerrain => (4, 0),
        IdChoice::DrawTownRandom => (5, 0),
        IdChoice::AssertTerrain(id) => (6, id.to_byte()),
        IdChoice::AssertDepth(id) => (7, id.to_byte()),
    };
    Ja2LoadingChoice { action, id }
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_source(id: u8, named: u8) -> Ja2LoadingSource {
    use loading::{ScreenId, Source};

    let (route, fixed) = match loading::choose_source(ScreenId::from_byte(id), named != 0) {
        Source::Fixed(index) => (0, index.to_byte()),
        Source::Heli => (1, 0),
        Source::LuaUnderground => (2, 0),
        Source::XmlRow => (3, 0),
    };
    Ja2LoadingSource { route, fixed }
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_field(
    id: u8,
    alternate: u8,
    has_format: u8,
) -> Ja2LoadingField {
    use loading::{ScreenId, XmlField};

    let choice = loading::choose_field(ScreenId::from_byte(id), alternate != 0, has_format != 0);
    let field = match choice.field {
        None => 0,
        Some(XmlField::Day) => 1,
        Some(XmlField::DayAlt) => 2,
        Some(XmlField::Night) => 3,
    };
    Ja2LoadingField {
        id: choice.id.to_byte(),
        field,
        use_format: u8::from(choice.use_format),
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_candidate(
    resolution: u32,
    attempt: u8,
) -> Ja2LoadingCandidate {
    let mut result = Ja2LoadingCandidate {
        suffix: [0; 10],
        length: 0,
        format: 0,
        probe: 0,
    };
    if let Some(candidate) = loading::choose_candidate(resolution, attempt) {
        for (dst, &src) in result.suffix.iter_mut().zip(candidate.suffix) {
            *dst = src;
            result.length += 1;
        }
        result.format = match candidate.format {
            loading::ImageFormat::Png => 1,
            loading::ImageFormat::Sti => 2,
        };
        result.probe = u8::from(candidate.probe);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of, size_of};

    #[test]
    fn abi_layout() {
        assert_eq!(
            (
                size_of::<Ja2LoadingChoice>(),
                align_of::<Ja2LoadingChoice>()
            ),
            (2, 1)
        );
        assert_eq!(
            (
                size_of::<Ja2LoadingSource>(),
                align_of::<Ja2LoadingSource>()
            ),
            (2, 1)
        );
        assert_eq!(
            (size_of::<Ja2LoadingField>(), align_of::<Ja2LoadingField>()),
            (3, 1)
        );
        assert_eq!(
            (
                size_of::<Ja2LoadingCandidate>(),
                align_of::<Ja2LoadingCandidate>()
            ),
            (13, 1)
        );
    }

    #[test]
    fn external_phase_sequence_accepts_noncanonical_true() {
        let call = |phase, value| ja2_platform_loading_id(phase, 255, i8::MIN, 128, value);
        let mut step = call(0, 255);
        assert_eq!(step, Ja2LoadingChoice { action: 1, id: 0 });
        step = call(step.action, 2);
        assert_eq!(step, Ja2LoadingChoice { action: 2, id: 0 });
        assert_eq!(call(step.action, 0), Ja2LoadingChoice { action: 0, id: 44 });
        assert_eq!(
            call(step.action, 128),
            Ja2LoadingChoice { action: 0, id: 45 }
        );
        assert_eq!(call(1, 0), Ja2LoadingChoice { action: 0, id: 48 });
        assert_eq!(call(255, 255), Ja2LoadingChoice { action: 255, id: 0 });
    }

    #[test]
    fn fixed_phase_sequences_and_assertions() {
        let a9 = |phase, value| ja2_platform_loading_id(phase, 8, 0, 255, value);
        let start = a9(0, 0);
        assert_eq!(start, Ja2LoadingChoice { action: 3, id: 0 });
        assert_eq!(a9(start.action, 0), Ja2LoadingChoice { action: 0, id: 36 });
        assert_eq!(a9(start.action, 2), Ja2LoadingChoice { action: 0, id: 17 });

        let town = |phase, value| ja2_platform_loading_id(phase, 255, 0, 0, value);
        let mut step = town(0, 0);
        assert_eq!(step, Ja2LoadingChoice { action: 4, id: 0 });
        step = town(step.action, 0);
        assert_eq!(step, Ja2LoadingChoice { action: 5, id: 0 });
        assert_eq!(
            town(step.action, 255),
            Ja2LoadingChoice { action: 0, id: 3 }
        );
        assert_eq!(town(4, 23), Ja2LoadingChoice { action: 0, id: 7 });
        assert_eq!(town(4, 255), Ja2LoadingChoice { action: 6, id: 1 });
        assert_eq!(
            ja2_platform_loading_id(0, 255, i8::MIN, 2, 0),
            Ja2LoadingChoice { action: 7, id: 9 }
        );
    }

    #[test]
    fn routes_and_xml_fields() {
        for (id, named, route, fixed) in [
            (42, 255, 0, 42),
            (43, 0, 0, 0),
            (45, 128, 1, 0),
            (48, 2, 2, 0),
            (46, 2, 3, 0),
            (47, 255, 3, 0),
            (255, 255, 0, 0),
        ] {
            assert_eq!(
                ja2_platform_loading_source(id, named),
                Ja2LoadingSource { route, fixed }
            );
        }

        for (id, alternate, has_format, expected_id, field, use_format) in [
            (43, 0, 255, 43, 1, 0),
            (43, 2, 0, 46, 2, 0),
            (44, 255, 128, 47, 3, 1),
            (46, 0, 0, 46, 2, 0),
            (47, 0, 0, 47, 3, 0),
            (47, 2, 255, 47, 3, 1),
            (255, 255, 0, 255, 0, 0),
        ] {
            assert_eq!(
                ja2_platform_loading_field(id, alternate, has_format),
                Ja2LoadingField {
                    id: expected_id,
                    field,
                    use_format,
                }
            );
        }
    }

    #[test]
    fn candidate_bytes_and_probe_flags() {
        let empty = |format, probe| Ja2LoadingCandidate {
            suffix: [0; 10],
            length: 0,
            format,
            probe,
        };
        assert_eq!(ja2_platform_loading_candidate(0, 0), empty(1, 1));
        assert_eq!(ja2_platform_loading_candidate(0, 1), empty(2, 1));
        assert_eq!(
            ja2_platform_loading_candidate(1, 0),
            Ja2LoadingCandidate {
                suffix: *b"_960x540\0\0",
                length: 8,
                format: 1,
                probe: 1,
            }
        );
        assert_eq!(
            ja2_platform_loading_candidate(24, 1),
            Ja2LoadingCandidate {
                suffix: *b"_2560x1600",
                length: 10,
                format: 2,
                probe: 1,
            }
        );
        for (resolution, tail) in [(0, 50), (24, 2), (25, 0), (u32::MAX, 0)] {
            assert_eq!(
                ja2_platform_loading_candidate(resolution, tail),
                empty(1, 1)
            );
            assert_eq!(
                ja2_platform_loading_candidate(resolution, tail + 1),
                empty(2, 0)
            );
            assert_eq!(
                ja2_platform_loading_candidate(resolution, tail + 2),
                empty(0, 0)
            );
            assert_eq!(
                ja2_platform_loading_candidate(resolution, u8::MAX),
                empty(0, 0)
            );
        }
    }
}

#[repr(C)]
pub struct Ja2LoadingRect {
    pub left: i32,
    pub right: i32,
    pub bottom: i32,
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_render(phase: u8, value: u8) -> u8 {
    use loading::{RenderAction, RenderEvent};
    let event = match phase {
        0 => RenderEvent::Start { repair: value != 0 },
        1 => RenderEvent::FileChecked { found: value != 0 },
        2 => RenderEvent::Added {
            success: value != 0,
        },
        3 | 4 => RenderEvent::MessageDrawn,
        5 => RenderEvent::ImageDrawn,
        6 => RenderEvent::SurfaceReleased,
        7 => RenderEvent::Refreshed,
        _ => return 255,
    };
    match loading::render(event) {
        RenderAction::Finish => 0,
        RenderAction::CheckFile => 1,
        RenderAction::AddSurface => 2,
        RenderAction::RepairMessage => 3,
        RenderAction::MissingMessage => 4,
        RenderAction::DrawImage => 5,
        RenderAction::ReleaseSurface => 6,
        RenderAction::Refresh => 7,
    }
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_aspect(width: u16, height: u16) -> f32 {
    loading::aspect(width, height)
}

#[no_mangle]
pub extern "C" fn ja2_platform_loading_rect(
    width: u16,
    height: u16,
    aspect: f32,
    mode: u32,
) -> Ja2LoadingRect {
    let loading::LoadingRect {
        left,
        right,
        bottom,
    } = loading::rect(width, height, aspect, mode);

    Ja2LoadingRect {
        left,
        right,
        bottom,
    }
}

#[cfg(test)]
mod display_tests {
    use super::ja2_platform_loading_render as render;

    #[test]
    fn render_decisions_for_every_byte() {
        let on_zero = [1, 4, 4, 7, 7, 6, 7, 0];
        let on_nonzero = [3, 2, 5, 7, 7, 6, 7, 0];

        for phase in 0..=u8::MAX {
            for value in 0..=u8::MAX {
                let expected = if value == 0 { &on_zero } else { &on_nonzero };
                assert_eq!(
                    render(phase, value),
                    expected.get(usize::from(phase)).copied().unwrap_or(255),
                    "phase={phase}, value={value}"
                );
            }
        }
    }
}
