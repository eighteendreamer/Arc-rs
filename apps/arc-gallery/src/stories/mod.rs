//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Story registry for `arc-gallery`.

pub mod p0_motion;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum StoryId {
    P0Motion,
}

impl StoryId {
    pub const ALL: &'static [StoryId] = &[StoryId::P0Motion];

    pub const fn id(self) -> &'static str {
        match self {
            Self::P0Motion => "story-p0-motion",
        }
    }

    pub const fn stage(self) -> &'static str {
        match self {
            Self::P0Motion => "P0",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::P0Motion => "Motion Primitives",
        }
    }
}
