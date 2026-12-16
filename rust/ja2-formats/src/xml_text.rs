#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum XmlTextStage {
    #[default]
    None,
    List,
    Entry,
    Property,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlTextTag {
    Unknown,
    Root,
    Entry,
    Index,
    Text,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum XmlTextAction {
    #[default]
    None,
    Commit,
    Index,
    Text,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct XmlTextState {
    pub stage: XmlTextStage,
    pub current_depth: u32,
    pub max_read_depth: u32,
    pub text_length: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlTextError {
    DepthOverflow,
    DepthUnderflow,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct XmlTextStart {
    pub state: XmlTextState,
    pub clear_text: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct XmlTextData {
    pub state: XmlTextState,
    pub append_length: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct XmlTextEnd {
    pub state: XmlTextState,
    pub action: XmlTextAction,
}

pub fn xml_text_start(
    mut state: XmlTextState,
    tag: XmlTextTag,
) -> Result<XmlTextStart, XmlTextError> {
    let readable = state.current_depth <= state.max_read_depth;
    if readable {
        let next_stage = match (state.stage, tag) {
            (XmlTextStage::None, XmlTextTag::Root) => Some(XmlTextStage::List),
            (XmlTextStage::List, XmlTextTag::Entry) => Some(XmlTextStage::Entry),
            (XmlTextStage::Entry, XmlTextTag::Index | XmlTextTag::Text) => {
                Some(XmlTextStage::Property)
            }
            _ => None,
        };
        if let Some(stage) = next_stage {
            state.stage = stage;
            state.max_read_depth = state
                .max_read_depth
                .checked_add(1)
                .ok_or(XmlTextError::DepthOverflow)?;
        }
        // P710 discards earlier text when any child starts at the active depth.
        state.text_length = 0;
    }
    state.current_depth = state
        .current_depth
        .checked_add(1)
        .ok_or(XmlTextError::DepthOverflow)?;
    Ok(XmlTextStart {
        state,
        clear_text: readable,
    })
}

pub fn xml_text_data(mut state: XmlTextState, length: u32, capacity: u32) -> XmlTextData {
    let append_length =
        if state.current_depth <= state.max_read_depth && state.text_length < capacity {
            length.min(capacity - state.text_length)
        } else {
            0
        };
    state.text_length += append_length;
    XmlTextData {
        state,
        append_length,
    }
}

pub fn xml_text_end(mut state: XmlTextState, tag: XmlTextTag) -> Result<XmlTextEnd, XmlTextError> {
    if state.current_depth == 0 {
        return Err(XmlTextError::DepthUnderflow);
    }
    let mut action = XmlTextAction::None;
    if state.current_depth <= state.max_read_depth {
        match tag {
            XmlTextTag::Root => state.stage = XmlTextStage::None,
            XmlTextTag::Entry => {
                state.stage = XmlTextStage::List;
                action = XmlTextAction::Commit;
            }
            XmlTextTag::Index => {
                state.stage = XmlTextStage::Entry;
                action = XmlTextAction::Index;
            }
            XmlTextTag::Text => {
                state.stage = XmlTextStage::Entry;
                action = XmlTextAction::Text;
            }
            XmlTextTag::Unknown => {}
        }
        state.max_read_depth = state
            .max_read_depth
            .checked_sub(1)
            .ok_or(XmlTextError::DepthUnderflow)?;
    }
    state.current_depth -= 1;
    Ok(XmlTextEnd { state, action })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(state: XmlTextState, tag: XmlTextTag) -> XmlTextStart {
        xml_text_start(state, tag).unwrap()
    }

    fn end(state: XmlTextState, tag: XmlTextTag) -> XmlTextEnd {
        xml_text_end(state, tag).unwrap()
    }

    #[test]
    fn recognized_path_emits_index_text_and_commit_actions() {
        let root = start(XmlTextState::default(), XmlTextTag::Root);
        assert!(root.clear_text);
        let entry = start(root.state, XmlTextTag::Entry);
        let index = start(entry.state, XmlTextTag::Index);
        let data = xml_text_data(index.state, 3, 500);
        assert_eq!(data.append_length, 3);
        let index_end = end(data.state, XmlTextTag::Index);
        assert_eq!(index_end.action, XmlTextAction::Index);
        let text = start(index_end.state, XmlTextTag::Text);
        let text_end = end(xml_text_data(text.state, 4, 500).state, XmlTextTag::Text);
        assert_eq!(text_end.action, XmlTextAction::Text);
        let entry_end = end(text_end.state, XmlTextTag::Entry);
        assert_eq!(entry_end.action, XmlTextAction::Commit);
        let root_end = end(entry_end.state, XmlTextTag::Root);
        assert_eq!(root_end.state.stage, XmlTextStage::None);
        assert_eq!(root_end.state.current_depth, 0);
        assert_eq!(root_end.state.max_read_depth, 0);
        assert_eq!(root_end.state.text_length, 4);
    }

    #[test]
    fn unknown_child_is_skipped_and_clears_earlier_property_text() {
        let root = start(XmlTextState::default(), XmlTextTag::Root);
        let entry = start(root.state, XmlTextTag::Entry);
        let text = start(entry.state, XmlTextTag::Text);
        let before = xml_text_data(text.state, 6, 500);
        let unknown = start(before.state, XmlTextTag::Unknown);
        assert!(unknown.clear_text);
        assert_eq!(unknown.state.text_length, 0);
        let skipped = xml_text_data(unknown.state, 7, 500);
        assert_eq!(skipped.append_length, 0);
        let unknown_end = end(skipped.state, XmlTextTag::Unknown);
        let after = xml_text_data(unknown_end.state, 5, 500);
        assert_eq!(after.append_length, 5);
    }

    #[test]
    fn text_chunks_stop_exactly_at_the_legacy_capacity() {
        let state = XmlTextState {
            current_depth: 1,
            max_read_depth: 1,
            ..XmlTextState::default()
        };
        let first = xml_text_data(state, 499, 500);
        assert_eq!(first.append_length, 499);
        let second = xml_text_data(first.state, 1, 500);
        assert_eq!(second.append_length, 1);
        let third = xml_text_data(second.state, 1, 500);
        assert_eq!(third.append_length, 0);
        assert_eq!(third.state.text_length, 500);
    }

    #[test]
    fn depth_arithmetic_is_checked() {
        let overflow = XmlTextState {
            current_depth: u32::MAX,
            max_read_depth: u32::MAX,
            ..XmlTextState::default()
        };
        assert_eq!(
            xml_text_start(overflow, XmlTextTag::Unknown),
            Err(XmlTextError::DepthOverflow)
        );
        assert_eq!(
            xml_text_end(XmlTextState::default(), XmlTextTag::Unknown),
            Err(XmlTextError::DepthUnderflow)
        );
    }
}
