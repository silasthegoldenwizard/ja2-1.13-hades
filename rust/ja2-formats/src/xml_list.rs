//! Positional JA2 mail and squad-name XML lists. The caller owns both vectors.
use crate::native_text::utf8_to_native_wide;
use crate::xml_table::linux_u16_atol;
use crate::xml_text::{
    xml_text_data, xml_text_end, xml_text_start, XmlTextAction, XmlTextState, XmlTextTag,
};

pub const BYTE_LIMIT: usize = 500;
pub const SUBJECT_LIMIT: usize = 128;
pub const SQUAD_LIMIT: usize = 30;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Schema {
    Mail,
    Translation,
    Squad,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event<'a> {
    Start(&'a [u8]),
    Data(&'a [u8]),
    End(&'a [u8]),
}

/// Successful text conversions include the trailing NUL. A split UTF-8
/// sequence leaves the previous message scratch buffer in effect.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Action {
    None,
    Sender(u8),
    Subject {
        row: usize,
        text: Vec<u32>,
    },
    Message {
        row: usize,
        replace: Option<u16>,
        text: Option<Vec<u32>>,
    },
    Squad(Vec<u32>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidEvent,
    InvalidState,
    MissingRow,
    MissingMessage,
    InvalidSquad,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub transition: XmlTextState,
    pub row: u16,
    pub message: u16,
    pub bytes: [u8; BYTE_LIMIT],
}

impl Default for State {
    fn default() -> Self {
        Self {
            transition: XmlTextState::default(),
            row: 0,
            message: 0,
            bytes: [0; BYTE_LIMIT],
        }
    }
}

fn tag(schema: Schema, name: &[u8], end: bool) -> XmlTextTag {
    use XmlTextTag::*;
    if schema == Schema::Squad {
        return match name {
            b"SQUAD_NAMES" => Root,
            b"SQUADNAME" => Entry,
            b"uiIndex" => Index,
            b"Squad" => Text,
            _ => Unknown,
        };
    }
    match name {
        b"EMAILS" => Root,
        b"EMAIL" => Entry,
        // The original end handler has no Index branch. The stage stays Property.
        b"Index" if !end => Index,
        b"Sender" | b"Subject" | b"Message" => Text,
        _ => Unknown,
    }
}

impl State {
    /// Apply a single Expat callback. The two counts describe the current
    /// mail vector and the message vector at this translation row. Rejection
    /// leaves all fields intact. Prior published rows belong to the caller.
    pub fn apply(
        &mut self,
        schema: Schema,
        event: Event<'_>,
        rows: usize,
        messages: usize,
    ) -> Result<Action, Error> {
        let t = self.transition;
        let old = t.text_length as usize;
        if t.max_read_depth > t.current_depth
            || old > BYTE_LIMIT
            || self.bytes[..old].contains(&0)
            || (schema != Schema::Translation && (self.row != 0 || self.message != 0))
        {
            return Err(Error::InvalidState);
        }
        let (Event::Data(input) | Event::Start(input) | Event::End(input)) = event;
        if input.is_empty() || input.contains(&0) {
            return Err(Error::InvalidEvent);
        }
        match event {
            Event::Start(name) => {
                self.transition = xml_text_start(t, tag(schema, name, false))
                    .map_err(|_| Error::InvalidState)?
                    .state;
            }
            Event::Data(bytes) => {
                let len = u32::try_from(bytes.len()).map_err(|_| Error::InvalidEvent)?;
                let result = xml_text_data(t, len, BYTE_LIMIT as u32);
                let n = result.append_length as usize;
                self.bytes[old..old + n].copy_from_slice(&bytes[..n]);
                self.transition = result.state;
            }
            Event::End(name) => {
                let result =
                    xml_text_end(t, tag(schema, name, true)).map_err(|_| Error::InvalidState)?;
                let action = match result.action {
                    XmlTextAction::Commit if schema == Schema::Translation => {
                        self.row = self.row.wrapping_add(1);
                        self.message = 0;
                        Action::None
                    }
                    XmlTextAction::Text => self.field(schema, name, rows, messages)?,
                    _ => Action::None,
                };
                self.transition = result.state;
                return Ok(action);
            }
        }
        Ok(Action::None)
    }

    fn field(
        &mut self,
        schema: Schema,
        name: &[u8],
        rows: usize,
        messages: usize,
    ) -> Result<Action, Error> {
        let bytes = &self.bytes[..self.transition.text_length as usize];
        if schema == Schema::Squad {
            let text = utf8_to_native_wide(bytes, true).map_err(|_| Error::InvalidSquad)?;
            if text.len() > SQUAD_LIMIT {
                return Err(Error::InvalidSquad);
            }
            return Ok(Action::Squad(text));
        }
        if name == b"Sender" {
            return Ok(if schema == Schema::Mail {
                Action::Sender(linux_u16_atol(bytes) as u8)
            } else {
                Action::None
            });
        }
        let row = if schema == Schema::Mail {
            rows.checked_sub(1).ok_or(Error::MissingRow)?
        } else {
            usize::from(self.row)
        };
        if row >= rows {
            return Err(Error::MissingRow);
        }
        let text = utf8_to_native_wide(bytes, true).ok();
        if name == b"Subject" {
            return Ok(match text {
                Some(text) if text.len() <= SUBJECT_LIMIT => Action::Subject { row, text },
                _ => Action::None,
            });
        }
        let replace = if schema == Schema::Translation {
            let index = self.message;
            if usize::from(index) >= messages {
                return Err(Error::MissingMessage);
            }
            self.message = index.wrapping_add(1);
            Some(index)
        } else {
            None
        };
        Ok(Action::Message { row, replace, text })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml_text::XmlTextStage;

    fn start(schema: Schema) -> State {
        let mut s = State::default();
        for name in if schema == Schema::Squad {
            [b"SQUAD_NAMES".as_slice(), b"SQUADNAME"]
        } else {
            [b"EMAILS".as_slice(), b"EMAIL"]
        } {
            assert_eq!(s.apply(schema, Event::Start(name), 0, 0), Ok(Action::None));
        }
        s
    }

    fn emit(s: &mut State, schema: Schema, name: &[u8], payload: &[u8]) -> Action {
        s.apply(schema, Event::Start(name), 0, 0).unwrap();
        for chunk in payload.chunks(7) {
            s.apply(schema, Event::Data(chunk), 0, 0).unwrap();
        }
        s.apply(schema, Event::End(name), 3, 5).unwrap()
    }

    #[test]
    fn sender_selects_last_row_and_index_stalls_remaining_fields() {
        let mut s = start(Schema::Mail);
        assert_eq!(
            emit(&mut s, Schema::Mail, b"Sender", b" -1?"),
            Action::Sender(255)
        );
        assert_eq!(
            emit(&mut s, Schema::Mail, b"Subject", b"x"),
            Action::Subject {
                row: 2,
                text: vec![120, 0]
            }
        );
        assert_eq!(emit(&mut s, Schema::Mail, b"Index", b"3"), Action::None);
        assert_eq!(s.transition.stage, XmlTextStage::Property);
        assert_eq!(emit(&mut s, Schema::Mail, b"Sender", b"2"), Action::None);
    }

    #[test]
    fn translation_only_changes_existing_positions() {
        let mut s = start(Schema::Translation);
        assert_eq!(
            emit(&mut s, Schema::Translation, b"Sender", b"7"),
            Action::None
        );
        assert_eq!(
            emit(&mut s, Schema::Translation, b"Message", b""),
            Action::Message {
                row: 0,
                replace: Some(0),
                text: Some(vec![0])
            }
        );
        s.apply(Schema::Translation, Event::Start(b"Message"), 1, 1)
            .unwrap();
        let before = s.clone();
        let event = Event::End(b"Message");
        assert_eq!(
            s.apply(Schema::Translation, event, 0, 1),
            Err(Error::MissingRow)
        );
        assert_eq!(
            s.apply(Schema::Translation, event, 1, 1),
            Err(Error::MissingMessage)
        );
        assert_eq!(s, before);
        s.message = u16::MAX;
        s.apply(Schema::Translation, event, 1, 65536).unwrap();
        assert_eq!(s.message, 0);
        s.row = u16::MAX;
        s.apply(Schema::Translation, Event::End(b"EMAIL"), 0, 0)
            .unwrap();
        assert_eq!((s.row, s.message), (0, 0));
    }

    #[test]
    fn byte_limit_has_distinct_subject_message_and_squad_outcomes() {
        let mut s = start(Schema::Mail);
        for n in 126..=129 {
            let action = emit(&mut s, Schema::Mail, b"Subject", &vec![b'x'; n]);
            assert_eq!(action == Action::None, n >= 128);
        }
        for n in 495..=501 {
            let mut input = vec![b'x'; n];
            input.extend_from_slice("🌍".as_bytes());
            let Action::Message { text, .. } = emit(&mut s, Schema::Mail, b"Message", &input)
            else {
                panic!()
            };
            assert_eq!(text.is_none(), (497..500).contains(&n));
        }
        let mut s = start(Schema::Squad);
        assert_eq!(
            emit(&mut s, Schema::Squad, b"uiIndex", b"65535"),
            Action::None
        );
        assert_eq!(
            emit(&mut s, Schema::Squad, b"Squad", "ü".as_bytes()),
            Action::Squad(vec![252, 0])
        );
        s.apply(Schema::Squad, Event::Start(b"Squad"), 0, 0)
            .unwrap();
        s.apply(Schema::Squad, Event::Data(&[b'x'; 30]), 0, 0)
            .unwrap();
        let before = s.clone();
        assert_eq!(
            s.apply(Schema::Squad, Event::End(b"Squad"), 0, 0),
            Err(Error::InvalidSquad)
        );
        assert_eq!(s, before);
    }

    #[test]
    fn invalid_events_and_states_do_not_mutate() {
        let mut s = start(Schema::Mail);
        s.apply(Schema::Mail, Event::Start(b"Message"), 0, 0)
            .unwrap();
        let before = s.clone();
        for event in [
            Event::Start(b""),
            Event::Data(b"bad\0"),
            Event::End(b"Message"),
        ] {
            assert!(s.apply(Schema::Mail, event, 0, 0).is_err());
            assert_eq!(s, before);
        }
        s.transition.text_length = 501;
        let before = s.clone();
        assert_eq!(
            s.apply(Schema::Mail, Event::Data(b"x"), 1, 0),
            Err(Error::InvalidState)
        );
        assert_eq!(s, before);
    }
}
