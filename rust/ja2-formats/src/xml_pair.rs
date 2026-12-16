use crate::native_text::{utf8_to_native_wide, NativeTextError};
use crate::xml_table::linux_u16_atol;
use crate::xml_text::{
    xml_text_data, xml_text_end, xml_text_start, XmlTextAction, XmlTextError, XmlTextState,
    XmlTextTag,
};

pub const XML_PAIR_BYTE_CAPACITY: usize = 500;
pub const XML_PAIR_FIRST_CAPACITY: usize = 128;
pub const XML_PAIR_SECOND_CAPACITY: usize = 640;
pub const XML_PAIR_ENTRY_COUNT: u16 = 255;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlPairSchema {
    EmailMercAvailable,
    EmailMercLevelUp,
    Minerals,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlPairEvent<'a> {
    Start(&'a [u8]),
    Data(&'a [u8]),
    End(&'a [u8]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlPairRejection {
    Text(NativeTextError),
    TextTooLong,
    IndexOutOfRange(u16),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum XmlPairAction {
    #[default]
    None,
    Commit {
        index: u16,
        first_units: u16,
        second_units: u16,
    },
    Rejected(XmlPairRejection),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlPairError {
    Transition(XmlTextError),
    EventTooLong,
    InvalidState,
}

impl From<XmlTextError> for XmlPairError {
    fn from(error: XmlTextError) -> Self {
        Self::Transition(error)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlPairState {
    transition: XmlTextState,
    bytes: [u8; XML_PAIR_BYTE_CAPACITY],
    index: u16,
    first: [u32; XML_PAIR_FIRST_CAPACITY],
    first_units: u16,
    second: [u32; XML_PAIR_SECOND_CAPACITY],
    second_units: u16,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlPairParts {
    pub transition: XmlTextState,
    pub bytes: [u8; XML_PAIR_BYTE_CAPACITY],
    pub index: u16,
    pub first: [u32; XML_PAIR_FIRST_CAPACITY],
    pub first_units: u16,
    pub second: [u32; XML_PAIR_SECOND_CAPACITY],
    pub second_units: u16,
}

impl Default for XmlPairState {
    fn default() -> Self {
        Self {
            transition: XmlTextState::default(),
            bytes: [0; XML_PAIR_BYTE_CAPACITY],
            index: 0,
            first: [0; XML_PAIR_FIRST_CAPACITY],
            first_units: 0,
            second: [0; XML_PAIR_SECOND_CAPACITY],
            second_units: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PairField {
    First,
    Second,
}

impl XmlPairState {
    pub fn from_parts(parts: XmlPairParts) -> Result<Self, XmlPairError> {
        let state = Self {
            transition: parts.transition,
            bytes: parts.bytes,
            index: parts.index,
            first: parts.first,
            first_units: parts.first_units,
            second: parts.second,
            second_units: parts.second_units,
        };
        state.validate()?;
        Ok(state)
    }

    pub fn parts(&self) -> XmlPairParts {
        XmlPairParts {
            transition: self.transition,
            bytes: self.bytes,
            index: self.index,
            first: self.first,
            first_units: self.first_units,
            second: self.second,
            second_units: self.second_units,
        }
    }

    pub fn current_index(&self) -> u16 {
        self.index
    }

    pub fn current_first(&self) -> &[u32] {
        &self.first[..usize::from(self.first_units.max(1))]
    }

    pub fn current_second(&self) -> &[u32] {
        &self.second[..usize::from(self.second_units.max(1))]
    }

    fn validate_text(text: &[u32], units: u16) -> bool {
        let units = usize::from(units);
        units <= text.len()
            && (units != 0 || text[0] == 0)
            && (units == 0 || text[units - 1] == 0)
            && !text[..units.saturating_sub(1)]
                .iter()
                .any(|&unit| unit == 0 || char::from_u32(unit).is_none())
    }

    fn validate(&self) -> Result<(), XmlPairError> {
        if self.transition.max_read_depth > self.transition.current_depth
            || self.transition.text_length as usize > self.bytes.len()
            || !Self::validate_text(&self.first, self.first_units)
            || !Self::validate_text(&self.second, self.second_units)
        {
            return Err(XmlPairError::InvalidState);
        }
        Ok(())
    }

    fn validate_schema(&self, schema: XmlPairSchema) -> Result<(), XmlPairError> {
        if usize::from(self.first_units.max(1)) > field_capacity(schema, PairField::First)
            || usize::from(self.second_units.max(1)) > field_capacity(schema, PairField::Second)
        {
            return Err(XmlPairError::InvalidState);
        }
        Ok(())
    }

    fn field_bytes(&self) -> &[u8] {
        let bytes = &self.bytes[..self.transition.text_length as usize];
        &bytes[..bytes
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(bytes.len())]
    }

    fn set_text(&mut self, field: PairField, decoded: &[u32]) {
        match field {
            PairField::First => {
                self.first = [0; XML_PAIR_FIRST_CAPACITY];
                self.first[..decoded.len()].copy_from_slice(decoded);
                self.first_units = decoded.len() as u16;
            }
            PairField::Second => {
                self.second = [0; XML_PAIR_SECOND_CAPACITY];
                self.second[..decoded.len()].copy_from_slice(decoded);
                self.second_units = decoded.len() as u16;
            }
        }
    }

    fn commit(&self) -> XmlPairAction {
        if self.index >= XML_PAIR_ENTRY_COUNT {
            XmlPairAction::Rejected(XmlPairRejection::IndexOutOfRange(self.index))
        } else {
            XmlPairAction::Commit {
                index: self.index,
                first_units: self.first_units.max(1),
                second_units: self.second_units.max(1),
            }
        }
    }
}

fn tag(schema: XmlPairSchema, name: &[u8]) -> (XmlTextTag, Option<PairField>) {
    match (schema, name) {
        (XmlPairSchema::EmailMercAvailable, b"EMAIL_MERC_AVAILABLE")
        | (XmlPairSchema::EmailMercLevelUp, b"EMAIL_MERC_LEVEL_UP")
        | (XmlPairSchema::Minerals, b"MINERALS") => (XmlTextTag::Root, None),
        (XmlPairSchema::EmailMercAvailable | XmlPairSchema::EmailMercLevelUp, b"EMAIL")
        | (XmlPairSchema::Minerals, b"TYPE") => (XmlTextTag::Entry, None),
        (_, b"uiIndex") => (XmlTextTag::Index, None),
        (XmlPairSchema::EmailMercAvailable | XmlPairSchema::EmailMercLevelUp, b"Subject")
        | (XmlPairSchema::Minerals, b"sNameType") => (XmlTextTag::Text, Some(PairField::First)),
        (XmlPairSchema::EmailMercAvailable | XmlPairSchema::EmailMercLevelUp, b"Message")
        | (XmlPairSchema::Minerals, b"sMineral") => (XmlTextTag::Text, Some(PairField::Second)),
        _ => (XmlTextTag::Unknown, None),
    }
}

fn index(schema: XmlPairSchema, bytes: &[u8]) -> u16 {
    let value = linux_u16_atol(bytes);
    match schema {
        XmlPairSchema::EmailMercAvailable | XmlPairSchema::EmailMercLevelUp => {
            u16::from(value as u8)
        }
        XmlPairSchema::Minerals => value,
    }
}

fn field_capacity(schema: XmlPairSchema, field: PairField) -> usize {
    match (schema, field) {
        (XmlPairSchema::Minerals, _) => 50,
        (_, PairField::First) => 128,
        (_, PairField::Second) => 640,
    }
}

fn apply_event(
    state: &mut XmlPairState,
    schema: XmlPairSchema,
    event: XmlPairEvent<'_>,
) -> Result<XmlPairAction, XmlPairError> {
    state.validate()?;
    state.validate_schema(schema)?;
    match event {
        XmlPairEvent::Start(name) => {
            state.transition = xml_text_start(state.transition, tag(schema, name).0)?.state;
            Ok(XmlPairAction::None)
        }
        XmlPairEvent::Data(bytes) => {
            let length = u32::try_from(bytes.len()).map_err(|_| XmlPairError::EventTooLong)?;
            let offset = state.transition.text_length as usize;
            let result = xml_text_data(state.transition, length, XML_PAIR_BYTE_CAPACITY as u32);
            let append_length = result.append_length as usize;
            let end = offset
                .checked_add(append_length)
                .filter(|end| *end <= state.bytes.len())
                .ok_or(XmlPairError::InvalidState)?;
            state.bytes[offset..end].copy_from_slice(&bytes[..append_length]);
            state.transition = result.state;
            Ok(XmlPairAction::None)
        }
        XmlPairEvent::End(name) => {
            let (tag, field) = tag(schema, name);
            let result = xml_text_end(state.transition, tag)?;
            state.transition = result.state;
            match result.action {
                XmlTextAction::None => Ok(XmlPairAction::None),
                XmlTextAction::Commit => Ok(state.commit()),
                XmlTextAction::Index => {
                    state.index = index(schema, state.field_bytes());
                    Ok(XmlPairAction::None)
                }
                XmlTextAction::Text => {
                    let field = field.ok_or(XmlPairError::InvalidState)?;
                    match utf8_to_native_wide(state.field_bytes(), true) {
                        Ok(decoded) if decoded.len() <= field_capacity(schema, field) => {
                            state.set_text(field, &decoded);
                            Ok(XmlPairAction::None)
                        }
                        Ok(_) => Ok(XmlPairAction::Rejected(XmlPairRejection::TextTooLong)),
                        Err(error) => Ok(XmlPairAction::Rejected(XmlPairRejection::Text(error))),
                    }
                }
            }
        }
    }
}

pub fn xml_pair_event(
    state: &mut XmlPairState,
    schema: XmlPairSchema,
    event: XmlPairEvent<'_>,
) -> Result<XmlPairAction, XmlPairError> {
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
        first: &'static [u8],
        second: &'static [u8],
    }

    fn tags(schema: XmlPairSchema) -> Tags {
        match schema {
            XmlPairSchema::EmailMercAvailable => Tags {
                root: b"EMAIL_MERC_AVAILABLE",
                entry: b"EMAIL",
                first: b"Subject",
                second: b"Message",
            },
            XmlPairSchema::EmailMercLevelUp => Tags {
                root: b"EMAIL_MERC_LEVEL_UP",
                entry: b"EMAIL",
                first: b"Subject",
                second: b"Message",
            },
            XmlPairSchema::Minerals => Tags {
                root: b"MINERALS",
                entry: b"TYPE",
                first: b"sNameType",
                second: b"sMineral",
            },
        }
    }

    fn event(
        state: &mut XmlPairState,
        schema: XmlPairSchema,
        event: XmlPairEvent<'_>,
    ) -> XmlPairAction {
        xml_pair_event(state, schema, event).unwrap()
    }

    fn property(
        state: &mut XmlPairState,
        schema: XmlPairSchema,
        name: &[u8],
        chunks: &[&[u8]],
    ) -> XmlPairAction {
        assert_eq!(
            event(state, schema, XmlPairEvent::Start(name)),
            XmlPairAction::None
        );
        for chunk in chunks {
            assert_eq!(
                event(state, schema, XmlPairEvent::Data(chunk)),
                XmlPairAction::None
            );
        }
        event(state, schema, XmlPairEvent::End(name))
    }

    fn start(state: &mut XmlPairState, schema: XmlPairSchema, name: &[u8]) {
        assert_eq!(
            event(state, schema, XmlPairEvent::Start(name)),
            XmlPairAction::None
        );
    }

    fn commit(state: &mut XmlPairState, schema: XmlPairSchema, entry: &[u8]) -> XmlPairAction {
        event(state, schema, XmlPairEvent::End(entry))
    }

    #[test]
    fn all_schemas_process_chunked_pairs_and_narrow_indices() {
        for schema in [
            XmlPairSchema::EmailMercAvailable,
            XmlPairSchema::EmailMercLevelUp,
            XmlPairSchema::Minerals,
        ] {
            let tags = tags(schema);
            let mut state = XmlPairState::default();
            start(&mut state, schema, tags.root);
            start(&mut state, schema, tags.entry);
            property(&mut state, schema, b"uiIndex", &[b" ", b"+65537tail"]);
            property(
                &mut state,
                schema,
                tags.first,
                &[b"Gr\xc3", b"\xbc\xc3\x9fe"],
            );
            property(
                &mut state,
                schema,
                tags.second,
                &[b"Erz ", b"\xf0\x9f", b"\x8c\x8d"],
            );
            assert_eq!(
                commit(&mut state, schema, tags.entry),
                XmlPairAction::Commit {
                    index: 1,
                    first_units: 6,
                    second_units: 6,
                }
            );
            assert_eq!(state.current_first(), &[71, 114, 252, 223, 101, 0]);
            assert_eq!(state.current_second(), &[69, 114, 122, 32, 0x1f30d, 0]);
        }
    }

    #[test]
    fn missing_duplicate_and_empty_fields_are_independent() {
        let schema = XmlPairSchema::EmailMercAvailable;
        let tags = tags(schema);
        let mut state = XmlPairState::default();
        start(&mut state, schema, tags.root);

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"2"]);
        property(&mut state, schema, tags.first, &[b"first"]);
        property(&mut state, schema, tags.first, &[b"subject"]);
        property(&mut state, schema, tags.second, &[b"message"]);
        assert!(matches!(
            commit(&mut state, schema, tags.entry),
            XmlPairAction::Commit { index: 2, .. }
        ));

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"3"]);
        property(&mut state, schema, tags.first, &[]);
        assert_eq!(
            commit(&mut state, schema, tags.entry),
            XmlPairAction::Commit {
                index: 3,
                first_units: 1,
                second_units: 8,
            }
        );
        assert_eq!(state.current_first(), &[0]);
        assert_eq!(
            state.current_second(),
            &[109, 101, 115, 115, 97, 103, 101, 0]
        );

        start(&mut state, schema, tags.entry);
        property(&mut state, schema, tags.second, &[]);
        assert_eq!(
            commit(&mut state, schema, tags.entry),
            XmlPairAction::Commit {
                index: 3,
                first_units: 1,
                second_units: 1,
            }
        );
    }

    #[test]
    fn unknown_children_clear_only_the_active_field_buffer() {
        let schema = XmlPairSchema::Minerals;
        let tags = tags(schema);
        let mut state = XmlPairState::default();
        start(&mut state, schema, tags.root);
        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"4"]);

        start(&mut state, schema, tags.first);
        event(&mut state, schema, XmlPairEvent::Data(b"before"));
        start(&mut state, schema, b"UNKNOWN");
        event(&mut state, schema, XmlPairEvent::Data(b"discarded"));
        event(&mut state, schema, XmlPairEvent::End(b"UNKNOWN"));
        event(&mut state, schema, XmlPairEvent::Data(b"after"));
        event(&mut state, schema, XmlPairEvent::End(tags.first));
        property(&mut state, schema, tags.second, &[b"kept"]);

        assert!(matches!(
            commit(&mut state, schema, tags.entry),
            XmlPairAction::Commit { index: 4, .. }
        ));
        assert_eq!(state.current_first(), &[97, 102, 116, 101, 114, 0]);
        assert_eq!(state.current_second(), &[107, 101, 112, 116, 0]);
    }

    #[test]
    fn field_failures_retain_each_previous_value() {
        let schema = XmlPairSchema::Minerals;
        let tags = tags(schema);
        let mut state = XmlPairState::default();
        start(&mut state, schema, tags.root);
        start(&mut state, schema, tags.entry);
        property(&mut state, schema, tags.first, &[b"old first"]);
        property(&mut state, schema, tags.second, &[b"old second"]);
        commit(&mut state, schema, tags.entry);
        let first = state.current_first().to_vec();
        let second = state.current_second().to_vec();

        start(&mut state, schema, tags.entry);
        assert_eq!(
            property(&mut state, schema, tags.first, &[&[b'a'; 50]]),
            XmlPairAction::Rejected(XmlPairRejection::TextTooLong)
        );
        assert_eq!(
            property(&mut state, schema, tags.second, &[b"\xff"]),
            XmlPairAction::Rejected(XmlPairRejection::Text(NativeTextError::InvalidUtf8))
        );
        assert!(matches!(
            commit(&mut state, schema, tags.entry),
            XmlPairAction::Commit { .. }
        ));
        assert_eq!(state.current_first(), first);
        assert_eq!(state.current_second(), second);
    }

    #[test]
    fn byte_limit_and_field_capacity_match_the_reference() {
        let schema = XmlPairSchema::EmailMercAvailable;
        let tags = tags(schema);
        let mut state = XmlPairState::default();
        start(&mut state, schema, tags.root);
        start(&mut state, schema, tags.entry);
        property(&mut state, schema, tags.first, &[&[b's'; 127]]);
        let first = state.current_first().to_vec();
        assert_eq!(first.len(), 128);
        assert_eq!(
            property(&mut state, schema, tags.first, &[&[b'x'; 128]]),
            XmlPairAction::Rejected(XmlPairRejection::TextTooLong)
        );
        assert_eq!(state.current_first(), first);

        let five_hundred = "😀".repeat(125);
        property(&mut state, schema, tags.second, &[five_hundred.as_bytes()]);
        let second = state.current_second().to_vec();
        assert_eq!(second.len(), 126);
        let mut split = vec![b'a'; 499];
        split.extend_from_slice("é".as_bytes());
        assert_eq!(
            property(&mut state, schema, tags.second, &[&split]),
            XmlPairAction::Rejected(XmlPairRejection::Text(NativeTextError::InvalidUtf8))
        );
        assert_eq!(state.current_second(), second);
    }

    #[test]
    fn narrowed_index_is_checked_only_when_the_row_commits() {
        for schema in [
            XmlPairSchema::EmailMercAvailable,
            XmlPairSchema::EmailMercLevelUp,
        ] {
            let tags = tags(schema);
            let mut state = XmlPairState::default();
            start(&mut state, schema, tags.root);
            start(&mut state, schema, tags.entry);
            property(&mut state, schema, b"uiIndex", &[b"256"]);
            assert_eq!(
                commit(&mut state, schema, tags.entry),
                XmlPairAction::Commit {
                    index: 0,
                    first_units: 1,
                    second_units: 1,
                }
            );
        }

        let schema = XmlPairSchema::Minerals;
        let tags = tags(schema);
        let mut state = XmlPairState::default();
        start(&mut state, schema, tags.root);
        start(&mut state, schema, tags.entry);
        property(&mut state, schema, b"uiIndex", &[b"256"]);
        assert_eq!(
            commit(&mut state, schema, tags.entry),
            XmlPairAction::Rejected(XmlPairRejection::IndexOutOfRange(256))
        );
        assert_eq!(
            state.parts().transition.stage,
            crate::xml_text::XmlTextStage::List
        );
    }

    #[test]
    fn transition_errors_do_not_modify_the_state() {
        let mut state = XmlPairState::default();
        assert_eq!(
            xml_pair_event(
                &mut state,
                XmlPairSchema::Minerals,
                XmlPairEvent::End(b"MINERALS")
            ),
            Err(XmlPairError::Transition(XmlTextError::DepthUnderflow))
        );
        assert_eq!(state, XmlPairState::default());
    }

    #[test]
    fn mineral_schema_rejects_both_oversized_retained_fields_before_every_event() {
        let schema = XmlPairSchema::Minerals;
        let mut open_row = XmlPairState::default();
        start(&mut open_row, schema, b"MINERALS");
        start(&mut open_row, schema, b"TYPE");
        for field in [PairField::First, PairField::Second] {
            let mut parts = open_row.parts();
            let (text, units) = match field {
                PairField::First => (&mut parts.first[..], &mut parts.first_units),
                PairField::Second => (&mut parts.second[..], &mut parts.second_units),
            };
            text[..50].fill(u32::from(b'x'));
            text[50] = 0;
            *units = 51;
            let oversized = XmlPairState::from_parts(parts).unwrap();

            for event in [
                XmlPairEvent::Start(b"MINERALS"),
                XmlPairEvent::Start(b"TYPE"),
                XmlPairEvent::Data(b"x"),
                XmlPairEvent::End(b"TYPE"),
            ] {
                let mut state = oversized.clone();
                assert_eq!(
                    xml_pair_event(&mut state, XmlPairSchema::Minerals, event),
                    Err(XmlPairError::InvalidState)
                );
                assert_eq!(state, oversized);
            }
        }
    }
}
