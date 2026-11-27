//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Story registry for `arc-gallery`.

pub mod p0_motion;
pub mod switch;
pub mod tabs;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum StoryId {
    P0Motion,
    Switch,
    Tabs,
}

impl StoryId {
    pub const ALL: &'static [StoryId] = &[StoryId::P0Motion, StoryId::Switch, StoryId::Tabs];

    pub const fn id(self) -> &'static str {
        match self {
            Self::P0Motion => "story-p0-motion",
            Self::Switch => "story-switch",
            Self::Tabs => "story-tabs",
        }
    }

    pub const fn stage(self) -> &'static str {
        match self {
            Self::P0Motion => "P0",
            Self::Switch => "P1",
            Self::Tabs => "P1",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::P0Motion => "Motion Primitives",
            Self::Switch => "Switch",
            Self::Tabs => "Tabs",
        }
    }
}
