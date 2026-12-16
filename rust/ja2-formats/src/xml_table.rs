use crate::native_text::{utf8_to_native_wide, NativeTextError};
use crate::xml_text::{
    xml_text_data, xml_text_end, xml_text_start, XmlTextAction, XmlTextError, XmlTextState,
    XmlTextTag,
};

pub const XML_TABLE_BYTE_CAPACITY: usize = 500;
pub const XML_TABLE_TEXT_CAPACITY: usize = 128;
pub const XML_TABLE_ENTRY_COUNT: u16 = 500;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlTableSchema {
    SenderNameList,
    History,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlTableEvent<'a> {
    Start(&'a [u8]),
    Data(&'a [u8]),
    End(&'a [u8]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlTableRejection {
    Text(NativeTextError),
    TextTooLong,
    IndexOutOfRange(u16),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum XmlTableAction {
    #[default]
    None,
    Commit {
        index: u16,
        units: u16,
    },
    Rejected(XmlTableRejection),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlTableError {
    Transition(XmlTextError),
    EventTooLong,
    InvalidState,
}

impl From<XmlTextError> for XmlTableError {
    fn from(error: XmlTextError) -> Self {
        Self::Transition(error)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlTableState {
    transition: XmlTextState,
    bytes: [u8; XML_TABLE_BYTE_CAPACITY],
    index: u16,
    text: [u32; XML_TABLE_TEXT_CAPACITY],
    text_units: u16,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlTableParts {
    pub transition: XmlTextState,
    pub bytes: [u8; XML_TABLE_BYTE_CAPACITY],
    pub index: u16,
    pub text: [u32; XML_TABLE_TEXT_CAPACITY],
    pub text_units: u16,
}

impl Default for XmlTableState {
    fn default() -> Self {
        Self {
            transition: XmlTextState::default(),
            bytes: [0; XML_TABLE_BYTE_CAPACITY],
            index: 0,
            text: [0; XML_TABLE_TEXT_CAPACITY],
            text_units: 0,
        }
    }
}

impl XmlTableState {
    pub fn from_parts(parts: XmlTableParts) -> Result<Self, XmlTableError> {
        let state = Self {
            transition: parts.transition,
            bytes: parts.bytes,
            index: parts.index,
            text: parts.text,
            text_units: parts.text_units,
        };
        state.validate()?;
        Ok(state)
    }

    pub fn parts(&self) -> XmlTableParts {
        XmlTableParts {
            transition: self.transition,
            bytes: self.bytes,
            index: self.index,
            text: self.text,
            text_units: self.text_units,
        }
    }

    pub fn current_index(&self) -> u16 {
        self.index
    }

    pub fn current_text(&self) -> &[u32] {
        let units = usize::from(self.text_units.max(1));
        &self.text[..units]
    }

    fn validate(&self) -> Result<(), XmlTableError> {
        let byte_length = self.transition.text_length as usize;
        let text_units = self.text_units as usize;
        if self.transition.max_read_depth > self.transition.current_depth
            || byte_length > self.bytes.len()
            || text_units > self.text.len()
            || (text_units == 0 && self.text[0] != 0)
            || (text_units != 0 && self.text[text_units - 1] != 0)
            || self.text[..text_units.saturating_sub(1)]
                .iter()
                .any(|&unit| unit == 0 || char::from_u32(unit).is_none())
        {
            return Err(XmlTableError::InvalidState);
        }
        Ok(())
    }

    fn field_bytes(&self) -> &[u8] {
        let length = self.transition.text_length as usize;
        let bytes = &self.bytes[..length];
        // The reference passes a terminated C string to atol and the decoder.
        &bytes[..bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len())]
    }

    fn set_text(&mut self, decoded: &[u32]) {
        self.text = [0; XML_TABLE_TEXT_CAPACITY];
        self.text[..decoded.len()].copy_from_slice(decoded);
        self.text_units = decoded.len() as u16;
    }

    fn commit(&self) -> XmlTableAction {
        if self.index >= XML_TABLE_ENTRY_COUNT {
            XmlTableAction::Rejected(XmlTableRejection::IndexOutOfRange(self.index))
        } else {
            XmlTableAction::Commit {
                index: self.index,
                units: self.text_units.max(1),
            }
        }
    }
}

fn tag(schema: XmlTableSchema, name: &[u8]) -> XmlTextTag {
    match (schema, name) {
        (XmlTableSchema::SenderNameList, b"SENDER_LIST")
        | (XmlTableSchema::History, b"STRINGS") => XmlTextTag::Root,
        (XmlTableSchema::SenderNameList, b"NAME") | (XmlTableSchema::History, b"TEXT") => {
            XmlTextTag::Entry
        }
        (_, b"uiIndex") => XmlTextTag::Index,
        (XmlTableSchema::SenderNameList, b"Name") | (XmlTableSchema::History, b"sHistory") => {
            XmlTextTag::Text
        }
        _ => XmlTextTag::Unknown,
    }
}

pub(crate) fn linux_u16_atol(bytes: &[u8]) -> u16 {
    linux_atol(bytes) as u16
}

pub(crate) fn linux_atol(bytes: &[u8]) -> i64 {
    let bytes = &bytes[..bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len())];
    let mut position = 0;
    while bytes
        .get(position)
        .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r'))
    {
        position += 1;
    }

    let negative = match bytes.get(position) {
        Some(b'-') => {
            position += 1;
            true
        }
        Some(b'+') => {
            position += 1;
            false
        }
        _ => false,
    };
    let limit = if negative {
        (i64::MAX as u64) + 1
    } else {
        i64::MAX as u64
    };
    let mut magnitude = 0u64;
    let mut found_digit = false;
    while let Some(digit) = bytes.get(position).and_then(|byte| byte.checked_sub(b'0')) {
        if digit > 9 {
            break;
        }
        found_digit = true;
        magnitude = magnitude
            .checked_mul(10)
            .and_then(|value| value.checked_add(u64::from(digit)))
            .filter(|value| *value <= limit)
            .unwrap_or(limit);
        position += 1;
    }
    if !found_digit {
        return 0;
    }

    if negative {
        if magnitude == (i64::MAX as u64) + 1 {
            i64::MIN
        } else {
            -(magnitude as i64)
        }
    } else {
        magnitude as i64
    }
}

fn apply_event(
    state: &mut XmlTableState,
    schema: XmlTableSchema,
    event: XmlTableEvent<'_>,
) -> Result<XmlTableAction, XmlTableError> {
    state.validate()?;
    match event {
        XmlTableEvent::Start(name) => {
            state.transition = xml_text_start(state.transition, tag(schema, name))?.state;
            Ok(XmlTableAction::None)
        }
        XmlTableEvent::Data(bytes) => {
            let length = u32::try_from(bytes.len()).map_err(|_| XmlTableError::EventTooLong)?;
            let offset = state.transition.text_length as usize;
            let result = xml_text_data(state.transition, length, XML_TABLE_BYTE_CAPACITY as u32);
            let append_length = result.append_length as usize;
            let end = offset
                .checked_add(append_length)
                .filter(|end| *end <= state.bytes.len())
                .ok_or(XmlTableError::InvalidState)?;
            state.bytes[offset..end].copy_from_slice(&bytes[..append_length]);
            state.transition = result.state;
            Ok(XmlTableAction::None)
        }
        XmlTableEvent::End(name) => {
            let result = xml_text_end(state.transition, tag(schema, name))?;
            state.transition = result.state;
            match result.action {
                XmlTextAction::None => Ok(XmlTableAction::None),
                XmlTextAction::Commit => Ok(state.commit()),
                XmlTextAction::Index => {
                    state.index = linux_u16_atol(state.field_bytes());
                    Ok(XmlTableAction::None)
                }
                XmlTextAction::Text => match utf8_to_native_wide(state.field_bytes(), true) {
                    Ok(decoded) if decoded.len() <= XML_TABLE_TEXT_CAPACITY => {
                        state.set_text(&decoded);
                        Ok(XmlTableAction::None)
                    }
                    Ok(_) => Ok(XmlTableAction::Rejected(XmlTableRejection::TextTooLong)),
                    Err(error) => Ok(XmlTableAction::Rejected(XmlTableRejection::Text(error))),
                },
            }
        }
    }
}

pub fn xml_table_event(
    state: &mut XmlTableState,
    schema: XmlTableSchema,
    event: XmlTableEvent<'_>,
) -> Result<XmlTableAction, XmlTableError> {
    let mut candidate = state.clone();
    let action = apply_event(&mut candidate, schema, event)?;
    *state = candidate;
    Ok(action)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tags {
        root: &'static [u8],
        entry: &'static [u8],
        text: &'static [u8],
    }

    fn tags(schema: XmlTableSchema) -> Tags {
        match schema {
            XmlTableSchema::SenderNameList => Tags {
                root: b"SENDER_LIST",
                entry: b"NAME",
                text: b"Name",
            },
            XmlTableSchema::History => Tags {
                root: b"STRINGS",
                entry: b"TEXT",
                text: b"sHistory",
            },
        }
    }

    fn event(
        state: &mut XmlTableState,
        schema: XmlTableSchema,
        event: XmlTableEvent<'_>,
    ) -> XmlTableAction {
        xml_table_event(state, schema, event).unwrap()
    }

    fn start(state: &mut XmlTableState, schema: XmlTableSchema, name: &[u8]) {
        assert_eq!(
            event(state, schema, XmlTableEvent::Start(name)),
            XmlTableAction::None
        );
    }

    fn data(state: &mut XmlTableState, schema: XmlTableSchema, bytes: &[u8]) {
        assert_eq!(
            event(state, schema, XmlTableEvent::Data(bytes)),
            XmlTableAction::None
        );
    }

    fn end(state: &mut XmlTableState, schema: XmlTableSchema, name: &[u8]) -> XmlTableAction {
        event(state, schema, XmlTableEvent::End(name))
    }

    fn property(
        state: &mut XmlTableState,
        schema: XmlTableSchema,
        name: &[u8],
        chunks: &[&[u8]],
    ) -> XmlTableAction {
        start(state, schema, name);
        for chunk in chunks {
            data(state, schema, chunk);
        }
        end(state, schema, name)
    }

    fn committed_text(state: &XmlTableState, action: XmlTableAction) -> (u16, Vec<u32>) {
        let XmlTableAction::Commit { index, units } = action else {
            panic!("expected a commit, got {action:?}");
        };
        assert_eq!(usize::from(units), state.current_text().len());
        (index, state.current_text().to_vec())
    }

    fn commit(state: &mut XmlTableState, schema: XmlTableSchema, entry: &[u8]) -> (u16, Vec<u32>) {
        let action = end(state, schema, entry);
        committed_text(state, action)
    }

    #[test]
    fn both_schemas_process_complete_chunked_rows() {
        for schema in [XmlTableSchema::SenderNameList, XmlTableSchema::History] {
            let tags = tags(schema);
            let mut state = XmlTableState::default();
            start(&mut state, schema, tags.root);
            start(&mut state, schema, tags.entry);
            property(&mut state, schema, b"uiIndex", &[b" \t+65537tail"]);
            property(
                &mut state,
                schema,
                tags.text,
                &[b"Gr\xc3", b"\xbc\xc3\x9f", b"e \xf0\x9f", b"\x8c\x8d"],
            );
            let row = commit(&mut state, schema, tags.entry);
            assert_eq!(row.0, 1);
            assert_eq!(row.1, vec![71, 114, 252, 223, 101, 32, 0x1f30d, 0]);
            assert_eq!(end(&mut state, schema, tags.root), XmlTableAction::None);
        }
    }

    #[test]
    fn missing_and_duplicate_fields_reuse_the_last_values() {
        let schema = XmlTableSchema::SenderNameList;
        let tags = tags(schema);
        let mut state = XmlTableState::default();
        start(&mut state, schema, tags.root);

        start(&mut state, schema, tags.entry);
        let empty = commit(&mut state, schema, tags.entry);
        assert_eq!(empty, (0, vec![0]));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"500"]);
        property(&mut state, schema, b"uiIndex", &[b"7"]);
        property(&mut state, schema, tags.text, &[b"first"]);
        property(&mut state, schema, tags.text, &[b"second"]);
        let duplicate = commit(&mut state, schema, tags.entry);
        assert_eq!(duplicate, (7, vec![115, 101, 99, 111, 110, 100, 0]));

        start(&mut state, schema, tags.entry);
        let inherited = commit(&mut state, schema, tags.entry);
        assert_eq!(inherited, duplicate);

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"8"]);
        let inherited_text = commit(&mut state, schema, tags.entry);
        assert_eq!(inherited_text, (8, duplicate.1));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, tags.text, &[b"third"]);
        let inherited_index = commit(&mut state, schema, tags.entry);
        assert_eq!(inherited_index, (8, vec![116, 104, 105, 114, 100, 0]));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[]);
        property(&mut state, schema, tags.text, &[]);
        let empty_fields = commit(&mut state, schema, tags.entry);
        assert_eq!(empty_fields, (0, vec![0]));
    }

    #[test]
    fn unknown_children_follow_the_reference_depth_rules() {
        let schema = XmlTableSchema::History;
        let tags = tags(schema);
        let mut state = XmlTableState::default();
        start(&mut state, schema, tags.root);
        start(&mut state, schema, tags.entry);

        start(&mut state, schema, b"UNKNOWN");
        property(&mut state, schema, b"uiIndex", &[b"401"]);
        property(&mut state, schema, tags.text, &[b"ignored"]);
        end(&mut state, schema, b"UNKNOWN");

        property(&mut state, schema, b"uiIndex", &[b"3"]);
        start(&mut state, schema, tags.text);
        data(&mut state, schema, b"before");
        start(&mut state, schema, b"UNKNOWN");
        data(&mut state, schema, b"discarded");
        end(&mut state, schema, b"UNKNOWN");
        data(&mut state, schema, b"after");
        assert_eq!(end(&mut state, schema, tags.text), XmlTableAction::None);

        let row = commit(&mut state, schema, tags.entry);
        assert_eq!(row, (3, vec![97, 102, 116, 101, 114, 0]));

        let mut wrong_schema = XmlTableState::default();
        for action in [
            event(
                &mut wrong_schema,
                schema,
                XmlTableEvent::Start(b"SENDER_LIST"),
            ),
            event(&mut wrong_schema, schema, XmlTableEvent::Start(b"NAME")),
            event(&mut wrong_schema, schema, XmlTableEvent::End(b"NAME")),
            event(
                &mut wrong_schema,
                schema,
                XmlTableEvent::End(b"SENDER_LIST"),
            ),
        ] {
            assert_eq!(action, XmlTableAction::None);
        }
    }

    #[test]
    fn byte_and_scalar_boundaries_retain_the_previous_valid_text() {
        let schema = XmlTableSchema::SenderNameList;
        let tags = tags(schema);
        let mut state = XmlTableState::default();
        start(&mut state, schema, tags.root);

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"10"]);
        let emoji_500 = "😀".repeat(125);
        assert_eq!(emoji_500.len(), 500);
        property(&mut state, schema, tags.text, &[emoji_500.as_bytes()]);
        let first = commit(&mut state, schema, tags.entry);
        assert_eq!(first.0, 10);
        assert_eq!(first.1.len(), 126);
        assert!(first.1[..125].iter().all(|unit| *unit == 0x1f600));
        assert_eq!(first.1[125], 0);

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"11"]);
        let mut truncated_valid = emoji_500.clone().into_bytes();
        truncated_valid.push(b'x');
        property(&mut state, schema, tags.text, &[&truncated_valid]);
        let second = commit(&mut state, schema, tags.entry);
        assert_eq!(second, (11, first.1.clone()));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"12"]);
        let mut split_scalar = vec![b'a'; 499];
        split_scalar.extend_from_slice("é".as_bytes());
        assert_eq!(
            property(&mut state, schema, tags.text, &[&split_scalar]),
            XmlTableAction::Rejected(XmlTableRejection::Text(NativeTextError::InvalidUtf8))
        );
        let third = commit(&mut state, schema, tags.entry);
        assert_eq!(third, (12, first.1.clone()));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"13"]);
        property(&mut state, schema, tags.text, &[&[b'z'; 127]]);
        let fourth = commit(&mut state, schema, tags.entry);
        assert_eq!(fourth.1, [vec![u32::from(b'z'); 127], vec![0]].concat());

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"14"]);
        assert_eq!(
            property(&mut state, schema, tags.text, &[&[b'q'; 128]]),
            XmlTableAction::Rejected(XmlTableRejection::TextTooLong)
        );
        let fifth = commit(&mut state, schema, tags.entry);
        assert_eq!(fifth, (14, fourth.1));
    }

    #[test]
    fn index_conversion_matches_linux_x86_64_atol_then_uint16() {
        let cases: &[(&[u8], u16)] = &[
            (b" \t\n\x0b\x0c\r+65537tail", 1),
            (b"-1", u16::MAX),
            (b"65536", 0),
            (b"invalid", 0),
            (b"+", 0),
            (b"+ 7", 0),
            (b"--1", 0),
            (b"9223372036854775807", u16::MAX),
            (b"9223372036854775808", u16::MAX),
            (b"999999999999999999999999999999", u16::MAX),
            (b"-9223372036854775808", 0),
            (b"-9223372036854775809", 0),
            (b"-999999999999999999999999999999", 0),
            (b"123\0ignored", 123),
        ];
        for (text, expected) in cases {
            assert_eq!(linux_u16_atol(text), *expected, "{text:?}");
        }
    }

    #[test]
    fn unsafe_table_indices_are_rejected_without_losing_following_rows() {
        let schema = XmlTableSchema::History;
        let tags = tags(schema);
        let mut state = XmlTableState::default();
        let mut table = vec![None; usize::from(XML_TABLE_ENTRY_COUNT)];
        start(&mut state, schema, tags.root);

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"500"]);
        property(&mut state, schema, tags.text, &[b"unsafe"]);
        assert_eq!(
            end(&mut state, schema, tags.entry),
            XmlTableAction::Rejected(XmlTableRejection::IndexOutOfRange(500))
        );
        assert!(table.iter().all(Option::is_none));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"499"]);
        let action = end(&mut state, schema, tags.entry);
        let (index, text) = committed_text(&state, action);
        table[usize::from(index)] = Some(text.clone());
        assert_eq!(table[499], Some(text));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"7"]);
        let action = end(&mut state, schema, tags.entry);
        let (index, text) = committed_text(&state, action);
        table[usize::from(index)] = Some(text.clone());
        assert_eq!(table[7], Some(text));

        assert_eq!(end(&mut state, schema, tags.root), XmlTableAction::None);
        let before_error = state.clone();
        assert_eq!(
            xml_table_event(&mut state, schema, XmlTableEvent::End(tags.root)),
            Err(XmlTableError::Transition(XmlTextError::DepthUnderflow))
        );
        assert_eq!(state, before_error);
        assert_eq!(table[7], Some(vec![117, 110, 115, 97, 102, 101, 0]));
        assert_eq!(table[499], table[7]);
    }

    #[test]
    fn transition_errors_are_atomic() {
        let schema = XmlTableSchema::SenderNameList;
        let mut state = XmlTableState {
            transition: XmlTextState {
                current_depth: u32::MAX,
                max_read_depth: u32::MAX,
                text_length: 9,
                ..XmlTextState::default()
            },
            bytes: [0x5a; XML_TABLE_BYTE_CAPACITY],
            index: 23,
            text: [0; XML_TABLE_TEXT_CAPACITY],
            text_units: 1,
        };
        let original = state.clone();
        assert_eq!(
            xml_table_event(&mut state, schema, XmlTableEvent::Start(b"SENDER_LIST")),
            Err(XmlTableError::Transition(XmlTextError::DepthOverflow))
        );
        assert_eq!(state, original);

        state.transition.text_length = XML_TABLE_BYTE_CAPACITY as u32 + 1;
        let invalid = state.clone();
        assert_eq!(
            xml_table_event(&mut state, schema, XmlTableEvent::Data(b"x")),
            Err(XmlTableError::InvalidState)
        );
        assert_eq!(state, invalid);
    }
}
