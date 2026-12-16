#![deny(unsafe_op_in_unsafe_fn)]

mod font_ffi;
pub use font_ffi::*;

use ja2_formats::{
    decode_encrypted_utf16le, decode_fixed_utf16le_name, native_wide_bytes_to_utf16le,
    native_wide_bytes_to_utf8, utf16le_to_native_wide, utf8_to_native_wide, validate_host_format,
    xml_pair_event, xml_record_event, xml_table_event, xml_text_data, xml_text_end, xml_text_start,
    CampaignRecord, ImpVoiceRecord, LoadScreenRecord, NativeFormatError, NativeFormatWidth,
    NativeTextError, OldAimRecord, XmlPairAction, XmlPairEvent, XmlPairParts, XmlPairRejection,
    XmlPairSchema, XmlPairState, XmlRecordAction, XmlRecordEvent, XmlRecordParts,
    XmlRecordRejection, XmlRecordSchema, XmlRecordState, XmlRecordValue, XmlTableAction,
    XmlTableEvent, XmlTableParts, XmlTableRejection, XmlTableSchema, XmlTableState, XmlTextAction,
    XmlTextStage, XmlTextState, XmlTextTag, CAMPAIGN_TEXT_CAPACITY, CAMPAIGN_TEXT_COUNT,
    IMP_VOICE_NAME_CAPACITY, LOAD_SCREEN_NAME_CAPACITY, OLD_AIM_BIO_CAPACITY,
    OLD_AIM_NAME_CAPACITY, OLD_AIM_NICKNAME_CAPACITY, XML_PAIR_BYTE_CAPACITY,
    XML_PAIR_FIRST_CAPACITY, XML_PAIR_SECOND_CAPACITY, XML_RECORD_BYTE_CAPACITY,
    XML_TABLE_BYTE_CAPACITY, XML_TABLE_TEXT_CAPACITY,
};
use std::mem::{align_of, size_of, MaybeUninit};
use std::ops::Range;
use std::panic::catch_unwind;
use std::ptr;
use std::slice;

pub const JA2_TEXT_OK: u32 = 0;
pub const JA2_TEXT_INVALID: u32 = 1;
pub const JA2_TEXT_CAPACITY: u32 = 2;
pub const JA2_TEXT_ALLOCATION: u32 = 3;

pub const JA2_XML_TEXT_OK: u32 = 0;
pub const JA2_XML_TEXT_INVALID: u32 = 1;

pub const JA2_XML_TEXT_STAGE_NONE: u32 = 0;
pub const JA2_XML_TEXT_STAGE_LIST: u32 = 1;
pub const JA2_XML_TEXT_STAGE_ENTRY: u32 = 2;
pub const JA2_XML_TEXT_STAGE_PROPERTY: u32 = 3;

pub const JA2_XML_TEXT_TAG_UNKNOWN: u32 = 0;
pub const JA2_XML_TEXT_TAG_ROOT: u32 = 1;
pub const JA2_XML_TEXT_TAG_ENTRY: u32 = 2;
pub const JA2_XML_TEXT_TAG_INDEX: u32 = 3;
pub const JA2_XML_TEXT_TAG_TEXT: u32 = 4;

pub const JA2_XML_TEXT_ACTION_NONE: u32 = 0;
pub const JA2_XML_TEXT_ACTION_COMMIT: u32 = 1;
pub const JA2_XML_TEXT_ACTION_INDEX: u32 = 2;
pub const JA2_XML_TEXT_ACTION_TEXT: u32 = 3;

pub const JA2_XML_TABLE_OK: u32 = 0;
pub const JA2_XML_TABLE_INVALID: u32 = 1;

pub const JA2_XML_TABLE_SCHEMA_SENDER_NAME_LIST: u32 = 0;
pub const JA2_XML_TABLE_SCHEMA_HISTORY: u32 = 1;

pub const JA2_XML_TABLE_EVENT_START: u32 = 0;
pub const JA2_XML_TABLE_EVENT_DATA: u32 = 1;
pub const JA2_XML_TABLE_EVENT_END: u32 = 2;

pub const JA2_XML_TABLE_ACTION_NONE: u32 = 0;
pub const JA2_XML_TABLE_ACTION_COMMIT: u32 = 1;
pub const JA2_XML_TABLE_ACTION_REJECTED: u32 = 2;

pub const JA2_XML_TABLE_REJECTION_NONE: u32 = 0;
pub const JA2_XML_TABLE_REJECTION_INVALID_UTF8: u32 = 1;
pub const JA2_XML_TABLE_REJECTION_INVALID_UTF16: u32 = 2;
pub const JA2_XML_TABLE_REJECTION_INVALID_SCALAR: u32 = 3;
pub const JA2_XML_TABLE_REJECTION_INVALID_EXTENT: u32 = 4;
pub const JA2_XML_TABLE_REJECTION_INVALID_TERMINATOR: u32 = 5;
pub const JA2_XML_TABLE_REJECTION_WIRE_LIMIT: u32 = 6;
pub const JA2_XML_TABLE_REJECTION_LENGTH_OVERFLOW: u32 = 7;
pub const JA2_XML_TABLE_REJECTION_ALLOCATION: u32 = 8;
pub const JA2_XML_TABLE_REJECTION_TEXT_TOO_LONG: u32 = 9;
pub const JA2_XML_TABLE_REJECTION_INDEX_OUT_OF_RANGE: u32 = 10;

pub const JA2_XML_PAIR_OK: u32 = 0;
pub const JA2_XML_PAIR_INVALID: u32 = 1;

pub const JA2_XML_PAIR_SCHEMA_EMAIL_MERC_AVAILABLE: u32 = 0;
pub const JA2_XML_PAIR_SCHEMA_EMAIL_MERC_LEVEL_UP: u32 = 1;
pub const JA2_XML_PAIR_SCHEMA_MINERALS: u32 = 2;

pub const JA2_XML_PAIR_EVENT_START: u32 = 0;
pub const JA2_XML_PAIR_EVENT_DATA: u32 = 1;
pub const JA2_XML_PAIR_EVENT_END: u32 = 2;

pub const JA2_XML_PAIR_ACTION_NONE: u32 = 0;
pub const JA2_XML_PAIR_ACTION_COMMIT: u32 = 1;
pub const JA2_XML_PAIR_ACTION_REJECTED: u32 = 2;

pub const JA2_XML_PAIR_REJECTION_NONE: u32 = 0;
pub const JA2_XML_PAIR_REJECTION_INVALID_UTF8: u32 = 1;
pub const JA2_XML_PAIR_REJECTION_INVALID_UTF16: u32 = 2;
pub const JA2_XML_PAIR_REJECTION_INVALID_SCALAR: u32 = 3;
pub const JA2_XML_PAIR_REJECTION_INVALID_EXTENT: u32 = 4;
pub const JA2_XML_PAIR_REJECTION_INVALID_TERMINATOR: u32 = 5;
pub const JA2_XML_PAIR_REJECTION_WIRE_LIMIT: u32 = 6;
pub const JA2_XML_PAIR_REJECTION_LENGTH_OVERFLOW: u32 = 7;
pub const JA2_XML_PAIR_REJECTION_ALLOCATION: u32 = 8;
pub const JA2_XML_PAIR_REJECTION_TEXT_TOO_LONG: u32 = 9;
pub const JA2_XML_PAIR_REJECTION_INDEX_OUT_OF_RANGE: u32 = 10;

pub const JA2_XML_RECORD_OK: u32 = 0;
pub const JA2_XML_RECORD_INVALID: u32 = 1;

pub const JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS: u32 = 0;
pub const JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS: u32 = 1;
pub const JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE: u32 = 2;
pub const JA2_XML_RECORD_SCHEMA_IMP_VOICES: u32 = 3;

pub const JA2_XML_RECORD_EVENT_START: u32 = 0;
pub const JA2_XML_RECORD_EVENT_DATA: u32 = 1;
pub const JA2_XML_RECORD_EVENT_END: u32 = 2;

pub const JA2_XML_RECORD_ACTION_NONE: u32 = 0;
pub const JA2_XML_RECORD_ACTION_CLEAR_TABLE: u32 = 1;
pub const JA2_XML_RECORD_ACTION_COMMIT: u32 = 2;
pub const JA2_XML_RECORD_ACTION_APPEND: u32 = 3;
pub const JA2_XML_RECORD_ACTION_REJECTED: u32 = 4;

pub const JA2_XML_RECORD_REJECTION_NONE: u32 = 0;
pub const JA2_XML_RECORD_REJECTION_INVALID_UTF8: u32 = 1;
pub const JA2_XML_RECORD_REJECTION_INVALID_UTF16: u32 = 2;
pub const JA2_XML_RECORD_REJECTION_INVALID_SCALAR: u32 = 3;
pub const JA2_XML_RECORD_REJECTION_INVALID_EXTENT: u32 = 4;
pub const JA2_XML_RECORD_REJECTION_INVALID_TERMINATOR: u32 = 5;
pub const JA2_XML_RECORD_REJECTION_WIRE_LIMIT: u32 = 6;
pub const JA2_XML_RECORD_REJECTION_LENGTH_OVERFLOW: u32 = 7;
pub const JA2_XML_RECORD_REJECTION_ALLOCATION: u32 = 8;
pub const JA2_XML_RECORD_REJECTION_TEXT_TOO_LONG: u32 = 9;
pub const JA2_XML_RECORD_REJECTION_INDEX_OUT_OF_RANGE: u32 = 10;

const JA2_XML_RECORD_TEXT_CAPACITY: usize = 3_000;

const _: [(); 500] = [(); XML_TABLE_BYTE_CAPACITY];
const _: [(); 128] = [(); XML_TABLE_TEXT_CAPACITY];
const _: [(); 500] = [(); XML_PAIR_BYTE_CAPACITY];
const _: [(); 128] = [(); XML_PAIR_FIRST_CAPACITY];
const _: [(); 640] = [(); XML_PAIR_SECOND_CAPACITY];
const _: [(); 1_000] = [(); XML_RECORD_BYTE_CAPACITY];
const _: [(); 3_000] = [(); JA2_XML_RECORD_TEXT_CAPACITY];
const _: [(); JA2_XML_RECORD_TEXT_CAPACITY] = [(); CAMPAIGN_TEXT_COUNT * CAMPAIGN_TEXT_CAPACITY];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2TextDecodeResult {
    pub status: u32,
    pub length: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2TextFormatResult {
    pub status: u32,
    pub length: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlTextState {
    pub stage: u32,
    pub current_depth: u32,
    pub max_read_depth: u32,
    pub text_length: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlTextResult {
    pub status: u32,
    pub state: Ja2XmlTextState,
    pub value: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlTableState {
    pub stage: u32,
    pub current_depth: u32,
    pub max_read_depth: u32,
    pub text_length: u32,
    pub bytes: [u8; 500],
    pub index: u16,
    pub text_units: u16,
    pub text: [u32; 128],
}

impl Default for Ja2XmlTableState {
    fn default() -> Self {
        Self {
            stage: JA2_XML_TEXT_STAGE_NONE,
            current_depth: 0,
            max_read_depth: 0,
            text_length: 0,
            bytes: [0; XML_TABLE_BYTE_CAPACITY],
            index: 0,
            text_units: 0,
            text: [0; XML_TABLE_TEXT_CAPACITY],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlTableResult {
    pub status: u32,
    pub action: u32,
    pub rejection: u32,
    pub index: u32,
    pub units: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlPairState {
    pub stage: u32,
    pub current_depth: u32,
    pub max_read_depth: u32,
    pub text_length: u32,
    pub bytes: [u8; 500],
    pub index: u16,
    pub first_units: u16,
    pub second_units: u16,
    pub first: [u32; 128],
    pub second: [u32; 640],
}

impl Default for Ja2XmlPairState {
    fn default() -> Self {
        Self {
            stage: JA2_XML_TEXT_STAGE_NONE,
            current_depth: 0,
            max_read_depth: 0,
            text_length: 0,
            bytes: [0; XML_PAIR_BYTE_CAPACITY],
            index: 0,
            first_units: 0,
            second_units: 0,
            first: [0; XML_PAIR_FIRST_CAPACITY],
            second: [0; XML_PAIR_SECOND_CAPACITY],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlPairResult {
    pub status: u32,
    pub action: u32,
    pub rejection: u32,
    pub index: u32,
    pub first_units: u32,
    pub second_units: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlRecordState {
    pub stage: u32,
    pub current_depth: u32,
    pub max_read_depth: u32,
    pub text_length: u32,
    pub bytes: [u8; 1_000],
    pub index: u16,
    pub face_id: i16,
    pub flags: u32,
    pub voice_set: u16,
    pub city_taken: u8,
    pub already_shown: u8,
    pub sex: u8,
    pub exists: u8,
    pub visible_old_merc: u8,
    pub reserved: u8,
    pub text: [u32; 3_000],
}

impl Default for Ja2XmlRecordState {
    fn default() -> Self {
        Self {
            stage: JA2_XML_TEXT_STAGE_NONE,
            current_depth: 0,
            max_read_depth: 0,
            text_length: 0,
            bytes: [0; XML_RECORD_BYTE_CAPACITY],
            index: 0,
            face_id: 0,
            flags: 0,
            voice_set: 0,
            city_taken: 0,
            already_shown: 0,
            sex: 0,
            exists: 0,
            visible_old_merc: 0,
            reserved: 0,
            text: [0; JA2_XML_RECORD_TEXT_CAPACITY],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct Ja2XmlRecordResult {
    pub status: u32,
    pub action: u32,
    pub rejection: u32,
    pub index: u32,
    pub write: u32,
}

fn xml_state(value: Ja2XmlTextState) -> Option<XmlTextState> {
    let stage = match value.stage {
        JA2_XML_TEXT_STAGE_NONE => XmlTextStage::None,
        JA2_XML_TEXT_STAGE_LIST => XmlTextStage::List,
        JA2_XML_TEXT_STAGE_ENTRY => XmlTextStage::Entry,
        JA2_XML_TEXT_STAGE_PROPERTY => XmlTextStage::Property,
        _ => return None,
    };
    Some(XmlTextState {
        stage,
        current_depth: value.current_depth,
        max_read_depth: value.max_read_depth,
        text_length: value.text_length,
    })
}

fn ffi_state(value: XmlTextState) -> Ja2XmlTextState {
    Ja2XmlTextState {
        stage: match value.stage {
            XmlTextStage::None => JA2_XML_TEXT_STAGE_NONE,
            XmlTextStage::List => JA2_XML_TEXT_STAGE_LIST,
            XmlTextStage::Entry => JA2_XML_TEXT_STAGE_ENTRY,
            XmlTextStage::Property => JA2_XML_TEXT_STAGE_PROPERTY,
        },
        current_depth: value.current_depth,
        max_read_depth: value.max_read_depth,
        text_length: value.text_length,
    }
}

fn xml_tag(value: u32) -> Option<XmlTextTag> {
    match value {
        JA2_XML_TEXT_TAG_UNKNOWN => Some(XmlTextTag::Unknown),
        JA2_XML_TEXT_TAG_ROOT => Some(XmlTextTag::Root),
        JA2_XML_TEXT_TAG_ENTRY => Some(XmlTextTag::Entry),
        JA2_XML_TEXT_TAG_INDEX => Some(XmlTextTag::Index),
        JA2_XML_TEXT_TAG_TEXT => Some(XmlTextTag::Text),
        _ => None,
    }
}

fn xml_action(value: XmlTextAction) -> u32 {
    match value {
        XmlTextAction::None => JA2_XML_TEXT_ACTION_NONE,
        XmlTextAction::Commit => JA2_XML_TEXT_ACTION_COMMIT,
        XmlTextAction::Index => JA2_XML_TEXT_ACTION_INDEX,
        XmlTextAction::Text => JA2_XML_TEXT_ACTION_TEXT,
    }
}

fn xml_table_schema(value: u32) -> Option<XmlTableSchema> {
    match value {
        JA2_XML_TABLE_SCHEMA_SENDER_NAME_LIST => Some(XmlTableSchema::SenderNameList),
        JA2_XML_TABLE_SCHEMA_HISTORY => Some(XmlTableSchema::History),
        _ => None,
    }
}

fn xml_table_state(value: Ja2XmlTableState) -> Option<XmlTableState> {
    let transition = xml_state(Ja2XmlTextState {
        stage: value.stage,
        current_depth: value.current_depth,
        max_read_depth: value.max_read_depth,
        text_length: value.text_length,
    })?;
    XmlTableState::from_parts(XmlTableParts {
        transition,
        bytes: value.bytes,
        index: value.index,
        text: value.text,
        text_units: value.text_units,
    })
    .ok()
}

fn ffi_xml_table_state(value: &XmlTableState) -> Ja2XmlTableState {
    let parts = value.parts();
    let transition = ffi_state(parts.transition);
    Ja2XmlTableState {
        stage: transition.stage,
        current_depth: transition.current_depth,
        max_read_depth: transition.max_read_depth,
        text_length: transition.text_length,
        bytes: parts.bytes,
        index: parts.index,
        text_units: parts.text_units.max(1),
        text: parts.text,
    }
}

fn xml_table_rejection(value: XmlTableRejection) -> (u32, u32) {
    match value {
        XmlTableRejection::Text(error) => (
            match error {
                NativeTextError::InvalidUtf8 => JA2_XML_TABLE_REJECTION_INVALID_UTF8,
                NativeTextError::InvalidUtf16 => JA2_XML_TABLE_REJECTION_INVALID_UTF16,
                NativeTextError::InvalidScalar => JA2_XML_TABLE_REJECTION_INVALID_SCALAR,
                NativeTextError::InvalidExtent => JA2_XML_TABLE_REJECTION_INVALID_EXTENT,
                NativeTextError::InvalidTerminator => JA2_XML_TABLE_REJECTION_INVALID_TERMINATOR,
                NativeTextError::WireLimit => JA2_XML_TABLE_REJECTION_WIRE_LIMIT,
                NativeTextError::LengthOverflow => JA2_XML_TABLE_REJECTION_LENGTH_OVERFLOW,
                NativeTextError::AllocationFailed => JA2_XML_TABLE_REJECTION_ALLOCATION,
            },
            0,
        ),
        XmlTableRejection::TextTooLong => (JA2_XML_TABLE_REJECTION_TEXT_TOO_LONG, 0),
        XmlTableRejection::IndexOutOfRange(index) => {
            (JA2_XML_TABLE_REJECTION_INDEX_OUT_OF_RANGE, u32::from(index))
        }
    }
}

fn xml_table_result(action: XmlTableAction) -> Ja2XmlTableResult {
    let mut result = Ja2XmlTableResult {
        status: JA2_XML_TABLE_OK,
        ..Ja2XmlTableResult::default()
    };
    match action {
        XmlTableAction::None => {}
        XmlTableAction::Commit { index, units } => {
            result.action = JA2_XML_TABLE_ACTION_COMMIT;
            result.index = u32::from(index);
            result.units = u32::from(units);
        }
        XmlTableAction::Rejected(rejection) => {
            result.action = JA2_XML_TABLE_ACTION_REJECTED;
            (result.rejection, result.index) = xml_table_rejection(rejection);
        }
    }
    result
}

fn xml_pair_schema(value: u32) -> Option<XmlPairSchema> {
    match value {
        JA2_XML_PAIR_SCHEMA_EMAIL_MERC_AVAILABLE => Some(XmlPairSchema::EmailMercAvailable),
        JA2_XML_PAIR_SCHEMA_EMAIL_MERC_LEVEL_UP => Some(XmlPairSchema::EmailMercLevelUp),
        JA2_XML_PAIR_SCHEMA_MINERALS => Some(XmlPairSchema::Minerals),
        _ => None,
    }
}

fn xml_pair_state(value: Ja2XmlPairState) -> Option<XmlPairState> {
    let transition = xml_state(Ja2XmlTextState {
        stage: value.stage,
        current_depth: value.current_depth,
        max_read_depth: value.max_read_depth,
        text_length: value.text_length,
    })?;
    XmlPairState::from_parts(XmlPairParts {
        transition,
        bytes: value.bytes,
        index: value.index,
        first: value.first,
        first_units: value.first_units,
        second: value.second,
        second_units: value.second_units,
    })
    .ok()
}

fn ffi_xml_pair_state(value: &XmlPairState) -> Ja2XmlPairState {
    let parts = value.parts();
    let transition = ffi_state(parts.transition);
    Ja2XmlPairState {
        stage: transition.stage,
        current_depth: transition.current_depth,
        max_read_depth: transition.max_read_depth,
        text_length: transition.text_length,
        bytes: parts.bytes,
        index: parts.index,
        first_units: parts.first_units.max(1),
        second_units: parts.second_units.max(1),
        first: parts.first,
        second: parts.second,
    }
}

fn xml_pair_rejection(value: XmlPairRejection) -> (u32, u32) {
    match value {
        XmlPairRejection::Text(error) => (
            match error {
                NativeTextError::InvalidUtf8 => JA2_XML_PAIR_REJECTION_INVALID_UTF8,
                NativeTextError::InvalidUtf16 => JA2_XML_PAIR_REJECTION_INVALID_UTF16,
                NativeTextError::InvalidScalar => JA2_XML_PAIR_REJECTION_INVALID_SCALAR,
                NativeTextError::InvalidExtent => JA2_XML_PAIR_REJECTION_INVALID_EXTENT,
                NativeTextError::InvalidTerminator => JA2_XML_PAIR_REJECTION_INVALID_TERMINATOR,
                NativeTextError::WireLimit => JA2_XML_PAIR_REJECTION_WIRE_LIMIT,
                NativeTextError::LengthOverflow => JA2_XML_PAIR_REJECTION_LENGTH_OVERFLOW,
                NativeTextError::AllocationFailed => JA2_XML_PAIR_REJECTION_ALLOCATION,
            },
            0,
        ),
        XmlPairRejection::TextTooLong => (JA2_XML_PAIR_REJECTION_TEXT_TOO_LONG, 0),
        XmlPairRejection::IndexOutOfRange(index) => {
            (JA2_XML_PAIR_REJECTION_INDEX_OUT_OF_RANGE, u32::from(index))
        }
    }
}

fn xml_pair_result(action: XmlPairAction) -> Ja2XmlPairResult {
    let mut result = Ja2XmlPairResult {
        status: JA2_XML_PAIR_OK,
        ..Ja2XmlPairResult::default()
    };
    match action {
        XmlPairAction::None => {}
        XmlPairAction::Commit {
            index,
            first_units,
            second_units,
        } => {
            result.action = JA2_XML_PAIR_ACTION_COMMIT;
            result.index = u32::from(index);
            result.first_units = u32::from(first_units);
            result.second_units = u32::from(second_units);
        }
        XmlPairAction::Rejected(rejection) => {
            result.action = JA2_XML_PAIR_ACTION_REJECTED;
            (result.rejection, result.index) = xml_pair_rejection(rejection);
        }
    }
    result
}

fn xml_record_schema(value: u32) -> Option<XmlRecordSchema> {
    match value {
        JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS => Some(XmlRecordSchema::CampaignStatsEvents),
        JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS => Some(XmlRecordSchema::LoadScreenHints),
        JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE => Some(XmlRecordSchema::OldAimArchive),
        JA2_XML_RECORD_SCHEMA_IMP_VOICES => Some(XmlRecordSchema::ImpVoices),
        _ => None,
    }
}

fn copied_array<const N: usize>(value: &[u32]) -> Option<[u32; N]> {
    value.try_into().ok()
}

fn xml_record_state(
    value: Ja2XmlRecordState,
    schema: XmlRecordSchema,
    localized: bool,
) -> Option<XmlRecordState> {
    if value.reserved != 0 {
        return None;
    }
    let transition = xml_state(Ja2XmlTextState {
        stage: value.stage,
        current_depth: value.current_depth,
        max_read_depth: value.max_read_depth,
        text_length: value.text_length,
    })?;
    let record = match schema {
        XmlRecordSchema::CampaignStatsEvents => {
            let mut texts = [[0; CAMPAIGN_TEXT_CAPACITY]; CAMPAIGN_TEXT_COUNT];
            for (index, text) in texts.iter_mut().enumerate() {
                let start = index * CAMPAIGN_TEXT_CAPACITY;
                *text = copied_array(&value.text[start..start + CAMPAIGN_TEXT_CAPACITY])?;
            }
            XmlRecordValue::Campaign(CampaignRecord {
                index: value.index,
                texts,
                city_taken: value.city_taken,
            })
        }
        XmlRecordSchema::LoadScreenHints => XmlRecordValue::LoadScreen(LoadScreenRecord {
            index: value.index,
            name: copied_array(&value.text[..LOAD_SCREEN_NAME_CAPACITY])?,
            flags: value.flags,
            already_shown: value.already_shown,
        }),
        XmlRecordSchema::OldAimArchive => {
            let name_start = OLD_AIM_NICKNAME_CAPACITY;
            let bio_start = name_start + OLD_AIM_NAME_CAPACITY;
            XmlRecordValue::OldAim(OldAimRecord {
                index: u8::try_from(value.index).ok()?,
                nickname: copied_array(&value.text[..name_start])?,
                name: copied_array(&value.text[name_start..bio_start])?,
                bio: copied_array(&value.text[bio_start..bio_start + OLD_AIM_BIO_CAPACITY])?,
                face_id: value.face_id,
                visible_old_merc: value.visible_old_merc,
            })
        }
        XmlRecordSchema::ImpVoices => XmlRecordValue::ImpVoice(ImpVoiceRecord {
            name: copied_array(&value.text[..IMP_VOICE_NAME_CAPACITY])?,
            voice_set: value.voice_set,
            sex: value.sex,
            exists: value.exists,
        }),
    };
    let state = XmlRecordState::from_parts(XmlRecordParts {
        schema,
        localized,
        transition,
        bytes: value.bytes,
        record,
    })
    .ok()?;
    if ffi_xml_record_state(&state) != value {
        return None;
    }
    Some(state)
}

fn ffi_xml_record_state(value: &XmlRecordState) -> Ja2XmlRecordState {
    let parts = value.parts();
    let transition = ffi_state(parts.transition);
    let mut result = Ja2XmlRecordState {
        stage: transition.stage,
        current_depth: transition.current_depth,
        max_read_depth: transition.max_read_depth,
        text_length: transition.text_length,
        bytes: parts.bytes,
        ..Ja2XmlRecordState::default()
    };
    match parts.record {
        XmlRecordValue::Campaign(record) => {
            result.index = record.index;
            result.city_taken = record.city_taken;
            for (index, text) in record.texts.iter().enumerate() {
                let start = index * CAMPAIGN_TEXT_CAPACITY;
                result.text[start..start + CAMPAIGN_TEXT_CAPACITY].copy_from_slice(text);
            }
        }
        XmlRecordValue::LoadScreen(record) => {
            result.index = record.index;
            result.flags = record.flags;
            result.already_shown = record.already_shown;
            result.text[..LOAD_SCREEN_NAME_CAPACITY].copy_from_slice(&record.name);
        }
        XmlRecordValue::OldAim(record) => {
            let name_start = OLD_AIM_NICKNAME_CAPACITY;
            let bio_start = name_start + OLD_AIM_NAME_CAPACITY;
            result.index = u16::from(record.index);
            result.face_id = record.face_id;
            result.visible_old_merc = record.visible_old_merc;
            result.text[..name_start].copy_from_slice(&record.nickname);
            result.text[name_start..bio_start].copy_from_slice(&record.name);
            result.text[bio_start..bio_start + OLD_AIM_BIO_CAPACITY].copy_from_slice(&record.bio);
        }
        XmlRecordValue::ImpVoice(record) => {
            result.voice_set = record.voice_set;
            result.sex = record.sex;
            result.exists = record.exists;
            result.text[..IMP_VOICE_NAME_CAPACITY].copy_from_slice(&record.name);
        }
    }
    result
}

fn xml_record_rejection(value: XmlRecordRejection) -> (u32, u32) {
    match value {
        XmlRecordRejection::Text(error) => (
            match error {
                NativeTextError::InvalidUtf8 => JA2_XML_RECORD_REJECTION_INVALID_UTF8,
                NativeTextError::InvalidUtf16 => JA2_XML_RECORD_REJECTION_INVALID_UTF16,
                NativeTextError::InvalidScalar => JA2_XML_RECORD_REJECTION_INVALID_SCALAR,
                NativeTextError::InvalidExtent => JA2_XML_RECORD_REJECTION_INVALID_EXTENT,
                NativeTextError::InvalidTerminator => JA2_XML_RECORD_REJECTION_INVALID_TERMINATOR,
                NativeTextError::WireLimit => JA2_XML_RECORD_REJECTION_WIRE_LIMIT,
                NativeTextError::LengthOverflow => JA2_XML_RECORD_REJECTION_LENGTH_OVERFLOW,
                NativeTextError::AllocationFailed => JA2_XML_RECORD_REJECTION_ALLOCATION,
            },
            0,
        ),
        XmlRecordRejection::TextTooLong => (JA2_XML_RECORD_REJECTION_TEXT_TOO_LONG, 0),
        XmlRecordRejection::IndexOutOfRange(index) => (
            JA2_XML_RECORD_REJECTION_INDEX_OUT_OF_RANGE,
            u32::from(index),
        ),
    }
}

fn xml_record_result(action: XmlRecordAction) -> Ja2XmlRecordResult {
    let mut result = Ja2XmlRecordResult {
        status: JA2_XML_RECORD_OK,
        ..Ja2XmlRecordResult::default()
    };
    match action {
        XmlRecordAction::None => {}
        XmlRecordAction::ClearTable => result.action = JA2_XML_RECORD_ACTION_CLEAR_TABLE,
        XmlRecordAction::Commit { index, write } => {
            result.action = JA2_XML_RECORD_ACTION_COMMIT;
            result.index = u32::from(index);
            result.write = u32::from(write);
        }
        XmlRecordAction::Append => result.action = JA2_XML_RECORD_ACTION_APPEND,
        XmlRecordAction::Rejected(rejection) => {
            result.action = JA2_XML_RECORD_ACTION_REJECTED;
            (result.rejection, result.index) = xml_record_rejection(rejection);
        }
    }
    result
}

fn invalid_xml_result(state: Ja2XmlTextState) -> Ja2XmlTextResult {
    Ja2XmlTextResult {
        status: JA2_XML_TEXT_INVALID,
        state,
        value: 0,
    }
}

fn invalid_xml_table_result() -> Ja2XmlTableResult {
    Ja2XmlTableResult {
        status: JA2_XML_TABLE_INVALID,
        ..Ja2XmlTableResult::default()
    }
}

fn invalid_xml_pair_result() -> Ja2XmlPairResult {
    Ja2XmlPairResult {
        status: JA2_XML_PAIR_INVALID,
        ..Ja2XmlPairResult::default()
    }
}

fn invalid_xml_record_result() -> Ja2XmlRecordResult {
    Ja2XmlRecordResult {
        status: JA2_XML_RECORD_INVALID,
        ..Ja2XmlRecordResult::default()
    }
}

fn invalid_result() -> Ja2TextDecodeResult {
    Ja2TextDecodeResult {
        status: JA2_TEXT_INVALID,
        length: 0,
    }
}

fn format_result(status: u32, length: usize) -> Ja2TextFormatResult {
    Ja2TextFormatResult { status, length }
}

fn invalid_format_result() -> Ja2TextFormatResult {
    format_result(JA2_TEXT_INVALID, 0)
}

fn span(pointer: *const u8, len: usize) -> Option<Range<usize>> {
    if len == 0 || len > isize::MAX as usize {
        return None;
    }
    let start = pointer as usize;
    Some(start..start.checked_add(len)?)
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    !left.is_empty() && !right.is_empty() && left.start < right.end && right.start < left.end
}

fn byte_span(pointer: *const u8, len: usize) -> Option<Range<usize>> {
    if pointer.is_null() || len > isize::MAX as usize {
        return None;
    }
    let start = pointer as usize;
    Some(start..start.checked_add(len)?)
}

fn conversion_result(status: u32, length: usize) -> Ja2TextDecodeResult {
    if length > i32::MAX as usize {
        return invalid_result();
    }
    Ja2TextDecodeResult {
        status,
        length: length as u32,
    }
}

fn native_wide_extent(units: usize) -> Option<usize> {
    units
        .checked_mul(size_of::<u32>())
        .filter(|&bytes| bytes <= isize::MAX as usize)
}

unsafe fn decode(
    data: *const u8,
    len: usize,
    output: *mut u32,
    capacity: usize,
) -> Ja2TextDecodeResult {
    if data.is_null()
        || len == 0
        || len > isize::MAX as usize
        || len / 2 > u32::MAX as usize
        || (capacity != 0 && (output.is_null() || (output as usize) % align_of::<u32>() != 0))
    {
        return invalid_result();
    }
    let Some(input_span) = span(data, len) else {
        return invalid_result();
    };
    if capacity != 0 {
        let Some(output_bytes) = capacity.checked_mul(size_of::<u32>()) else {
            return invalid_result();
        };
        let Some(output_span) = span(output.cast_const().cast(), output_bytes) else {
            return invalid_result();
        };
        if overlaps(&input_span, &output_span) {
            return invalid_result();
        }
    }

    let bytes = unsafe { slice::from_raw_parts(data, len) };
    let Ok(decoded) = decode_encrypted_utf16le(bytes) else {
        return invalid_result();
    };
    let Ok(length) = u32::try_from(decoded.len()) else {
        return invalid_result();
    };
    if decoded.len() > capacity {
        return Ja2TextDecodeResult {
            status: JA2_TEXT_CAPACITY,
            length,
        };
    }
    if !decoded.is_empty() {
        let destination = unsafe { slice::from_raw_parts_mut(output, decoded.len()) };
        destination.copy_from_slice(&decoded);
    }
    Ja2TextDecodeResult {
        status: JA2_TEXT_OK,
        length,
    }
}

/// Decode one complete encrypted UTF-16LE record into Unicode scalar values.
///
/// # Safety
/// The non-null input must cover `len` initialized bytes. For nonzero
/// `capacity`, output must be aligned and writable for that many `uint32_t`
/// values. Both extents must remain live for the call; overlap is rejected
/// before either Rust slice is created.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_decode_encrypted_utf16le(
    data: *const u8,
    len: usize,
    output: *mut u32,
    capacity: usize,
) -> Ja2TextDecodeResult {
    catch_unwind(|| unsafe { decode(data, len, output, capacity) })
        .unwrap_or_else(|_| invalid_result())
}

unsafe fn convert_utf8_to_native_wide(
    source: *const u8,
    source_bytes: usize,
    destination: *mut u8,
    capacity_units: usize,
    terminate: u32,
) -> Ja2TextDecodeResult {
    let terminate = terminate != 0;
    if source_bytes == 0 && !terminate {
        return invalid_result();
    }
    let Some(input_span) = byte_span(source, source_bytes) else {
        return invalid_result();
    };
    if capacity_units != 0 {
        let Some(output_bytes) = native_wide_extent(capacity_units) else {
            return invalid_result();
        };
        let Some(output_span) = byte_span(destination.cast_const(), output_bytes) else {
            return invalid_result();
        };
        if overlaps(&input_span, &output_span) {
            return invalid_result();
        }
    }

    let bytes = unsafe { slice::from_raw_parts(source, source_bytes) };
    let Ok(converted) = utf8_to_native_wide(bytes, terminate) else {
        return invalid_result();
    };
    let result = conversion_result(JA2_TEXT_OK, converted.len());
    if result.status != JA2_TEXT_OK {
        return result;
    }
    if destination.is_null() && capacity_units == 0 {
        return result;
    }
    if converted.len() > capacity_units {
        return conversion_result(JA2_TEXT_CAPACITY, converted.len());
    }

    let Some(output_bytes) = native_wide_extent(converted.len()) else {
        return invalid_result();
    };
    if output_bytes != 0 {
        for (index, unit) in converted.iter().enumerate() {
            let bytes = unit.to_ne_bytes();
            unsafe {
                ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    destination.add(index * size_of::<u32>()),
                    size_of::<u32>(),
                );
            }
        }
    }
    result
}

unsafe fn convert_native_wide_to_utf8(
    source: *const u8,
    source_units: usize,
    destination: *mut u8,
    capacity_bytes: usize,
    terminate: u32,
) -> Ja2TextDecodeResult {
    let terminate = terminate != 0;
    if source_units == 0 && !terminate {
        return invalid_result();
    }
    let Some(input_bytes) = native_wide_extent(source_units) else {
        return invalid_result();
    };
    let Some(input_span) = byte_span(source, input_bytes) else {
        return invalid_result();
    };
    if capacity_bytes != 0 {
        let Some(output_span) = byte_span(destination.cast_const(), capacity_bytes) else {
            return invalid_result();
        };
        if overlaps(&input_span, &output_span) {
            return invalid_result();
        }
    }

    let bytes = unsafe { slice::from_raw_parts(source, input_bytes) };
    let Ok(converted) = native_wide_bytes_to_utf8(bytes, terminate) else {
        return invalid_result();
    };
    let result = conversion_result(JA2_TEXT_OK, converted.len());
    if result.status != JA2_TEXT_OK {
        return result;
    }
    if destination.is_null() && capacity_bytes == 0 {
        return result;
    }
    if converted.len() > capacity_bytes {
        return conversion_result(JA2_TEXT_CAPACITY, converted.len());
    }

    if !converted.is_empty() {
        unsafe {
            ptr::copy_nonoverlapping(converted.as_ptr(), destination, converted.len());
        }
    }
    result
}

unsafe fn convert_native_wide_to_utf16le(
    source: *const u8,
    source_units: usize,
    max_wire_units: usize,
    destination: *mut u8,
    capacity_bytes: usize,
) -> Ja2TextDecodeResult {
    let Some(input_bytes) = native_wide_extent(source_units) else {
        return invalid_result();
    };
    let Some(input_span) = byte_span(source, input_bytes) else {
        return invalid_result();
    };
    if capacity_bytes != 0 {
        let Some(output_span) = byte_span(destination.cast_const(), capacity_bytes) else {
            return invalid_result();
        };
        if overlaps(&input_span, &output_span) {
            return invalid_result();
        }
    }

    let bytes = unsafe { slice::from_raw_parts(source, input_bytes) };
    let Ok(converted) = native_wide_bytes_to_utf16le(bytes, max_wire_units) else {
        return invalid_result();
    };
    let result = conversion_result(JA2_TEXT_OK, converted.len());
    if result.status != JA2_TEXT_OK {
        return result;
    }
    if destination.is_null() && capacity_bytes == 0 {
        return result;
    }
    if converted.len() > capacity_bytes {
        return conversion_result(JA2_TEXT_CAPACITY, converted.len());
    }
    unsafe {
        ptr::copy_nonoverlapping(converted.as_ptr(), destination, converted.len());
    }
    result
}

unsafe fn convert_utf16le_to_native_wide(
    source: *const u8,
    source_bytes: usize,
    max_wire_units: usize,
    destination: *mut u8,
    capacity_units: usize,
) -> Ja2TextDecodeResult {
    let Some(input_span) = byte_span(source, source_bytes) else {
        return invalid_result();
    };
    if capacity_units != 0 {
        let Some(output_bytes) = native_wide_extent(capacity_units) else {
            return invalid_result();
        };
        let Some(output_span) = byte_span(destination.cast_const(), output_bytes) else {
            return invalid_result();
        };
        if overlaps(&input_span, &output_span) {
            return invalid_result();
        }
    }

    let bytes = unsafe { slice::from_raw_parts(source, source_bytes) };
    let Ok(converted) = utf16le_to_native_wide(bytes, max_wire_units) else {
        return invalid_result();
    };
    let result = conversion_result(JA2_TEXT_OK, converted.len());
    if result.status != JA2_TEXT_OK {
        return result;
    }
    if destination.is_null() && capacity_units == 0 {
        return result;
    }
    if converted.len() > capacity_units {
        return conversion_result(JA2_TEXT_CAPACITY, converted.len());
    }
    for (index, unit) in converted.iter().enumerate() {
        let bytes = unit.to_ne_bytes();
        unsafe {
            ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                destination.add(index * size_of::<u32>()),
                size_of::<u32>(),
            );
        }
    }
    result
}

unsafe fn decode_fixed_name(
    source: *const u8,
    wire_units: usize,
    destination: *mut u8,
    capacity_units: usize,
) -> Ja2TextDecodeResult {
    if wire_units != 10 && wire_units != 30 {
        return invalid_result();
    }
    let Some(input_bytes) = wire_units.checked_mul(size_of::<u16>()) else {
        return invalid_result();
    };
    let Some(input_span) = byte_span(source, input_bytes) else {
        return invalid_result();
    };
    let Some(output_bytes) = native_wide_extent(wire_units) else {
        return invalid_result();
    };
    if capacity_units != 0 && destination.is_null() {
        return invalid_result();
    }
    if capacity_units >= wire_units {
        let Some(output_span) = byte_span(destination.cast_const(), output_bytes) else {
            return invalid_result();
        };
        if overlaps(&input_span, &output_span) {
            return invalid_result();
        }
    }

    let bytes = unsafe { slice::from_raw_parts(source, input_bytes) };
    let Ok(decoded) = decode_fixed_utf16le_name(bytes) else {
        return invalid_result();
    };
    let result = conversion_result(JA2_TEXT_OK, decoded.len());
    if result.status != JA2_TEXT_OK {
        return result;
    }
    if destination.is_null() && capacity_units == 0 {
        return result;
    }
    if capacity_units < wire_units {
        return conversion_result(JA2_TEXT_CAPACITY, decoded.len());
    }

    unsafe {
        ptr::write_bytes(destination, 0, output_bytes);
    }
    for (index, unit) in decoded.iter().enumerate() {
        let bytes = unit.to_ne_bytes();
        unsafe {
            ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                destination.add(index * size_of::<u32>()),
                size_of::<u32>(),
            );
        }
    }
    result
}

unsafe fn translate_host_format(
    source: *const u8,
    source_units: usize,
    unit_bytes: usize,
    destination: *mut u8,
    capacity_units: usize,
) -> Ja2TextFormatResult {
    let width = match unit_bytes {
        1 => NativeFormatWidth::Byte,
        4 => NativeFormatWidth::Wide,
        _ => return invalid_format_result(),
    };
    let Some(input_bytes) = source_units.checked_mul(unit_bytes) else {
        return invalid_format_result();
    };
    let Some(input_span) = byte_span(source, input_bytes) else {
        return invalid_format_result();
    };
    if capacity_units != 0 && destination.is_null() {
        return invalid_format_result();
    }
    let bytes = unsafe { slice::from_raw_parts(source, input_bytes) };
    let format = match validate_host_format(bytes, width) {
        Ok(format) => format,
        Err(_) => return invalid_format_result(),
    };
    let output_units = format.output_units();
    if destination.is_null() && capacity_units == 0 {
        return format_result(JA2_TEXT_OK, output_units);
    }
    if capacity_units < output_units {
        return format_result(JA2_TEXT_CAPACITY, output_units);
    }
    let Some(output_bytes) = output_units.checked_mul(unit_bytes) else {
        return invalid_format_result();
    };
    let Some(output_span) = byte_span(destination.cast_const(), output_bytes) else {
        return invalid_format_result();
    };
    if overlaps(&input_span, &output_span) {
        return invalid_format_result();
    }
    if output_bytes == 0 {
        return format_result(JA2_TEXT_OK, output_units);
    }
    let output =
        unsafe { slice::from_raw_parts_mut(destination.cast::<MaybeUninit<u8>>(), output_bytes) };
    match format.write_into(output) {
        Ok(()) => {}
        Err(NativeFormatError::AllocationFailed) => {
            return format_result(JA2_TEXT_ALLOCATION, output_units);
        }
        _ => return invalid_format_result(),
    }
    format_result(JA2_TEXT_OK, output_units)
}

/// Convert an explicit UTF-8 byte extent into native-endian UTF-32 units.
///
/// # Safety
/// `source` must cover `source_bytes` initialized bytes. For nonzero
/// `capacity_units`, `destination` must be writable for four times that many
/// bytes. Both extents must remain live for the call; overlap is rejected
/// before either Rust slice is created.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_utf8_to_native_wide(
    source: *const u8,
    source_bytes: usize,
    destination: *mut u8,
    capacity_units: usize,
    terminate: u32,
) -> Ja2TextDecodeResult {
    catch_unwind(|| unsafe {
        convert_utf8_to_native_wide(source, source_bytes, destination, capacity_units, terminate)
    })
    .unwrap_or_else(|_| invalid_result())
}

/// Convert an explicit native-endian UTF-32 extent into UTF-8 bytes.
///
/// # Safety
/// `source` must cover four times `source_units` initialized bytes. For
/// nonzero `capacity_bytes`, `destination` must cover that writable extent.
/// Both extents must remain live for the call; overlap is rejected before
/// either Rust slice is created.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_native_wide_to_utf8(
    source: *const u8,
    source_units: usize,
    destination: *mut u8,
    capacity_bytes: usize,
    terminate: u32,
) -> Ja2TextDecodeResult {
    catch_unwind(|| unsafe {
        convert_native_wide_to_utf8(source, source_units, destination, capacity_bytes, terminate)
    })
    .unwrap_or_else(|_| invalid_result())
}

/// Convert native-endian UTF-32 scalars into terminated UTF-16LE bytes.
///
/// # Safety
/// `source` must cover four times `source_units` initialized bytes. For
/// nonzero `capacity_bytes`, `destination` must cover that writable extent.
/// Both extents must remain live for the call; overlap is rejected before
/// either Rust slice is created.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_native_wide_to_utf16le(
    source: *const u8,
    source_units: usize,
    max_wire_units: usize,
    destination: *mut u8,
    capacity_bytes: usize,
) -> Ja2TextDecodeResult {
    catch_unwind(|| unsafe {
        convert_native_wide_to_utf16le(
            source,
            source_units,
            max_wire_units,
            destination,
            capacity_bytes,
        )
    })
    .unwrap_or_else(|_| invalid_result())
}

/// Convert one terminated UTF-16LE field into native-endian UTF-32 scalars.
///
/// # Safety
/// `source` must cover `source_bytes` initialized bytes. For nonzero
/// `capacity_units`, `destination` must be writable for four times that many
/// bytes. Both extents must remain live for the call; overlap is rejected
/// before either Rust slice is created.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_utf16le_to_native_wide(
    source: *const u8,
    source_bytes: usize,
    max_wire_units: usize,
    destination: *mut u8,
    capacity_units: usize,
) -> Ja2TextDecodeResult {
    catch_unwind(|| unsafe {
        convert_utf16le_to_native_wide(
            source,
            source_bytes,
            max_wire_units,
            destination,
            capacity_units,
        )
    })
    .unwrap_or_else(|_| invalid_result())
}

/// Decode one fixed-width historical UTF-16LE name into native UTF-32 units.
///
/// # Safety
/// `source` must cover twice `wire_units` initialized bytes. The only accepted
/// widths are 10 and 30. A nonzero-capacity `destination` must be non-null; if
/// that capacity reaches `wire_units`, it must cover four times `wire_units`
/// writable bytes. Both extents must remain live for the call; overlap is
/// rejected before either Rust slice is created.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_decode_fixed_utf16le_name(
    source: *const u8,
    wire_units: usize,
    destination: *mut u8,
    capacity_units: usize,
) -> Ja2TextDecodeResult {
    catch_unwind(|| unsafe { decode_fixed_name(source, wire_units, destination, capacity_units) })
        .unwrap_or_else(|_| invalid_result())
}

/// Translate one explicit Windows-style format extent into the host grammar.
///
/// # Safety
/// `source` must cover `source_units * unit_bytes` initialized bytes. The only
/// accepted unit widths are one and four native-endian bytes. `source` must not
/// be mutated during the call. If the reported output fits, a non-null
/// `destination` must cover `length * unit_bytes` writable bytes. Both extents
/// must remain live for the call; overlap is rejected before writing. A null
/// destination with zero capacity queries the required number of output units.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_host_format(
    source: *const u8,
    source_units: usize,
    unit_bytes: usize,
    destination: *mut u8,
    capacity_units: usize,
) -> Ja2TextFormatResult {
    catch_unwind(|| unsafe {
        translate_host_format(
            source,
            source_units,
            unit_bytes,
            destination,
            capacity_units,
        )
    })
    .unwrap_or_else(|_| invalid_format_result())
}

unsafe fn apply_xml_table_event(
    state: *mut Ja2XmlTableState,
    schema: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlTableResult {
    let (Some(schema), true) = (xml_table_schema(schema), length != 0) else {
        return invalid_xml_table_result();
    };
    if state.is_null() || (state as usize) % align_of::<Ja2XmlTableState>() != 0 {
        return invalid_xml_table_result();
    }
    let Some(state_span) = byte_span(state.cast_const().cast(), size_of::<Ja2XmlTableState>())
    else {
        return invalid_xml_table_result();
    };
    let Some(input_span) = byte_span(bytes, length) else {
        return invalid_xml_table_result();
    };
    if overlaps(&state_span, &input_span) {
        return invalid_xml_table_result();
    }

    let value = unsafe { ptr::read(state) };
    let Some(mut core_state) = xml_table_state(value) else {
        return invalid_xml_table_result();
    };
    let input = unsafe { slice::from_raw_parts(bytes, length) };
    let event = match event {
        JA2_XML_TABLE_EVENT_START => XmlTableEvent::Start(input),
        JA2_XML_TABLE_EVENT_DATA => XmlTableEvent::Data(input),
        JA2_XML_TABLE_EVENT_END => XmlTableEvent::End(input),
        _ => return invalid_xml_table_result(),
    };
    let Ok(action) = xml_table_event(&mut core_state, schema, event) else {
        return invalid_xml_table_result();
    };
    let result = xml_table_result(action);
    let next = ffi_xml_table_state(&core_state);
    unsafe {
        ptr::write(state, next);
    }
    result
}

/// Apply one XML table event to an in-place value state.
///
/// # Safety
/// `state` must be aligned, initialized and writable for one
/// `Ja2XmlTableState`. `bytes` must cover `length` initialized bytes and must
/// not be mutated during the call. Both extents must remain live and may not
/// overlap.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_xml_table_event(
    state: *mut Ja2XmlTableState,
    schema: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlTableResult {
    catch_unwind(|| unsafe { apply_xml_table_event(state, schema, event, bytes, length) })
        .unwrap_or_else(|_| invalid_xml_table_result())
}

unsafe fn apply_xml_pair_event(
    state: *mut Ja2XmlPairState,
    schema: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlPairResult {
    let (Some(schema), true) = (xml_pair_schema(schema), length != 0) else {
        return invalid_xml_pair_result();
    };
    if state.is_null() || (state as usize) % align_of::<Ja2XmlPairState>() != 0 {
        return invalid_xml_pair_result();
    }
    let Some(state_span) = byte_span(state.cast_const().cast(), size_of::<Ja2XmlPairState>())
    else {
        return invalid_xml_pair_result();
    };
    let Some(input_span) = byte_span(bytes, length) else {
        return invalid_xml_pair_result();
    };
    if overlaps(&state_span, &input_span) {
        return invalid_xml_pair_result();
    }

    let value = unsafe { ptr::read(state) };
    let Some(mut core_state) = xml_pair_state(value) else {
        return invalid_xml_pair_result();
    };
    let input = unsafe { slice::from_raw_parts(bytes, length) };
    let event = match event {
        JA2_XML_PAIR_EVENT_START => XmlPairEvent::Start(input),
        JA2_XML_PAIR_EVENT_DATA => XmlPairEvent::Data(input),
        JA2_XML_PAIR_EVENT_END => XmlPairEvent::End(input),
        _ => return invalid_xml_pair_result(),
    };
    let Ok(action) = xml_pair_event(&mut core_state, schema, event) else {
        return invalid_xml_pair_result();
    };
    let result = xml_pair_result(action);
    let next = ffi_xml_pair_state(&core_state);
    unsafe {
        ptr::write(state, next);
    }
    result
}

/// Apply one two-text XML table event to an in-place value state.
///
/// # Safety
/// Null pointers, misaligned state pointers, overlapping ranges and
/// unrepresentable extents are rejected before either buffer is accessed.
/// Otherwise `state` must point to one initialized `Ja2XmlPairState` with
/// exclusive read/write access. `bytes` must point to `length` initialized,
/// immutable bytes in a single allocation. Both buffers must remain live
/// for the full call.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_xml_pair_event(
    state: *mut Ja2XmlPairState,
    schema: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlPairResult {
    catch_unwind(|| unsafe { apply_xml_pair_event(state, schema, event, bytes, length) })
        .unwrap_or_else(|_| invalid_xml_pair_result())
}

unsafe fn apply_xml_record_event(
    state: *mut Ja2XmlRecordState,
    schema: u32,
    localized: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlRecordResult {
    let (Some(schema), localized, true) = (
        xml_record_schema(schema),
        match localized {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        },
        length != 0,
    ) else {
        return invalid_xml_record_result();
    };
    let Some(localized) = localized else {
        return invalid_xml_record_result();
    };
    if state.is_null() || (state as usize) % align_of::<Ja2XmlRecordState>() != 0 {
        return invalid_xml_record_result();
    }
    let Some(state_span) = byte_span(state.cast_const().cast(), size_of::<Ja2XmlRecordState>())
    else {
        return invalid_xml_record_result();
    };
    let Some(input_span) = byte_span(bytes, length) else {
        return invalid_xml_record_result();
    };
    if overlaps(&state_span, &input_span) {
        return invalid_xml_record_result();
    }

    let value = unsafe { ptr::read(state) };
    let Some(mut core_state) = xml_record_state(value, schema, localized) else {
        return invalid_xml_record_result();
    };
    let input = unsafe { slice::from_raw_parts(bytes, length) };
    let event = match event {
        JA2_XML_RECORD_EVENT_START => XmlRecordEvent::Start(input),
        JA2_XML_RECORD_EVENT_DATA => XmlRecordEvent::Data(input),
        JA2_XML_RECORD_EVENT_END => XmlRecordEvent::End(input),
        _ => return invalid_xml_record_result(),
    };
    let Ok(action) = xml_record_event(&mut core_state, event) else {
        return invalid_xml_record_result();
    };
    let result = xml_record_result(action);
    let next = ffi_xml_record_state(&core_state);
    unsafe {
        ptr::write(state, next);
    }
    result
}

/// Apply one full-record XML event to an in-place value state.
///
/// # Safety
/// `state` must be aligned, initialized and writable for one
/// `Ja2XmlRecordState`. `bytes` must cover `length` initialized bytes and must
/// not be mutated during the call. Both extents must remain live and may not
/// overlap.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_xml_record_event(
    state: *mut Ja2XmlRecordState,
    schema: u32,
    localized: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlRecordResult {
    catch_unwind(|| unsafe {
        apply_xml_record_event(state, schema, localized, event, bytes, length)
    })
    .unwrap_or_else(|_| invalid_xml_record_result())
}

pub const JA2_XML_MAP_BRIEFING: u32 = 0;
pub const JA2_XML_MAP_SHIPPING: u32 = 1;

pub const JA2_XML_MAP_START: u32 = 0;
pub const JA2_XML_MAP_DATA: u32 = 1;
pub const JA2_XML_MAP_END: u32 = 2;

pub const JA2_XML_MAP_OK: u32 = 0;
pub const JA2_XML_MAP_INVALID: u32 = 1;
pub const JA2_XML_MAP_BOUNDS: u32 = 2;

pub const JA2_XML_MAP_NONE: u32 = 0;
pub const JA2_XML_MAP_SET_BRIEFING: u32 = 1;
pub const JA2_XML_MAP_ADD_DESTINATION: u32 = 2;
pub const JA2_XML_MAP_TRANSLATE_BRIEFING: u32 = 3;
pub const JA2_XML_MAP_TRANSLATE_DESTINATION: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2XmlMapState {
    pub transition: Ja2XmlTextState,
    pub bytes: [u8; 500],
    pub name: [u32; 160],
    pub index: u32,
    pub hidden: u32,
    pub pages: u32,
    pub images: i32,
    pub next_mission: i32,
    pub x: u32,
    pub y: u32,
    pub z: u32,
    pub grid: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2XmlMapResult {
    pub status: u32,
    pub action: u32,
    pub length: u32,
    pub hidden: u32,
    pub next_mission: i32,
}

/// Read one briefing or shipping event. A successful commit returns the
/// length of the name prefix including NUL. The record in the state holds
/// the inherited input fields, the result the derived briefing flags.
///
/// # Safety
/// Supply one initialized, aligned, exclusively writable state per parser,
/// zeroed on entry. Supply a separate, stable allocation of at least length
/// initialized input bytes without NUL. The call borrows both spans only
/// until return. Capacity counts live briefing rows, zero for shipping.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_xml_map_event(
    state: *mut Ja2XmlMapState,
    schema: u32,
    localized: u32,
    file_type: u32,
    capacity: usize,
    event: u32,
    bytes: *const u8,
    length: usize,
) -> Ja2XmlMapResult {
    use ja2_formats::xml_map::{Action, Error, Event, Record, Schema, State};
    let invalid = Ja2XmlMapResult {
        status: JA2_XML_MAP_INVALID,
        ..Default::default()
    };
    let schema = match schema {
        JA2_XML_MAP_BRIEFING if capacity != 0 => Schema::Briefing {
            capacity,
            file_type,
        },
        JA2_XML_MAP_SHIPPING if capacity == 0 && file_type == 0 => Schema::Shipping,
        _ => return invalid,
    };
    if localized > 1 || !state.is_aligned() || length == 0 || length > i32::MAX as usize {
        return invalid;
    }
    let Some(state_span) = byte_span(state.cast_const().cast(), size_of::<Ja2XmlMapState>()) else {
        return invalid;
    };
    let Some(input_span) = byte_span(bytes, length) else {
        return invalid;
    };
    if overlaps(&state_span, &input_span) {
        return invalid;
    }
    // SAFETY: checked extents and disjointness, live storage by caller contract.
    let input = unsafe { slice::from_raw_parts(bytes, length) };
    let event = match event {
        JA2_XML_MAP_START => Event::Start(input),
        JA2_XML_MAP_DATA => Event::Data(input),
        JA2_XML_MAP_END => Event::End(input),
        _ => return invalid,
    };
    // SAFETY: the aligned state contains initialized integer fields only.
    let target = unsafe { &mut *state };
    let Some(transition) = xml_state(target.transition) else {
        return invalid;
    };
    if target.hidden > 255 || target.z > 255 {
        return invalid;
    }
    let mut next = State {
        transition,
        bytes: target.bytes,
        record: Record {
            name: target.name,
            index: target.index,
            hidden: target.hidden as u8,
            pages: target.pages,
            images: target.images,
            next_mission: target.next_mission,
            x: target.x,
            y: target.y,
            z: target.z as u8,
            grid: target.grid,
        },
    };
    let mut result = Ja2XmlMapResult::default();
    result.action = match next.apply(schema, localized != 0, event) {
        Ok(Action::None) => JA2_XML_MAP_NONE,
        Ok(Action::Briefing {
            hidden,
            next_mission,
        }) => {
            result.hidden = hidden.into();
            result.next_mission = next_mission;
            JA2_XML_MAP_SET_BRIEFING
        }
        Ok(Action::Destination) => JA2_XML_MAP_ADD_DESTINATION,
        Ok(Action::TranslateBriefing) => JA2_XML_MAP_TRANSLATE_BRIEFING,
        Ok(Action::TranslateDestination) => JA2_XML_MAP_TRANSLATE_DESTINATION,
        Err(Error::Bounds) => {
            return Ja2XmlMapResult {
                status: JA2_XML_MAP_BOUNDS,
                ..Default::default()
            }
        }
        Err(Error::Invalid) => return invalid,
    };
    if result.action != JA2_XML_MAP_NONE {
        let Ok(count) = next.record.name_length(schema) else {
            return invalid;
        };
        result.length = count as u32;
    }
    *target = Ja2XmlMapState {
        transition: ffi_state(next.transition),
        bytes: next.bytes,
        name: next.record.name,
        index: next.record.index,
        hidden: next.record.hidden.into(),
        pages: next.record.pages,
        images: next.record.images,
        next_mission: next.record.next_mission,
        x: next.record.x,
        y: next.record.y,
        z: next.record.z.into(),
        grid: next.record.grid,
    };
    result
}

pub const JA2_XML_LIST_MAIL: u32 = 0;
pub const JA2_XML_LIST_TRANSLATION: u32 = 1;
pub const JA2_XML_LIST_SQUAD: u32 = 2;

pub const JA2_XML_LIST_START: u32 = 0;
pub const JA2_XML_LIST_DATA: u32 = 1;
pub const JA2_XML_LIST_END: u32 = 2;

pub const JA2_XML_LIST_OK: u32 = 0;
pub const JA2_XML_LIST_INVALID: u32 = 1;
pub const JA2_XML_LIST_BOUNDS: u32 = 2;
pub const JA2_XML_LIST_BAD_NAME: u32 = 3;

pub const JA2_XML_LIST_NONE: u32 = 0;
pub const JA2_XML_LIST_SENDER: u32 = 1;
pub const JA2_XML_LIST_SUBJECT: u32 = 2;
pub const JA2_XML_LIST_APPEND: u32 = 3;
pub const JA2_XML_LIST_REPLACE: u32 = 4;
pub const JA2_XML_LIST_NAME: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ja2XmlListState {
    pub transition: Ja2XmlTextState,
    pub row: u16,
    pub message: u16,
    pub bytes: [u8; 500],
    pub wide: [u32; 501],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ja2XmlListResult {
    pub status: u32,
    pub action: u32,
    pub row: usize,
    pub value: u32,
    pub length: u32,
}

fn list_error(status: u32) -> Ja2XmlListResult {
    Ja2XmlListResult {
        status,
        ..Ja2XmlListResult::default()
    }
}

/// Consume one callback. The return length counts a complete wide prefix
/// including NUL. For a message only, zero retains the caller's last line.
/// A rejected event leaves the state and output intact.
///
/// # Safety
/// Supply an exclusively writable, initialized, aligned state, zeroed for
/// the first callback of each parser. Use one schema throughout. The input
/// must be a live, stable span of initialized bytes in a separate allocation,
/// without a terminator. Both pointers are borrowed only during this call.
#[no_mangle]
pub unsafe extern "C" fn ja2_text_xml_list_event(
    state: *mut Ja2XmlListState,
    schema: u32,
    event: u32,
    bytes: *const u8,
    length: usize,
    rows: usize,
    messages: usize,
) -> Ja2XmlListResult {
    use ja2_formats::xml_list::{Action, Error, Event, Schema, State};
    let invalid = list_error(JA2_XML_LIST_INVALID);
    let schema = match schema {
        JA2_XML_LIST_MAIL => Schema::Mail,
        JA2_XML_LIST_TRANSLATION => Schema::Translation,
        JA2_XML_LIST_SQUAD => Schema::Squad,
        _ => return invalid,
    };
    if !state.is_aligned() || length == 0 || length > i32::MAX as usize {
        return invalid;
    }
    let Some(state_span) = byte_span(state.cast_const().cast(), size_of::<Ja2XmlListState>())
    else {
        return invalid;
    };
    let Some(input_span) = byte_span(bytes, length) else {
        return invalid;
    };
    if overlaps(&state_span, &input_span) {
        return invalid;
    }
    // SAFETY: checked extents and disjointness, live storage by caller contract.
    let input = unsafe { slice::from_raw_parts(bytes, length) };
    let event = match event {
        JA2_XML_LIST_START => Event::Start(input),
        JA2_XML_LIST_DATA => Event::Data(input),
        JA2_XML_LIST_END => Event::End(input),
        _ => return invalid,
    };
    // SAFETY: the initialized value contains only integers and the caller grants exclusive access.
    let target = unsafe { &mut *state };
    let Some(transition) = xml_state(target.transition) else {
        return invalid;
    };
    let mut next = State {
        transition,
        row: target.row,
        message: target.message,
        bytes: target.bytes,
    };
    let mut result = Ja2XmlListResult::default();
    let output = match next.apply(schema, event, rows, messages) {
        Ok(Action::None) => None,
        Ok(Action::Sender(sender)) => {
            result.action = JA2_XML_LIST_SENDER;
            result.value = sender.into();
            None
        }
        Ok(Action::Subject { row, text }) => {
            result.action = JA2_XML_LIST_SUBJECT;
            result.row = row;
            Some(text)
        }
        Ok(Action::Message { row, replace, text }) => {
            result.row = row;
            result.action = if let Some(position) = replace {
                result.value = position.into();
                JA2_XML_LIST_REPLACE
            } else {
                JA2_XML_LIST_APPEND
            };
            text
        }
        Ok(Action::Squad(text)) => {
            result.action = JA2_XML_LIST_NAME;
            Some(text)
        }
        Err(Error::MissingMessage | Error::MissingRow) => return list_error(JA2_XML_LIST_BOUNDS),
        Err(Error::InvalidSquad) => return list_error(JA2_XML_LIST_BAD_NAME),
        Err(_) => return invalid,
    };
    if let Some(text) = output {
        let Some(prefix) = target.wide.get_mut(..text.len()) else {
            return invalid;
        };
        prefix.copy_from_slice(&text);
        result.length = text.len() as u32;
    }
    target.transition = ffi_state(next.transition);
    target.row = next.row;
    target.message = next.message;
    target.bytes = next.bytes;
    result
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_start(state: Ja2XmlTextState, tag: u32) -> Ja2XmlTextResult {
    let (Some(core_state), Some(tag)) = (xml_state(state), xml_tag(tag)) else {
        return invalid_xml_result(state);
    };
    let Ok(result) = xml_text_start(core_state, tag) else {
        return invalid_xml_result(state);
    };
    Ja2XmlTextResult {
        status: JA2_XML_TEXT_OK,
        state: ffi_state(result.state),
        value: u32::from(result.clear_text),
    }
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_data(
    state: Ja2XmlTextState,
    length: u32,
    capacity: u32,
) -> Ja2XmlTextResult {
    let Some(core_state) = xml_state(state) else {
        return invalid_xml_result(state);
    };
    let result = xml_text_data(core_state, length, capacity);
    Ja2XmlTextResult {
        status: JA2_XML_TEXT_OK,
        state: ffi_state(result.state),
        value: result.append_length,
    }
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_end(state: Ja2XmlTextState, tag: u32) -> Ja2XmlTextResult {
    let (Some(core_state), Some(tag)) = (xml_state(state), xml_tag(tag)) else {
        return invalid_xml_result(state);
    };
    let Ok(result) = xml_text_end(core_state, tag) else {
        return invalid_xml_result(state);
    };
    Ja2XmlTextResult {
        status: JA2_XML_TEXT_OK,
        state: ffi_state(result.state),
        value: xml_action(result.action),
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct Ja2XmlLoadStep {
    pub value: u32,
    pub action: u8,
    pub result: u8,
    pub reserved: u16,
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_load(
    schema: u8,
    localized: u8,
    phase: u8,
    status: u8,
    size: u32,
) -> Ja2XmlLoadStep {
    use ja2_formats::xml_load::{transition, Action, Phase, Schema};

    let next = match (Schema::try_from(schema), Phase::try_from((phase, status))) {
        (Ok(schema), Ok(phase)) => transition(schema, localized, phase, size),
        _ => Action::Return(0),
    };

    let (action, value, result) = match next {
        Action::Open => (1, 0, 0),
        Action::Size => (2, 0, 0),
        Action::Allocate(value) => (3, value, 0),
        Action::Read(value) => (4, value, 0),
        Action::Terminate(value) => (5, value, 0),
        Action::CloseFailed => (6, 0, 0),
        Action::CloseReady => (7, 0, 0),
        Action::Setup => (8, 0, 0),
        Action::Parse(value) => (9, value, 0),
        Action::Report => (10, 0, 0),
        Action::Release => (11, 0, 0),
        Action::Finish => (12, 0, 0),
        Action::Return(result) => (13, 0, result),
    };

    Ja2XmlLoadStep {
        value,
        action,
        result,
        reserved: 0,
    }
}

use ja2_formats::xml_post;

#[repr(C)]
pub struct Ja2XmlFaceInput {
    pub index: [u16; 200],
    pub face0: u16,
    pub eyes_x: i8,
    pub eyes_y: i8,
    pub mouth_x: i8,
    pub mouth_y: i8,
}

#[repr(C)]
pub struct Ja2XmlFaceRows {
    pub index: [u16; 200],
}

#[repr(C)]
pub struct Ja2XmlArchiveInput {
    pub face_id: [i16; 255],
}

#[repr(C)]
pub struct Ja2XmlArchivePlan {
    pub source: [u8; 255],
    pub kept: u8,
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_faces(input: Ja2XmlFaceInput) -> Ja2XmlFaceRows {
    Ja2XmlFaceRows {
        index: xml_post::faces(
            input.index,
            input.face0,
            [input.eyes_x, input.eyes_y, input.mouth_x, input.mouth_y],
        ),
    }
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_archive(input: Ja2XmlArchiveInput) -> Ja2XmlArchivePlan {
    let (source, kept) = xml_post::archive(input.face_id);
    Ja2XmlArchivePlan { source, kept }
}

use ja2_formats::xml_language;

#[repr(C)]
pub struct Ja2XmlLanguageInput {
    pub name: [u8; 7],
    pub length: u8,
    pub alphabet: [u8; 26],
}

#[repr(C)]
pub struct Ja2XmlLanguage {
    pub tag: u8,
    pub known: u8,
}

#[repr(C)]
pub struct Ja2XmlLocale {
    pub prefix: [u8; 9],
    pub rows: u8,
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_language(input: Ja2XmlLanguageInput) -> Ja2XmlLanguage {
    let tag = input
        .name
        .get(..usize::from(input.length))
        .and_then(|name| xml_language::language(name, &input.alphabet));

    match tag {
        Some(tag) => Ja2XmlLanguage { tag, known: 1 },
        None => Ja2XmlLanguage { tag: 0, known: 0 },
    }
}

#[no_mangle]
pub extern "C" fn ja2_text_xml_locale(tag: u8) -> Ja2XmlLocale {
    let (prefix, rows) = xml_language::locale(tag);
    Ja2XmlLocale { prefix, rows }
}

#[cfg(test)]
mod xml_language_ffi_tests {
    use super::*;

    #[test]
    fn only_the_declared_bytes_are_compared() {
        for length in 0..=u8::MAX {
            let result = ja2_text_xml_language(Ja2XmlLanguageInput {
                name: *b"dutch!?",
                length,
                alphabet: *b"abcdefghijklmnopqrstuvwxyz",
            });
            let expected = if length == 5 { (3, 1) } else { (0, 0) };
            assert_eq!((result.tag, result.known), expected, "{length}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of_val, MaybeUninit};
    use std::ptr;

    fn wire(units: &[u16]) -> Vec<u8> {
        units.iter().flat_map(|unit| unit.to_le_bytes()).collect()
    }

    fn call(bytes: &[u8], output: &mut [u32]) -> Ja2TextDecodeResult {
        unsafe {
            ja2_text_decode_encrypted_utf16le(
                bytes.as_ptr(),
                bytes.len(),
                output.as_mut_ptr(),
                output.len(),
            )
        }
    }

    fn table_event(
        state: &mut Ja2XmlTableState,
        schema: u32,
        event: u32,
        bytes: &[u8],
    ) -> Ja2XmlTableResult {
        unsafe { ja2_text_xml_table_event(state, schema, event, bytes.as_ptr(), bytes.len()) }
    }

    fn pair_event(
        state: &mut Ja2XmlPairState,
        schema: u32,
        event: u32,
        bytes: &[u8],
    ) -> Ja2XmlPairResult {
        unsafe { ja2_text_xml_pair_event(state, schema, event, bytes.as_ptr(), bytes.len()) }
    }

    fn record_event(
        state: &mut Ja2XmlRecordState,
        schema: u32,
        localized: bool,
        event: u32,
        bytes: &[u8],
    ) -> Ja2XmlRecordResult {
        unsafe {
            ja2_text_xml_record_event(
                state,
                schema,
                u32::from(localized),
                event,
                bytes.as_ptr(),
                bytes.len(),
            )
        }
    }

    fn record_property(
        state: &mut Ja2XmlRecordState,
        schema: u32,
        localized: bool,
        name: &[u8],
        chunks: &[&[u8]],
    ) -> Ja2XmlRecordResult {
        assert_eq!(
            record_event(state, schema, localized, JA2_XML_RECORD_EVENT_START, name,),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                ..Ja2XmlRecordResult::default()
            }
        );
        for chunk in chunks {
            assert_eq!(
                record_event(state, schema, localized, JA2_XML_RECORD_EVENT_DATA, chunk,),
                Ja2XmlRecordResult {
                    status: JA2_XML_RECORD_OK,
                    ..Ja2XmlRecordResult::default()
                }
            );
        }
        record_event(state, schema, localized, JA2_XML_RECORD_EVENT_END, name)
    }

    fn native_bytes(units: &[u32]) -> Vec<u8> {
        units.iter().flat_map(|unit| unit.to_ne_bytes()).collect()
    }

    #[test]
    fn result_layout_is_stable_for_c() {
        assert_eq!(size_of::<Ja2TextDecodeResult>(), 8);
        assert_eq!(align_of::<Ja2TextDecodeResult>(), 4);
        assert_eq!(offset_of!(Ja2TextDecodeResult, status), 0);
        assert_eq!(offset_of!(Ja2TextDecodeResult, length), 4);
        assert_eq!(size_of::<Ja2TextFormatResult>(), 16);
        assert_eq!(align_of::<Ja2TextFormatResult>(), 8);
        assert_eq!(offset_of!(Ja2TextFormatResult, status), 0);
        assert_eq!(offset_of!(Ja2TextFormatResult, length), 8);
    }

    #[test]
    fn xml_result_layout_is_stable_for_c() {
        assert_eq!(size_of::<Ja2XmlTextState>(), 16);
        assert_eq!(align_of::<Ja2XmlTextState>(), 4);
        assert_eq!(offset_of!(Ja2XmlTextState, stage), 0);
        assert_eq!(offset_of!(Ja2XmlTextState, current_depth), 4);
        assert_eq!(offset_of!(Ja2XmlTextState, max_read_depth), 8);
        assert_eq!(offset_of!(Ja2XmlTextState, text_length), 12);
        assert_eq!(size_of::<Ja2XmlTextResult>(), 24);
        assert_eq!(align_of::<Ja2XmlTextResult>(), 4);
        assert_eq!(offset_of!(Ja2XmlTextResult, status), 0);
        assert_eq!(offset_of!(Ja2XmlTextResult, state), 4);
        assert_eq!(offset_of!(Ja2XmlTextResult, value), 20);
        assert_eq!(size_of::<Ja2XmlTableState>(), 1032);
        assert_eq!(align_of::<Ja2XmlTableState>(), 4);
        assert_eq!(offset_of!(Ja2XmlTableState, stage), 0);
        assert_eq!(offset_of!(Ja2XmlTableState, current_depth), 4);
        assert_eq!(offset_of!(Ja2XmlTableState, max_read_depth), 8);
        assert_eq!(offset_of!(Ja2XmlTableState, text_length), 12);
        assert_eq!(offset_of!(Ja2XmlTableState, bytes), 16);
        assert_eq!(offset_of!(Ja2XmlTableState, index), 516);
        assert_eq!(offset_of!(Ja2XmlTableState, text_units), 518);
        assert_eq!(offset_of!(Ja2XmlTableState, text), 520);
        assert_eq!(size_of::<Ja2XmlTableResult>(), 20);
        assert_eq!(align_of::<Ja2XmlTableResult>(), 4);
        assert_eq!(offset_of!(Ja2XmlTableResult, status), 0);
        assert_eq!(offset_of!(Ja2XmlTableResult, action), 4);
        assert_eq!(offset_of!(Ja2XmlTableResult, rejection), 8);
        assert_eq!(offset_of!(Ja2XmlTableResult, index), 12);
        assert_eq!(offset_of!(Ja2XmlTableResult, units), 16);
        assert_eq!(size_of::<Ja2XmlPairState>(), 3596);
        assert_eq!(align_of::<Ja2XmlPairState>(), 4);
        assert_eq!(offset_of!(Ja2XmlPairState, stage), 0);
        assert_eq!(offset_of!(Ja2XmlPairState, current_depth), 4);
        assert_eq!(offset_of!(Ja2XmlPairState, max_read_depth), 8);
        assert_eq!(offset_of!(Ja2XmlPairState, text_length), 12);
        assert_eq!(offset_of!(Ja2XmlPairState, bytes), 16);
        assert_eq!(offset_of!(Ja2XmlPairState, index), 516);
        assert_eq!(offset_of!(Ja2XmlPairState, first_units), 518);
        assert_eq!(offset_of!(Ja2XmlPairState, second_units), 520);
        assert_eq!(offset_of!(Ja2XmlPairState, first), 524);
        assert_eq!(offset_of!(Ja2XmlPairState, second), 1036);
        assert_eq!(size_of::<Ja2XmlPairResult>(), 24);
        assert_eq!(align_of::<Ja2XmlPairResult>(), 4);
        assert_eq!(offset_of!(Ja2XmlPairResult, status), 0);
        assert_eq!(offset_of!(Ja2XmlPairResult, action), 4);
        assert_eq!(offset_of!(Ja2XmlPairResult, rejection), 8);
        assert_eq!(offset_of!(Ja2XmlPairResult, index), 12);
        assert_eq!(offset_of!(Ja2XmlPairResult, first_units), 16);
        assert_eq!(offset_of!(Ja2XmlPairResult, second_units), 20);
        assert_eq!(size_of::<Ja2XmlRecordState>(), 13_032);
        assert_eq!(align_of::<Ja2XmlRecordState>(), 4);
        assert_eq!(offset_of!(Ja2XmlRecordState, stage), 0);
        assert_eq!(offset_of!(Ja2XmlRecordState, current_depth), 4);
        assert_eq!(offset_of!(Ja2XmlRecordState, max_read_depth), 8);
        assert_eq!(offset_of!(Ja2XmlRecordState, text_length), 12);
        assert_eq!(offset_of!(Ja2XmlRecordState, bytes), 16);
        assert_eq!(offset_of!(Ja2XmlRecordState, index), 1016);
        assert_eq!(offset_of!(Ja2XmlRecordState, face_id), 1018);
        assert_eq!(offset_of!(Ja2XmlRecordState, flags), 1020);
        assert_eq!(offset_of!(Ja2XmlRecordState, voice_set), 1024);
        assert_eq!(offset_of!(Ja2XmlRecordState, city_taken), 1026);
        assert_eq!(offset_of!(Ja2XmlRecordState, already_shown), 1027);
        assert_eq!(offset_of!(Ja2XmlRecordState, sex), 1028);
        assert_eq!(offset_of!(Ja2XmlRecordState, exists), 1029);
        assert_eq!(offset_of!(Ja2XmlRecordState, visible_old_merc), 1030);
        assert_eq!(offset_of!(Ja2XmlRecordState, reserved), 1031);
        assert_eq!(offset_of!(Ja2XmlRecordState, text), 1032);
        assert_eq!(size_of::<Ja2XmlRecordResult>(), 20);
        assert_eq!(align_of::<Ja2XmlRecordResult>(), 4);
        assert_eq!(offset_of!(Ja2XmlRecordResult, status), 0);
        assert_eq!(offset_of!(Ja2XmlRecordResult, action), 4);
        assert_eq!(offset_of!(Ja2XmlRecordResult, rejection), 8);
        assert_eq!(offset_of!(Ja2XmlRecordResult, index), 12);
        assert_eq!(offset_of!(Ja2XmlRecordResult, write), 16);
    }

    #[test]
    fn xml_table_export_processes_both_schemas_and_chunked_utf8() {
        for (schema, root, entry, text) in [
            (
                JA2_XML_TABLE_SCHEMA_SENDER_NAME_LIST,
                b"SENDER_LIST".as_slice(),
                b"NAME".as_slice(),
                b"Name".as_slice(),
            ),
            (
                JA2_XML_TABLE_SCHEMA_HISTORY,
                b"STRINGS".as_slice(),
                b"TEXT".as_slice(),
                b"sHistory".as_slice(),
            ),
        ] {
            let mut state = Ja2XmlTableState::default();
            assert_eq!(
                table_event(&mut state, schema, JA2_XML_TABLE_EVENT_START, root),
                Ja2XmlTableResult {
                    status: JA2_XML_TABLE_OK,
                    ..Ja2XmlTableResult::default()
                }
            );
            assert_eq!(state.text_units, 1);
            assert_eq!(state.text[0], 0);
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_START, entry);
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_START, b"uiIndex");
            table_event(
                &mut state,
                schema,
                JA2_XML_TABLE_EVENT_DATA,
                b" \t+65537tail",
            );
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_END, b"uiIndex");
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_START, text);
            for chunk in [b"Gr\xc3".as_slice(), b"\xbc\xc3\x9fe".as_slice()] {
                table_event(&mut state, schema, JA2_XML_TABLE_EVENT_DATA, chunk);
            }
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_END, text);
            assert_eq!(
                table_event(&mut state, schema, JA2_XML_TABLE_EVENT_END, entry),
                Ja2XmlTableResult {
                    status: JA2_XML_TABLE_OK,
                    action: JA2_XML_TABLE_ACTION_COMMIT,
                    rejection: JA2_XML_TABLE_REJECTION_NONE,
                    index: 1,
                    units: 6,
                }
            );
            assert_eq!(state.index, 1);
            assert_eq!(state.text_units, 6);
            assert_eq!(&state.text[..6], &[71, 114, 252, 223, 101, 0]);
        }
    }

    #[test]
    fn xml_table_export_advances_rejections_and_preserves_previous_text() {
        let schema = JA2_XML_TABLE_SCHEMA_SENDER_NAME_LIST;
        let mut state = Ja2XmlTableState::default();
        for (event, text) in [
            (JA2_XML_TABLE_EVENT_START, b"SENDER_LIST".as_slice()),
            (JA2_XML_TABLE_EVENT_START, b"NAME".as_slice()),
            (JA2_XML_TABLE_EVENT_START, b"Name".as_slice()),
            (JA2_XML_TABLE_EVENT_DATA, b"old".as_slice()),
            (JA2_XML_TABLE_EVENT_END, b"Name".as_slice()),
            (JA2_XML_TABLE_EVENT_END, b"NAME".as_slice()),
            (JA2_XML_TABLE_EVENT_START, b"NAME".as_slice()),
            (JA2_XML_TABLE_EVENT_START, b"uiIndex".as_slice()),
            (JA2_XML_TABLE_EVENT_DATA, b"2".as_slice()),
            (JA2_XML_TABLE_EVENT_END, b"uiIndex".as_slice()),
            (JA2_XML_TABLE_EVENT_START, b"Name".as_slice()),
            (JA2_XML_TABLE_EVENT_DATA, b"\xff".as_slice()),
        ] {
            table_event(&mut state, schema, event, text);
        }
        assert_eq!(
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_END, b"Name",),
            Ja2XmlTableResult {
                status: JA2_XML_TABLE_OK,
                action: JA2_XML_TABLE_ACTION_REJECTED,
                rejection: JA2_XML_TABLE_REJECTION_INVALID_UTF8,
                index: 0,
                units: 0,
            }
        );
        assert_eq!(&state.text[..4], &[111, 108, 100, 0]);
        assert_eq!(
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_END, b"NAME"),
            Ja2XmlTableResult {
                status: JA2_XML_TABLE_OK,
                action: JA2_XML_TABLE_ACTION_COMMIT,
                rejection: JA2_XML_TABLE_REJECTION_NONE,
                index: 2,
                units: 4,
            }
        );

        for (event, text) in [
            (JA2_XML_TABLE_EVENT_START, b"NAME".as_slice()),
            (JA2_XML_TABLE_EVENT_START, b"uiIndex".as_slice()),
            (JA2_XML_TABLE_EVENT_DATA, b"500".as_slice()),
            (JA2_XML_TABLE_EVENT_END, b"uiIndex".as_slice()),
        ] {
            table_event(&mut state, schema, event, text);
        }
        assert_eq!(
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_END, b"NAME"),
            Ja2XmlTableResult {
                status: JA2_XML_TABLE_OK,
                action: JA2_XML_TABLE_ACTION_REJECTED,
                rejection: JA2_XML_TABLE_REJECTION_INDEX_OUT_OF_RANGE,
                index: 500,
                units: 0,
            }
        );
        assert_eq!(state.stage, JA2_XML_TEXT_STAGE_LIST);
    }

    #[test]
    fn xml_table_export_rejects_bad_abi_inputs_atomically() {
        let schema = JA2_XML_TABLE_SCHEMA_HISTORY;
        let mut state = Ja2XmlTableState::default();
        let input = b"STRINGS";

        for result in [
            unsafe {
                ja2_text_xml_table_event(
                    &mut state,
                    u32::MAX,
                    JA2_XML_TABLE_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            unsafe {
                ja2_text_xml_table_event(&mut state, schema, u32::MAX, input.as_ptr(), input.len())
            },
            unsafe {
                ja2_text_xml_table_event(
                    &mut state,
                    schema,
                    JA2_XML_TABLE_EVENT_START,
                    ptr::null(),
                    1,
                )
            },
            unsafe {
                ja2_text_xml_table_event(
                    &mut state,
                    schema,
                    JA2_XML_TABLE_EVENT_START,
                    input.as_ptr(),
                    0,
                )
            },
        ] {
            assert_eq!(result, invalid_xml_table_result());
            assert_eq!(state, Ja2XmlTableState::default());
        }

        let before = state;
        let overlapping = state.bytes.as_ptr();
        assert_eq!(
            unsafe {
                ja2_text_xml_table_event(
                    &mut state,
                    schema,
                    JA2_XML_TABLE_EVENT_DATA,
                    overlapping,
                    1,
                )
            },
            invalid_xml_table_result()
        );
        assert_eq!(state, before);

        state.text_units = 1;
        state.text[0] = 1;
        let invalid_state = state;
        assert_eq!(
            table_event(&mut state, schema, JA2_XML_TABLE_EVENT_START, input,),
            invalid_xml_table_result()
        );
        assert_eq!(state, invalid_state);

        #[repr(align(4))]
        struct AlignedStateBytes([u8; size_of::<Ja2XmlTableState>() + 1]);
        let mut storage = AlignedStateBytes([0; size_of::<Ja2XmlTableState>() + 1]);
        assert_eq!(
            unsafe {
                ja2_text_xml_table_event(
                    storage.0.as_mut_ptr().add(1).cast(),
                    schema,
                    JA2_XML_TABLE_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            invalid_xml_table_result()
        );
    }

    #[test]
    fn xml_pair_export_processes_all_schemas_and_both_values() {
        for (schema, root, entry, first, second) in [
            (
                JA2_XML_PAIR_SCHEMA_EMAIL_MERC_AVAILABLE,
                b"EMAIL_MERC_AVAILABLE".as_slice(),
                b"EMAIL".as_slice(),
                b"Subject".as_slice(),
                b"Message".as_slice(),
            ),
            (
                JA2_XML_PAIR_SCHEMA_EMAIL_MERC_LEVEL_UP,
                b"EMAIL_MERC_LEVEL_UP".as_slice(),
                b"EMAIL".as_slice(),
                b"Subject".as_slice(),
                b"Message".as_slice(),
            ),
            (
                JA2_XML_PAIR_SCHEMA_MINERALS,
                b"MINERALS".as_slice(),
                b"TYPE".as_slice(),
                b"sNameType".as_slice(),
                b"sMineral".as_slice(),
            ),
        ] {
            let mut state = Ja2XmlPairState::default();
            assert_eq!(
                pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_START, root),
                Ja2XmlPairResult {
                    status: JA2_XML_PAIR_OK,
                    ..Ja2XmlPairResult::default()
                }
            );
            assert_eq!(state.first_units, 1);
            assert_eq!(state.second_units, 1);
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_START, entry);
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_START, b"uiIndex");
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_DATA, b"65537");
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_END, b"uiIndex");
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_START, first);
            for chunk in [b"Gr\xc3".as_slice(), b"\xbc\xc3\x9fe".as_slice()] {
                pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_DATA, chunk);
            }
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_END, first);
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_START, second);
            for chunk in [b"Erz \xf0".as_slice(), b"\x9f\x8c\x8d".as_slice()] {
                pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_DATA, chunk);
            }
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_END, second);
            assert_eq!(
                pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_END, entry),
                Ja2XmlPairResult {
                    status: JA2_XML_PAIR_OK,
                    action: JA2_XML_PAIR_ACTION_COMMIT,
                    rejection: JA2_XML_PAIR_REJECTION_NONE,
                    index: 1,
                    first_units: 6,
                    second_units: 6,
                }
            );
            assert_eq!(&state.first[..6], &[71, 114, 252, 223, 101, 0]);
            assert_eq!(&state.second[..6], &[69, 114, 122, 32, 0x1f30d, 0]);
        }
    }

    #[test]
    fn xml_pair_export_advances_rejections_and_checks_narrowed_indices() {
        let schema = JA2_XML_PAIR_SCHEMA_MINERALS;
        let mut state = Ja2XmlPairState::default();
        for (event, text) in [
            (JA2_XML_PAIR_EVENT_START, b"MINERALS".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"TYPE".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"sNameType".as_slice()),
            (JA2_XML_PAIR_EVENT_DATA, b"old first".as_slice()),
            (JA2_XML_PAIR_EVENT_END, b"sNameType".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"sMineral".as_slice()),
            (JA2_XML_PAIR_EVENT_DATA, b"old second".as_slice()),
            (JA2_XML_PAIR_EVENT_END, b"sMineral".as_slice()),
            (JA2_XML_PAIR_EVENT_END, b"TYPE".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"TYPE".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"uiIndex".as_slice()),
            (JA2_XML_PAIR_EVENT_DATA, b"256".as_slice()),
            (JA2_XML_PAIR_EVENT_END, b"uiIndex".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"sNameType".as_slice()),
            (JA2_XML_PAIR_EVENT_DATA, b"\xff".as_slice()),
        ] {
            pair_event(&mut state, schema, event, text);
        }
        let previous_first = state.first;
        let previous_second = state.second;
        assert_eq!(
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_END, b"sNameType"),
            Ja2XmlPairResult {
                status: JA2_XML_PAIR_OK,
                action: JA2_XML_PAIR_ACTION_REJECTED,
                rejection: JA2_XML_PAIR_REJECTION_INVALID_UTF8,
                index: 0,
                first_units: 0,
                second_units: 0,
            }
        );
        assert_eq!(state.first, previous_first);
        assert_eq!(state.second, previous_second);
        assert_eq!(
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_END, b"TYPE"),
            Ja2XmlPairResult {
                status: JA2_XML_PAIR_OK,
                action: JA2_XML_PAIR_ACTION_REJECTED,
                rejection: JA2_XML_PAIR_REJECTION_INDEX_OUT_OF_RANGE,
                index: 256,
                first_units: 0,
                second_units: 0,
            }
        );
        assert_eq!(state.stage, JA2_XML_TEXT_STAGE_LIST);

        let email = JA2_XML_PAIR_SCHEMA_EMAIL_MERC_AVAILABLE;
        let mut narrowed = Ja2XmlPairState::default();
        for (event, text) in [
            (JA2_XML_PAIR_EVENT_START, b"EMAIL_MERC_AVAILABLE".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"EMAIL".as_slice()),
            (JA2_XML_PAIR_EVENT_START, b"uiIndex".as_slice()),
            (JA2_XML_PAIR_EVENT_DATA, b"256".as_slice()),
            (JA2_XML_PAIR_EVENT_END, b"uiIndex".as_slice()),
        ] {
            pair_event(&mut narrowed, email, event, text);
        }
        assert_eq!(
            pair_event(&mut narrowed, email, JA2_XML_PAIR_EVENT_END, b"EMAIL").index,
            0
        );
    }

    #[test]
    fn xml_pair_export_rejects_bad_abi_inputs_atomically() {
        let schema = JA2_XML_PAIR_SCHEMA_MINERALS;
        let mut state = Ja2XmlPairState::default();
        let input = b"MINERALS";
        for result in [
            unsafe {
                ja2_text_xml_pair_event(
                    &mut state,
                    u32::MAX,
                    JA2_XML_PAIR_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            unsafe {
                ja2_text_xml_pair_event(&mut state, schema, u32::MAX, input.as_ptr(), input.len())
            },
            unsafe {
                ja2_text_xml_pair_event(
                    &mut state,
                    schema,
                    JA2_XML_PAIR_EVENT_START,
                    ptr::null(),
                    1,
                )
            },
            unsafe {
                ja2_text_xml_pair_event(
                    &mut state,
                    schema,
                    JA2_XML_PAIR_EVENT_START,
                    input.as_ptr(),
                    0,
                )
            },
        ] {
            assert_eq!(result, invalid_xml_pair_result());
            assert_eq!(state, Ja2XmlPairState::default());
        }

        let before = state;
        assert_eq!(
            unsafe {
                ja2_text_xml_pair_event(
                    &mut state,
                    schema,
                    JA2_XML_PAIR_EVENT_DATA,
                    state.bytes.as_ptr(),
                    1,
                )
            },
            invalid_xml_pair_result()
        );
        assert_eq!(state, before);

        state.second_units = 1;
        state.second[0] = 1;
        let invalid_state = state;
        assert_eq!(
            pair_event(&mut state, schema, JA2_XML_PAIR_EVENT_START, input),
            invalid_xml_pair_result()
        );
        assert_eq!(state, invalid_state);

        let mut open_row = Ja2XmlPairState::default();
        for tag in [b"MINERALS".as_slice(), b"TYPE".as_slice()] {
            assert_eq!(
                pair_event(&mut open_row, schema, JA2_XML_PAIR_EVENT_START, tag).status,
                JA2_XML_PAIR_OK
            );
        }
        for first in [true, false] {
            let mut oversized = open_row;
            let (text, units) = if first {
                (&mut oversized.first[..], &mut oversized.first_units)
            } else {
                (&mut oversized.second[..], &mut oversized.second_units)
            };
            text[..50].fill(u32::from(b'x'));
            text[50] = 0;
            *units = 51;

            for (event, text) in [
                (JA2_XML_PAIR_EVENT_START, b"MINERALS".as_slice()),
                (JA2_XML_PAIR_EVENT_START, b"TYPE".as_slice()),
                (JA2_XML_PAIR_EVENT_DATA, b"x".as_slice()),
                (JA2_XML_PAIR_EVENT_END, b"TYPE".as_slice()),
            ] {
                let mut candidate = oversized;
                assert_eq!(
                    pair_event(&mut candidate, schema, event, text),
                    invalid_xml_pair_result()
                );
                assert_eq!(candidate, oversized);
            }
        }

        #[repr(align(4))]
        struct AlignedStateBytes([u8; size_of::<Ja2XmlPairState>() + 1]);
        let mut storage = AlignedStateBytes([0; size_of::<Ja2XmlPairState>() + 1]);
        assert_eq!(
            unsafe {
                ja2_text_xml_pair_event(
                    storage.0.as_mut_ptr().add(1).cast(),
                    schema,
                    JA2_XML_PAIR_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            invalid_xml_pair_result()
        );
    }

    #[test]
    fn xml_record_export_processes_all_four_schemas() {
        let ok = Ja2XmlRecordResult {
            status: JA2_XML_RECORD_OK,
            ..Ja2XmlRecordResult::default()
        };

        let mut campaign = Ja2XmlRecordState::default();
        assert_eq!(
            record_event(
                &mut campaign,
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                false,
                JA2_XML_RECORD_EVENT_START,
                b"CAMPAIGNSTATSEVENTS",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_CLEAR_TABLE,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert_eq!(
            record_event(
                &mut campaign,
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                false,
                JA2_XML_RECORD_EVENT_START,
                b"EVENT",
            ),
            ok
        );
        assert_eq!(
            record_property(
                &mut campaign,
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                false,
                b"uiIndex",
                &[b"2"],
            ),
            ok
        );
        assert_eq!(
            record_property(
                &mut campaign,
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                false,
                b"szText0",
                &[b"Gr\xc3", b"\xbc\xc3\x9fe"],
            ),
            ok
        );
        assert_eq!(
            record_property(
                &mut campaign,
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                false,
                b"usCityTaken",
                &[b"258"],
            ),
            ok
        );
        assert_eq!(
            record_event(
                &mut campaign,
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"EVENT",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_COMMIT,
                index: 2,
                write: 1,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert_eq!(campaign.index, 2);
        assert_eq!(campaign.city_taken, 2);
        assert_eq!(&campaign.text[..6], &[71, 114, 252, 223, 101, 0]);

        let mut hint = Ja2XmlRecordState::default();
        record_event(
            &mut hint,
            JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"LOADSCREENHINTS",
        );
        record_event(
            &mut hint,
            JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"LOADSCREENHINT",
        );
        for (name, value) in [
            (b"uiIndex".as_slice(), b"1000".as_slice()),
            (b"szName".as_slice(), b"Hint".as_slice()),
            (b"lore".as_slice(), b"1".as_slice()),
            (b"weapons".as_slice(), b"256".as_slice()),
            (b"covertops".as_slice(), b"-1".as_slice()),
        ] {
            assert_eq!(
                record_property(
                    &mut hint,
                    JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS,
                    false,
                    name,
                    &[value],
                ),
                ok
            );
        }
        assert_eq!(
            record_event(
                &mut hint,
                JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"LOADSCREENHINT",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_COMMIT,
                index: 1000,
                write: 0,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert_eq!(hint.flags, 0x101);
        assert_eq!(&hint.text[..5], &[72, 105, 110, 116, 0]);

        let mut archive = Ja2XmlRecordState {
            visible_old_merc: 7,
            ..Ja2XmlRecordState::default()
        };
        record_event(
            &mut archive,
            JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"OLD_MERC",
        );
        record_event(
            &mut archive,
            JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"MERC",
        );
        for (name, value) in [
            (b"uiIndex".as_slice(), b"254".as_slice()),
            (b"NickName".as_slice(), b"Nick".as_slice()),
            (b"Name".as_slice(), b"Full".as_slice()),
            (b"Bio".as_slice(), b"Biography".as_slice()),
            (b"FaceID".as_slice(), b"-2".as_slice()),
        ] {
            assert_eq!(
                record_property(
                    &mut archive,
                    JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
                    false,
                    name,
                    &[value],
                ),
                ok
            );
        }
        assert_eq!(
            record_event(
                &mut archive,
                JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"MERC",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_COMMIT,
                index: 254,
                write: 1,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert_eq!(archive.face_id, -2);
        assert_eq!(archive.visible_old_merc, 7);
        assert_eq!(&archive.text[..5], &[78, 105, 99, 107, 0]);
        assert_eq!(&archive.text[160..165], &[70, 117, 108, 108, 0]);
        assert_eq!(
            &archive.text[320..330],
            &[66, 105, 111, 103, 114, 97, 112, 104, 121, 0]
        );

        let mut voice = Ja2XmlRecordState::default();
        record_event(
            &mut voice,
            JA2_XML_RECORD_SCHEMA_IMP_VOICES,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"IMPVOICELIST",
        );
        record_event(
            &mut voice,
            JA2_XML_RECORD_SCHEMA_IMP_VOICES,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"VOICE",
        );
        for (name, value) in [
            (b"szVoiceSetName".as_slice(), b"Voice".as_slice()),
            (b"voiceset".as_slice(), b"65537".as_slice()),
            (b"bSex".as_slice(), b"-1".as_slice()),
        ] {
            assert_eq!(
                record_property(
                    &mut voice,
                    JA2_XML_RECORD_SCHEMA_IMP_VOICES,
                    false,
                    name,
                    &[value],
                ),
                ok
            );
        }
        assert_eq!(
            record_event(
                &mut voice,
                JA2_XML_RECORD_SCHEMA_IMP_VOICES,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"VOICE",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_APPEND,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert_eq!(voice.voice_set, 1);
        assert_eq!(voice.sex, u8::MAX);
        assert_eq!(voice.exists, 1);
        assert_eq!(&voice.text[..6], &[86, 111, 105, 99, 101, 0]);
    }

    #[test]
    fn xml_record_export_keeps_overlay_state_and_reports_rejections() {
        let schema = JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS;
        let mut state = Ja2XmlRecordState {
            city_taken: 9,
            ..Ja2XmlRecordState::default()
        };
        state.text[..6].copy_from_slice(&[79, 108, 100, 0, 88, 0]);
        record_event(
            &mut state,
            schema,
            true,
            JA2_XML_RECORD_EVENT_START,
            b"CAMPAIGNSTATSEVENTS",
        );
        record_event(
            &mut state,
            schema,
            true,
            JA2_XML_RECORD_EVENT_START,
            b"EVENT",
        );
        record_property(&mut state, schema, true, b"uiIndex", &[b"3"]);
        assert_eq!(
            record_event(&mut state, schema, true, JA2_XML_RECORD_EVENT_END, b"EVENT",),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_COMMIT,
                index: 3,
                write: 1,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert_eq!(state.city_taken, 9);
        assert_eq!(&state.text[..6], &[79, 108, 100, 0, 88, 0]);

        let mut old = Ja2XmlRecordState::default();
        record_event(
            &mut old,
            JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"OLD_MERC",
        );
        record_event(
            &mut old,
            JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
            false,
            JA2_XML_RECORD_EVENT_START,
            b"MERC",
        );
        record_property(
            &mut old,
            JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
            false,
            b"uiIndex",
            &[b"255"],
        );
        assert_eq!(
            record_event(
                &mut old,
                JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"MERC",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_REJECTED,
                rejection: JA2_XML_RECORD_REJECTION_INDEX_OUT_OF_RANGE,
                index: 255,
                ..Ja2XmlRecordResult::default()
            }
        );
    }

    #[test]
    fn xml_record_export_enforces_both_input_byte_limits() {
        let mut campaign = Ja2XmlRecordState::default();
        let schema = JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS;
        for name in [b"CAMPAIGNSTATSEVENTS".as_slice(), b"EVENT", b"szText0"] {
            record_event(
                &mut campaign,
                schema,
                false,
                JA2_XML_RECORD_EVENT_START,
                name,
            );
        }
        for chunk in [vec![b'a'; 499], vec![b'b'], vec![b'c']] {
            assert_eq!(
                record_event(
                    &mut campaign,
                    schema,
                    false,
                    JA2_XML_RECORD_EVENT_DATA,
                    &chunk,
                )
                .status,
                JA2_XML_RECORD_OK
            );
        }
        assert_eq!(campaign.text_length, 500);
        assert_eq!(campaign.bytes[498], b'a');
        assert_eq!(campaign.bytes[499], b'b');
        assert_eq!(
            record_event(
                &mut campaign,
                schema,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"szText0",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                action: JA2_XML_RECORD_ACTION_REJECTED,
                rejection: JA2_XML_RECORD_REJECTION_TEXT_TOO_LONG,
                ..Ja2XmlRecordResult::default()
            }
        );

        let mut archive = Ja2XmlRecordState::default();
        let schema = JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE;
        for name in [b"OLD_MERC".as_slice(), b"MERC", b"Bio"] {
            record_event(
                &mut archive,
                schema,
                false,
                JA2_XML_RECORD_EVENT_START,
                name,
            );
        }
        for chunk in [vec![b'x'; 999], vec![b'y'], vec![b'z']] {
            assert_eq!(
                record_event(
                    &mut archive,
                    schema,
                    false,
                    JA2_XML_RECORD_EVENT_DATA,
                    &chunk,
                )
                .status,
                JA2_XML_RECORD_OK
            );
        }
        assert_eq!(archive.text_length, 1000);
        assert_eq!(
            record_event(
                &mut archive,
                schema,
                false,
                JA2_XML_RECORD_EVENT_END,
                b"Bio",
            ),
            Ja2XmlRecordResult {
                status: JA2_XML_RECORD_OK,
                ..Ja2XmlRecordResult::default()
            }
        );
        assert!(archive.text[320..1319]
            .iter()
            .all(|value| *value == u32::from(b'x')));
        assert_eq!(archive.text[1319], u32::from(b'y'));
        assert_eq!(archive.text[1320], 0);
    }

    #[test]
    fn xml_record_export_rejects_bad_abi_inputs_atomically() {
        let schema = JA2_XML_RECORD_SCHEMA_IMP_VOICES;
        let input = b"IMPVOICELIST";
        let mut state = Ja2XmlRecordState::default();
        for result in [
            unsafe {
                ja2_text_xml_record_event(
                    &mut state,
                    u32::MAX,
                    0,
                    JA2_XML_RECORD_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            unsafe {
                ja2_text_xml_record_event(
                    &mut state,
                    schema,
                    2,
                    JA2_XML_RECORD_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            unsafe {
                ja2_text_xml_record_event(
                    &mut state,
                    schema,
                    0,
                    u32::MAX,
                    input.as_ptr(),
                    input.len(),
                )
            },
            unsafe {
                ja2_text_xml_record_event(
                    &mut state,
                    schema,
                    0,
                    JA2_XML_RECORD_EVENT_START,
                    ptr::null(),
                    1,
                )
            },
            unsafe {
                ja2_text_xml_record_event(
                    &mut state,
                    schema,
                    0,
                    JA2_XML_RECORD_EVENT_START,
                    input.as_ptr(),
                    0,
                )
            },
        ] {
            assert_eq!(result, invalid_xml_record_result());
            assert_eq!(state, Ja2XmlRecordState::default());
        }

        let before = state;
        let overlapping = state.bytes.as_ptr();
        assert_eq!(
            unsafe {
                ja2_text_xml_record_event(
                    &mut state,
                    schema,
                    0,
                    JA2_XML_RECORD_EVENT_DATA,
                    overlapping,
                    1,
                )
            },
            invalid_xml_record_result()
        );
        assert_eq!(state, before);

        for invalid in [
            Ja2XmlRecordState {
                reserved: 1,
                ..Ja2XmlRecordState::default()
            },
            Ja2XmlRecordState {
                index: 1,
                ..Ja2XmlRecordState::default()
            },
            Ja2XmlRecordState {
                face_id: 1,
                ..Ja2XmlRecordState::default()
            },
            {
                let mut value = Ja2XmlRecordState::default();
                value.text[IMP_VOICE_NAME_CAPACITY] = 1;
                value
            },
            {
                let mut value = Ja2XmlRecordState::default();
                value.text[..IMP_VOICE_NAME_CAPACITY].fill(u32::from(b'A'));
                value
            },
            {
                let mut value = Ja2XmlRecordState::default();
                value.text[0] = 0xd800;
                value
            },
            {
                let mut value = Ja2XmlRecordState {
                    text_length: 3,
                    ..Ja2XmlRecordState::default()
                };
                value.bytes[..3].copy_from_slice(b"a\0x");
                value
            },
        ] {
            let mut candidate = invalid;
            assert_eq!(
                record_event(
                    &mut candidate,
                    schema,
                    false,
                    JA2_XML_RECORD_EVENT_START,
                    input,
                ),
                invalid_xml_record_result()
            );
            assert_eq!(candidate, invalid);
        }

        let mut old = Ja2XmlRecordState {
            index: 256,
            ..Ja2XmlRecordState::default()
        };
        let old_before = old;
        assert_eq!(
            record_event(
                &mut old,
                JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
                false,
                JA2_XML_RECORD_EVENT_START,
                b"OLD_MERC",
            ),
            invalid_xml_record_result()
        );
        assert_eq!(old, old_before);

        for (invalid_schema, root, invalid) in [
            (
                JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS,
                b"CAMPAIGNSTATSEVENTS".as_slice(),
                Ja2XmlRecordState {
                    face_id: 1,
                    ..Ja2XmlRecordState::default()
                },
            ),
            (
                JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS,
                b"LOADSCREENHINTS".as_slice(),
                {
                    let mut value = Ja2XmlRecordState::default();
                    value.text[LOAD_SCREEN_NAME_CAPACITY] = 1;
                    value
                },
            ),
            (
                JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
                b"OLD_MERC".as_slice(),
                Ja2XmlRecordState {
                    flags: 1,
                    ..Ja2XmlRecordState::default()
                },
            ),
            (
                JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE,
                b"OLD_MERC".as_slice(),
                {
                    let mut value = Ja2XmlRecordState::default();
                    value.text[OLD_AIM_NICKNAME_CAPACITY
                        + OLD_AIM_NAME_CAPACITY
                        + OLD_AIM_BIO_CAPACITY] = 1;
                    value
                },
            ),
        ] {
            let mut candidate = invalid;
            assert_eq!(
                record_event(
                    &mut candidate,
                    invalid_schema,
                    false,
                    JA2_XML_RECORD_EVENT_START,
                    root,
                ),
                invalid_xml_record_result()
            );
            assert_eq!(candidate, invalid);
        }

        #[repr(align(4))]
        struct AlignedStateBytes([u8; size_of::<Ja2XmlRecordState>() + 1]);
        let mut storage = AlignedStateBytes([0; size_of::<Ja2XmlRecordState>() + 1]);
        assert_eq!(
            unsafe {
                ja2_text_xml_record_event(
                    storage.0.as_mut_ptr().add(1).cast(),
                    schema,
                    0,
                    JA2_XML_RECORD_EVENT_START,
                    input.as_ptr(),
                    input.len(),
                )
            },
            invalid_xml_record_result()
        );
    }

    #[test]
    fn xml_value_exports_preserve_actions_and_capacity() {
        let root = ja2_text_xml_start(Ja2XmlTextState::default(), JA2_XML_TEXT_TAG_ROOT);
        assert_eq!(root.status, JA2_XML_TEXT_OK);
        assert_eq!(root.value, 1);
        let entry = ja2_text_xml_start(root.state, JA2_XML_TEXT_TAG_ENTRY);
        let text = ja2_text_xml_start(entry.state, JA2_XML_TEXT_TAG_TEXT);
        let first = ja2_text_xml_data(text.state, 499, 500);
        assert_eq!(first.value, 499);
        let second = ja2_text_xml_data(first.state, 2, 500);
        assert_eq!(second.value, 1);
        let text_end = ja2_text_xml_end(second.state, JA2_XML_TEXT_TAG_TEXT);
        assert_eq!(text_end.value, JA2_XML_TEXT_ACTION_TEXT);
        let entry_end = ja2_text_xml_end(text_end.state, JA2_XML_TEXT_TAG_ENTRY);
        assert_eq!(entry_end.value, JA2_XML_TEXT_ACTION_COMMIT);
    }

    #[test]
    fn xml_value_exports_reject_invalid_discriminants_and_depths() {
        let invalid_stage = Ja2XmlTextState {
            stage: u32::MAX,
            ..Ja2XmlTextState::default()
        };
        assert_eq!(
            ja2_text_xml_start(invalid_stage, JA2_XML_TEXT_TAG_ROOT),
            invalid_xml_result(invalid_stage)
        );
        assert_eq!(
            ja2_text_xml_start(Ja2XmlTextState::default(), u32::MAX).status,
            JA2_XML_TEXT_INVALID
        );
        assert_eq!(
            ja2_text_xml_end(Ja2XmlTextState::default(), JA2_XML_TEXT_TAG_ROOT).status,
            JA2_XML_TEXT_INVALID
        );
    }

    #[test]
    fn writes_exact_scalars_only_after_success() {
        let bytes = wire(&[0x00aa, 0x4e2e, 0xd83e, 0xde01, 0]);
        let mut output = [u32::MAX; 5];
        assert_eq!(
            call(&bytes, &mut output),
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 3,
            }
        );
        assert_eq!(&output[..3], &[0x00a9, 0x4e2d, 0x1f600]);
        assert_eq!(&output[3..], &[u32::MAX; 2]);

        let mut exact = [u32::MAX; 3];
        assert_eq!(
            call(&bytes, &mut exact),
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 3,
            }
        );
        assert_eq!(exact, [0x00a9, 0x4e2d, 0x1f600]);
    }

    #[test]
    fn reports_required_capacity_without_partial_output() {
        let bytes = wire(&[0x42, 0x4a, 0x4e, 0]);
        let mut output = [0xfeedface; 2];
        assert_eq!(
            call(&bytes, &mut output),
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 3,
            }
        );
        assert_eq!(output, [0xfeedface; 2]);
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(bytes.as_ptr(), bytes.len(), ptr::null_mut(), 0)
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 3,
            }
        );
    }

    #[test]
    fn accepts_an_empty_decoded_record_without_an_output_buffer() {
        let bytes = wire(&[0, 0xffff]);
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(bytes.as_ptr(), bytes.len(), ptr::null_mut(), 0)
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 0,
            }
        );
    }

    #[test]
    fn invalid_input_preserves_all_output() {
        let cases = [wire(&[0xd801, 0]), wire(&[0x42, 0x42])];
        for bytes in cases {
            let mut output = [0xfeedface; 4];
            assert_eq!(call(&bytes, &mut output), invalid_result());
            assert_eq!(output, [0xfeedface; 4]);
        }
        let mut odd = wire(&[0x42, 0]);
        odd.push(0xff);
        let mut output = [0xfeedface; 4];
        assert_eq!(call(&odd, &mut output), invalid_result());
        assert_eq!(output, [0xfeedface; 4]);
    }

    #[test]
    fn rejects_null_misaligned_and_impossible_extents() {
        let bytes = wire(&[0x42, 0]);
        let mut output = [0u32; 2];
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(
                    ptr::null(),
                    bytes.len(),
                    output.as_mut_ptr(),
                    output.len(),
                )
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(bytes.as_ptr(), bytes.len(), ptr::null_mut(), 1)
            },
            invalid_result()
        );
        let misaligned = unsafe { output.as_mut_ptr().cast::<u8>().add(1).cast::<u32>() };
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(bytes.as_ptr(), bytes.len(), misaligned, 1)
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(
                    bytes.as_ptr(),
                    isize::MAX as usize + 1,
                    output.as_mut_ptr(),
                    output.len(),
                )
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(
                    bytes.as_ptr(),
                    bytes.len(),
                    output.as_mut_ptr(),
                    usize::MAX,
                )
            },
            invalid_result()
        );
    }

    #[test]
    fn rejects_overlapping_extents_without_writing() {
        let encrypted = wire(&[0x42, 0x4a, 0]);
        let mut storage = [0u32; 4];
        let storage_bytes = unsafe {
            slice::from_raw_parts_mut(storage.as_mut_ptr().cast::<u8>(), size_of_val(&storage))
        };
        storage_bytes[..encrypted.len()].copy_from_slice(&encrypted);
        let before = storage;
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(
                    storage.as_ptr().cast::<u8>(),
                    encrypted.len(),
                    storage.as_mut_ptr(),
                    storage.len(),
                )
            },
            invalid_result()
        );
        assert_eq!(storage, before);

        let mut partial = [0u32; 4];
        let partial_bytes = unsafe {
            slice::from_raw_parts_mut(partial.as_mut_ptr().cast::<u8>(), size_of_val(&partial))
        };
        partial_bytes[4..4 + encrypted.len()].copy_from_slice(&encrypted);
        let before = partial;
        assert_eq!(
            unsafe {
                ja2_text_decode_encrypted_utf16le(
                    partial.as_ptr().cast::<u8>().add(4),
                    encrypted.len(),
                    partial.as_mut_ptr(),
                    2,
                )
            },
            invalid_result()
        );
        assert_eq!(partial, before);
    }

    #[test]
    fn native_text_exports_preserve_lengths_terminators_and_embedded_nul() {
        let utf8 = "Aé中😀".as_bytes();
        let expected = [0x41, 0xe9, 0x4e2d, 0x1f600, 0];
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(utf8.as_ptr(), utf8.len(), ptr::null_mut(), 0, 1)
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 5,
            }
        );
        let mut wide = [u32::MAX; 6];
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    utf8.as_ptr(),
                    utf8.len(),
                    wide.as_mut_ptr().cast(),
                    5,
                    1,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 5,
            }
        );
        assert_eq!(&wide[..5], &expected);
        assert_eq!(wide[5], u32::MAX);

        let embedded = b"A\0B";
        let mut embedded_wide = [u32::MAX; 4];
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    embedded.as_ptr(),
                    embedded.len(),
                    embedded_wide.as_mut_ptr().cast(),
                    3,
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 3,
            }
        );
        assert_eq!(embedded_wide, [65, 0, 66, u32::MAX]);

        let source = native_bytes(&expected[..4]);
        assert_eq!(
            unsafe { ja2_text_native_wide_to_utf8(source.as_ptr(), 4, ptr::null_mut(), 0, 1,) },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: u32::try_from(utf8.len() + 1).unwrap(),
            }
        );
        let mut encoded = [0xa5; 16];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf8(
                    source.as_ptr(),
                    4,
                    encoded.as_mut_ptr(),
                    utf8.len() + 1,
                    1,
                )
            }
            .status,
            JA2_TEXT_OK
        );
        assert_eq!(&encoded[..utf8.len()], utf8);
        assert_eq!(encoded[utf8.len()], 0);
        assert_eq!(encoded[utf8.len() + 1], 0xa5);

        let embedded_source = native_bytes(&[65, 0, 66]);
        let mut embedded_utf8 = [0xa5; 4];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf8(
                    embedded_source.as_ptr(),
                    3,
                    embedded_utf8.as_mut_ptr(),
                    3,
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 3,
            }
        );
        assert_eq!(embedded_utf8, [b'A', 0, b'B', 0xa5]);
    }

    #[test]
    fn native_text_capacity_and_encoding_errors_are_atomic() {
        let utf8 = "A😀".as_bytes();
        let mut wide = [u32::MAX; 3];
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    utf8.as_ptr(),
                    utf8.len(),
                    wide.as_mut_ptr().cast(),
                    2,
                    1,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 3,
            }
        );
        assert_eq!(wide, [u32::MAX; 3]);
        for invalid in [
            &b"\x80"[..],
            &b"\xc0\xaf"[..],
            &b"\xed\xa0\x80"[..],
            &b"\xf4\x90\x80\x80"[..],
        ] {
            assert_eq!(
                unsafe {
                    ja2_text_utf8_to_native_wide(
                        invalid.as_ptr(),
                        invalid.len(),
                        wide.as_mut_ptr().cast(),
                        wide.len(),
                        1,
                    )
                },
                invalid_result()
            );
            assert_eq!(wide, [u32::MAX; 3]);
        }

        let valid_source = native_bytes(&[0x41, 0x1f600]);
        let mut encoded = [0xa5; 8];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf8(valid_source.as_ptr(), 2, encoded.as_mut_ptr(), 5, 1)
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 6,
            }
        );
        assert_eq!(encoded, [0xa5; 8]);
        for invalid in [0xd800, 0xdfff, 0x11_0000, u32::MAX] {
            let source = native_bytes(&[invalid]);
            assert_eq!(
                unsafe {
                    ja2_text_native_wide_to_utf8(
                        source.as_ptr(),
                        1,
                        encoded.as_mut_ptr(),
                        encoded.len(),
                        1,
                    )
                },
                invalid_result()
            );
            assert_eq!(encoded, [0xa5; 8]);
        }
    }

    #[test]
    fn native_text_exports_reject_invalid_and_overlapping_extents() {
        let utf8 = b"text";
        let mut wide = [u32::MAX; 5];
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    ptr::null(),
                    utf8.len(),
                    wide.as_mut_ptr().cast(),
                    wide.len(),
                    1,
                )
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    utf8.as_ptr(),
                    0,
                    wide.as_mut_ptr().cast(),
                    wide.len(),
                    0,
                )
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(utf8.as_ptr(), utf8.len(), ptr::null_mut(), 1, 1)
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    utf8.as_ptr(),
                    isize::MAX as usize + 1,
                    wide.as_mut_ptr().cast(),
                    wide.len(),
                    1,
                )
            },
            invalid_result()
        );
        assert_eq!(wide, [u32::MAX; 5]);

        let mut overlap = [0xa5_u8; 32];
        overlap[..utf8.len()].copy_from_slice(utf8);
        let before = overlap;
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    overlap.as_ptr(),
                    utf8.len(),
                    overlap.as_mut_ptr(),
                    5,
                    1,
                )
            },
            invalid_result()
        );
        assert_eq!(overlap, before);

        let mut wide_overlap = native_bytes(&[0x41, 0x1f600, 0]);
        wide_overlap.resize(16, 0xa5);
        let before = wide_overlap.clone();
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf8(
                    wide_overlap.as_ptr(),
                    2,
                    wide_overlap.as_mut_ptr(),
                    6,
                    1,
                )
            },
            invalid_result()
        );
        assert_eq!(wide_overlap, before);
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf8(
                    wide_overlap.as_ptr(),
                    usize::MAX,
                    ptr::null_mut(),
                    0,
                    1,
                )
            },
            invalid_result()
        );
    }

    #[test]
    fn native_text_size_checks_do_not_require_large_allocations() {
        assert_eq!(
            conversion_result(JA2_TEXT_OK, i32::MAX as usize),
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: i32::MAX as u32,
            }
        );
        assert_eq!(
            conversion_result(JA2_TEXT_OK, i32::MAX as usize + 1),
            invalid_result()
        );
        assert_eq!(native_wide_extent(usize::MAX), None);
        assert_eq!(native_wide_extent(isize::MAX as usize), None);
        assert_eq!(
            native_wide_extent(isize::MAX as usize / size_of::<u32>()),
            Some((isize::MAX as usize / size_of::<u32>()) * size_of::<u32>())
        );
    }

    #[test]
    fn native_text_exports_initialize_uninitialized_destinations() {
        let utf8 = "A😀".as_bytes();
        let mut wide = [MaybeUninit::<u32>::uninit(); 2];
        assert_eq!(
            unsafe {
                ja2_text_utf8_to_native_wide(
                    utf8.as_ptr(),
                    utf8.len(),
                    wide.as_mut_ptr().cast(),
                    wide.len(),
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 2,
            }
        );
        let wide = unsafe { [wide[0].assume_init(), wide[1].assume_init()] };
        assert_eq!(wide, [0x41, 0x1f600]);

        let source = native_bytes(&wide);
        let mut encoded = [MaybeUninit::<u8>::uninit(); 5];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf8(
                    source.as_ptr(),
                    wide.len(),
                    encoded.as_mut_ptr().cast(),
                    encoded.len(),
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 5,
            }
        );
        let encoded = encoded.map(|byte| unsafe { byte.assume_init() });
        assert_eq!(encoded, [b'A', 0xf0, 0x9f, 0x98, 0x80]);
    }

    #[test]
    fn utf16le_exports_roundtrip_exact_fields() {
        let scalars = [0x41, 0xe9, 0x4e2d, 0x1f600];
        let source = native_bytes(&scalars);
        let expected = [0x41, 0, 0xe9, 0, 0x2d, 0x4e, 0x3d, 0xd8, 0, 0xde, 0, 0];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    source.as_ptr(),
                    scalars.len(),
                    6,
                    ptr::null_mut(),
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 12,
            }
        );
        let mut wire = [0xa5; 14];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    source.as_ptr(),
                    scalars.len(),
                    6,
                    wire.as_mut_ptr(),
                    12,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 12,
            }
        );
        assert_eq!(&wire[..12], &expected);
        assert_eq!(&wire[12..], &[0xa5; 2]);

        assert_eq!(
            unsafe {
                ja2_text_utf16le_to_native_wide(
                    expected.as_ptr(),
                    expected.len(),
                    6,
                    ptr::null_mut(),
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 4,
            }
        );
        let mut wide = [u32::MAX; 5];
        assert_eq!(
            unsafe {
                ja2_text_utf16le_to_native_wide(
                    expected.as_ptr(),
                    expected.len(),
                    6,
                    wide.as_mut_ptr().cast(),
                    4,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 4,
            }
        );
        assert_eq!(&wide[..4], &scalars);
        assert_eq!(wide[4], u32::MAX);
    }

    #[test]
    fn utf16le_exports_enforce_limits_atomically() {
        let source = native_bytes(&[0x41, 0x1f600]);
        let mut wire = [0xa5; 8];
        assert_eq!(
            unsafe { ja2_text_native_wide_to_utf16le(source.as_ptr(), 2, 4, wire.as_mut_ptr(), 7) },
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 8,
            }
        );
        assert_eq!(wire, [0xa5; 8]);
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    source.as_ptr(),
                    2,
                    3,
                    wire.as_mut_ptr(),
                    wire.len(),
                )
            },
            invalid_result()
        );
        assert_eq!(wire, [0xa5; 8]);

        let valid = [0x41, 0, 0x3d, 0xd8, 0, 0xde, 0, 0];
        let mut wide = [u32::MAX; 2];
        assert_eq!(
            unsafe {
                ja2_text_utf16le_to_native_wide(
                    valid.as_ptr(),
                    valid.len(),
                    4,
                    wide.as_mut_ptr().cast(),
                    1,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 2,
            }
        );
        assert_eq!(wide, [u32::MAX; 2]);
        for invalid in [
            &b""[..],
            &b"\0"[..],
            &b"A\0"[..],
            &b"\0\0A\0\0\0"[..],
            &b"\0\xd8\0\0"[..],
            &b"\0\xdc\0\0"[..],
            &b"\0\xd8A\0\0\0"[..],
        ] {
            assert_eq!(
                unsafe {
                    ja2_text_utf16le_to_native_wide(
                        invalid.as_ptr(),
                        invalid.len(),
                        8,
                        wide.as_mut_ptr().cast(),
                        wide.len(),
                    )
                },
                invalid_result()
            );
            assert_eq!(wide, [u32::MAX; 2]);
        }
    }

    #[test]
    fn utf16le_exports_cover_uninitialized_buffers_extents_and_512_units() {
        let source = native_bytes(&[0x1f600]);
        let mut wire = [MaybeUninit::<u8>::uninit(); 6];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    source.as_ptr(),
                    1,
                    3,
                    wire.as_mut_ptr().cast(),
                    wire.len(),
                )
            }
            .status,
            JA2_TEXT_OK
        );
        let wire = wire.map(|byte| unsafe { byte.assume_init() });
        assert_eq!(wire, [0x3d, 0xd8, 0, 0xde, 0, 0]);
        let mut wide = [MaybeUninit::<u32>::uninit(); 1];
        assert_eq!(
            unsafe {
                ja2_text_utf16le_to_native_wide(
                    wire.as_ptr(),
                    wire.len(),
                    3,
                    wide.as_mut_ptr().cast(),
                    wide.len(),
                )
            }
            .status,
            JA2_TEXT_OK
        );
        assert_eq!(unsafe { wide[0].assume_init() }, 0x1f600);

        let mut field = vec![u32::from(b'B'); 509];
        field.push(0x1f600);
        let field_bytes = native_bytes(&field);
        let mut encoded = vec![0xa5; 1024];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    field_bytes.as_ptr(),
                    field.len(),
                    512,
                    encoded.as_mut_ptr(),
                    encoded.len(),
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 1024,
            }
        );
        assert_eq!(
            unsafe {
                ja2_text_utf16le_to_native_wide(
                    encoded.as_ptr(),
                    encoded.len(),
                    512,
                    ptr::null_mut(),
                    0,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 510,
            }
        );

        let before = encoded.clone();
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    encoded.as_ptr(),
                    1,
                    3,
                    encoded.as_mut_ptr(),
                    encoded.len(),
                )
            },
            invalid_result()
        );
        assert_eq!(encoded, before);
        let wire_bytes = encoded.len();
        encoded.resize(510 * size_of::<u32>(), 0xa5);
        let before = encoded.clone();
        assert_eq!(
            unsafe {
                ja2_text_utf16le_to_native_wide(
                    encoded.as_ptr(),
                    wire_bytes,
                    512,
                    encoded.as_mut_ptr(),
                    510,
                )
            },
            invalid_result()
        );
        assert_eq!(encoded, before);
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(source.as_ptr(), usize::MAX, 3, ptr::null_mut(), 0)
            },
            invalid_result()
        );
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(
                    source.as_ptr(),
                    0,
                    i32::MAX as usize / 4 + 1,
                    ptr::null_mut(),
                    0,
                )
            },
            invalid_result()
        );

        let mut empty = [0xa5; 3];
        assert_eq!(
            unsafe {
                ja2_text_native_wide_to_utf16le(empty.as_ptr().add(1), 0, 1, empty.as_mut_ptr(), 2)
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 2,
            }
        );
        assert_eq!(empty, [0, 0, 0xa5]);
    }

    #[test]
    fn fixed_name_export_decodes_both_widths_and_zeros_the_tail() {
        let mut field = wire(&[0x41, 0x03a9, 0xd83d, 0xde42, 0, 0xdc00]);
        field.resize(20, 0xa5);
        assert_eq!(
            unsafe { ja2_text_decode_fixed_utf16le_name(field.as_ptr(), 10, ptr::null_mut(), 0,) },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 3,
            }
        );
        let mut output = [MaybeUninit::<u32>::uninit(); 10];
        assert_eq!(
            unsafe {
                ja2_text_decode_fixed_utf16le_name(
                    field.as_ptr(),
                    10,
                    output.as_mut_ptr().cast(),
                    output.len(),
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 3,
            }
        );
        let output = output.map(|unit| unsafe { unit.assume_init() });
        assert_eq!(&output[..3], &[0x41, 0x03a9, 0x1f642]);
        assert_eq!(&output[3..], &[0; 7]);

        let field = wire(&[u16::from(b'Z'); 30]);
        let mut output = [u32::MAX; 30];
        assert_eq!(
            unsafe {
                ja2_text_decode_fixed_utf16le_name(
                    field.as_ptr(),
                    30,
                    output.as_mut_ptr().cast(),
                    output.len(),
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_OK,
                length: 30,
            }
        );
        assert_eq!(output, [u32::from(b'Z'); 30]);
    }

    #[test]
    fn fixed_name_export_rejects_atomically() {
        for field in [
            wire(&[0xd800, b'X' as u16, 0]),
            wire(&[0xdc00, 0]),
            wire(&[b'A' as u16; 9])
                .into_iter()
                .chain([0, 0xd8])
                .collect(),
        ] {
            let mut field = field;
            field.resize(20, 0);
            let mut output = [0xfeed_face_u32; 10];
            assert_eq!(
                unsafe {
                    ja2_text_decode_fixed_utf16le_name(
                        field.as_ptr(),
                        10,
                        output.as_mut_ptr().cast(),
                        output.len(),
                    )
                },
                invalid_result()
            );
            assert_eq!(output, [0xfeed_face_u32; 10]);
        }

        let field = wire(&[b'A' as u16; 10]);
        let mut output = [0xfeed_face_u32; 10];
        assert_eq!(
            unsafe {
                ja2_text_decode_fixed_utf16le_name(
                    field.as_ptr(),
                    10,
                    output.as_mut_ptr().cast(),
                    9,
                )
            },
            Ja2TextDecodeResult {
                status: JA2_TEXT_CAPACITY,
                length: 10,
            }
        );
        assert_eq!(output, [0xfeed_face_u32; 10]);
        for width in [0, 9, 11, 29, 31, usize::MAX] {
            assert_eq!(
                unsafe {
                    ja2_text_decode_fixed_utf16le_name(
                        field.as_ptr(),
                        width,
                        output.as_mut_ptr().cast(),
                        output.len(),
                    )
                },
                invalid_result()
            );
        }
        assert_eq!(output, [0xfeed_face_u32; 10]);
    }

    #[test]
    fn fixed_name_export_rejects_null_and_overlapping_extents() {
        let field = wire(&[b'A' as u16; 10]);
        let mut output = [0xfeed_face_u32; 10];
        assert_eq!(
            unsafe {
                ja2_text_decode_fixed_utf16le_name(
                    ptr::null(),
                    10,
                    output.as_mut_ptr().cast(),
                    output.len(),
                )
            },
            invalid_result()
        );
        assert_eq!(
            unsafe { ja2_text_decode_fixed_utf16le_name(field.as_ptr(), 10, ptr::null_mut(), 10) },
            invalid_result()
        );

        let mut storage = [0xa5_u8; 64];
        storage[..field.len()].copy_from_slice(&field);
        let before = storage;
        assert_eq!(
            unsafe {
                ja2_text_decode_fixed_utf16le_name(
                    storage.as_ptr(),
                    10,
                    storage.as_mut_ptr().add(8),
                    10,
                )
            },
            invalid_result()
        );
        assert_eq!(storage, before);
    }

    #[test]
    fn host_format_export_translates_both_raw_unit_widths() {
        let narrow = b"%s/%S/%lld";
        let expected = b"%s/%ls/%lld";
        assert_eq!(
            unsafe { ja2_text_host_format(narrow.as_ptr(), narrow.len(), 1, ptr::null_mut(), 0,) },
            format_result(JA2_TEXT_OK, expected.len())
        );
        let mut output = [MaybeUninit::<u8>::uninit(); 16];
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    narrow.as_ptr(),
                    narrow.len(),
                    1,
                    output.as_mut_ptr().cast(),
                    expected.len(),
                )
            },
            format_result(JA2_TEXT_OK, expected.len())
        );
        let output = unsafe { slice::from_raw_parts(output.as_ptr().cast::<u8>(), expected.len()) };
        assert_eq!(output, expected);

        let wide = native_bytes(&[
            u32::from(b'%'),
            u32::from(b'S'),
            u32::from(b':'),
            u32::from(b'%'),
            u32::from(b's'),
            u32::from(b':'),
            u32::from(b'%'),
            u32::from(b'l'),
            u32::from(b'c'),
        ]);
        let expected_units = [
            u32::from(b'%'),
            u32::from(b's'),
            u32::from(b':'),
            u32::from(b'%'),
            u32::from(b'l'),
            u32::from(b's'),
            u32::from(b':'),
            u32::from(b'%'),
            u32::from(b'l'),
            u32::from(b'c'),
        ];
        let mut output = [u32::MAX; 12];
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    wide.as_ptr(),
                    wide.len() / size_of::<u32>(),
                    size_of::<u32>(),
                    output.as_mut_ptr().cast(),
                    output.len(),
                )
            },
            format_result(JA2_TEXT_OK, expected_units.len())
        );
        assert_eq!(&output[..expected_units.len()], &expected_units);
        assert_eq!(output[expected_units.len()], u32::MAX);
    }

    #[test]
    fn host_format_export_preserves_raw_values_and_stops_at_nul() {
        let source = native_bytes(&[0xd800, 0x11_0000, 0, u32::from(b'%'), u32::from(b'n')]);
        let mut output = [u32::MAX; 3];
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    source.as_ptr(),
                    source.len() / size_of::<u32>(),
                    size_of::<u32>(),
                    output.as_mut_ptr().cast(),
                    output.len(),
                )
            },
            format_result(JA2_TEXT_OK, 2)
        );
        assert_eq!(output, [0xd800, 0x11_0000, u32::MAX]);
    }

    #[test]
    fn host_format_export_rejects_atomically() {
        let invalid = b"prefix %n";
        let mut output = [0xa5; 16];
        let before = output;
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    invalid.as_ptr(),
                    invalid.len(),
                    1,
                    output.as_mut_ptr(),
                    output.len(),
                )
            },
            invalid_format_result()
        );
        assert_eq!(output, before);

        let valid = b"%S";
        assert_eq!(
            unsafe { ja2_text_host_format(valid.as_ptr(), valid.len(), 1, output.as_mut_ptr(), 2) },
            format_result(JA2_TEXT_CAPACITY, 3)
        );
        assert_eq!(output, before);
        for unit_bytes in [0, 2, 3, 8, usize::MAX] {
            assert_eq!(
                unsafe {
                    ja2_text_host_format(
                        valid.as_ptr(),
                        valid.len(),
                        unit_bytes,
                        output.as_mut_ptr(),
                        output.len(),
                    )
                },
                invalid_format_result()
            );
        }
        assert_eq!(output, before);
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    valid.as_ptr(),
                    usize::MAX,
                    4,
                    output.as_mut_ptr(),
                    output.len(),
                )
            },
            invalid_format_result()
        );
        assert_eq!(output, before);
    }

    #[test]
    fn host_format_export_rejects_null_and_overlapping_extents() {
        let input = b"%S";
        let mut output = [0xa5; 8];
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    ptr::null(),
                    input.len(),
                    1,
                    output.as_mut_ptr(),
                    output.len(),
                )
            },
            invalid_format_result()
        );
        assert_eq!(
            unsafe { ja2_text_host_format(input.as_ptr(), input.len(), 1, ptr::null_mut(), 1) },
            invalid_format_result()
        );

        let mut storage = [0xa5; 16];
        storage[..input.len()].copy_from_slice(input);
        let before = storage;
        assert_eq!(
            unsafe {
                ja2_text_host_format(
                    storage.as_ptr(),
                    input.len(),
                    1,
                    storage.as_mut_ptr().add(1),
                    3,
                )
            },
            invalid_format_result()
        );
        assert_eq!(storage, before);

        let empty = b"";
        assert_eq!(
            unsafe { ja2_text_host_format(empty.as_ptr(), 0, 1, ptr::null_mut(), 0) },
            format_result(JA2_TEXT_OK, 0)
        );
    }
}
