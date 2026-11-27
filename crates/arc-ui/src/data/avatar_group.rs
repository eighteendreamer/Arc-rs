//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Reference: `Arc源码/arc-library/registry/components/avatar-group/avatar-group.tsx` & `.module.css`
//!
//! P2 Component #23: `avatar-group`
//!
//! - Composes [`Avatar`] with `-6px` overlap and `2px surface` separation rings.
//! - Hovering an avatar floats a pill tooltip above it without shifting any neighbor.
//! - Overflow chip (`+N`) tracks growth/shrink direction and animates count updates smoothly.

use std::time::Duration;

use arc_motion::{BlurFallback, arc_transition, is_reduced_motion};
use arc_tokens::{ActiveArcTheme as _, Radii, Typography};
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    base::StyledExt as _, div, prelude::*, px,
};

use super::avatar::{Avatar, AvatarSize, AvatarStatus};

/// One member rendered inside an [`AvatarGroup`].
#[derive(Clone)]
pub struct AvatarGroupMember {
    pub name: SharedString,
    pub src: Option<SharedString>,
    pub status: Option<AvatarStatus>,
}

impl AvatarGroupMember {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            src: None,
            status: None,
        }
    }

    pub fn src(mut self, src: impl Into<SharedString>) -> Self {
        self.src = Some(src.into());
        self
    }

    pub fn status(mut self, status: AvatarStatus) -> Self {
        self.status = Some(status);
        self
    }
}

#[derive(Clone, Default)]
struct AvatarGroupInternal {
    hovered_idx: Option<usize>,
    last_overflow: usize,
    overflow_direction: f32,
    overflow_gen: u64,
}

/// Arc `AvatarGroup` — overlapping team avatar stack with hover nameplates and animated `+N` overflow.
#[derive(IntoElement)]
pub struct AvatarGroup {
    id: ElementId,
    members: Vec<AvatarGroupMember>,
    max: usize,
    size: AvatarSize,
    label: SharedString,
}

impl AvatarGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            members: Vec::new(),
            max: 4,
            size: AvatarSize::Md,
            label: "Team members".into(),
        }
    }

    pub fn member(mut self, member: AvatarGroupMember) -> Self {
        self.members.push(member);
        self
    }

    pub fn members(mut self, members: impl IntoIterator<Item = AvatarGroupMember>) -> Self {
        self.members.extend(members);
        self
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = match size {
            AvatarSize::Xl => AvatarSize::Lg,
            other => other,
        };
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.arc_theme().clone();
        let colors = theme.colors;
        let motion = theme.motion;
        let reduced = is_reduced_motion(cx);

        let visible_count = self.members.len().min(self.max);
        let overflow = self.members.len().saturating_sub(visible_count);

        let state_id =
            ElementId::NamedChild(self.id.clone().into(), "__arc-avatar-group-state".into());
        let internal = window.use_keyed_state(state_id, cx, |_, _| AvatarGroupInternal {
            hovered_idx: None,
            last_overflow: overflow,
            overflow_direction: 1.0,
            overflow_gen: 0,
        });

        if internal.read(cx).last_overflow != overflow {
            internal.update(cx, |s, _| {
                s.overflow_direction = if overflow < s.last_overflow {
                    -1.0
                } else {
                    1.0
                };
                s.last_overflow = overflow;
                s.overflow_gen = s.overflow_gen.wrapping_add(1);
            });
        }
        let snap = internal.read(cx).clone();

        let dim = self.size.px_size();
        let overflow_font = match self.size {
            AvatarSize::Sm => px(10.0),
            AvatarSize::Md => Typography::TEXT_XS,
            AvatarSize::Lg | AvatarSize::Xl => Typography::TEXT_SM,
        };

        let mut row = div()
            .id(self.id.clone())
            .h(px(dim))
            .pl(px(6.0))
            .flex()
            .flex_row()
            .items_center();

        for (idx, member) in self.members.into_iter().take(visible_count).enumerate() {
            let hovered = snap.hovered_idx == Some(idx);
            let tip_p = arc_transition(
                (self.id.clone(), format!("tip-{idx}")),
                if hovered { 1.0 } else { 0.0 },
                if reduced {
                    Duration::ZERO
                } else {
                    motion.duration.fast
                },
                motion.ease.standard,
                window,
                cx,
            );
            let int_hover = internal.clone();
            let member_name = member.name.clone();

            let slot = div()
                .id(ElementId::NamedChild(
                    self.id.clone().into(),
                    SharedString::from(format!("slot-{idx}")),
                ))
                .relative()
                .flex_none()
                .h(px(dim))
                .ml(px(-6.0))
                .flex()
                .items_center()
                .on_hover(move |is_in, window, cx| {
                    int_hover.update(cx, |s, _| {
                        if *is_in {
                            s.hovered_idx = Some(idx);
                        } else if s.hovered_idx == Some(idx) {
                            s.hovered_idx = None;
                        }
                    });
                    window.refresh();
                })
                .child(
                    Avatar::new(
                        ElementId::NamedChild(
                            self.id.clone().into(),
                            SharedString::from(format!("av-{idx}")),
                        ),
                        member.name,
                    )
                    .src_opt(member.src)
                    .status_opt(member.status)
                    .size(self.size)
                    .ring_border(true),
                )
                .when(hovered || tip_p > 0.02, |this| {
                    let y_lift = if reduced { 0.0 } else { (1.0 - tip_p) * 3.0 };
                    this.child(
                        div()
                            .absolute()
                            .bottom(px(dim + 8.0 - y_lift))
                            .left_0()
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(Radii::PILL)
                            .bg(colors.foreground)
                            .text_color(colors.background)
                            .text_size(Typography::TEXT_XS)
                            .font_medium()
                            .opacity(tip_p.clamp(0.0, 1.0))
                            .whitespace_nowrap()
                            .child(member_name),
                    )
                });

            row = row.child(slot);
        }

        if overflow > 0 {
            let count_p = if snap.overflow_gen == 0 || reduced {
                1.0
            } else {
                arc_transition(
                    (self.id.clone(), format!("ov-{}", snap.overflow_gen)),
                    1.0,
                    motion.duration.standard,
                    motion.ease.enter,
                    window,
                    cx,
                )
            };
            let blur = BlurFallback::evaluate(motion.blur.subtle * (1.0 - count_p), reduced);
            let y_shift = if reduced {
                0.0
            } else {
                (1.0 - count_p) * 5.0 * snap.overflow_direction
            };

            row = row.child(
                div()
                    .relative()
                    .flex_none()
                    .ml(px(-6.0))
                    .w(px(dim))
                    .h(px(dim))
                    .rounded(Radii::PILL)
                    .border_2()
                    .border_color(colors.surface)
                    .bg(colors.surface_muted)
                    .overflow_hidden()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(overflow_font)
                    .font_medium()
                    .text_color(colors.text_secondary)
                    .child(
                        div()
                            .mt(px(y_shift))
                            .opacity((count_p * blur.opacity_multiplier).clamp(0.0, 1.0))
                            .child(format!("+{overflow}")),
                    ),
            );
        }

        let _ = self.label;
        row
    }
}

#[cfg(test)]
mod tests {
    use arc_tokens::{Accent, Spacing, ThemeMode, install_arc_theme};
    use gpui_kit::{Context, Render, TestAppContext, div, px, test::TestWindowExt as _};

    use super::*;

    struct GroupHost {
        count: usize,
    }

    impl Render for GroupHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let all = [
                AvatarGroupMember::new("Ada Lovelace").status(AvatarStatus::Online),
                AvatarGroupMember::new("Elia Kuratli").status(AvatarStatus::Online),
                AvatarGroupMember::new("Grace Hopper"),
                AvatarGroupMember::new("Alan Turing").status(AvatarStatus::Offline),
                AvatarGroupMember::new("Linus Torvalds"),
                AvatarGroupMember::new("Barbara Liskov"),
            ];
            div().w(px(400.0)).p(Spacing::S4).child(
                AvatarGroup::new("team")
                    .max(4)
                    .members(all.into_iter().take(self.count)),
            )
        }
    }

    #[gpui_kit::test]
    fn avatar_group_renders_and_updates_overflow_cleanly(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let (view, cx) = cx.add_window_view(|_, _| GroupHost { count: 4 });

        cx.update(|window, cx| {
            window.render_frame(cx);
            view.update(cx, |v, cx| {
                v.count = 6;
                cx.notify();
            });
            window.render_frame(cx);
            view.update(cx, |v, cx| {
                v.count = 3;
                cx.notify();
            });
            window.render_frame(cx);
        });
    }
}
