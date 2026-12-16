//! Briefing and shipping records. All vector and table storage belongs to the engine.
use crate::native_text::utf8_to_native_wide;
use crate::xml_table::linux_atol;
use crate::xml_text::{
    xml_text_data, xml_text_end, xml_text_start, XmlTextAction, XmlTextStage, XmlTextState,
    XmlTextTag,
};

pub const BYTE_LIMIT: usize = 500;
pub const BRIEFING_NAME: usize = 160;
pub const DESTINATION_NAME: usize = 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Schema {
    Briefing { capacity: usize, file_type: u32 },
    Shipping,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event<'a> {
    Start(&'a [u8]),
    Data(&'a [u8]),
    End(&'a [u8]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    None,
    Briefing { hidden: bool, next_mission: i32 },
    Destination,
    TranslateBriefing,
    TranslateDestination,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Invalid,
    Bounds,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Record {
    pub index: u32,
    pub name: [u32; BRIEFING_NAME],
    pub hidden: u8,
    pub pages: u32,
    pub images: i32,
    pub next_mission: i32,
    pub x: u32,
    pub y: u32,
    pub z: u8,
    pub grid: u32,
}

impl Default for Record {
    fn default() -> Self {
        Self {
            index: 0,
            name: [0; BRIEFING_NAME],
            hidden: 0,
            pages: 0,
            images: 0,
            next_mission: 0,
            x: 0,
            y: 0,
            z: 0,
            grid: 0,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub transition: XmlTextState,
    pub bytes: [u8; BYTE_LIMIT],
    pub record: Record,
}

impl Default for State {
    fn default() -> Self {
        Self {
            transition: XmlTextState::default(),
            bytes: [0; BYTE_LIMIT],
            record: Record::default(),
        }
    }
}

// Linux x86-64 uses the C23 form of strtoul here. Base zero recognizes
// 0b, 0x and octal. A negative in-range value wraps *after* parsing.
// Overflow saturates at ULONG_MAX for either sign.
fn unsigned(mut input: &[u8], auto: bool) -> u32 {
    while matches!(input.first(), Some(b' ' | b'\t'..=b'\r')) {
        input = &input[1..];
    }
    let negative = input.first() == Some(&b'-');
    if matches!(input.first(), Some(b'+' | b'-')) {
        input = &input[1..];
    }
    let radix = match (auto, input) {
        (true, [b'0', b'x' | b'X', tail @ ..]) => {
            input = tail;
            16
        }
        (true, [b'0', b'b' | b'B', tail @ ..]) => {
            input = tail;
            2
        }
        (true, [b'0', ..]) => 8,
        _ => 10,
    };
    let mut value = 0u64;
    for &byte in input {
        let Some(digit) = char::from(byte).to_digit(radix) else {
            break;
        };
        let Some(next) = value
            .checked_mul(u64::from(radix))
            .and_then(|v| v.checked_add(u64::from(digit)))
        else {
            return u32::MAX;
        };
        value = next;
    }
    if negative {
        value.wrapping_neg() as u32
    } else {
        value as u32
    }
}

fn tag(schema: Schema, name: &[u8]) -> XmlTextTag {
    use Schema::*;
    use XmlTextTag::*;
    match (schema, name) {
        (Briefing { .. }, b"BRIEFINGROOM") | (Shipping, b"DESTINATIONLIST") => Root,
        (Briefing { .. }, b"DATA") | (Shipping, b"DESTINATION") => Entry,
        (_, b"uiIndex") => Index,
        (
            Briefing { .. },
            b"Name" | b"Hidden" | b"MaxPages" | b"MaxImages" | b"ImagePositionX"
            | b"ImagePositionY" | b"NextMission",
        )
        | (Shipping, b"name" | b"ubMapX" | b"ubMapY" | b"ubMapZ" | b"sGridNo") => Text,
        _ => Unknown,
    }
}

impl Record {
    fn name_limit(schema: Schema) -> usize {
        if schema == Schema::Shipping {
            DESTINATION_NAME
        } else {
            BRIEFING_NAME
        }
    }

    pub fn name_length(&self, schema: Schema) -> Result<usize, Error> {
        let name = &self.name[..Self::name_limit(schema)];
        let n = name.iter().position(|&c| c == 0).ok_or(Error::Invalid)?;
        if name[..n].iter().any(|&v| char::from_u32(v).is_none()) {
            return Err(Error::Invalid);
        }
        Ok(n + 1)
    }

    fn set(&mut self, schema: Schema, name: &[u8], bytes: &[u8]) {
        match name {
            b"Name" | b"name" => {
                if let Ok(text) = utf8_to_native_wide(bytes, true) {
                    if text.len() <= Self::name_limit(schema) {
                        self.name[..text.len()].copy_from_slice(&text);
                    }
                }
            }
            b"uiIndex" if schema == Schema::Shipping => self.index = unsigned(bytes, false) & 255,
            b"uiIndex" => self.index = unsigned(bytes, true),
            b"Hidden" => self.hidden = linux_atol(bytes) as u8,
            b"MaxPages" => self.pages = unsigned(bytes, true),
            b"MaxImages" => self.images = linux_atol(bytes) as i32,
            b"NextMission" => self.next_mission = linux_atol(bytes) as i32,
            b"ImagePositionX" => self.x = unsigned(bytes, true),
            b"ImagePositionY" => self.y = unsigned(bytes, true),
            b"ubMapX" => self.x = unsigned(bytes, false) & 255,
            b"ubMapY" => self.y = unsigned(bytes, false) & 255,
            b"ubMapZ" => self.z = unsigned(bytes, false) as u8,
            b"sGridNo" => self.grid = linux_atol(bytes) as u32,
            _ => {}
        }
    }

    fn publish(&self, schema: Schema, localized: bool) -> Result<Action, Error> {
        match schema {
            Schema::Briefing {
                capacity,
                file_type,
            } => {
                if self.index as usize >= capacity {
                    return Err(Error::Bounds);
                }
                Ok(if localized {
                    Action::TranslateBriefing
                } else {
                    Action::Briefing {
                        hidden: self.hidden == 0,
                        next_mission: if file_type == 4 {
                            self.next_mission
                        } else {
                            -1
                        },
                    }
                })
            }
            Schema::Shipping => Ok(if localized {
                Action::TranslateDestination
            } else {
                Action::Destination
            }),
        }
    }
}

impl State {
    /// Apply one callback, with no partial state change on error. Shipping
    /// starts fresh on each accepted entry. Briefings retain omitted fields.
    pub fn apply(
        &mut self,
        schema: Schema,
        localized: bool,
        event: Event<'_>,
    ) -> Result<Action, Error> {
        let t = self.transition;
        let old = t.text_length as usize;
        if t.max_read_depth > t.current_depth
            || old > BYTE_LIMIT
            || self.bytes[..old].contains(&0)
            || (schema == Schema::Shipping
                && (self.record.index > 255 || self.record.x > 255 || self.record.y > 255))
        {
            return Err(Error::Invalid);
        }
        self.record.name_length(schema)?;
        let (Event::Data(input) | Event::Start(input) | Event::End(input)) = event;
        if input.is_empty() || input.contains(&0) {
            return Err(Error::Invalid);
        }
        match event {
            Event::Start(name) => {
                let kind = tag(schema, name);
                let next = xml_text_start(t, kind).map_err(|_| Error::Invalid)?;
                if schema == Schema::Shipping
                    && next.clear_text
                    && t.stage == XmlTextStage::List
                    && kind == XmlTextTag::Entry
                {
                    self.record = Record::default();
                }
                self.transition = next.state;
            }
            Event::Data(bytes) => {
                let count = u32::try_from(bytes.len()).map_err(|_| Error::Invalid)?;
                let result = xml_text_data(t, count, BYTE_LIMIT as u32);
                let n = result.append_length as usize;
                self.bytes[old..old + n].copy_from_slice(&bytes[..n]);
                self.transition = result.state;
            }
            Event::End(name) => {
                let next = xml_text_end(t, tag(schema, name)).map_err(|_| Error::Invalid)?;
                let action = match next.action {
                    XmlTextAction::Index | XmlTextAction::Text => {
                        self.record.set(schema, name, &self.bytes[..old]);
                        Action::None
                    }
                    XmlTextAction::Commit => self.record.publish(schema, localized)?,
                    _ => Action::None,
                };
                self.transition = next.state;
                return Ok(action);
            }
        }
        Ok(Action::None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: Schema = Schema::Briefing {
        capacity: 4,
        file_type: 4,
    };

    #[test]
    fn linux_bases_and_unsigned_saturation() {
        for (text, auto, decimal) in [
            ("010", 8, 10),
            ("09", 0, 9),
            ("0xFF!", 255, 0),
            ("+0X20", 32, 0),
            ("0b101", 5, 0),
            ("\r\t-0B11!", u32::MAX - 2, 0),
            ("--2", 0, 0),
            ("12tail", 12, 12),
            ("0x", 0, 0),
            ("-1", u32::MAX, u32::MAX),
            ("18446744073709551616", u32::MAX, u32::MAX),
            ("-18446744073709551615", 1, 1),
            ("-18446744073709551616", u32::MAX, u32::MAX),
        ] {
            assert_eq!(unsigned(text.as_bytes(), true), auto);
            assert_eq!(unsigned(text.as_bytes(), false), decimal);
        }
    }

    fn emit(s: &mut State, schema: Schema, name: &[u8], data: &[u8]) {
        s.apply(schema, false, Event::Start(name)).unwrap();
        for part in data.chunks(4) {
            s.apply(schema, false, Event::Data(part)).unwrap();
        }
        s.apply(schema, false, Event::End(name)).unwrap();
    }

    #[test]
    fn briefing_carry_and_late_capacity_validation() {
        let mut s = State::default();
        for tag in [b"BRIEFINGROOM".as_slice(), b"DATA"] {
            s.apply(BASE, false, Event::Start(tag)).unwrap();
        }
        emit(&mut s, BASE, b"uiIndex", b"0x3");
        emit(&mut s, BASE, b"Name", "Ä".as_bytes());
        emit(&mut s, BASE, b"Hidden", b"256");
        emit(&mut s, BASE, b"NextMission", b"-7");
        assert_eq!(
            s.apply(BASE, false, Event::End(b"DATA")),
            Ok(Action::Briefing {
                hidden: true,
                next_mission: -7
            })
        );
        s.apply(BASE, false, Event::Start(b"DATA")).unwrap();
        emit(&mut s, BASE, b"Name", &[b'x'; 160]);
        emit(&mut s, BASE, b"uiIndex", b"4");
        assert_eq!(&s.record.name[..2], &[196, 0]);
        assert_eq!(s.record.next_mission, -7);
        let before = s.clone();
        assert_eq!(s.apply(BASE, true, Event::End(b"DATA")), Err(Error::Bounds));
        assert_eq!(s, before);
        let larger = Schema::Briefing {
            capacity: 5,
            file_type: 0,
        };
        assert_eq!(
            s.apply(larger, false, Event::End(b"DATA")),
            Ok(Action::Briefing {
                hidden: true,
                next_mission: -1
            })
        );
    }

    #[test]
    fn shipping_clears_and_keeps_first_name_on_failed_conversion() {
        let mut s = State::default();
        let kind = Schema::Shipping;
        for tag in [b"DESTINATIONLIST".as_slice(), b"DESTINATION"] {
            s.apply(kind, false, Event::Start(tag)).unwrap();
        }
        emit(&mut s, kind, b"uiIndex", b"258");
        emit(&mut s, kind, b"ubMapZ", b"-1");
        emit(&mut s, kind, b"name", &[b'x'; 31]);
        emit(&mut s, kind, b"name", &[b'y'; 32]);
        assert_eq!(s.record.index, 2);
        assert_eq!(s.record.z, 255);
        assert_eq!(s.record.name[30], 120);
        assert_eq!(
            s.apply(kind, true, Event::End(b"DESTINATION")),
            Ok(Action::TranslateDestination)
        );
        s.apply(kind, true, Event::Start(b"DESTINATION")).unwrap();
        assert_eq!(s.record, Record::default());
    }

    #[test]
    fn foreign_state_rejected_before_updates() {
        for i in 0..5 {
            let mut s = State::default();
            match i {
                0 => s.record.name[0] = 0xd800,
                1 => s.record.name[..32].fill(42),
                2 => s.record.x = 256,
                3 => s.transition.text_length = 501,
                _ => s.transition.max_read_depth = 1,
            }
            let before = s.clone();
            assert_eq!(
                s.apply(Schema::Shipping, false, Event::Data(b"bad")),
                Err(Error::Invalid)
            );
            assert_eq!(s, before);
        }
    }
}
