//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Story registry for `arc-gallery`.

pub mod elastic_slider;
pub mod p0_motion;
pub mod switch;
pub mod tabs;
pub mod toast_stack;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum StoryId {
    P0Motion,
    Switch,
    Tabs,
    ElasticSlider,
    ToastStack,
}

impl StoryId {
    pub const ALL: &'static [StoryId] = &[
        StoryId::P0Motion,
        StoryId::Switch,
        StoryId::Tabs,
        StoryId::ElasticSlider,
        StoryId::ToastStack,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::P0Motion => "story-p0-motion",
            Self::Switch => "story-switch",
            Self::Tabs => "story-tabs",
            Self::ElasticSlider => "story-elastic-slider",
            Self::ToastStack => "story-toast-stack",
        }
    }

    pub const fn stage(self) -> &'static str {
        match self {
            Self::P0Motion => "P0",
            Self::Switch => "P1",
            Self::Tabs => "P1",
            Self::ElasticSlider => "P1",
            Self::ToastStack => "P1",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::P0Motion => "Motion Primitives",
            Self::Switch => "Switch",
            Self::Tabs => "Tabs",
            Self::ElasticSlider => "Elastic slider",
            Self::ToastStack => "Toast stack",
        }
    }
}
