//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Gallery story & 15-section `uiarc.dev`-style doc page for P3 `user-menu`.

use arc_tokens::{ActiveArcLocale as _, ActiveArcTheme as _, Radii, Spacing, Typography};
use arc_ui::{ThemePreference, UserMenu, UserMenuAlign, UserMenuItem, UserMenuUser, UserStatus};
use gpui_kit::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, assets::IconName,
    div,
};

use crate::doc_page::{ApiPropDoc, Bilingual, ComponentDoc, ComponentDocPage, KeyBindingDoc};

const USER_MENU_DOC: ComponentDoc = ComponentDoc {
    id: "user-menu",
    stage: "P3",
    registry_id: "user-menu",
    name: Bilingual::new("用户菜单 User menu", "User menu"),
    description: Bilingual::new(
        "顶栏头像胶囊背后的账户菜单：支持颜色+几何形状同步变形的在线状态点（Available 实心 / Busy 横杠 / Away 镂空圆环）、身份与套餐徽章头部、快捷键条目、保持展开的内联三段式 Status / Theme 切换器，以及上升切换与旋转弧加载的退出登录状态。",
        "Account menu behind a user's avatar pill: shape+colour morphing presence dot (Available solid / Busy barred / Away hollow), identity header with plan badge, shortcut-annotated items, inline 3-way Status & Theme switches that keep the menu open, and a rising Sign out / Signing out loader state.",
    ),
    preview_code: r#"UserMenu::new(
    "account-menu",
    UserMenuUser::new("Elia Kuratli", "elia@uiarc.dev").plan("Pro"),
)
.show_name(true)
.default_status(UserStatus::Available)
.default_theme(ThemePreference::System)
.items([
    UserMenuItem::new("个人资料").keys(["⌘", "P"]),
    UserMenuItem::new("账单与订阅").keys(["⌘", "B"]),
    UserMenuItem::new("快捷键").keys(["?"]),
])
.sign_out_keys(["⇧", "⌘", "Q"])"#,
    when_to_use: &[Bilingual::new(
        "应用顶栏或侧边栏底部的账户入口，需要把身份展示、在线状态切换、外观主题偏好与退出登录整合在同一个浮层中。",
        "Top-bar or sidebar account switcher combining identity, online presence, theme preference, and sign-out in one compact popover.",
    )],
    when_not_to_use: &[Bilingual::new(
        "普通动作列表或无需身份头部的菜单——请改用 `DropdownMenu`。",
        "Generic action menus without user identity or inline preferences — use `DropdownMenu` instead.",
    )],
    usage_intro: Bilingual::new(
        "传入 `UserMenuUser::new(name, email)` 构建触发器与头部；调用 `.status(...)` / `.default_status(...)` 或 `.on_status_change(...)` 启用在线状态点与内联状态分段切换器；调用 `.signing_out(true)` 可在异步登出期间保持菜单打开并播放文案上浮切换与旋转弧。",
        "Pass `UserMenuUser::new(name, email)` to populate the avatar and identity header. Enable the morphing presence dot and inline status switch via `.status(...)`, `.default_status(...)`, or `.on_status_change(...)`. Pass `.signing_out(true)` to hold the menu open with a spinner and rising label while sign-out is in flight.",
    ),
    usage_code: r#"use arc_ui::{
    ThemePreference, UserMenu, UserMenuItem, UserMenuUser, UserStatus,
};

UserMenu::new(
    "topbar-user",
    UserMenuUser::new("Elia Kuratli", "elia@uiarc.dev").plan("Pro"),
)
.show_name(true)
.status(current_status)
.on_status_change(|next, _, cx| { /* update status */ })
.theme_preference(current_theme)
.on_theme_change(|next, _, cx| { /* update theme */ })
.items([
    UserMenuItem::new("Profile").keys(["⌘", "P"]),
    UserMenuItem::new("Settings").keys(["⌘", ","]),
])
.signing_out(is_signing_out)
.on_sign_out(|_, _, cx| { /* trigger sign out */ })"#,
    api_props: &[
        ApiPropDoc {
            name: "UserMenu::new(id, user)",
            ty: "(impl Into<ElementId>, UserMenuUser)",
            default: "—",
            description: Bilingual::new(
                "创建用户菜单，包含姓名、邮箱、可选 `plan` 套餐徽章与头像图片地址。",
                "Creates a user menu with name, email, optional `plan` badge, and optional avatar image URL.",
            ),
        },
        ApiPropDoc {
            name: ".status / .default_status / .on_status_change",
            ty: "UserStatus (Available | Busy | Away)",
            default: "Available (hidden until configured)",
            description: Bilingual::new(
                "启用头像右下角与状态分段切换器中的颜色+形状变形状态点。",
                "Enables the colour+shape morphing presence dot on the avatar and inline 3-way status switcher.",
            ),
        },
        ApiPropDoc {
            name: ".theme_preference / .default_theme / .show_theme",
            ty: "ThemePreference (Light | Dark | System) / bool",
            default: "System / true",
            description: Bilingual::new(
                "控制内联三段式主题切换器（太阳 / 新月 / 显示器图标）。",
                "Controls the inline 3-way theme segmented control (sun / crescent / monitor glyphs).",
            ),
        },
        ApiPropDoc {
            name: ".show_name(bool) / .align(UserMenuAlign)",
            ty: "bool / Start | Center | End",
            default: "false / End",
            description: Bilingual::new(
                "是否在 40px 触发胶囊中展示用户名与旋转尖角，以及 248px 面板的水平对齐方式。",
                "Whether the 40px trigger pill displays the user's name and chevron, plus panel alignment.",
            ),
        },
        ApiPropDoc {
            name: ".signing_out(bool) / .on_sign_out",
            ty: "bool / Fn(&(), &mut Window, &mut App)",
            default: "false",
            description: Bilingual::new(
                "为 `true` 时保持菜单打开，将退出行切换为旋转加载弧与上升入场的 `Signing out` 文案。",
                "Holds the menu open on sign-out with a spinning arc and rising `Signing out` label.",
            ),
        },
    ],
    keyboard: &[
        KeyBindingDoc {
            key: "ArrowDown / ArrowUp / Home / End",
            action: Bilingual::new(
                "在菜单条目、Status 分段行、Theme 分段行与 Sign out 之间移动焦点。",
                "Moves focus across destination rows, the Status group, the Theme group, and Sign out.",
            ),
        },
        KeyBindingDoc {
            key: "ArrowLeft / ArrowRight",
            action: Bilingual::new(
                "当焦点位于 Status 或 Theme 分段切换行时，循环切换三个分段选项并保持菜单打开。",
                "Cycles through the 3 cells when the Status or Theme segmented group is focused.",
            ),
        },
        KeyBindingDoc {
            key: "Enter / Space / Esc",
            action: Bilingual::new(
                "激活当前条目（或触发 Sign out），Esc 关闭菜单并将焦点归还触发器。",
                "Activates the focused item or Sign out; Esc closes the menu and restores trigger focus.",
            ),
        },
    ],
    accessibility: &[Bilingual::new(
        "在线状态不仅依赖红/黄/绿颜色，还同步变形为实心圆（Available）、中心横杠（Busy）与镂空圆环（Away），对色觉障碍用户清晰可辨。",
        "Presence never relies on colour alone: Available is a solid disc, Busy morphs a horizontal bar, and Away opens a hollow center ring.",
    )],
    motion: &[Bilingual::new(
        "状态点内孔与横杠、触发器 180° 尖角、行高亮胶囊与内联分段滑块全部由 `spring.snappy` 驱动；悬停进入内联分段控件时自动释放外层行高亮胶囊；面板行按 `30ms + i * 16ms` 错层入场；Sign out 文案切换采用 180ms 双向 6px 垂直交叉位移渐显。",
        "Presence dot hole/bar, 180° trigger chevron, row highlight pill, and inline segmented thumbs all run on `spring.snappy`; hovering a segmented control releases the row highlight pill; rows stagger in at `30ms + i * 16ms`; Sign out / Signing out crossfades vertically over 180ms.",
    )],
    responsive: &[Bilingual::new(
        "触发器既可仅显示 40×40 圆形头像（`show_name(false)`），也可展开为带最大 140px 截断姓名的胶囊（`show_name(true)`）。",
        "Trigger supports both a compact 40×40 avatar pill (`show_name(false)`) and a named pill with 140px ellipsis (`show_name(true)`).",
    )],
    performance: &[Bilingual::new(
        "面板关闭后完全卸载；仅在弹簧滑行、错层入场或 `signing_out` 旋转弧运行时请求动画帧。",
        "Panel unmounts when closed; animation frames are requested only while springs, stagger, or the sign-out spinner are active.",
    )],
    ai_notes: &[Bilingual::new(
        "上游对照：`Arc源码/arc-library/registry/components/user-menu/user-menu.tsx` 与 `.module.css`。",
        "Upstream: `Arc源码/arc-library/registry/components/user-menu/user-menu.tsx` & `.module.css`.",
    )],
};

pub struct UserMenuStory {
    status: UserStatus,
    theme_pref: ThemePreference,
    signing_out: bool,
    last_action: SharedString,
}

impl UserMenuStory {
    pub fn new() -> Self {
        Self {
            status: UserStatus::Available,
            theme_pref: ThemePreference::System,
            signing_out: false,
            last_action: "Ready".into(),
        }
    }
}

impl Render for UserMenuStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.arc_theme().colors;
        let locale = cx.arc_locale();
        let status = self.status;
        let theme_pref = self.theme_pref;
        let signing_out = self.signing_out;

        let preview = div()
            .flex()
            .flex_col()
            .gap(Spacing::S5)
            .p(Spacing::S5)
            .rounded(Radii::PANEL)
            .bg(colors.surface_raised)
            .border_1()
            .border_color(colors.border)
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S3)
                            .child(
                                UserMenu::new(
                                    "story-user-menu-named",
                                    UserMenuUser::new("Elia Kuratli", "elia@uiarc.dev").plan("Pro"),
                                )
                                .show_name(true)
                                .align(UserMenuAlign::Start)
                                .status(status)
                                .on_status_change(cx.listener(|this, next: &UserStatus, _, cx| {
                                    this.status = *next;
                                    this.last_action = format!("Status -> {}", next.label()).into();
                                    cx.notify();
                                }))
                                .theme_preference(theme_pref)
                                .on_theme_change(cx.listener(
                                    |this, next: &ThemePreference, _, cx| {
                                        this.theme_pref = *next;
                                        this.last_action =
                                            format!("Theme -> {}", next.label()).into();
                                        cx.notify();
                                    },
                                ))
                                .items([
                                    UserMenuItem::new(locale.text("个人资料", "Profile"))
                                        .icon(IconName::User)
                                        .keys(["⌘", "P"])
                                        .on_select(cx.listener(|this, _, _, cx| {
                                            this.last_action = "Profile".into();
                                            cx.notify();
                                        })),
                                    UserMenuItem::new(locale.text("偏好设置", "Settings"))
                                        .icon(IconName::Settings)
                                        .keys(["⌘", ","])
                                        .on_select(cx.listener(|this, _, _, cx| {
                                            this.last_action = "Settings".into();
                                            cx.notify();
                                        })),
                                    UserMenuItem::new(locale.text("键盘快捷键", "Shortcuts"))
                                        .icon(IconName::Keyboard)
                                        .keys(["?"])
                                        .on_select(cx.listener(|this, _, _, cx| {
                                            this.last_action = "Shortcuts".into();
                                            cx.notify();
                                        })),
                                ])
                                .sign_out_keys(["⇧", "⌘", "Q"])
                                .signing_out(signing_out)
                                .on_sign_out(cx.listener(
                                    |this, _, _, cx| {
                                        this.signing_out = !this.signing_out;
                                        this.last_action = if this.signing_out {
                                            "Signing out...".into()
                                        } else {
                                            "Signed out".into()
                                        };
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                UserMenu::new(
                                    "story-user-menu-compact",
                                    UserMenuUser::new("Linus Chen", "linus@uiarc.dev").plan("Team"),
                                )
                                .show_name(false)
                                .align(UserMenuAlign::Start)
                                .status(status)
                                .on_status_change(cx.listener(|this, next: &UserStatus, _, cx| {
                                    this.status = *next;
                                    cx.notify();
                                }))
                                .theme_preference(theme_pref)
                                .on_theme_change(cx.listener(
                                    |this, next: &ThemePreference, _, cx| {
                                        this.theme_pref = *next;
                                        cx.notify();
                                    },
                                ))
                                .items([UserMenuItem::new(
                                    locale.text("工作区设置", "Workspace settings"),
                                )
                                .icon(IconName::Settings)
                                .keys(["⌘", ","])]),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(Spacing::S2)
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!(
                                "{} · {} · {}",
                                status.label(),
                                theme_pref.label(),
                                self.last_action
                            )),
                    ),
            );

        ComponentDocPage::new(&USER_MENU_DOC, preview)
    }
}
