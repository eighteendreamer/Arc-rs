//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Root gallery shell: sidebar story list, preview stage, parameter inspector panel,
//! zh-CN / en-US language switch, theme/accent controls, 0.25x slow-mo, and FPS readout.

use std::time::Instant;

use arc_motion::{ReducedMotionChoice, set_reduced_motion, set_time_scale};
use arc_tokens::{
    Accent, ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, ThemeMode,
    Typography, install_arc_theme, set_locale,
};
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, ScrollEvent, ScrollHandle, Styled,
    TestSupportExt as _, Window, base::StyledExt as _, div, point, prelude::*, px,
};

use crate::stories::{
    StoryId, accordion::AccordionStory, action_button::ActionButtonStory,
    action_swap::ActionSwapStory, alert::AlertStory, animated_counter::AnimatedCounterStory,
    avatar::AvatarStory, avatar_group::AvatarGroupStory, badge::BadgeStory,
    billing_toggle::BillingToggleStory, bottom_sheet::BottomSheetStory,
    breadcrumb::BreadcrumbStory, button::ButtonStory, button_group::ButtonGroupStory,
    calendar::CalendarStory, checkbox::CheckboxStory, chip_group::ChipGroupStory,
    color_picker::ColorPickerStory, combobox::ComboboxStory, context_menu::ContextMenuStory,
    copy_button::CopyButtonStory, date_picker::DatePickerStory,
    date_range_picker::DateRangePickerStory, dialog::DialogStory, drawer::DrawerStory,
    dropdown_menu::DropdownMenuStory, elastic_slider::ElasticSliderStory,
    expandable_card::ExpandableCardStory, expandable_text::ExpandableTextStory,
    expanding_button_group::ExpandingButtonGroupStory, expanding_search::ExpandingSearchStory,
    file_dropzone::FileDropzoneStory, floating_button_group::FloatingButtonGroupStory,
    flow_canvas::FlowCanvasStory, hover_card::HoverCardStory, icon_morph::IconMorphStory,
    in_view_title::InViewTitleStory, inline_edit::InlineEditStory, input::InputStory,
    mention_input::MentionInputStory, money_input::MoneyInputStory, morph_select::MorphSelectStory,
    multi_select::MultiSelectStory, number_field::NumberFieldStory, p0_motion::P0MotionStory,
    pagination::PaginationStory, password_field::PasswordFieldStory,
    password_strength::PasswordStrengthStory, phone_input::PhoneInputStory, popover::PopoverStory,
    progress::ProgressStory, radio_cards::RadioCardsStory, radio_group::RadioGroupStory,
    range_histogram_slider::RangeHistogramSliderStory, rating::RatingStory,
    resizable_panels::ResizablePanelsStory, rich_text_editor::RichTextEditorStory,
    ruler_slider::RulerSliderStory, scroll_area::ScrollAreaStory, scrub_input::ScrubInputStory,
    search_field::SearchFieldStory, segmented_control::SegmentedControlStory, select::SelectStory,
    shortcut_recorder::ShortcutRecorderStory, signature_pad::SignaturePadStory,
    skeleton::SkeletonStory, slider::SliderStory, slot_text::SlotTextStory,
    split_button::SplitButtonStory, switch::SwitchStory, tabs::TabsStory, tag_input::TagInputStory,
    text_morph::TextMorphStory, text_reveal::TextRevealStory, text_shimmer::TextShimmerStory,
    textarea::TextareaStory, theme_switch::ThemeSwitchStory, time_picker::TimePickerStory,
    toast::ToastStory, toast_stack::ToastStackStory, toggle_group::ToggleGroupStory,
    tooltip::TooltipStory, user_menu::UserMenuStory,
};

pub struct GalleryApp {
    pub active_story: StoryId,
    pub mode: ThemeMode,
    pub accent: Accent,
    pub locale: Locale,
    pub slow_mo: bool,
    pub reduced_motion: bool,
    pub p0_motion: Entity<P0MotionStory>,
    pub switch_story: Entity<SwitchStory>,
    pub tabs_story: Entity<TabsStory>,
    pub elastic_slider_story: Entity<ElasticSliderStory>,
    pub toast_stack_story: Entity<ToastStackStory>,
    pub button_story: Entity<ButtonStory>,
    pub action_button_story: Entity<ActionButtonStory>,
    pub copy_button_story: Entity<CopyButtonStory>,
    pub split_button_story: Entity<SplitButtonStory>,
    pub button_group_story: Entity<ButtonGroupStory>,
    pub icon_morph_story: Entity<IconMorphStory>,
    pub action_swap_story: Entity<ActionSwapStory>,
    pub theme_switch_story: Entity<ThemeSwitchStory>,
    pub checkbox_story: Entity<CheckboxStory>,
    pub radio_group_story: Entity<RadioGroupStory>,
    pub radio_cards_story: Entity<RadioCardsStory>,
    pub input_story: Entity<InputStory>,
    pub textarea_story: Entity<TextareaStory>,
    pub password_field_story: Entity<PasswordFieldStory>,
    pub search_field_story: Entity<SearchFieldStory>,
    pub segmented_control_story: Entity<SegmentedControlStory>,
    pub toggle_group_story: Entity<ToggleGroupStory>,
    pub badge_story: Entity<BadgeStory>,
    pub avatar_story: Entity<AvatarStory>,
    pub avatar_group_story: Entity<AvatarGroupStory>,
    pub progress_story: Entity<ProgressStory>,
    pub skeleton_story: Entity<SkeletonStory>,
    pub alert_story: Entity<AlertStory>,
    pub breadcrumb_story: Entity<BreadcrumbStory>,
    pub pagination_story: Entity<PaginationStory>,
    pub animated_counter_story: Entity<AnimatedCounterStory>,
    pub slot_text_story: Entity<SlotTextStory>,
    pub text_reveal_story: Entity<TextRevealStory>,
    pub text_shimmer_story: Entity<TextShimmerStory>,
    pub text_morph_story: Entity<TextMorphStory>,
    pub in_view_title_story: Entity<InViewTitleStory>,
    pub flow_canvas_story: Entity<FlowCanvasStory>,
    pub tooltip_story: Entity<TooltipStory>,
    pub popover_story: Entity<PopoverStory>,
    pub hover_card_story: Entity<HoverCardStory>,
    pub dropdown_menu_story: Entity<DropdownMenuStory>,
    pub context_menu_story: Entity<ContextMenuStory>,
    pub user_menu_story: Entity<UserMenuStory>,
    pub dialog_story: Entity<DialogStory>,
    pub drawer_story: Entity<DrawerStory>,
    pub bottom_sheet_story: Entity<BottomSheetStory>,
    pub accordion_story: Entity<AccordionStory>,
    pub expandable_card_story: Entity<ExpandableCardStory>,
    pub expandable_text_story: Entity<ExpandableTextStory>,
    pub scroll_area_story: Entity<ScrollAreaStory>,
    pub resizable_panels_story: Entity<ResizablePanelsStory>,
    pub floating_button_group_story: Entity<FloatingButtonGroupStory>,
    pub expanding_button_group_story: Entity<ExpandingButtonGroupStory>,
    pub toast_story: Entity<ToastStory>,
    pub select_story: Entity<SelectStory>,
    pub combobox_story: Entity<ComboboxStory>,
    pub multi_select_story: Entity<MultiSelectStory>,
    pub morph_select_story: Entity<MorphSelectStory>,
    pub tag_input_story: Entity<TagInputStory>,
    pub chip_group_story: Entity<ChipGroupStory>,
    pub number_field_story: Entity<NumberFieldStory>,
    pub scrub_input_story: Entity<ScrubInputStory>,
    pub money_input_story: Entity<MoneyInputStory>,
    pub phone_input_story: Entity<PhoneInputStory>,
    pub mention_input_story: Entity<MentionInputStory>,
    pub password_strength_story: Entity<PasswordStrengthStory>,
    pub expanding_search_story: Entity<ExpandingSearchStory>,
    pub inline_edit_story: Entity<InlineEditStory>,
    pub date_range_picker_story: Entity<DateRangePickerStory>,
    pub time_picker_story: Entity<TimePickerStory>,
    pub date_picker_story: Entity<DatePickerStory>,
    pub calendar_story: Entity<CalendarStory>,
    pub rating_story: Entity<RatingStory>,
    pub ruler_slider_story: Entity<RulerSliderStory>,
    pub range_histogram_slider_story: Entity<RangeHistogramSliderStory>,
    pub slider_story: Entity<SliderStory>,
    pub shortcut_recorder_story: Entity<ShortcutRecorderStory>,
    pub file_dropzone_story: Entity<FileDropzoneStory>,
    pub signature_pad_story: Entity<SignaturePadStory>,
    pub color_picker_story: Entity<ColorPickerStory>,
    pub billing_toggle_story: Entity<BillingToggleStory>,
    pub rich_text_editor_story: Entity<RichTextEditorStory>,
    pub stage_scroll_handle: ScrollHandle,
    pub sidebar_scroll_handle: ScrollHandle,
    pub inspector_scroll_handle: ScrollHandle,
    last_frame_at: Instant,
    fps_ema: f32,
}

impl GalleryApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            active_story: StoryId::FlowCanvas,
            mode: ThemeMode::Light,
            accent: Accent::Neutral,
            locale: cx.arc_locale(),
            slow_mo: false,
            reduced_motion: false,
            p0_motion: cx.new(|_| P0MotionStory::new()),
            switch_story: cx.new(|_| SwitchStory::new()),
            tabs_story: cx.new(|_| TabsStory::new()),
            elastic_slider_story: cx.new(|_| ElasticSliderStory::new()),
            toast_stack_story: cx.new(ToastStackStory::new),
            button_story: cx.new(|_| ButtonStory::new()),
            action_button_story: cx.new(|_| ActionButtonStory::new()),
            copy_button_story: cx.new(|_| CopyButtonStory::new()),
            split_button_story: cx.new(|_| SplitButtonStory::new()),
            button_group_story: cx.new(|_| ButtonGroupStory::new()),
            icon_morph_story: cx.new(|_| IconMorphStory::new()),
            action_swap_story: cx.new(|_| ActionSwapStory::new()),
            theme_switch_story: cx.new(|_| ThemeSwitchStory::new()),
            checkbox_story: cx.new(|_| CheckboxStory::new()),
            radio_group_story: cx.new(|_| RadioGroupStory::new()),
            radio_cards_story: cx.new(|_| RadioCardsStory::new()),
            input_story: cx.new(|cx| InputStory::new(window, cx)),
            textarea_story: cx.new(|cx| TextareaStory::new(window, cx)),
            password_field_story: cx.new(|cx| PasswordFieldStory::new(window, cx)),
            search_field_story: cx.new(|cx| SearchFieldStory::new(window, cx)),
            segmented_control_story: cx.new(|_| SegmentedControlStory::new()),
            toggle_group_story: cx.new(|_| ToggleGroupStory::new()),
            badge_story: cx.new(|_| BadgeStory::new()),
            avatar_story: cx.new(|_| AvatarStory::new()),
            avatar_group_story: cx.new(|_| AvatarGroupStory::new()),
            progress_story: cx.new(|_| ProgressStory::new()),
            skeleton_story: cx.new(|_| SkeletonStory::new()),
            alert_story: cx.new(|_| AlertStory::new()),
            breadcrumb_story: cx.new(|_| BreadcrumbStory::new()),
            pagination_story: cx.new(|_| PaginationStory::new()),
            animated_counter_story: cx.new(|_| AnimatedCounterStory::new()),
            slot_text_story: cx.new(|_| SlotTextStory::new()),
            text_reveal_story: cx.new(|_| TextRevealStory::new()),
            text_shimmer_story: cx.new(|_| TextShimmerStory::new()),
            text_morph_story: cx.new(|_| TextMorphStory::new()),
            in_view_title_story: cx.new(|_| InViewTitleStory::new()),
            flow_canvas_story: cx.new(FlowCanvasStory::new),
            tooltip_story: cx.new(|_| TooltipStory::new()),
            popover_story: cx.new(|_| PopoverStory::new()),
            hover_card_story: cx.new(|_| HoverCardStory::new()),
            dropdown_menu_story: cx.new(|_| DropdownMenuStory::new()),
            context_menu_story: cx.new(|_| ContextMenuStory::new()),
            user_menu_story: cx.new(|_| UserMenuStory::new()),
            dialog_story: cx.new(|_| DialogStory::new()),
            drawer_story: cx.new(|_| DrawerStory::new()),
            bottom_sheet_story: cx.new(|_| BottomSheetStory::new()),
            accordion_story: cx.new(|_| AccordionStory::new()),
            expandable_card_story: cx.new(|_| ExpandableCardStory::new()),
            expandable_text_story: cx.new(|_| ExpandableTextStory::new()),
            scroll_area_story: cx.new(|_| ScrollAreaStory::new()),
            resizable_panels_story: cx.new(|_| ResizablePanelsStory::new()),
            floating_button_group_story: cx.new(|_| FloatingButtonGroupStory::new()),
            expanding_button_group_story: cx.new(|_| ExpandingButtonGroupStory::new()),
            toast_story: cx.new(|_| ToastStory::new()),
            select_story: cx.new(|_| SelectStory::new()),
            combobox_story: cx.new(|_| ComboboxStory::new()),
            multi_select_story: cx.new(|_| MultiSelectStory::new()),
            morph_select_story: cx.new(|_| MorphSelectStory::new()),
            tag_input_story: cx.new(|_| TagInputStory::new()),
            chip_group_story: cx.new(|_| ChipGroupStory::new()),
            number_field_story: cx.new(|_| NumberFieldStory::new()),
            scrub_input_story: cx.new(|_| ScrubInputStory::new()),
            money_input_story: cx.new(|_| MoneyInputStory::new()),
            phone_input_story: cx.new(|_| PhoneInputStory::new()),
            mention_input_story: cx.new(|_| MentionInputStory::new()),
            password_strength_story: cx.new(|_| PasswordStrengthStory::new()),
            expanding_search_story: cx.new(|_| ExpandingSearchStory::new()),
            inline_edit_story: cx.new(|_| InlineEditStory::new()),
            date_range_picker_story: cx.new(|_| DateRangePickerStory::new()),
            time_picker_story: cx.new(|_| TimePickerStory::new()),
            date_picker_story: cx.new(|_| DatePickerStory::new()),
            calendar_story: cx.new(|_| CalendarStory::new()),
            rating_story: cx.new(|_| RatingStory::new()),
            ruler_slider_story: cx.new(|_| RulerSliderStory::new()),
            range_histogram_slider_story: cx.new(|_| RangeHistogramSliderStory::new()),
            slider_story: cx.new(|_| SliderStory::new()),
            shortcut_recorder_story: cx.new(|_| ShortcutRecorderStory::new()),
            file_dropzone_story: cx.new(|_| FileDropzoneStory::new()),
            signature_pad_story: cx.new(|_| SignaturePadStory::new()),
            color_picker_story: cx.new(|_| ColorPickerStory::new()),
            billing_toggle_story: cx.new(|_| BillingToggleStory::new()),
            rich_text_editor_story: cx.new(|_| RichTextEditorStory::new()),
            stage_scroll_handle: ScrollHandle::new(),
            sidebar_scroll_handle: ScrollHandle::new(),
            inspector_scroll_handle: ScrollHandle::new(),
            last_frame_at: Instant::now(),
            fps_ema: 60.0,
        }
    }

    fn apply_shift_horizontal_scroll(
        handle: &ScrollHandle,
        event: &ScrollEvent,
        window: &mut Window,
    ) -> bool {
        if !event.modifiers.shift {
            return false;
        }
        let delta = event.delta.pixel_delta(window.line_height());
        let dx = if delta.x != px(0.0) {
            delta.x
        } else {
            delta.y
        };
        if dx == px(0.0) {
            return true;
        }
        let offset = handle.offset();
        let max_offset = handle.max_offset();
        let next_x = (offset.x + dx).clamp(-max_offset.x, px(0.0));
        handle.set_offset(point(next_x, offset.y));
        true
    }

    pub fn set_mode(&mut self, mode: ThemeMode, cx: &mut Context<Self>) {
        self.mode = mode;
        install_arc_theme(self.mode, self.accent, cx);
        cx.notify();
    }

    pub fn set_accent(&mut self, accent: Accent, cx: &mut Context<Self>) {
        self.accent = accent;
        install_arc_theme(self.mode, self.accent, cx);
        cx.notify();
    }

    pub fn toggle_locale(&mut self, cx: &mut Context<Self>) {
        self.locale = self.locale.toggled();
        set_locale(self.locale, cx);
        cx.notify();
    }

    pub fn set_slow_mo(&mut self, slow_mo: bool, cx: &mut Context<Self>) {
        self.slow_mo = slow_mo;
        set_time_scale(if slow_mo { 0.25 } else { 1.0 }, cx);
        cx.notify();
    }

    pub fn set_reduced_motion(&mut self, reduced: bool, cx: &mut Context<Self>) {
        self.reduced_motion = reduced;
        set_reduced_motion(
            if reduced {
                ReducedMotionChoice::Reduce
            } else {
                ReducedMotionChoice::Allow
            },
            cx,
        );
        cx.notify();
    }

    fn update_fps(&mut self) {
        let now = Instant::now();
        let dt = now
            .saturating_duration_since(self.last_frame_at)
            .as_secs_f32();
        self.last_frame_at = now;
        if dt > 0.0005 {
            let instant_fps = 1.0 / dt;
            if dt < 0.05 {
                // Continuous animation frames: smooth the reading.
                self.fps_ema = self.fps_ema * 0.85 + instant_fps * 0.15;
            } else {
                // Idle gap (no animation running): a pause is not dropped frames, so restart the
                // reading instead of letting emptiness drag the number down.
                self.fps_ema = instant_fps;
            }
        }
    }

    fn render_pill_button(
        id: &'static str,
        label: &'static str,
        active: bool,
        on_click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;
        let hover_bg = colors.surface_muted;
        div()
            .id(id)
            .test_support()
            .px(Spacing::S3)
            .py(Spacing::S1)
            .rounded(Radii::PILL)
            .border_1()
            .border_color(if active { colors.accent } else { colors.border })
            .bg(if active {
                colors.accent_subtle
            } else {
                colors.surface
            })
            .when(!active, |this| this.hover(move |s| s.bg(hover_bg)))
            .text_size(Typography::TEXT_XS)
            .text_color(if active {
                colors.accent_strong
            } else {
                colors.text_secondary
            })
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, window, cx| on_click(this, window, cx)))
            .child(label)
            .into_any_element()
    }

    fn accent_label(accent: Accent, locale: Locale) -> &'static str {
        match accent {
            Accent::Neutral => locale.text("中性", "neutral"),
            Accent::Violet => locale.text("紫罗兰", "violet"),
            Accent::Blue => locale.text("蓝", "blue"),
            Accent::Green => locale.text("绿", "green"),
            Accent::Amber => locale.text("琥珀", "amber"),
            Accent::Orange => locale.text("橙", "orange"),
            Accent::Coral => locale.text("珊瑚", "coral"),
            Accent::Rose => locale.text("玫瑰", "rose"),
        }
    }

    fn kv_row(
        key: &'static str,
        val: impl Into<gpui_kit::SharedString>,
        colors: arc_tokens::ArcColors,
    ) -> gpui_kit::AnyElement {
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .py(Spacing::S1)
            .border_b_1()
            .border_color(colors.border_subtle)
            .text_size(Typography::TEXT_XS)
            .child(div().text_color(colors.text_muted).child(key))
            .child(div().text_color(colors.foreground).child(val.into()))
            .into_any_element()
    }
}

impl Render for GalleryApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.update_fps();
        let colors = cx.arc_theme().colors;
        let locale = self.locale;
        let active_story = self.active_story;

        let sidebar_scroll = self.sidebar_scroll_handle.clone();
        let sidebar = div()
            .id("gallery-sidebar-scroll")
            .w(px(244.0))
            .flex_none()
            .h_full()
            .track_scroll(&self.sidebar_scroll_handle)
            .overflow_scroll()
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                if Self::apply_shift_horizontal_scroll(&sidebar_scroll, event, window) {
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .bg(colors.surface_muted)
            .border_r_1()
            .border_color(colors.border)
            .child(
                div()
                    .min_w_full()
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .p(Spacing::S4)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .pb(Spacing::S3)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_LG)
                                    .font_semibold()
                                    .text_color(colors.foreground)
                                    .child(locale.text("Arc-rs 组件画廊", "Arc-rs Gallery")),
                            )
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child("GPUI Kit 0.11.0 · Flow + P0–P4"),
                            ),
                    )
                    .children(StoryId::ALL.iter().copied().map(|story| {
                        let selected = story == active_story;
                        let hover_bg = colors.surface;
                        div()
                            .id(story.id())
                            .test_support()
                            .px(Spacing::S3)
                            .py(Spacing::S2)
                            .rounded(Radii::CONTROL)
                            .bg(if selected {
                                colors.surface
                            } else {
                                gpui_kit::Hsla::transparent_black()
                            })
                            .border_1()
                            .border_color(if selected {
                                colors.border
                            } else {
                                gpui_kit::Hsla::transparent_black()
                            })
                            .when(!selected, |this| this.hover(move |s| s.bg(hover_bg)))
                            .text_size(Typography::TEXT_SM)
                            .text_color(if selected {
                                colors.accent_strong
                            } else {
                                colors.text_secondary
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.active_story = story;
                                cx.notify();
                            }))
                            .child(format!("{} · {}", story.stage(), story.title(locale)))
                    })),
            );

        let toolbar = div()
            .w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(Spacing::S3)
            .px(Spacing::S6)
            .py(Spacing::S3)
            .bg(colors.surface)
            .border_b_1()
            .border_color(colors.border)
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(Self::render_pill_button(
                        "toggle-locale",
                        locale.toggle_label(),
                        true,
                        |this, _, cx| this.toggle_locale(cx),
                        cx,
                    ))
                    .child(Self::render_pill_button(
                        "toggle-theme",
                        if self.mode.is_dark() {
                            locale.text("深色主题", "Dark")
                        } else {
                            locale.text("浅色主题", "Light")
                        },
                        self.mode.is_dark(),
                        |this, _, cx| {
                            let next = if this.mode.is_dark() {
                                ThemeMode::Light
                            } else {
                                ThemeMode::Dark
                            };
                            this.set_mode(next, cx);
                        },
                        cx,
                    ))
                    .child(Self::render_pill_button(
                        "toggle-slow-mo",
                        if self.slow_mo {
                            locale.text("慢放 0.25x", "Slow-Mo 0.25x")
                        } else {
                            locale.text("常速 1.0x", "Speed 1.0x")
                        },
                        self.slow_mo,
                        |this, _, cx| this.set_slow_mo(!this.slow_mo, cx),
                        cx,
                    ))
                    .child(Self::render_pill_button(
                        "toggle-reduced-motion",
                        if self.reduced_motion {
                            locale.text("减弱动画：开", "Reduce Motion: ON")
                        } else {
                            locale.text("减弱动画：关", "Reduce Motion: OFF")
                        },
                        self.reduced_motion,
                        |this, _, cx| this.set_reduced_motion(!this.reduced_motion, cx),
                        cx,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S1)
                    .children(Accent::ALL.iter().copied().map(|accent| {
                        let active = accent == self.accent;
                        Self::render_pill_button(
                            accent.name(),
                            Self::accent_label(accent, locale),
                            active,
                            move |this, _, cx| this.set_accent(accent, cx),
                            cx,
                        )
                    }))
                    .child(
                        div()
                            .pl(Spacing::S3)
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(format!("{:.0} FPS", self.fps_ema)),
                    ),
            );

        let stage = match active_story {
            StoryId::P0Motion => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.p0_motion.clone()),
            StoryId::Switch => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.switch_story.clone()),
            StoryId::Tabs => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.tabs_story.clone()),
            StoryId::ElasticSlider => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.elastic_slider_story.clone()),
            StoryId::ToastStack => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.toast_stack_story.clone()),
            StoryId::Button => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.button_story.clone()),
            StoryId::ActionButton => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.action_button_story.clone()),
            StoryId::CopyButton => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.copy_button_story.clone()),
            StoryId::SplitButton => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.split_button_story.clone()),
            StoryId::ButtonGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.button_group_story.clone()),
            StoryId::IconMorph => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.icon_morph_story.clone()),
            StoryId::ActionSwap => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.action_swap_story.clone()),
            StoryId::ThemeSwitch => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.theme_switch_story.clone()),
            StoryId::Checkbox => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.checkbox_story.clone()),
            StoryId::RadioGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.radio_group_story.clone()),
            StoryId::RadioCards => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.radio_cards_story.clone()),
            StoryId::Input => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.input_story.clone()),
            StoryId::Textarea => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.textarea_story.clone()),
            StoryId::PasswordField => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.password_field_story.clone()),
            StoryId::SearchField => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.search_field_story.clone()),
            StoryId::SegmentedControl => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.segmented_control_story.clone()),
            StoryId::ToggleGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.toggle_group_story.clone()),
            StoryId::Badge => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.badge_story.clone()),
            StoryId::Avatar => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.avatar_story.clone()),
            StoryId::AvatarGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.avatar_group_story.clone()),
            StoryId::Progress => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.progress_story.clone()),
            StoryId::Skeleton => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.skeleton_story.clone()),
            StoryId::Alert => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.alert_story.clone()),
            StoryId::Breadcrumb => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.breadcrumb_story.clone()),
            StoryId::Pagination => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.pagination_story.clone()),
            StoryId::AnimatedCounter => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.animated_counter_story.clone()),
            StoryId::SlotText => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.slot_text_story.clone()),
            StoryId::TextReveal => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.text_reveal_story.clone()),
            StoryId::TextShimmer => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.text_shimmer_story.clone()),
            StoryId::TextMorph => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.text_morph_story.clone()),
            StoryId::InViewTitle => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.in_view_title_story.clone()),
            StoryId::FlowCanvas => div()
                .w_full()
                .max_w(px(1100.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.flow_canvas_story.clone()),
            StoryId::Tooltip => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.tooltip_story.clone()),
            StoryId::Popover => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.popover_story.clone()),
            StoryId::HoverCard => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.hover_card_story.clone()),
            StoryId::DropdownMenu => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.dropdown_menu_story.clone()),
            StoryId::ContextMenu => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.context_menu_story.clone()),
            StoryId::UserMenu => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.user_menu_story.clone()),
            StoryId::Dialog => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.dialog_story.clone()),
            StoryId::Drawer => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.drawer_story.clone()),
            StoryId::BottomSheet => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.bottom_sheet_story.clone()),
            StoryId::Accordion => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.accordion_story.clone()),
            StoryId::ExpandableCard => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.expandable_card_story.clone()),
            StoryId::ExpandableText => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.expandable_text_story.clone()),
            StoryId::ScrollArea => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.scroll_area_story.clone()),
            StoryId::ResizablePanels => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.resizable_panels_story.clone()),
            StoryId::FloatingButtonGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.floating_button_group_story.clone()),
            StoryId::ExpandingButtonGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.expanding_button_group_story.clone()),
            StoryId::Toast => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.toast_story.clone()),
            StoryId::Select => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.select_story.clone()),
            StoryId::Combobox => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.combobox_story.clone()),
            StoryId::MultiSelect => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.multi_select_story.clone()),
            StoryId::MorphSelect => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.morph_select_story.clone()),
            StoryId::TagInput => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.tag_input_story.clone()),
            StoryId::ChipGroup => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.chip_group_story.clone()),
            StoryId::NumberField => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.number_field_story.clone()),
            StoryId::ScrubInput => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.scrub_input_story.clone()),
            StoryId::MoneyInput => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.money_input_story.clone()),
            StoryId::PhoneInput => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.phone_input_story.clone()),
            StoryId::MentionInput => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.mention_input_story.clone()),
            StoryId::PasswordStrength => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.password_strength_story.clone()),
            StoryId::ExpandingSearch => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.expanding_search_story.clone()),
            StoryId::InlineEdit => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.inline_edit_story.clone()),
            StoryId::DateRangePicker => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.date_range_picker_story.clone()),
            StoryId::TimePicker => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.time_picker_story.clone()),
            StoryId::DatePicker => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.date_picker_story.clone()),
            StoryId::Calendar => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.calendar_story.clone()),
            StoryId::Rating => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.rating_story.clone()),
            StoryId::RulerSlider => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.ruler_slider_story.clone()),
            StoryId::RangeHistogramSlider => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.range_histogram_slider_story.clone()),
            StoryId::Slider => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.slider_story.clone()),
            StoryId::ShortcutRecorder => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.shortcut_recorder_story.clone()),
            StoryId::FileDropzone => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.file_dropzone_story.clone()),
            StoryId::SignaturePad => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.signature_pad_story.clone()),
            StoryId::ColorPicker => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.color_picker_story.clone()),
            StoryId::BillingToggle => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.billing_toggle_story.clone()),
            StoryId::RichTextEditor => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.rich_text_editor_story.clone()),
        };

        let toc_items = [
            locale.text("名称与介绍", "Overview"),
            locale.text("预览 / 代码", "Preview & Code"),
            locale.text("何时使用 / 不使用", "When (not) to use"),
            locale.text("安装", "Installation"),
            locale.text("用途", "Usage"),
            locale.text("API 参考", "API Reference"),
            locale.text("键盘交互", "Keyboard"),
            locale.text("可达性", "Accessibility"),
            locale.text("运动", "Motion"),
            locale.text("响应行为", "Responsive"),
            locale.text("性能", "Performance"),
            locale.text("人工智能笔记", "AI notes"),
        ];

        let inspector_scroll = self.inspector_scroll_handle.clone();
        let stage_scroll = self.stage_scroll_handle.clone();
        let inspector = div()
            .id("gallery-inspector-scroll")
            .w(px(248.0))
            .flex_none()
            .h_full()
            .track_scroll(&self.inspector_scroll_handle)
            .overflow_scroll()
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                if Self::apply_shift_horizontal_scroll(&inspector_scroll, event, window) {
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .bg(colors.surface)
            .border_l_1()
            .border_color(colors.border)
            .child(
                div()
                    .min_w_full()
                    .p(Spacing::S4)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S4)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_SM)
                                    .font_semibold()
                                    .text_color(colors.foreground)
                                    .child(locale.text("参数与状态面板", "Inspector")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(Spacing::S1)
                                    .child(Self::kv_row(
                                        locale.text("当前组件", "Component"),
                                        active_story.title(locale),
                                        colors,
                                    ))
                                    .child(Self::kv_row(
                                        locale.text("阶段", "Stage"),
                                        active_story.stage(),
                                        colors,
                                    ))
                                    .child(Self::kv_row(
                                        locale.text("语言", "Locale"),
                                        locale.code(),
                                        colors,
                                    ))
                                    .child(Self::kv_row(
                                        locale.text("主题", "Theme"),
                                        if self.mode.is_dark() {
                                            locale.text("深色", "Dark")
                                        } else {
                                            locale.text("浅色", "Light")
                                        },
                                        colors,
                                    ))
                                    .child(Self::kv_row(
                                        locale.text("强调色", "Accent"),
                                        Self::accent_label(self.accent, locale),
                                        colors,
                                    ))
                                    .child(Self::kv_row(
                                        locale.text("时间倍速", "Time Scale"),
                                        if self.slow_mo { "0.25x" } else { "1.0x" },
                                        colors,
                                    ))
                                    .child(Self::kv_row(
                                        locale.text("减弱动画", "Reduce Motion"),
                                        if self.reduced_motion {
                                            locale.text("开启", "Enabled")
                                        } else {
                                            locale.text("关闭", "Off")
                                        },
                                        colors,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(Spacing::S2)
                            .child(
                                div()
                                    .text_size(Typography::TEXT_XS)
                                    .font_semibold()
                                    .text_color(colors.text_muted)
                                    .child(locale.text("本页目录", "On this page")),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .pl(Spacing::S2)
                                    .border_l_1()
                                    .border_color(colors.border)
                                    .children(toc_items.into_iter().map(|label| {
                                        div()
                                            .text_size(Typography::TEXT_XS)
                                            .text_color(colors.text_secondary)
                                            .child(label)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .p(Spacing::S3)
                            .rounded(Radii::CONTROL)
                            .bg(colors.surface_muted)
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_secondary)
                            .child(active_story.summary(locale)),
                    ),
            );

        div()
            .size_full()
            .flex()
            .flex_row()
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(toolbar)
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_row()
                            .child(
                                div()
                                    .id("gallery-stage-scroll")
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .track_scroll(&self.stage_scroll_handle)
                                    .overflow_scroll()
                                    .on_scroll(move |event: &ScrollEvent, window, cx| {
                                        if Self::apply_shift_horizontal_scroll(
                                            &stage_scroll,
                                            event,
                                            window,
                                        ) {
                                            cx.stop_propagation();
                                            window.refresh();
                                        }
                                    })
                                    .child(div().min_w_full().p(Spacing::S6).child(stage)),
                            )
                            .child(inspector),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use arc_motion::{is_reduced_motion, time_scale};
    use gpui_kit::{ElementId, SharedString, TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[gpui_kit::test]
    fn gallery_controls_toggle_theme_locale_slow_mo_and_reduced_motion(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });

        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click("toggle-locale", cx);
            window.click("toggle-theme", cx);
            window.click("toggle-slow-mo", cx);
            window.click("toggle-reduced-motion", cx);
        });

        cx.read(|cx| {
            let app = view.read(cx);
            assert_eq!(app.locale, Locale::EnUs);
            assert_eq!(app.mode, ThemeMode::Dark);
            assert!(app.slow_mo);
            assert!(app.reduced_motion);
            assert!((time_scale(cx) - 0.25).abs() < 1e-6);
            assert!(is_reduced_motion(cx));
        });
    }

    #[gpui_kit::test]
    fn gallery_all_stories_and_toast_undo_morph_do_not_crash(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });

        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(StoryId::Switch.id(), cx);
            // Toggle Preview <-> Code tab on Switch doc page and back to Preview
            window.click("doc-tab-code-switch", cx);
            window.click("doc-copy-preview-switch", cx);
            window.click("doc-tab-preview-switch", cx);

            // Click a visible sidebar item to verify sidebar interaction, then switch through every
            // story (including items scrolled below the fold) to verify none panic on render.
            window.click(StoryId::Button.id(), cx);
            for story in StoryId::ALL {
                view.update(cx, |app, cx| {
                    app.active_story = *story;
                    cx.notify();
                });
                window.render_frame(cx);
            }
            // Navigate back to ToastStack story, push Info + Undo toast and click Undo action.
            window.click(StoryId::ToastStack.id(), cx);
            // Previously this triggered a re-entrant Entity<ToastStackStore> update panic!
            window.click("toast-push-info-action", cx);
            let toast_id = {
                let story = view.read(cx).toast_stack_story.clone();
                let store = story.read(cx).store.clone();
                store.read(cx).toasts()[0].id.clone()
            };
            let action_id = ElementId::NamedChild(
                ElementId::from("story-toast-stack").into(),
                SharedString::from(format!("action-{toast_id}")),
            );
            window.click(action_id, cx);

            // Verify toast morphed in place cleanly to Success instead of crashing or closing
            let story = view.read(cx).toast_stack_story.clone();
            let store = story.read(cx).store.clone();
            let current = &store.read(cx).toasts()[0];
            assert_eq!(current.kind, arc_ui::ToastType::Success);
            assert_eq!(current.version, 1);
            assert!(current.action.is_none());
        });
    }
}
