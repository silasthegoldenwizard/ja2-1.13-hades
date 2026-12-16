use crate::native_text::{utf8_to_native_wide, NativeTextError};
use crate::xml_table::linux_u16_atol;
use crate::xml_text::{
    xml_text_data, xml_text_end, xml_text_start, XmlTextAction, XmlTextError, XmlTextStage,
    XmlTextState, XmlTextTag,
};

pub const XML_RECORD_BYTE_CAPACITY: usize = 1_000;
pub const CAMPAIGN_TEXT_COUNT: usize = 10;
pub const CAMPAIGN_TEXT_CAPACITY: usize = 300;
pub const CAMPAIGN_ENTRY_COUNT: u16 = 20;
pub const LOAD_SCREEN_NAME_CAPACITY: usize = 190;
pub const LOAD_SCREEN_ENTRY_COUNT: u16 = 1_000;
pub const OLD_AIM_NICKNAME_CAPACITY: usize = 160;
pub const OLD_AIM_NAME_CAPACITY: usize = 160;
pub const OLD_AIM_BIO_CAPACITY: usize = 1_120;
pub const OLD_AIM_ENTRY_COUNT: u16 = 255;
pub const IMP_VOICE_NAME_CAPACITY: usize = 20;

const SHORT_BYTE_CAPACITY: u32 = 500;
const LONG_BYTE_CAPACITY: u32 = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlRecordSchema {
    CampaignStatsEvents,
    LoadScreenHints,
    OldAimArchive,
    ImpVoices,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlRecordEvent<'a> {
    Start(&'a [u8]),
    Data(&'a [u8]),
    End(&'a [u8]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlRecordRejection {
    Text(NativeTextError),
    TextTooLong,
    IndexOutOfRange(u16),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum XmlRecordAction {
    #[default]
    None,
    ClearTable,
    Commit {
        index: u16,
        write: bool,
    },
    Append,
    Rejected(XmlRecordRejection),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlRecordError {
    Transition(XmlTextError),
    EventTooLong,
    InvalidState,
}

impl From<XmlTextError> for XmlRecordError {
    fn from(error: XmlTextError) -> Self {
        Self::Transition(error)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CampaignRecord {
    pub index: u16,
    pub texts: [[u32; CAMPAIGN_TEXT_CAPACITY]; CAMPAIGN_TEXT_COUNT],
    pub city_taken: u8,
}

impl Default for CampaignRecord {
    fn default() -> Self {
        Self {
            index: 0,
            texts: [[0; CAMPAIGN_TEXT_CAPACITY]; CAMPAIGN_TEXT_COUNT],
            city_taken: 0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LoadScreenRecord {
    pub index: u16,
    pub name: [u32; LOAD_SCREEN_NAME_CAPACITY],
    pub flags: u32,
    pub already_shown: u8,
}

impl Default for LoadScreenRecord {
    fn default() -> Self {
        Self {
            index: 0,
            name: [0; LOAD_SCREEN_NAME_CAPACITY],
            flags: 0,
            already_shown: 0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OldAimRecord {
    pub index: u8,
    pub nickname: [u32; OLD_AIM_NICKNAME_CAPACITY],
    pub name: [u32; OLD_AIM_NAME_CAPACITY],
    pub bio: [u32; OLD_AIM_BIO_CAPACITY],
    pub face_id: i16,
    pub visible_old_merc: u8,
}

impl Default for OldAimRecord {
    fn default() -> Self {
        Self {
            index: 0,
            nickname: [0; OLD_AIM_NICKNAME_CAPACITY],
            name: [0; OLD_AIM_NAME_CAPACITY],
            bio: [0; OLD_AIM_BIO_CAPACITY],
            face_id: 0,
            visible_old_merc: 0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImpVoiceRecord {
    pub name: [u32; IMP_VOICE_NAME_CAPACITY],
    pub voice_set: u16,
    pub sex: u8,
    pub exists: u8,
}

impl Default for ImpVoiceRecord {
    fn default() -> Self {
        Self {
            name: [0; IMP_VOICE_NAME_CAPACITY],
            voice_set: 0,
            sex: 0,
            exists: 0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
// Inline storage keeps event transitions free of hidden heap allocation.
#[allow(clippy::large_enum_variant)]
pub enum XmlRecordValue {
    Campaign(CampaignRecord),
    LoadScreen(LoadScreenRecord),
    OldAim(OldAimRecord),
    ImpVoice(ImpVoiceRecord),
}

impl XmlRecordValue {
    fn new(schema: XmlRecordSchema) -> Self {
        match schema {
            XmlRecordSchema::CampaignStatsEvents => Self::Campaign(CampaignRecord::default()),
            XmlRecordSchema::LoadScreenHints => Self::LoadScreen(LoadScreenRecord::default()),
            XmlRecordSchema::OldAimArchive => Self::OldAim(OldAimRecord::default()),
            XmlRecordSchema::ImpVoices => Self::ImpVoice(ImpVoiceRecord::default()),
        }
    }

    fn matches(&self, schema: XmlRecordSchema) -> bool {
        matches!(
            (schema, self),
            (
                XmlRecordSchema::CampaignStatsEvents,
                XmlRecordValue::Campaign(_)
            ) | (
                XmlRecordSchema::LoadScreenHints,
                XmlRecordValue::LoadScreen(_)
            ) | (XmlRecordSchema::OldAimArchive, XmlRecordValue::OldAim(_))
                | (XmlRecordSchema::ImpVoices, XmlRecordValue::ImpVoice(_))
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlRecordState {
    schema: XmlRecordSchema,
    localized: bool,
    transition: XmlTextState,
    bytes: [u8; XML_RECORD_BYTE_CAPACITY],
    record: XmlRecordValue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlRecordParts {
    pub schema: XmlRecordSchema,
    pub localized: bool,
    pub transition: XmlTextState,
    pub bytes: [u8; XML_RECORD_BYTE_CAPACITY],
    pub record: XmlRecordValue,
}

impl XmlRecordState {
    pub fn new(schema: XmlRecordSchema, localized: bool) -> Self {
        Self {
            schema,
            localized,
            transition: XmlTextState::default(),
            bytes: [0; XML_RECORD_BYTE_CAPACITY],
            record: XmlRecordValue::new(schema),
        }
    }

    pub fn from_parts(parts: XmlRecordParts) -> Result<Self, XmlRecordError> {
        let state = Self {
            schema: parts.schema,
            localized: parts.localized,
            transition: parts.transition,
            bytes: parts.bytes,
            record: parts.record,
        };
        state.validate()?;
        state.validate_record_values()?;
        Ok(state)
    }

    pub fn parts(&self) -> XmlRecordParts {
        XmlRecordParts {
            schema: self.schema,
            localized: self.localized,
            transition: self.transition,
            bytes: self.bytes,
            record: self.record.clone(),
        }
    }

    pub fn record(&self) -> &XmlRecordValue {
        &self.record
    }

    pub fn schema(&self) -> XmlRecordSchema {
        self.schema
    }

    pub fn localized(&self) -> bool {
        self.localized
    }

    pub fn input_length(&self) -> u32 {
        self.transition.text_length
    }

    fn byte_capacity(&self) -> u32 {
        match self.schema {
            XmlRecordSchema::OldAimArchive => LONG_BYTE_CAPACITY,
            _ => SHORT_BYTE_CAPACITY,
        }
    }

    fn validate(&self) -> Result<(), XmlRecordError> {
        if self.transition.max_read_depth > self.transition.current_depth
            || self.transition.text_length > self.byte_capacity()
            || self.bytes[..self.transition.text_length as usize].contains(&0)
            || !self.record.matches(self.schema)
        {
            return Err(XmlRecordError::InvalidState);
        }
        Ok(())
    }

    fn validate_record_values(&self) -> Result<(), XmlRecordError> {
        fn valid(text: &[u32]) -> bool {
            text.contains(&0)
                && text
                    .iter()
                    .all(|&value| value == 0 || char::from_u32(value).is_some())
        }
        let valid = match &self.record {
            XmlRecordValue::Campaign(record) => record.texts.iter().all(|text| valid(text)),
            XmlRecordValue::LoadScreen(record) => valid(&record.name),
            XmlRecordValue::OldAim(record) => {
                valid(&record.nickname) && valid(&record.name) && valid(&record.bio)
            }
            XmlRecordValue::ImpVoice(record) => valid(&record.name),
        };
        if valid {
            Ok(())
        } else {
            Err(XmlRecordError::InvalidState)
        }
    }

    fn field_bytes(&self) -> &[u8] {
        let bytes = &self.bytes[..self.transition.text_length as usize];
        &bytes[..bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len())]
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RecordField {
    None,
    Index,
    CampaignText(usize),
    CampaignCity,
    LoadName,
    LoadFlag(u32),
    OldNickname,
    OldName,
    OldBio,
    OldFace,
    ImpName,
    ImpVoiceSet,
    ImpSex,
}

fn tag(schema: XmlRecordSchema, name: &[u8]) -> (XmlTextTag, RecordField) {
    match (schema, name) {
        (XmlRecordSchema::CampaignStatsEvents, b"CAMPAIGNSTATSEVENTS")
        | (XmlRecordSchema::LoadScreenHints, b"LOADSCREENHINTS")
        | (XmlRecordSchema::OldAimArchive, b"OLD_MERC")
        | (XmlRecordSchema::ImpVoices, b"IMPVOICELIST") => (XmlTextTag::Root, RecordField::None),
        (XmlRecordSchema::CampaignStatsEvents, b"EVENT")
        | (XmlRecordSchema::LoadScreenHints, b"LOADSCREENHINT")
        | (XmlRecordSchema::OldAimArchive, b"MERC")
        | (XmlRecordSchema::ImpVoices, b"VOICE") => (XmlTextTag::Entry, RecordField::None),
        (XmlRecordSchema::CampaignStatsEvents, b"uiIndex")
        | (XmlRecordSchema::LoadScreenHints, b"uiIndex")
        | (XmlRecordSchema::OldAimArchive, b"uiIndex") => (XmlTextTag::Index, RecordField::Index),
        (XmlRecordSchema::CampaignStatsEvents, b"szText0") => {
            (XmlTextTag::Text, RecordField::CampaignText(0))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText1") => {
            (XmlTextTag::Text, RecordField::CampaignText(1))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText2") => {
            (XmlTextTag::Text, RecordField::CampaignText(2))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText3") => {
            (XmlTextTag::Text, RecordField::CampaignText(3))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText4") => {
            (XmlTextTag::Text, RecordField::CampaignText(4))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText5") => {
            (XmlTextTag::Text, RecordField::CampaignText(5))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText6") => {
            (XmlTextTag::Text, RecordField::CampaignText(6))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText7") => {
            (XmlTextTag::Text, RecordField::CampaignText(7))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText8") => {
            (XmlTextTag::Text, RecordField::CampaignText(8))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"szText9") => {
            (XmlTextTag::Text, RecordField::CampaignText(9))
        }
        (XmlRecordSchema::CampaignStatsEvents, b"usCityTaken") => {
            (XmlTextTag::Text, RecordField::CampaignCity)
        }
        (XmlRecordSchema::LoadScreenHints, b"szName") => (XmlTextTag::Text, RecordField::LoadName),
        (XmlRecordSchema::LoadScreenHints, b"lore") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x001))
        }
        (XmlRecordSchema::LoadScreenHints, b"weapons") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x002))
        }
        (XmlRecordSchema::LoadScreenHints, b"items") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x004))
        }
        (XmlRecordSchema::LoadScreenHints, b"keybind") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x008))
        }
        (XmlRecordSchema::LoadScreenHints, b"food") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x010))
        }
        (XmlRecordSchema::LoadScreenHints, b"zombie") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x020))
        }
        (XmlRecordSchema::LoadScreenHints, b"overheat") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x040))
        }
        (XmlRecordSchema::LoadScreenHints, b"ncth") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x080))
        }
        (XmlRecordSchema::LoadScreenHints, b"covertops") => {
            (XmlTextTag::Text, RecordField::LoadFlag(0x100))
        }
        (XmlRecordSchema::OldAimArchive, b"NickName") => {
            (XmlTextTag::Text, RecordField::OldNickname)
        }
        (XmlRecordSchema::OldAimArchive, b"Name") => (XmlTextTag::Text, RecordField::OldName),
        (XmlRecordSchema::OldAimArchive, b"Bio") => (XmlTextTag::Text, RecordField::OldBio),
        (XmlRecordSchema::OldAimArchive, b"FaceID") => (XmlTextTag::Text, RecordField::OldFace),
        (XmlRecordSchema::ImpVoices, b"szVoiceSetName") => (XmlTextTag::Text, RecordField::ImpName),
        (XmlRecordSchema::ImpVoices, b"voiceset") => (XmlTextTag::Text, RecordField::ImpVoiceSet),
        (XmlRecordSchema::ImpVoices, b"bSex") => (XmlTextTag::Text, RecordField::ImpSex),
        _ => (XmlTextTag::Unknown, RecordField::None),
    }
}

fn write_wide(destination: &mut [u32], bytes: &[u8]) -> Option<XmlRecordRejection> {
    let decoded = utf8_to_native_wide(bytes, true);
    destination[destination.len() - 1] = 0;
    match decoded {
        Ok(decoded) if decoded.len() <= destination.len() => {
            destination[..decoded.len()].copy_from_slice(&decoded);
            None
        }
        Ok(_) => Some(XmlRecordRejection::TextTooLong),
        Err(error) => Some(XmlRecordRejection::Text(error)),
    }
}

fn reset_entry(state: &mut XmlRecordState) {
    match &mut state.record {
        XmlRecordValue::Campaign(record) => *record = CampaignRecord::default(),
        XmlRecordValue::LoadScreen(record) => *record = LoadScreenRecord::default(),
        XmlRecordValue::OldAim(_) | XmlRecordValue::ImpVoice(_) => {}
    }
}

fn set_index(state: &mut XmlRecordState) -> Result<(), XmlRecordError> {
    let value = linux_u16_atol(state.field_bytes());
    match &mut state.record {
        XmlRecordValue::Campaign(record) => record.index = value,
        XmlRecordValue::LoadScreen(record) => record.index = value,
        XmlRecordValue::OldAim(record) => record.index = value as u8,
        XmlRecordValue::ImpVoice(_) => return Err(XmlRecordError::InvalidState),
    }
    Ok(())
}

fn set_field(
    state: &mut XmlRecordState,
    field: RecordField,
) -> Result<XmlRecordAction, XmlRecordError> {
    let length = state.transition.text_length as usize;
    let bytes = &state.bytes[..length];
    let bytes = &bytes[..bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len())];
    let rejection = match (&mut state.record, field) {
        (XmlRecordValue::Campaign(record), RecordField::CampaignText(index)) => {
            write_wide(&mut record.texts[index], bytes)
        }
        (XmlRecordValue::Campaign(record), RecordField::CampaignCity) => {
            record.city_taken = linux_u16_atol(bytes) as u8;
            None
        }
        (XmlRecordValue::LoadScreen(record), RecordField::LoadName) => {
            write_wide(&mut record.name, bytes)
        }
        (XmlRecordValue::LoadScreen(record), RecordField::LoadFlag(flag)) => {
            if linux_u16_atol(bytes) as u8 != 0 {
                record.flags |= flag;
            }
            None
        }
        (XmlRecordValue::OldAim(record), RecordField::OldNickname) => {
            write_wide(&mut record.nickname, bytes)
        }
        (XmlRecordValue::OldAim(record), RecordField::OldName) => {
            write_wide(&mut record.name, bytes)
        }
        (XmlRecordValue::OldAim(record), RecordField::OldBio) => write_wide(&mut record.bio, bytes),
        (XmlRecordValue::OldAim(record), RecordField::OldFace) => {
            record.face_id = linux_u16_atol(bytes) as i16;
            None
        }
        (XmlRecordValue::ImpVoice(record), RecordField::ImpName) => {
            write_wide(&mut record.name, bytes)
        }
        (XmlRecordValue::ImpVoice(record), RecordField::ImpVoiceSet) => {
            record.voice_set = linux_u16_atol(bytes);
            None
        }
        (XmlRecordValue::ImpVoice(record), RecordField::ImpSex) => {
            record.sex = linux_u16_atol(bytes) as u8;
            None
        }
        _ => return Err(XmlRecordError::InvalidState),
    };
    Ok(rejection.map_or(XmlRecordAction::None, XmlRecordAction::Rejected))
}

fn commit(state: &mut XmlRecordState) -> XmlRecordAction {
    match &mut state.record {
        XmlRecordValue::Campaign(record) => XmlRecordAction::Commit {
            index: record.index,
            write: record.index < CAMPAIGN_ENTRY_COUNT,
        },
        XmlRecordValue::LoadScreen(record) => XmlRecordAction::Commit {
            index: record.index,
            write: record.index < LOAD_SCREEN_ENTRY_COUNT,
        },
        XmlRecordValue::OldAim(record) => {
            let index = u16::from(record.index);
            if index < OLD_AIM_ENTRY_COUNT {
                XmlRecordAction::Commit { index, write: true }
            } else {
                XmlRecordAction::Rejected(XmlRecordRejection::IndexOutOfRange(index))
            }
        }
        XmlRecordValue::ImpVoice(record) => {
            record.exists = 1;
            XmlRecordAction::Append
        }
    }
}

fn apply_event(
    state: &mut XmlRecordState,
    event: XmlRecordEvent<'_>,
) -> Result<XmlRecordAction, XmlRecordError> {
    state.validate()?;
    match event {
        XmlRecordEvent::Start(name) => {
            let (kind, _) = tag(state.schema, name);
            let readable = state.transition.current_depth <= state.transition.max_read_depth;
            let accepted_root = readable
                && state.transition.stage == XmlTextStage::None
                && kind == XmlTextTag::Root;
            let accepted_entry = readable
                && state.transition.stage == XmlTextStage::List
                && kind == XmlTextTag::Entry;
            state.transition = xml_text_start(state.transition, kind)?.state;
            if accepted_entry && !state.localized {
                reset_entry(state);
            }
            if accepted_root
                && !state.localized
                && matches!(
                    state.schema,
                    XmlRecordSchema::CampaignStatsEvents | XmlRecordSchema::LoadScreenHints
                )
            {
                Ok(XmlRecordAction::ClearTable)
            } else {
                Ok(XmlRecordAction::None)
            }
        }
        XmlRecordEvent::Data(bytes) => {
            u32::try_from(bytes.len()).map_err(|_| XmlRecordError::EventTooLong)?;
            let source_length = bytes
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(bytes.len());
            let length = source_length as u32;
            let offset = state.transition.text_length as usize;
            let result = xml_text_data(state.transition, length, state.byte_capacity());
            let append_length = result.append_length as usize;
            let end = offset
                .checked_add(append_length)
                .filter(|end| *end <= state.bytes.len())
                .ok_or(XmlRecordError::InvalidState)?;
            state.bytes[offset..end].copy_from_slice(&bytes[..append_length]);
            state.transition = result.state;
            Ok(XmlRecordAction::None)
        }
        XmlRecordEvent::End(name) => {
            let (kind, field) = tag(state.schema, name);
            let result = xml_text_end(state.transition, kind)?;
            state.transition = result.state;
            match result.action {
                XmlTextAction::None => Ok(XmlRecordAction::None),
                XmlTextAction::Commit => Ok(commit(state)),
                XmlTextAction::Index => {
                    set_index(state)?;
                    Ok(XmlRecordAction::None)
                }
                XmlTextAction::Text => set_field(state, field),
            }
        }
    }
}

pub fn xml_record_event(
    state: &mut XmlRecordState,
    event: XmlRecordEvent<'_>,
) -> Result<XmlRecordAction, XmlRecordError> {
    let mut candidate = state.clone();
    let action = apply_event(&mut candidate, event)?;
    *state = candidate;
    Ok(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(state: &mut XmlRecordState, event: XmlRecordEvent<'_>) -> XmlRecordAction {
        xml_record_event(state, event).unwrap()
    }

    fn start(state: &mut XmlRecordState, name: &[u8]) -> XmlRecordAction {
        event(state, XmlRecordEvent::Start(name))
    }

    fn data(state: &mut XmlRecordState, bytes: &[u8]) {
        assert_eq!(
            event(state, XmlRecordEvent::Data(bytes)),
            XmlRecordAction::None
        );
    }

    fn end(state: &mut XmlRecordState, name: &[u8]) -> XmlRecordAction {
        event(state, XmlRecordEvent::End(name))
    }

    fn property(state: &mut XmlRecordState, name: &[u8], chunks: &[&[u8]]) -> XmlRecordAction {
        assert_eq!(start(state, name), XmlRecordAction::None);
        for chunk in chunks {
            data(state, chunk);
        }
        end(state, name)
    }

    fn campaign(state: &XmlRecordState) -> &CampaignRecord {
        let XmlRecordValue::Campaign(record) = state.record() else {
            panic!("expected campaign record")
        };
        record
    }

    fn load_screen(state: &XmlRecordState) -> &LoadScreenRecord {
        let XmlRecordValue::LoadScreen(record) = state.record() else {
            panic!("expected load-screen record")
        };
        record
    }

    fn old_aim(state: &XmlRecordState) -> &OldAimRecord {
        let XmlRecordValue::OldAim(record) = state.record() else {
            panic!("expected old-AIM record")
        };
        record
    }

    fn imp_voice(state: &XmlRecordState) -> &ImpVoiceRecord {
        let XmlRecordValue::ImpVoice(record) = state.record() else {
            panic!("expected IMP voice record")
        };
        record
    }

    #[test]
    fn campaign_base_clears_and_resets_each_record() {
        let mut state = XmlRecordState::new(XmlRecordSchema::CampaignStatsEvents, false);
        assert_eq!(
            start(&mut state, b"CAMPAIGNSTATSEVENTS"),
            XmlRecordAction::ClearTable
        );
        assert_eq!(start(&mut state, b"EVENT"), XmlRecordAction::None);
        property(&mut state, b"uiIndex", &[b"-1"]);
        property(&mut state, b"szText0", &[b"Alpha", b" Beta"]);
        property(&mut state, b"usCityTaken", &[b"258"]);
        assert_eq!(
            end(&mut state, b"EVENT"),
            XmlRecordAction::Commit {
                index: u16::MAX,
                write: false,
            }
        );
        assert_eq!(campaign(&state).city_taken, 2);
        assert_eq!(
            &campaign(&state).texts[0][..11],
            &[65, 108, 112, 104, 97, 32, 66, 101, 116, 97, 0]
        );

        assert_eq!(start(&mut state, b"EVENT"), XmlRecordAction::None);
        property(&mut state, b"uiIndex", &[b"3"]);
        assert_eq!(
            end(&mut state, b"EVENT"),
            XmlRecordAction::Commit {
                index: 3,
                write: true,
            }
        );
        assert_eq!(campaign(&state).city_taken, 0);
        assert_eq!(campaign(&state).texts[0], [0; CAMPAIGN_TEXT_CAPACITY]);
    }

    #[test]
    fn campaign_translation_inherits_missing_fields() {
        let mut state = XmlRecordState::new(XmlRecordSchema::CampaignStatsEvents, true);
        assert_eq!(
            start(&mut state, b"CAMPAIGNSTATSEVENTS"),
            XmlRecordAction::None
        );
        start(&mut state, b"EVENT");
        property(&mut state, b"uiIndex", &[b"2"]);
        property(&mut state, b"szText4", &["Grüße".as_bytes()]);
        end(&mut state, b"EVENT");

        start(&mut state, b"EVENT");
        property(&mut state, b"uiIndex", &[b"5"]);
        assert_eq!(
            end(&mut state, b"EVENT"),
            XmlRecordAction::Commit {
                index: 5,
                write: true,
            }
        );
        assert_eq!(
            &campaign(&state).texts[4][..6],
            &[71, 114, 252, 223, 101, 0]
        );
    }

    #[test]
    fn campaign_text_capacity_matches_the_fixed_destination() {
        let mut state = XmlRecordState::new(XmlRecordSchema::CampaignStatsEvents, false);
        start(&mut state, b"CAMPAIGNSTATSEVENTS");
        start(&mut state, b"EVENT");
        let accepted = vec![b'a'; CAMPAIGN_TEXT_CAPACITY - 1];
        assert_eq!(
            property(&mut state, b"szText0", &[&accepted]),
            XmlRecordAction::None
        );
        let before = campaign(&state).texts[0];
        let rejected = vec![b'b'; CAMPAIGN_TEXT_CAPACITY];
        assert_eq!(
            property(&mut state, b"szText0", &[&rejected]),
            XmlRecordAction::Rejected(XmlRecordRejection::TextTooLong)
        );
        assert_eq!(campaign(&state).texts[0], before);
    }

    #[test]
    fn load_screen_flags_use_uint8_truth_and_counter_index_survives_rejection() {
        let mut state = XmlRecordState::new(XmlRecordSchema::LoadScreenHints, false);
        assert_eq!(
            start(&mut state, b"LOADSCREENHINTS"),
            XmlRecordAction::ClearTable
        );
        start(&mut state, b"LOADSCREENHINT");
        property(&mut state, b"uiIndex", &[b"999"]);
        property(&mut state, b"szName", &[b"Hint"]);
        property(&mut state, b"lore", &[b"1"]);
        property(&mut state, b"weapons", &[b"256"]);
        property(&mut state, b"covertops", &[b"-1"]);
        assert_eq!(
            end(&mut state, b"LOADSCREENHINT"),
            XmlRecordAction::Commit {
                index: 999,
                write: true,
            }
        );
        assert_eq!(load_screen(&state).flags, 0x101);

        start(&mut state, b"LOADSCREENHINT");
        property(&mut state, b"uiIndex", &[b"1000"]);
        assert_eq!(
            end(&mut state, b"LOADSCREENHINT"),
            XmlRecordAction::Commit {
                index: 1000,
                write: false,
            }
        );
        assert_eq!(load_screen(&state).flags, 0);
        assert_eq!(load_screen(&state).name, [0; LOAD_SCREEN_NAME_CAPACITY]);
    }

    #[test]
    fn load_screen_translation_does_not_reset_hidden_values() {
        let mut state = XmlRecordState::new(XmlRecordSchema::LoadScreenHints, true);
        let mut parts = state.parts();
        let XmlRecordValue::LoadScreen(record) = &mut parts.record else {
            unreachable!()
        };
        record.index = 17;
        record.flags = 0x55;
        record.already_shown = 9;
        state = XmlRecordState::from_parts(parts).unwrap();
        start(&mut state, b"LOADSCREENHINTS");
        start(&mut state, b"LOADSCREENHINT");
        property(&mut state, b"szName", &[b"Translated"]);
        assert_eq!(
            end(&mut state, b"LOADSCREENHINT"),
            XmlRecordAction::Commit {
                index: 17,
                write: true,
            }
        );
        assert_eq!(load_screen(&state).flags, 0x55);
        assert_eq!(load_screen(&state).already_shown, 9);
    }

    #[test]
    fn old_archive_carries_records_and_rejects_the_undefined_index() {
        let mut state = XmlRecordState::new(XmlRecordSchema::OldAimArchive, false);
        let mut parts = state.parts();
        let XmlRecordValue::OldAim(record) = &mut parts.record else {
            unreachable!()
        };
        record.visible_old_merc = 7;
        state = XmlRecordState::from_parts(parts).unwrap();
        start(&mut state, b"OLD_MERC");
        start(&mut state, b"MERC");
        property(&mut state, b"uiIndex", &[b"254"]);
        property(&mut state, b"Name", &[b"abcdef"]);
        property(&mut state, b"FaceID", &[b"-32769"]);
        assert_eq!(
            end(&mut state, b"MERC"),
            XmlRecordAction::Commit {
                index: 254,
                write: true,
            }
        );
        assert_eq!(old_aim(&state).face_id, 32767);

        start(&mut state, b"MERC");
        property(&mut state, b"Name", &[b"x"]);
        end(&mut state, b"MERC");
        assert_eq!(&old_aim(&state).name[..7], &[120, 0, 99, 100, 101, 102, 0]);
        assert_eq!(old_aim(&state).visible_old_merc, 7);

        start(&mut state, b"MERC");
        property(&mut state, b"uiIndex", &[b"255"]);
        assert_eq!(
            end(&mut state, b"MERC"),
            XmlRecordAction::Rejected(XmlRecordRejection::IndexOutOfRange(255))
        );
    }

    #[test]
    fn old_archive_input_limit_is_1000_bytes() {
        let mut state = XmlRecordState::new(XmlRecordSchema::OldAimArchive, false);
        start(&mut state, b"OLD_MERC");
        start(&mut state, b"MERC");
        for length in [999, 1000, 1001] {
            let input = vec![b'a'; length];
            assert_eq!(start(&mut state, b"Bio"), XmlRecordAction::None);
            data(&mut state, &input);
            assert_eq!(state.input_length(), length.min(1000) as u32);
            assert_eq!(end(&mut state, b"Bio"), XmlRecordAction::None);
            assert_eq!(old_aim(&state).bio[length.min(1000)], 0);
        }
    }

    #[test]
    fn imp_voice_append_preserves_full_record_tail_and_raw_values() {
        let mut state = XmlRecordState::new(XmlRecordSchema::ImpVoices, false);
        start(&mut state, b"IMPVOICELIST");
        start(&mut state, b"VOICE");
        property(&mut state, b"szVoiceSetName", &[b"abcdef"]);
        property(&mut state, b"voiceset", &[b"65537"]);
        property(&mut state, b"bSex", &[b"258"]);
        assert_eq!(end(&mut state, b"VOICE"), XmlRecordAction::Append);
        assert_eq!(imp_voice(&state).voice_set, 1);
        assert_eq!(imp_voice(&state).sex, 2);
        assert_eq!(imp_voice(&state).exists, 1);

        start(&mut state, b"VOICE");
        property(&mut state, b"szVoiceSetName", &[b"x"]);
        assert_eq!(end(&mut state, b"VOICE"), XmlRecordAction::Append);
        assert_eq!(
            &imp_voice(&state).name[..7],
            &[120, 0, 99, 100, 101, 102, 0]
        );
        assert_eq!(imp_voice(&state).voice_set, 1);
        assert_eq!(imp_voice(&state).sex, 2);
    }

    #[test]
    fn invalid_utf8_retains_the_field_except_for_the_forced_last_nul() {
        let mut state = XmlRecordState::new(XmlRecordSchema::ImpVoices, false);
        let mut parts = state.parts();
        let XmlRecordValue::ImpVoice(record) = &mut parts.record else {
            unreachable!()
        };
        record.name[0] = 65;
        record.name[IMP_VOICE_NAME_CAPACITY - 1] = 77;
        state = XmlRecordState::from_parts(parts).unwrap();
        start(&mut state, b"IMPVOICELIST");
        start(&mut state, b"VOICE");
        assert_eq!(
            property(&mut state, b"szVoiceSetName", &[&[0xff]]),
            XmlRecordAction::Rejected(XmlRecordRejection::Text(NativeTextError::InvalidUtf8))
        );
        assert_eq!(imp_voice(&state).name[0], 65);
        assert_eq!(imp_voice(&state).name[IMP_VOICE_NAME_CAPACITY - 1], 0);
    }

    #[test]
    fn short_input_limit_and_embedded_nul_match_the_c_buffer() {
        let mut state = XmlRecordState::new(XmlRecordSchema::ImpVoices, false);
        start(&mut state, b"IMPVOICELIST");
        start(&mut state, b"VOICE");
        for length in [499, 500, 501] {
            assert_eq!(start(&mut state, b"szVoiceSetName"), XmlRecordAction::None);
            let input = vec![b'a'; length];
            data(&mut state, &input);
            assert_eq!(state.input_length(), length.min(500) as u32);
            assert_eq!(
                end(&mut state, b"szVoiceSetName"),
                XmlRecordAction::Rejected(XmlRecordRejection::TextTooLong)
            );
        }
        assert_eq!(
            property(&mut state, b"szVoiceSetName", &[b"ok\0ignored"]),
            XmlRecordAction::None
        );
        assert_eq!(&imp_voice(&state).name[..3], &[111, 107, 0]);
    }

    #[test]
    fn nul_inside_one_callback_uses_the_next_callback_at_the_c_string_end() {
        let mut state = XmlRecordState::new(XmlRecordSchema::ImpVoices, false);
        start(&mut state, b"IMPVOICELIST");
        start(&mut state, b"VOICE");
        assert_eq!(
            property(&mut state, b"szVoiceSetName", &[b"ab\0x", b"cd"]),
            XmlRecordAction::None
        );
        assert_eq!(&imp_voice(&state).name[..5], &[97, 98, 99, 100, 0]);

        assert_eq!(start(&mut state, b"szVoiceSetName"), XmlRecordAction::None);
        data(&mut state, b"\0ignored");
        data(&mut state, b"later");
        assert_eq!(end(&mut state, b"szVoiceSetName"), XmlRecordAction::None);
        assert_eq!(&imp_voice(&state).name[..6], &[108, 97, 116, 101, 114, 0]);
    }

    #[test]
    fn imported_fixed_fields_need_a_nul_but_keep_valid_tail_values() {
        let mut imp = XmlRecordState::new(XmlRecordSchema::ImpVoices, false).parts();
        let XmlRecordValue::ImpVoice(record) = &mut imp.record else {
            unreachable!()
        };
        record.name.fill(u32::from(b'A'));
        assert_eq!(
            XmlRecordState::from_parts(imp.clone()),
            Err(XmlRecordError::InvalidState)
        );
        let XmlRecordValue::ImpVoice(record) = &mut imp.record else {
            unreachable!()
        };
        record.name[1] = 0;
        record.name[2] = u32::from(b'B');
        let mut accepted = XmlRecordState::from_parts(imp).unwrap();
        start(&mut accepted, b"IMPVOICELIST");
        start(&mut accepted, b"VOICE");
        assert_eq!(end(&mut accepted, b"VOICE"), XmlRecordAction::Append);
        assert_eq!(&imp_voice(&accepted).name[..3], &[65, 0, 66]);

        let mut campaign = XmlRecordState::new(XmlRecordSchema::CampaignStatsEvents, false).parts();
        let XmlRecordValue::Campaign(record) = &mut campaign.record else {
            unreachable!()
        };
        record.texts[3].fill(u32::from(b'C'));
        assert_eq!(
            XmlRecordState::from_parts(campaign),
            Err(XmlRecordError::InvalidState)
        );

        let mut load = XmlRecordState::new(XmlRecordSchema::LoadScreenHints, false).parts();
        let XmlRecordValue::LoadScreen(record) = &mut load.record else {
            unreachable!()
        };
        record.name.fill(u32::from(b'L'));
        assert_eq!(
            XmlRecordState::from_parts(load),
            Err(XmlRecordError::InvalidState)
        );

        let mut old = XmlRecordState::new(XmlRecordSchema::OldAimArchive, false).parts();
        let XmlRecordValue::OldAim(record) = &mut old.record else {
            unreachable!()
        };
        record.bio.fill(u32::from(b'O'));
        assert_eq!(
            XmlRecordState::from_parts(old),
            Err(XmlRecordError::InvalidState)
        );
    }

    #[test]
    fn transition_and_state_errors_are_atomic() {
        let mut state = XmlRecordState::new(XmlRecordSchema::CampaignStatsEvents, false);
        let before = state.clone();
        assert_eq!(
            xml_record_event(&mut state, XmlRecordEvent::End(b"CAMPAIGNSTATSEVENTS")),
            Err(XmlRecordError::Transition(XmlTextError::DepthUnderflow))
        );
        assert_eq!(state, before);

        let mut parts = state.parts();
        parts.record = XmlRecordValue::ImpVoice(ImpVoiceRecord::default());
        assert_eq!(
            XmlRecordState::from_parts(parts),
            Err(XmlRecordError::InvalidState)
        );

        let mut parts = state.parts();
        let XmlRecordValue::Campaign(record) = &mut parts.record else {
            unreachable!()
        };
        record.texts[9][299] = 0xd800;
        assert_eq!(
            XmlRecordState::from_parts(parts),
            Err(XmlRecordError::InvalidState)
        );

        let mut parts = state.parts();
        parts.transition.text_length = 3;
        parts.bytes[..3].copy_from_slice(b"a\0x");
        assert_eq!(
            XmlRecordState::from_parts(parts),
            Err(XmlRecordError::InvalidState)
        );
    }
}
