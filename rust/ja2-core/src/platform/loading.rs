//! Wahl von Ladebild, Quelle und Dateinamen für einen P710-Sektor.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ExternalId {
    Day = 43,
    Night = 44,
    Heli = 45,
    DayAlt = 46,
    NightAlt = 47,
    Underground = 48,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedIndex(u8);

impl FixedIndex {
    pub fn to_byte(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenId {
    Fixed(FixedIndex),
    External(ExternalId),
    Unknown(u8),
}

impl ScreenId {
    pub fn from_byte(byte: u8) -> Self {
        match byte {
            0..=42 => Self::Fixed(FixedIndex(byte)),
            43 => Self::External(ExternalId::Day),
            44 => Self::External(ExternalId::Night),
            45 => Self::External(ExternalId::Heli),
            46 => Self::External(ExternalId::DayAlt),
            47 => Self::External(ExternalId::NightAlt),
            48 => Self::External(ExternalId::Underground),
            _ => Self::Unknown(byte),
        }
    }

    pub fn to_byte(self) -> u8 {
        match self {
            Self::Fixed(index) => index.to_byte(),
            Self::External(id) => id as u8,
            Self::Unknown(byte) => byte,
        }
    }
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum Fixed {
    Nothing = 0,
    DayGeneric = 1,
    DayTown1 = 2,
    DayTown2 = 3,
    DayWild = 4,
    DayTropical = 5,
    DayForest = 6,
    DayDesert = 7,
    DayPalace = 8,
    NightGeneric = 9,
    NightWild = 10,
    NightTown1 = 11,
    NightTown2 = 12,
    NightForest = 13,
    NightTropical = 14,
    NightDesert = 15,
    NightPalace = 16,
    Heli = 17,
    Basement = 18,
    Mine = 19,
    Cave = 20,
    DayMilitary = 23,
    NightMilitary = 24,
    DaySam = 25,
    NightSam = 26,
    DayPrison = 27,
    NightPrison = 28,
    DayHospital = 29,
    NightHospital = 30,
    DayAirport = 31,
    NightAirport = 32,
    DayLab = 33,
    NightLab = 34,
    DayOmerta = 35,
    NightOmerta = 36,
    DayChitzena = 37,
    NightChitzena = 38,
    DayMine = 39,
    NightMine = 40,
    DayBalime = 41,
    NightBalime = 42,
}

impl Fixed {
    fn screen(self) -> ScreenId {
        ScreenId::Fixed(FixedIndex(self as u8))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    Town,
    Road,
    Plains,
    Sand,
    Sparse,
    Dense,
    Swamp,
    Water,
    Hills,
    GroundBarrier,
    NsRiver,
    EwRiver,
    EdgeOfWorld,
    Tropics,
    Farmland,
    PlainsRoad,
    SparseRoad,
    FarmlandRoad,
    TropicsRoad,
    DenseRoad,
    Coastal,
    HillsRoad,
    CoastalRoad,
    SandRoad,
    SwampRoad,
}

impl Terrain {
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Town,
            1 => Self::Road,
            2 => Self::Plains,
            3 => Self::Sand,
            4 => Self::Sparse,
            5 => Self::Dense,
            6 => Self::Swamp,
            7 => Self::Water,
            8 => Self::Hills,
            9 => Self::GroundBarrier,
            10 => Self::NsRiver,
            11 => Self::EwRiver,
            12 => Self::EdgeOfWorld,
            13 => Self::Tropics,
            14 => Self::Farmland,
            15 => Self::PlainsRoad,
            16 => Self::SparseRoad,
            17 => Self::FarmlandRoad,
            18 => Self::TropicsRoad,
            19 => Self::DenseRoad,
            20 => Self::Coastal,
            21 => Self::HillsRoad,
            22 => Self::CoastalRoad,
            23 => Self::SandRoad,
            24 => Self::SwampRoad,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdInput {
    Start { external: bool },
    ExternalGameStart(bool),
    ExternalGameStartAgain(bool),
    FixedA9GameStart(bool),
    Terrain(Option<Terrain>),
    TownRandom(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdChoice {
    Return(ScreenId),
    AskExternalGameStart,
    AskExternalGameStartAgain,
    AskFixedA9GameStart,
    ReadTerrain,
    DrawTownRandom,
    AssertTerrain(ScreenId),
    AssertDepth(ScreenId),
}

const fn sector(row: u8, column: u8) -> u8 {
    (row - b'A') * 16 + (column - 1)
}

const A2: u8 = sector(b'A', 2);
const A9: u8 = sector(b'A', 9);
const A10: u8 = sector(b'A', 10);
const B2: u8 = sector(b'B', 2);
const B13: u8 = sector(b'B', 13);
const D2: u8 = sector(b'D', 2);
const D4: u8 = sector(b'D', 4);
const D15: u8 = sector(b'D', 15);
const F8: u8 = sector(b'F', 8);
const H3: u8 = sector(b'H', 3);
const H8: u8 = sector(b'H', 8);
const H13: u8 = sector(b'H', 13);
const H14: u8 = sector(b'H', 14);
const I8: u8 = sector(b'I', 8);
const I13: u8 = sector(b'I', 13);
const J9: u8 = sector(b'J', 9);
const K4: u8 = sector(b'K', 4);
const L11: u8 = sector(b'L', 11);
const L12: u8 = sector(b'L', 12);
const N3: u8 = sector(b'N', 3);
const N4: u8 = sector(b'N', 4);
const N7: u8 = sector(b'N', 7);
const O3: u8 = sector(b'O', 3);
const P3: u8 = sector(b'P', 3);

fn fixed_for_time(night: bool, day: Fixed, after_dark: Fixed) -> ScreenId {
    if night { after_dark } else { day }.screen()
}

fn generic(night: bool) -> ScreenId {
    fixed_for_time(night, Fixed::DayGeneric, Fixed::NightGeneric)
}

fn external_for_time(night: bool) -> ExternalId {
    if night {
        ExternalId::Night
    } else {
        ExternalId::Day
    }
}

fn fixed_surface(sector: u8, night: bool) -> IdChoice {
    use Fixed::*;

    let (day, after_dark) = match sector {
        A2 | B2 => (DayChitzena, NightChitzena),
        A9 => return IdChoice::AskFixedA9GameStart,
        A10 => (DayOmerta, NightOmerta),
        P3 => (DayPalace, NightPalace),
        H13 | H14 | I13 | N7 => (DayMilitary, NightMilitary),
        K4 => (DayLab, NightLab),
        J9 => (DayPrison, NightPrison),
        D2 | D15 | I8 | N4 => (DaySam, NightSam),
        F8 => (DayHospital, NightHospital),
        B13 | N3 => (DayAirport, NightAirport),
        L11 | L12 => (DayBalime, NightBalime),
        H3 | H8 | D4 => (DayMine, NightMine),
        _ => return IdChoice::ReadTerrain,
    };
    IdChoice::Return(fixed_for_time(night, day, after_dark))
}

fn terrain_choice(terrain: Option<Terrain>, night: bool) -> IdChoice {
    use Fixed::*;
    use Terrain::*;

    let (day, after_dark) = match terrain {
        Some(Town) => return IdChoice::DrawTownRandom,
        Some(Sand | SandRoad) => (DayDesert, NightDesert),
        Some(Farmland | FarmlandRoad | Road) => (DayGeneric, NightGeneric),
        Some(Plains | Sparse | Hills | PlainsRoad | SparseRoad | HillsRoad) => (DayWild, NightWild),
        Some(Dense | Swamp | SwampRoad | DenseRoad) => (DayForest, NightForest),
        Some(Tropics | TropicsRoad | Water | NsRiver | EwRiver | Coastal | CoastalRoad) => {
            (DayTropical, NightTropical)
        }
        Some(GroundBarrier | EdgeOfWorld) | None => return IdChoice::AssertTerrain(generic(night)),
    };
    IdChoice::Return(fixed_for_time(night, day, after_dark))
}

/// Wertet einen Schritt aus und überlässt die Phasenfolge dem Aufrufer.
pub fn choose_id(sector: u8, depth: i8, night: bool, input: IdInput) -> IdChoice {
    use Fixed::*;

    match input {
        IdInput::Start { external: true } => IdChoice::AskExternalGameStart,
        IdInput::Start { external: false } => match depth {
            0 => fixed_surface(sector, night),
            1 => {
                let screen = match sector {
                    A10 | I13 | J9 | K4 | O3 | P3 => Basement,
                    _ => Mine,
                };
                IdChoice::Return(screen.screen())
            }
            2 | 3 => IdChoice::Return(Cave.screen()),
            _ => IdChoice::AssertDepth(generic(night)),
        },
        IdInput::ExternalGameStart(true) => IdChoice::AskExternalGameStartAgain,
        IdInput::ExternalGameStart(false) => {
            let id = if depth == 0 {
                external_for_time(night)
            } else {
                ExternalId::Underground
            };
            IdChoice::Return(ScreenId::External(id))
        }
        IdInput::ExternalGameStartAgain(started) => {
            let id = if started {
                ExternalId::Heli
            } else {
                // Nach der zweiten Abfrage zählt die Tiefe nicht mehr.
                external_for_time(night)
            };
            IdChoice::Return(ScreenId::External(id))
        }
        IdInput::FixedA9GameStart(true) => IdChoice::Return(Heli.screen()),
        IdInput::FixedA9GameStart(false) => {
            IdChoice::Return(fixed_for_time(night, DayOmerta, NightOmerta))
        }
        IdInput::Terrain(terrain) => terrain_choice(terrain, night),
        IdInput::TownRandom(false) => IdChoice::Return(fixed_for_time(night, DayTown1, NightTown1)),
        IdInput::TownRandom(true) => IdChoice::Return(fixed_for_time(night, DayTown2, NightTown2)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Fixed(FixedIndex),
    Heli,
    LuaUnderground,
    XmlRow,
}

pub fn choose_source(id: ScreenId, named: bool) -> Source {
    match id {
        ScreenId::Fixed(index) => Source::Fixed(index),
        ScreenId::External(id) if named => match id {
            ExternalId::Heli => Source::Heli,
            ExternalId::Underground => Source::LuaUnderground,
            ExternalId::Day | ExternalId::Night | ExternalId::DayAlt | ExternalId::NightAlt => {
                Source::XmlRow
            }
        },
        _ => Source::Fixed(FixedIndex(Fixed::Nothing as u8)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmlField {
    Day,
    DayAlt,
    Night,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldChoice {
    pub id: ScreenId,
    pub field: Option<XmlField>,
    pub use_format: bool,
}

pub fn choose_field(id: ScreenId, alternate: bool, has_format: bool) -> FieldChoice {
    use ExternalId::*;

    let id = match (id, alternate) {
        (ScreenId::External(Day), true) => ScreenId::External(DayAlt),
        (ScreenId::External(Night), true) => ScreenId::External(NightAlt),
        _ => id,
    };
    let field = match id {
        ScreenId::External(Day) => Some(XmlField::Day),
        ScreenId::External(DayAlt) => Some(XmlField::DayAlt),
        // Auch die alternative Nacht-ID liest weiterhin szNight.
        ScreenId::External(Night | NightAlt) => Some(XmlField::Night),
        _ => None,
    };
    FieldChoice {
        id,
        field,
        use_format: alternate && has_format,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Sti,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub suffix: &'static [u8],
    pub format: ImageFormat,
    pub probe: bool,
}

const SUFFIXES: [&[u8]; 25] = [
    b"",
    b"_960x540",
    b"_800x600",
    b"_1024x600",
    b"_1280x720",
    b"_1024x768",
    b"_1280x768",
    b"_1360x768",
    b"_1366x768",
    b"_1280x800",
    b"_1440x900",
    b"_1600x900",
    b"_1280x960",
    b"_1440x960",
    b"_1770x1000",
    b"_1280x1024",
    b"_1360x1024",
    b"_1600x1024",
    b"_1440x1050",
    b"_1680x1050",
    b"_1920x1080",
    b"_1600x1200",
    b"_1920x1200",
    b"_2560x1440",
    b"_2560x1600",
];

/// Liefert einen Suchschritt ohne Dateizugriff.
pub fn choose_candidate(resolution: u32, attempt: u8) -> Option<Candidate> {
    let start = if resolution < SUFFIXES.len() as u32 {
        resolution as usize
    } else {
        SUFFIXES.len()
    };
    let index = start + usize::from(attempt / 2);
    let png = attempt & 1 == 0;
    let format = if png {
        ImageFormat::Png
    } else {
        ImageFormat::Sti
    };

    if let Some(&suffix) = SUFFIXES.get(index) {
        Some(Candidate {
            suffix,
            format,
            probe: true,
        })
    } else if index == SUFFIXES.len() {
        Some(Candidate {
            suffix: b"",
            format,
            probe: png,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_start_reads_twice_and_second_false_ignores_depth() {
        let step = |input| choose_id(0, i8::MIN, true, input);
        assert_eq!(
            step(IdInput::Start { external: true }),
            IdChoice::AskExternalGameStart
        );
        assert_eq!(
            step(IdInput::ExternalGameStart(true)),
            IdChoice::AskExternalGameStartAgain
        );
        assert_eq!(
            step(IdInput::ExternalGameStartAgain(false)),
            IdChoice::Return(ScreenId::External(ExternalId::Night))
        );
        assert_eq!(
            step(IdInput::ExternalGameStartAgain(true)),
            IdChoice::Return(ScreenId::External(ExternalId::Heli))
        );
        assert_eq!(
            step(IdInput::ExternalGameStart(false)),
            IdChoice::Return(ScreenId::External(ExternalId::Underground))
        );
    }

    #[test]
    fn fixed_sectors_precede_terrain_and_follow_depth() {
        let start = IdInput::Start { external: false };
        assert_eq!(sector(b'P', 16), u8::MAX);
        assert_eq!(choose_id(8, 0, false, start), IdChoice::AskFixedA9GameStart);
        assert_eq!(
            choose_id(9, 0, true, start),
            IdChoice::Return(Fixed::NightOmerta.screen())
        );
        assert_eq!(
            choose_id(242, 1, true, start),
            IdChoice::Return(Fixed::Basement.screen())
        );
        assert_eq!(
            choose_id(255, 1, false, start),
            IdChoice::Return(Fixed::Mine.screen())
        );
        assert_eq!(
            choose_id(255, 3, false, start),
            IdChoice::Return(Fixed::Cave.screen())
        );
        assert_eq!(choose_id(255, 0, false, start), IdChoice::ReadTerrain);
        assert_eq!(
            choose_id(255, i8::MAX, true, start),
            IdChoice::AssertDepth(Fixed::NightGeneric.screen())
        );
    }

    #[test]
    fn terrain_draws_only_for_town_and_preserves_assert_fallback() {
        let step = |input| choose_id(255, 0, true, input);
        assert_eq!(
            step(IdInput::Terrain(Terrain::from_byte(0))),
            IdChoice::DrawTownRandom
        );
        assert_eq!(
            step(IdInput::TownRandom(false)),
            IdChoice::Return(Fixed::NightTown1.screen())
        );
        assert_eq!(
            step(IdInput::TownRandom(true)),
            IdChoice::Return(Fixed::NightTown2.screen())
        );
        assert_eq!(
            step(IdInput::Terrain(Terrain::from_byte(23))),
            IdChoice::Return(Fixed::NightDesert.screen())
        );
        for byte in [9, 12, 25, u8::MAX] {
            assert_eq!(
                step(IdInput::Terrain(Terrain::from_byte(byte))),
                IdChoice::AssertTerrain(Fixed::NightGeneric.screen())
            );
        }
    }

    #[test]
    fn source_and_field_keep_legacy_choices() {
        let night_alt = ScreenId::External(ExternalId::NightAlt);
        assert_eq!(choose_source(night_alt, true), Source::XmlRow);
        assert_eq!(
            choose_source(night_alt, false),
            Source::Fixed(FixedIndex(0))
        );
        assert_eq!(
            choose_field(ScreenId::External(ExternalId::Night), true, true),
            FieldChoice {
                id: night_alt,
                field: Some(XmlField::Night),
                use_format: true,
            }
        );
        assert_eq!(
            choose_field(night_alt, false, true),
            FieldChoice {
                id: night_alt,
                field: Some(XmlField::Night),
                use_format: false,
            }
        );
        for byte in 0..=u8::MAX {
            assert_eq!(ScreenId::from_byte(byte).to_byte(), byte);
        }
    }

    #[test]
    fn candidate_order_and_unconditional_sti_fallback() {
        let candidate = |suffix, format, probe| {
            Some(Candidate {
                suffix,
                format,
                probe,
            })
        };
        assert_eq!(
            choose_candidate(0, 0),
            candidate(b"", ImageFormat::Png, true)
        );
        assert_eq!(
            choose_candidate(0, 1),
            candidate(b"", ImageFormat::Sti, true)
        );
        assert_eq!(
            choose_candidate(0, 2),
            candidate(b"_960x540", ImageFormat::Png, true)
        );
        assert_eq!(
            choose_candidate(0, 49),
            candidate(b"_2560x1600", ImageFormat::Sti, true)
        );
        assert_eq!(
            choose_candidate(0, 50),
            candidate(b"", ImageFormat::Png, true)
        );
        assert_eq!(
            choose_candidate(0, 51),
            candidate(b"", ImageFormat::Sti, false)
        );
        assert_eq!(choose_candidate(0, 52), None);
        assert_eq!(
            choose_candidate(u32::MAX, 0),
            candidate(b"", ImageFormat::Png, true)
        );
        assert_eq!(
            choose_candidate(u32::MAX, 1),
            candidate(b"", ImageFormat::Sti, false)
        );
        assert_eq!(choose_candidate(u32::MAX, u8::MAX), None);
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LoadingRect {
    pub left: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderEvent {
    Start { repair: bool },
    FileChecked { found: bool },
    Added { success: bool },
    MessageDrawn,
    ImageDrawn,
    SurfaceReleased,
    Refreshed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderAction {
    Finish,
    CheckFile,
    AddSurface,
    RepairMessage,
    MissingMessage,
    DrawImage,
    ReleaseSurface,
    Refresh,
}

pub fn render(event: RenderEvent) -> RenderAction {
    use RenderAction::*;
    use RenderEvent::*;
    match event {
        Start { repair: true } => RepairMessage,
        Start { repair: false } => CheckFile,
        FileChecked { found: true } => AddSurface,
        FileChecked { found: false } | Added { success: false } => MissingMessage,
        Added { success: true } => DrawImage,
        ImageDrawn => ReleaseSurface,
        MessageDrawn | SurfaceReleased => Refresh,
        Refreshed => Finish,
    }
}

pub fn aspect(width: u16, height: u16) -> f32 {
    if height == 0 {
        return 0.0;
    }
    f32::from(width) / f32::from(height)
}

pub fn rect(width: u16, height: u16, aspect: f32, mode: u32) -> LoadingRect {
    const MAX_SCREEN_DIM: u16 = 32_768;
    const MIN_ASPECT: f32 = 1.0 / 65_535.0;
    const MAX_ASPECT: f32 = 65_535.0;

    if !(1..=MAX_SCREEN_DIM).contains(&width)
        || !(1..=MAX_SCREEN_DIM).contains(&height)
        || !(MIN_ASPECT..=MAX_ASPECT).contains(&aspect)
    {
        return LoadingRect::default();
    }

    let screen_aspect = f32::from(width) / f32::from(height);
    let width_i32 = i32::from(width);
    let bottom = i32::from(height);

    if mode == 1 || (mode == 2 && aspect > screen_aspect) {
        // Wie im Original: zwei f32-Operationen, dann Cast und Integerdivision.
        let scaled_width = f32::from(height) * aspect;
        let calculated_width = (scaled_width + 0.5_f32) as i32;
        let left = (width_i32 - calculated_width) / 2;
        LoadingRect {
            left,
            right: width_i32 - left,
            bottom,
        }
    } else {
        LoadingRect {
            left: 0,
            right: width_i32,
            bottom,
        }
    }
}

#[cfg(test)]
mod display_tests {
    use super::{aspect, rect, render, LoadingRect, RenderAction, RenderEvent};

    fn dst(left: i32, right: i32, bottom: i32) -> LoadingRect {
        LoadingRect {
            left,
            right,
            bottom,
        }
    }

    #[test]
    fn both_message_paths_refresh_without_a_surface() {
        use RenderAction::*;
        use RenderEvent::*;

        assert_eq!(render(Start { repair: true }), RepairMessage);
        assert_eq!(render(FileChecked { found: false }), MissingMessage);
        assert_eq!(render(Added { success: false }), MissingMessage);
        assert_eq!(render(MessageDrawn), Refresh);
        assert_eq!(render(Refreshed), Finish);
    }

    #[test]
    fn release_precedes_refresh() {
        use RenderAction::*;
        use RenderEvent::*;

        assert_eq!(render(Start { repair: false }), CheckFile);
        assert_eq!(render(FileChecked { found: true }), AddSurface);
        assert_eq!(render(Added { success: true }), DrawImage);
        assert_eq!(render(ImageDrawn), ReleaseSurface);
        assert_eq!(render(SurfaceReleased), Refresh);
    }

    #[test]
    fn aspect_uses_f32_and_handles_zero_height() {
        assert_eq!(aspect(640, 480).to_bits(), (4.0_f32 / 3.0).to_bits());
        assert_eq!(
            aspect(1, u16::MAX).to_bits(),
            (1.0_f32 / 65_535.0).to_bits()
        );
        assert_eq!(aspect(u16::MAX, 1).to_bits(), 65_535.0_f32.to_bits());
        assert_eq!(aspect(u16::MAX, u16::MAX).to_bits(), 1.0_f32.to_bits());
        assert_eq!(aspect(0, 1).to_bits(), 0.0_f32.to_bits());
        assert_eq!(aspect(1, 0).to_bits(), 0.0_f32.to_bits());
        assert_eq!(aspect(0, 0).to_bits(), 0.0_f32.to_bits());
    }

    #[test]
    fn stretch_modes_and_screen_aspect() {
        let full = dst(0, 800, 600);
        for mode in [0, 3, 256, u32::MAX] {
            assert_eq!(rect(800, 600, 1.0, mode), full);
            assert_eq!(rect(800, 600, 2.0, mode), full);
        }

        assert_eq!(rect(800, 600, 1.0, 1), dst(100, 700, 600));
        assert_eq!(rect(800, 600, 2.0, 1), dst(-200, 1000, 600));
        assert_eq!(rect(800, 600, 1.0, 2), full);
        assert_eq!(rect(800, 600, aspect(800, 600), 2), full);
        assert_eq!(rect(800, 600, 2.0, 2), dst(-200, 1000, 600));
    }

    #[test]
    fn odd_differences_truncate_toward_zero_on_both_sides() {
        assert_eq!(rect(9, 4, 1.5, 1), dst(1, 8, 4));
        assert_eq!(rect(9, 4, 3.0, 1), dst(-1, 10, 4));
        assert_eq!(rect(9, 4, 3.0, 2), dst(-1, 10, 4));
    }

    #[test]
    fn width_rounding_keeps_both_f32_steps() {
        assert_eq!(rect(8, 1, 2.5, 1), dst(2, 6, 1));

        // Die Addition rundet hier auf 1; in f64 bliebe sie knapp darunter.
        let just_below_half = f32::from_bits(0.5_f32.to_bits() - 1);
        assert_eq!(rect(2, 1, just_below_half, 1), dst(0, 2, 1));

        // Erst das gerundete Produkt erlaubt der Summe, auf 1 zu runden.
        // Eine fusionierte Operation ergäbe einen Wert knapp unter 1.
        let separate_rounding = 14_128_181.0_f32 / 536_870_912.0_f32;
        assert_eq!(rect(2, 19, separate_rounding, 1), dst(0, 2, 19));
    }

    #[test]
    fn inclusive_limits_and_large_integer_centering() {
        assert_eq!(rect(1, 1, 1.0, 1), dst(0, 1, 1));
        assert_eq!(rect(32_768, 32_768, 1.0, 2), dst(0, 32_768, 32_768));
        let min_aspect = aspect(1, u16::MAX);
        assert_eq!(rect(32_768, 1, min_aspect, 1), dst(16_384, 16_384, 1));
        assert_eq!(
            rect(32_768, 32_768, min_aspect, 1),
            dst(16_383, 16_385, 32_768)
        );

        // Die ungerade Differenz ist in f32 nicht mehr exakt darstellbar.
        let max_aspect = aspect(u16::MAX, 1);
        let expected = dst(-1_073_725_439, 1_073_725_440, 32_768);
        assert_eq!(rect(1, 32_768, max_aspect, 1), expected);
        assert_eq!(rect(1, 32_768, max_aspect, 2), expected);
    }

    #[test]
    fn rejects_invalid_geometry_even_without_aspect_correction() {
        let empty = LoadingRect::default();
        for (width, height) in [(0, 1), (1, 0), (32_769, 1), (1, 32_769), (u16::MAX, 1)] {
            assert_eq!(rect(width, height, 1.0, 0), empty);
            assert_eq!(rect(width, height, 1.0, 1), empty);
        }

        let below_min = f32::from_bits(aspect(1, u16::MAX).to_bits() - 1);
        let above_max = f32::from_bits(aspect(u16::MAX, 1).to_bits() + 1);
        for invalid in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            -1.0,
            -0.0,
            0.0,
            below_min,
            above_max,
        ] {
            for mode in [0, 1, 2, u32::MAX] {
                assert_eq!(rect(640, 480, invalid, mode), empty);
            }
        }
    }
}
