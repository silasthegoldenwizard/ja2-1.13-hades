//! Button creation flags and display properties. Text storage stays with the caller.

use super::pictures::{GENERIC, HOT_SPOT};
use super::{ALLOW_DISABLED_CALLBACK, CHECKBOX, DIRTY, IGNORE_CLICKS, NEWTOGGLE, NO_TOGGLE};

const ALLOWED: u32 = NO_TOGGLE | ALLOW_DISABLED_CALLBACK | CHECKBOX | NEWTOGGLE | IGNORE_CLICKS;
const COLOR_TEXT: u32 = 65536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub flags: u32,
    pub font: u16,
    pub up: (i16, i16),
    pub down: (i16, i16),
    pub hover: (i16, i16),
    pub width: i16,
    pub align: i8,
    pub offset: (i8, i8),
    pub sub_offset: (i8, i8),
    pub shift: u8,
    pub multi: u8,
    pub disabled: i8,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            flags: 0,
            font: 0,
            up: (0, -1),
            down: (-1, -1),
            hover: (-1, -1),
            width: -1,
            align: 0,
            offset: (-1, -1),
            sub_offset: (0, 0),
            shift: 1,
            multi: 0,
            disabled: 1,
        }
    }
}

pub struct IconText {
    pub down: (i16, i16),
    pub align: i8,
}

pub enum Edit {
    Install,
    TextChanged,
    RemoveText,
    Disabled(i8),
    Width(i16),
    Font(u32),
    Multi(u8),
    Up(i16, i16),
    Down(i16, i16),
    Hover(i16, i16),
    Align(i8),
    Offset(i8, i8, u8),
    SubOffset(i8, i8, u8),
    RegisterText {
        font: u32,
        up: (i16, i16),
        icon: Option<IconText>,
    },
}

impl Style {
    pub fn apply(mut self, edit: Edit) -> Self {
        match edit {
            Edit::Install => {
                return Self {
                    flags: self.flags,
                    ..Self::default()
                };
            }
            Edit::TextChanged => {}
            Edit::RemoveText => {
                self = Self {
                    flags: self.flags,
                    multi: self.multi,
                    disabled: self.disabled,
                    ..Self::default()
                };
            }
            Edit::Disabled(value) if (0..=3).contains(&value) => self.disabled = value,
            Edit::Width(value) if value == -1 || value > 0 => self.width = value,
            Edit::Font(value) => {
                let Ok(font) = u16::try_from(value) else {
                    return self;
                };
                self.font = font;
            }
            Edit::Multi(value) => self.multi = value,
            Edit::Up(fore, shadow) => self.up = (fore, shadow),
            Edit::Down(fore, shadow) => self.down = (fore, shadow),
            Edit::Hover(fore, shadow) => self.hover = (fore, shadow),
            Edit::Align(value) => self.align = if (-1..=1).contains(&value) { value } else { 0 },
            Edit::Offset(x, y, shift) => {
                self.offset = (x, y);
                self.shift = shift;
            }
            Edit::SubOffset(x, y, shift) => {
                self.sub_offset = (x, y);
                self.shift = shift;
            }
            Edit::RegisterText { font, up, icon } => {
                let Ok(font) = u16::try_from(font) else {
                    return self;
                };
                self.font = font;
                self.up = up;
                if let Some(icon) = icon {
                    self.down = icon.down;
                    self.align = icon.align;
                }
                return self;
            }
            Edit::Disabled(_) | Edit::Width(_) => return self,
        }
        self.flags |= DIRTY;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateKind {
    Text,
    Quick,
    IconAndText,
    HotSpot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatePlan {
    pub image: u32,
    pub flags: u32,
    pub width: u16,
    pub height: u16,
}

pub fn plan_create(
    kind: CreateKind,
    image: u32,
    flags: u32,
    font: u32,
    width: i16,
    height: i16,
) -> Option<CreatePlan> {
    let (image, flags, width, height) = match kind {
        CreateKind::Text if flags & !ALLOWED == 0 && u16::try_from(font).is_ok() => {
            let image = match image {
                u32::MAX => 0,
                0..=39 => image,
                _ => return None,
            };
            (
                image,
                flags | GENERIC,
                width.max(4) as u16,
                height.max(3) as u16,
            )
        }
        CreateKind::Quick if flags & !ALLOWED == 0 => (image, flags, 0, 0),
        CreateKind::IconAndText
            if image <= i32::MAX as u32
                && flags & !(ALLOWED | COLOR_TEXT) == 0
                && u16::try_from(font).is_ok() =>
        {
            (image, flags, 0, 0)
        }
        CreateKind::HotSpot => (
            u32::MAX,
            HOT_SPOT,
            u16::try_from(width).ok()?,
            u16::try_from(height).ok()?,
        ),
        _ => return None,
    };
    Some(CreatePlan {
        image,
        flags,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_flag_is_filtered_by_constructor_kind() {
        for bit in 0..32 {
            let raw = 1u32 << bit;
            for kind in [CreateKind::Text, CreateKind::Quick, CreateKind::IconAndText] {
                let plan = plan_create(kind, 0, raw, 0, 7, 9);
                let allowed = matches!(bit, 2 | 9 | 12 | 13 | 15)
                    || (kind == CreateKind::IconAndText && bit == 16);
                assert_eq!(plan.is_some(), allowed, "{kind:?} bit {bit}");
            }
        }
    }

    #[test]
    fn text_plan_normalizes_sentinel_and_minimum_dimensions() {
        assert_eq!(
            plan_create(CreateKind::Text, u32::MAX, 0, 0, i16::MIN, 2),
            Some(CreatePlan {
                image: 0,
                flags: GENERIC,
                width: 4,
                height: 3,
            })
        );
        assert_eq!(plan_create(CreateKind::Text, 40, 0, 0, 4, 3), None);
    }
}
