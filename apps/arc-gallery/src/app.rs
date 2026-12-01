//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Root gallery shell: sidebar story list, preview stage, parameter inspector panel,
//! zh-CN / en-US language switch, theme/accent controls, 0.25x slow-mo, and FPS readout.

use std::{rc::Rc, time::Instant};

use arc_motion::{ArcPresence, ReducedMotionChoice, set_reduced_motion, set_time_scale};
use arc_tokens::{
    Accent, ActiveArcLocale as _, ActiveArcTheme as _, Locale, Radii, Spacing, ThemeMode,
    Typography, install_arc_theme, set_locale,
};
use arc_ui::{
    Announcement, AnnouncementAction, AnnouncementBar, AnnouncementBarTone, InputState, SearchField,
};
use gpui_kit::component::input::InputEvent;
use gpui_kit::{
    Context, Entity, Focusable as _, IntoElement, ParentElement, Render, ScrollEvent, ScrollHandle,
    Styled, TestSupportExt as _, Window, base::StyledExt as _, div, point, prelude::*, px,
};

use crate::stories::{
    SidebarGroup, StoryId,
    accordion::AccordionStory,
    action_button::ActionButtonStory,
    action_swap::ActionSwapStory,
    activity_heatmap::ActivityHeatmapStory,
    alert::AlertStory,
    animated_counter::AnimatedCounterStory,
    announcement_bar::AnnouncementBarStory,
    avatar::AvatarStory,
    avatar_group::AvatarGroupStory,
    badge::BadgeStory,
    bar_chart::BarChartStory,
    billing_toggle::BillingToggleStory,
    bottom_sheet::BottomSheetStory,
    breadcrumb::BreadcrumbStory,
    brush_chart::BrushChartStory,
    button::ButtonStory,
    button_group::ButtonGroupStory,
    calendar::CalendarStory,
    card::CardStory,
    card_stack::CardStackStory,
    carousel::CarouselStory,
    chat_thread::ChatThreadStory,
    checkbox::CheckboxStory,
    chip_group::ChipGroupStory,
    code_block::CodeBlockStory,
    color_picker::ColorPickerStory,
    combobox::ComboboxStory,
    command_palette::CommandPaletteStory,
    comment_thread::CommentThreadStory,
    confirm_morph::ConfirmMorphStory,
    context_menu::ContextMenuStory,
    cookie_consent::CookieConsentStory,
    copy_button::CopyButtonStory,
    countdown::CountdownStory,
    date_picker::DatePickerStory,
    date_range_picker::DateRangePickerStory,
    dialog::DialogStory,
    donut_chart::DonutChartStory,
    drawer::DrawerStory,
    dropdown_menu::DropdownMenuStory,
    elastic_slider::ElasticSliderStory,
    empty_state::EmptyStateStory,
    expandable_card::ExpandableCardStory,
    expandable_text::ExpandableTextStory,
    expanding_button_group::ExpandingButtonGroupStory,
    expanding_search::ExpandingSearchStory,
    file_dropzone::FileDropzoneStory,
    filter_toolbar::FilterToolbarStory,
    floating_button_group::FloatingButtonGroupStory,
    flow_canvas::FlowCanvasStory,
    gauge::GaugeStory,
    graph_canvas::GraphCanvasStory,
    hold_to_confirm::HoldToConfirmStory,
    hover_card::HoverCardStory,
    icon_morph::IconMorphStory,
    image_compare::ImageCompareStory,
    in_view_title::InViewTitleStory,
    inline_edit::InlineEditStory,
    input::InputStory,
    json_viewer::JsonViewerStory,
    line_chart::LineChartStory,
    mention_input::MentionInputStory,
    metric_card::MetricCardStory,
    money_input::MoneyInputStory,
    morph_select::MorphSelectStory,
    multi_select::MultiSelectStory,
    number_field::NumberFieldStory,
    onboarding_checklist::OnboardingChecklistStory,
    p0_motion::P0MotionStory,
    p7_blocks::{P7Block, P7BlockStory},
    pagination::PaginationStory,
    password_field::PasswordFieldStory,
    password_strength::PasswordStrengthStory,
    phone_input::PhoneInputStory,
    popover::PopoverStory,
    progress::ProgressStory,
    radio_cards::RadioCardsStory,
    radio_group::RadioGroupStory,
    range_histogram_slider::RangeHistogramSliderStory,
    rating::RatingStory,
    reactions::ReactionsStory,
    reorderable_list::ReorderableListStory,
    resizable_panels::ResizablePanelsStory,
    rich_text_editor::RichTextEditorStory,
    ridgeline::RidgelineStory,
    ruler_slider::RulerSliderStory,
    scroll_area::ScrollAreaStory,
    scrub_input::ScrubInputStory,
    search_field::SearchFieldStory,
    segmented_control::SegmentedControlStory,
    select::SelectStory,
    shortcut_recorder::ShortcutRecorderStory,
    signature_pad::SignaturePadStory,
    skeleton::SkeletonStory,
    slider::SliderStory,
    slope_chart::SlopeChartStory,
    slot_text::SlotTextStory,
    sortable_data_table::SortableDataTableStory,
    sparkline::SparklineStory,
    split_button::SplitButtonStory,
    stepper::StepperStory,
    streamgraph::StreamgraphStory,
    swipe_actions::SwipeActionsStory,
    switch::SwitchStory,
    tabs::TabsStory,
    tag_input::TagInputStory,
    text_morph::TextMorphStory,
    text_reveal::TextRevealStory,
    text_shimmer::TextShimmerStory,
    textarea::TextareaStory,
    theme_switch::ThemeSwitchStory,
    time_picker::TimePickerStory,
    timeline::TimelineStory,
    toast::ToastStory,
    toast_stack::ToastStackStory,
    toggle_group::ToggleGroupStory,
    tooltip::TooltipStory,
    tree_table::TreeTableStory,
    tree_view::TreeViewStory,
    treemap::TreemapStory,
    usage_meter::UsageMeterStory,
    user_menu::UserMenuStory,
    viewport3d::Viewport3dStory,
    waffle_chart::WaffleChartStory,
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
    pub flow_canvas_story: Option<Entity<FlowCanvasStory>>,
    pub graph_canvas_story: Option<Entity<GraphCanvasStory>>,
    pub viewport3d_story: Option<Entity<Viewport3dStory>>,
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
    pub hold_to_confirm_story: Entity<HoldToConfirmStory>,
    pub swipe_actions_story: Entity<SwipeActionsStory>,
    pub reactions_story: Entity<ReactionsStory>,
    pub confirm_morph_story: Entity<ConfirmMorphStory>,
    pub stepper_story: Entity<StepperStory>,
    pub countdown_story: Entity<CountdownStory>,
    pub usage_meter_story: Entity<UsageMeterStory>,
    pub onboarding_checklist_story: Entity<OnboardingChecklistStory>,
    pub announcement_bar_story: Entity<AnnouncementBarStory>,
    pub cookie_consent_story: Entity<CookieConsentStory>,
    pub card_story: Entity<CardStory>,
    pub metric_card_story: Entity<MetricCardStory>,
    pub empty_state_story: Entity<EmptyStateStory>,
    pub tree_view_story: Entity<TreeViewStory>,
    pub tree_table_story: Entity<TreeTableStory>,
    pub sortable_data_table_story: Entity<SortableDataTableStory>,
    pub filter_toolbar_story: Entity<FilterToolbarStory>,
    pub reorderable_list_story: Entity<ReorderableListStory>,
    pub timeline_story: Entity<TimelineStory>,
    pub code_block_story: Entity<CodeBlockStory>,
    pub json_viewer_story: Entity<JsonViewerStory>,
    pub image_compare_story: Entity<ImageCompareStory>,
    pub carousel_story: Entity<CarouselStory>,
    pub card_stack_story: Entity<CardStackStory>,
    pub chat_thread_story: Entity<ChatThreadStory>,
    pub comment_thread_story: Entity<CommentThreadStory>,
    pub sparkline_story: Entity<SparklineStory>,
    pub gauge_story: Entity<GaugeStory>,
    pub bar_chart_story: Entity<BarChartStory>,
    pub line_chart_story: Entity<LineChartStory>,
    pub donut_chart_story: Entity<DonutChartStory>,
    pub streamgraph_story: Entity<StreamgraphStory>,
    pub brush_chart_story: Entity<BrushChartStory>,
    pub ridgeline_story: Entity<RidgelineStory>,
    pub treemap_story: Entity<TreemapStory>,
    pub waffle_chart_story: Entity<WaffleChartStory>,
    pub slope_chart_story: Entity<SlopeChartStory>,
    pub activity_heatmap_story: Entity<ActivityHeatmapStory>,
    pub command_palette_story: Entity<CommandPaletteStory>,
    pub p7_block_stories: [Entity<P7BlockStory>; 7],
    pub stage_scroll_handle: ScrollHandle,
    pub sidebar_scroll_handle: ScrollHandle,
    sidebar_query: Entity<InputState>,
    shell_focus: gpui_kit::FocusHandle,
    pub inspector_scroll_handle: ScrollHandle,
    last_frame_at: Instant,
    fps_ema: f32,
    // 本地设计：只替换内容，不重建 Story Entity，保留每个组件的交互状态。
    rendered_story: Option<StoryId>,
    page_transition_generation: usize,
    page_transition_progress: f32,
    /// 首页 Hero 的光瀑渲染器：只在首页画布挂载时推进。
    pub(crate) home_lightfall: Rc<std::cell::RefCell<crate::lightfall::Lightfall>>,
    /// 首页各区块的滚动入场状态，由 1px 探针在 prepaint 阶段触发。
    /// 每个区块用 `Rc` 共享，避免克隆时把状态复制走。
    pub(crate) home_reveal: Rc<Vec<Rc<crate::home::RevealCell>>>,
}

impl GalleryApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 测试辅助：ARC_GALLERY_STORY=<story id 短名> 启动时直达组件，
        // 例如 page-header / empty-states / otp-input / changelog-feed。
        let initial_story = std::env::var("ARC_GALLERY_STORY").ok().and_then(|name| {
            if name.trim().eq_ignore_ascii_case("home") {
                return Some(StoryId::Home);
            }
            StoryId::ALL.iter().copied().find(|story| {
                story
                    .id()
                    .trim_start_matches("story-")
                    .eq_ignore_ascii_case(name.trim())
            })
        });
        let sidebar_query =
            cx.new(|cx| InputState::new(window, cx).placeholder("中文 / English / ID"));
        cx.subscribe_in(
            &sidebar_query,
            window,
            |this, query, event, _, cx| match event {
                InputEvent::Change => {
                    this.sidebar_scroll_handle
                        .set_offset(point(px(0.0), px(0.0)));
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    if let Some(story) = Self::matching_stories(&query.read(cx).value()).first() {
                        this.active_story = *story;
                        this.stage_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                        cx.notify();
                    }
                }
                _ => {}
            },
        )
        .detach();
        let shell_focus = cx.focus_handle();
        window.focus(&shell_focus, cx);
        Self {
            shell_focus,
            sidebar_query,
            active_story: initial_story.unwrap_or(StoryId::Home),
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
            flow_canvas_story: None,
            graph_canvas_story: None,
            viewport3d_story: None,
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
            hold_to_confirm_story: cx.new(|_| HoldToConfirmStory::new()),
            swipe_actions_story: cx.new(|_| SwipeActionsStory::new()),
            reactions_story: cx.new(|_| ReactionsStory::new()),
            confirm_morph_story: cx.new(|_| ConfirmMorphStory::new()),
            stepper_story: cx.new(|_| StepperStory::new()),
            countdown_story: cx.new(|_| CountdownStory::new()),
            usage_meter_story: cx.new(|_| UsageMeterStory::new()),
            onboarding_checklist_story: cx.new(OnboardingChecklistStory::new),
            announcement_bar_story: cx.new(AnnouncementBarStory::new),
            cookie_consent_story: cx.new(CookieConsentStory::new),
            card_story: cx.new(CardStory::new),
            metric_card_story: cx.new(MetricCardStory::new),
            empty_state_story: cx.new(EmptyStateStory::new),
            tree_view_story: cx.new(TreeViewStory::new),
            tree_table_story: cx.new(TreeTableStory::new),
            sortable_data_table_story: cx.new(SortableDataTableStory::new),
            filter_toolbar_story: cx.new(FilterToolbarStory::new),
            reorderable_list_story: cx.new(ReorderableListStory::new),
            timeline_story: cx.new(TimelineStory::new),
            code_block_story: cx.new(CodeBlockStory::new),
            json_viewer_story: cx.new(JsonViewerStory::new),
            image_compare_story: cx.new(ImageCompareStory::new),
            carousel_story: cx.new(CarouselStory::new),
            card_stack_story: cx.new(CardStackStory::new),
            chat_thread_story: cx.new(ChatThreadStory::new),
            comment_thread_story: cx.new(CommentThreadStory::new),
            sparkline_story: cx.new(SparklineStory::new),
            gauge_story: cx.new(GaugeStory::new),
            bar_chart_story: cx.new(BarChartStory::new),
            line_chart_story: cx.new(LineChartStory::new),
            donut_chart_story: cx.new(DonutChartStory::new),
            streamgraph_story: cx.new(StreamgraphStory::new),
            brush_chart_story: cx.new(BrushChartStory::new),
            ridgeline_story: cx.new(RidgelineStory::new),
            treemap_story: cx.new(TreemapStory::new),
            waffle_chart_story: cx.new(WaffleChartStory::new),
            slope_chart_story: cx.new(SlopeChartStory::new),
            activity_heatmap_story: cx.new(ActivityHeatmapStory::new),
            command_palette_story: cx.new(|_| CommandPaletteStory::new()),
            p7_block_stories: P7Block::ALL.map(|block| cx.new(|_| P7BlockStory::new(block))),
            stage_scroll_handle: ScrollHandle::new(),
            sidebar_scroll_handle: ScrollHandle::new(),
            inspector_scroll_handle: ScrollHandle::new(),
            last_frame_at: Instant::now(),
            fps_ema: 60.0,
            rendered_story: None,
            page_transition_generation: 0,
            page_transition_progress: 1.0,
            home_lightfall: Rc::new(std::cell::RefCell::new(crate::lightfall::Lightfall::new())),
            home_reveal: Rc::new(
                (0..crate::home::HOME_SECTIONS)
                    .map(|_| Rc::new(crate::home::RevealCell::default()))
                    .collect(),
            ),
        }
    }

    /// 同时匹配两种语言与稳定 ID；多个词全部命中，空格和连字符可互换。
    fn matching_stories(query: &str) -> Vec<StoryId> {
        let normalized = query.trim().to_lowercase().replace(['-', '_'], " ");
        let terms: Vec<_> = normalized.split_whitespace().collect();
        StoryId::ALL
            .iter()
            .copied()
            .filter(|story| {
                let text = format!(
                    "{} {} {}",
                    story.sidebar_label(Locale::ZhCn),
                    story.title(Locale::EnUs),
                    story.id()
                )
                .to_lowercase()
                .replace(['-', '_'], " ");
                terms.iter().all(|term| text.contains(term))
            })
            .collect()
    }

    /// 在唯一内容入口采样，统一覆盖侧栏、搜索及程序导航；初始页面直接显示。
    /// 从首页进入画廊：切换页面并把焦点交还画廊壳层，保证 Ctrl/⌘K 立即可用。
    pub(crate) fn enter_gallery(
        &mut self,
        story: StoryId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_story = story;
        window.focus(&self.shell_focus, cx);
        cx.notify();
    }

    /// 页面生命周期统一入口：只创建访问过的重型页面，离开时释放 GPU 并暂停布局。
    fn sync_page_resources(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.rendered_story == Some(self.active_story) {
            return;
        }
        if let Some(story) = &self.graph_canvas_story {
            let active = self.active_story == StoryId::GraphCanvas;
            story.update(cx, |story, cx| story.set_active(active, window, cx));
        }
        if self.active_story != StoryId::Viewport3d
            && let Some(story) = &self.viewport3d_story
        {
            story.update(cx, |story, cx| story.release_gpu(window, cx));
        }
        match self.active_story {
            StoryId::FlowCanvas if self.flow_canvas_story.is_none() => {
                self.flow_canvas_story = Some(cx.new(FlowCanvasStory::new));
            }
            StoryId::GraphCanvas if self.graph_canvas_story.is_none() => {
                self.graph_canvas_story = Some(cx.new(GraphCanvasStory::new));
            }
            StoryId::Viewport3d if self.viewport3d_story.is_none() => {
                self.viewport3d_story = Some(cx.new(Viewport3dStory::new));
            }
            _ => {}
        }
    }

    fn sample_page_transition(&mut self, window: &mut Window, cx: &mut Context<Self>) -> f32 {
        if self.rendered_story != Some(self.active_story) {
            if self.rendered_story.is_some() {
                self.page_transition_generation = self.page_transition_generation.wrapping_add(1);
                self.stage_scroll_handle.set_offset(point(px(0.0), px(0.0)));
            }
            self.rendered_story = Some(self.active_story);
        }
        // 每次导航独立的入场 channel，快速 A→B→A 也不会沿用 A 的已完成进度。
        // keyed state 随旧帧淘汰，不缓存旧页面或叠放可交互的离场内容。
        self.page_transition_progress = ArcPresence::new(
            (self.page_transition_generation, "gallery-page-enter"),
            true,
        )
        .animate_initial(self.page_transition_generation != 0)
        .sample(window, cx)
        .progress
        .clamp(0.0, 1.0);
        self.page_transition_progress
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
        let dx = if delta.x != px(0.0) { delta.x } else { delta.y };
        if dx == px(0.0) {
            return true;
        }
        let offset = handle.offset();
        let max_offset = handle.max_offset();
        let min_x = (-max_offset.x).min(px(0.0));
        let next_x = (offset.x + dx).clamp(min_x, px(0.0));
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
        // 诊断用：ARC_GALLERY_FPS_LOG=1 时每 120 帧输出一次平滑帧率。
        if cfg!(debug_assertions) && std::env::var_os("ARC_GALLERY_FPS_LOG").is_some() {
            use std::sync::atomic::{AtomicU64, Ordering};
            static FRAMES: AtomicU64 = AtomicU64::new(0);
            let count = FRAMES.fetch_add(1, Ordering::Relaxed);
            if count.is_multiple_of(120) {
                eprintln!("fps {:>6.1} | frame {:>6.2} ms", self.fps_ema, dt * 1000.0);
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_page_resources(window, cx);
        let page_progress = self.sample_page_transition(window, cx);
        self.update_fps();
        let colors = cx.arc_theme().colors;
        let locale = self.locale;
        let active_story = self.active_story;

        let matched = Self::matching_stories(&self.sidebar_query.read(cx).value());
        let searching = !self.sidebar_query.read(cx).value().trim().is_empty();
        let sidebar_scroll = self.sidebar_scroll_handle.clone();
        let sidebar_list = div()
            .id("gallery-sidebar-scroll")
            .w_full()
            .flex_1()
            .min_h_0()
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
                    .w_full()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    .p(Spacing::S4)
                    .when(matched.is_empty(), |this| {
                        this.child(
                            div()
                                .id("gallery-search-empty")
                                .test_support()
                                .p(Spacing::S3)
                                .text_size(Typography::TEXT_SM)
                                .text_color(colors.text_muted)
                                .child(locale.text(
                                    "未找到组件，试试中文名或英文名",
                                    "No components found. Try another name.",
                                )),
                        )
                    })
                    .children(
                        SidebarGroup::ALL
                            .iter()
                            .copied()
                            .filter(|group| {
                                matched.iter().any(|story| story.sidebar_group() == *group)
                            })
                            .map(|group| {
                                div()
                                    .w_full()
                                    .flex_none()
                                    .flex()
                                    .flex_col()
                                    .gap(Spacing::S1)
                                    .pb(Spacing::S4)
                                    .child(
                                        div()
                                            .px(Spacing::S3)
                                            .py(Spacing::S2)
                                            .text_size(Typography::TEXT_XS)
                                            .font_semibold()
                                            .text_color(colors.text_muted)
                                            .child(group.label(locale)),
                                    )
                                    .children(
                                        matched
                                            .iter()
                                            .copied()
                                            .filter(move |story| story.sidebar_group() == group)
                                            .map(|story| {
                                                let selected = story == active_story;
                                                let hover_bg = colors.surface;
                                                div()
                                                    .id(story.id())
                                                    .test_support()
                                                    .w_full()
                                                    .flex_none()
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
                                                    .when(!selected, |this| {
                                                        this.hover(move |s| s.bg(hover_bg))
                                                    })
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
                                                    .child(story.sidebar_label(locale))
                                            }),
                                    )
                            }),
                    ),
            );

        let sidebar = div()
            .id("gallery-sidebar")
            .test_support()
            .w(px(244.0))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .bg(colors.surface_muted)
            .child(
                div()
                    .id("gallery-search-header")
                    .test_support()
                    .flex_none()
                    .p(Spacing::S4)
                    .pb(Spacing::S2)
                    .flex()
                    .flex_col()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .id("gallery-brand-home")
                            .test_support()
                            .cursor_pointer()
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.active_story = StoryId::Home;
                                cx.notify();
                            }))
                            .text_size(Typography::TEXT_LG)
                            .font_semibold()
                            .text_color(colors.foreground)
                            .child(locale.text("Arc-rs 组件画廊", "Arc-rs Gallery")),
                    )
                    .child(
                        SearchField::new(
                            "gallery-component-search",
                            locale.text("搜索组件", "Search components"),
                            &self.sidebar_query,
                        )
                        .clear_label(locale.text("清空组件搜索", "Clear component search")),
                    )
                    .child(
                        div()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(if searching {
                                format!(
                                    "{} {}",
                                    matched.len(),
                                    locale.text("个结果 · Enter 打开", "results · Enter to open")
                                )
                            } else {
                                locale
                                    .text("Ctrl/⌘ K 快速搜索", "Ctrl/⌘ K to search")
                                    .to_owned()
                            }),
                    ),
            )
            .child(
                arc_ui::Button::new("gallery-home-nav")
                    .label(locale.text("首页", "Home"))
                    .variant(arc_ui::ButtonVariant::Ghost)
                    .selected(active_story == StoryId::Home)
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.active_story = StoryId::Home;
                        cx.notify();
                    })),
            )
            .child(sidebar_list);

        // 公共公告栏直接使用 arc-ui 实现，关闭状态在首页/组件页之间保持。
        // 当前内容为赞助信息，点击动作跳转赞助方站点。
        let announcement = AnnouncementBar::new(
            "gallery-public-announcement",
            [Announcement::new(
                "sponsor",
                locale.text(
                    "本项目由 LaySoai 全力赞助开发",
                    "This project is proudly sponsored by LaySoai",
                ),
            )
            .action(
                AnnouncementAction::new(locale.text("访问 LaySoai ↗", "Visit LaySoai ↗"))
                    .on_click(|_, cx| cx.open_url(crate::home::SPONSOR)),
            )],
        )
        .storage_id("gallery-sponsor")
        .tone(AnnouncementBarTone::Inverted)
        .controls(true);

        // 首页是顶层产品入口，不进入组件画廊的三栏壳层。
        if active_story == StoryId::Home {
            return self
                .render_home_shell(announcement, page_progress, window, cx)
                .into_any_element();
        }

        let toolbar = div()
            .id("gallery-debug-toolbar")
            .test_support()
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
            StoryId::Home => div().w_full().child(self.render_home(window, cx)),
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
                .children(self.flow_canvas_story.clone()),
            StoryId::GraphCanvas => div()
                .w_full()
                .max_w(px(1100.0))
                .mx_auto()
                .pb(Spacing::S12)
                .children(self.graph_canvas_story.clone()),
            StoryId::Viewport3d => div()
                .w_full()
                .max_w(px(1100.0))
                .mx_auto()
                .pb(Spacing::S12)
                .children(self.viewport3d_story.clone()),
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
            StoryId::HoldToConfirm => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.hold_to_confirm_story.clone()),
            StoryId::SwipeActions => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.swipe_actions_story.clone()),
            StoryId::Reactions => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.reactions_story.clone()),
            StoryId::ConfirmMorph => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.confirm_morph_story.clone()),
            StoryId::Stepper => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.stepper_story.clone()),
            StoryId::Countdown => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.countdown_story.clone()),
            StoryId::UsageMeter => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.usage_meter_story.clone()),
            StoryId::OnboardingChecklist => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.onboarding_checklist_story.clone()),
            StoryId::AnnouncementBar => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.announcement_bar_story.clone()),
            StoryId::CookieConsent => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.cookie_consent_story.clone()),
            StoryId::Card => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.card_story.clone()),
            StoryId::MetricCard => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.metric_card_story.clone()),
            StoryId::EmptyState => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.empty_state_story.clone()),
            StoryId::TreeView => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.tree_view_story.clone()),
            StoryId::TreeTable => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.tree_table_story.clone()),
            StoryId::SortableDataTable => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.sortable_data_table_story.clone()),
            StoryId::FilterToolbar => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.filter_toolbar_story.clone()),
            StoryId::ReorderableList => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.reorderable_list_story.clone()),
            StoryId::Timeline => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.timeline_story.clone()),
            StoryId::CodeBlock => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.code_block_story.clone()),
            StoryId::JsonViewer => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.json_viewer_story.clone()),
            StoryId::ImageCompare => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.image_compare_story.clone()),
            StoryId::Carousel => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.carousel_story.clone()),
            StoryId::CardStack => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.card_stack_story.clone()),
            StoryId::ChatThread => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.chat_thread_story.clone()),
            StoryId::CommentThread => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.comment_thread_story.clone()),
            StoryId::Sparkline => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.sparkline_story.clone()),
            StoryId::Gauge => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.gauge_story.clone()),
            StoryId::BarChart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.bar_chart_story.clone()),
            StoryId::LineChart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.line_chart_story.clone()),
            StoryId::DonutChart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.donut_chart_story.clone()),
            StoryId::Streamgraph => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.streamgraph_story.clone()),
            StoryId::BrushChart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.brush_chart_story.clone()),
            StoryId::Ridgeline => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.ridgeline_story.clone()),
            StoryId::Treemap => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.treemap_story.clone()),
            StoryId::WaffleChart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.waffle_chart_story.clone()),
            StoryId::SlopeChart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.slope_chart_story.clone()),
            StoryId::ActivityHeatmap => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.activity_heatmap_story.clone()),
            StoryId::CommandPalette => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.command_palette_story.clone()),
            story @ (StoryId::NotificationCenter
            | StoryId::FileUpload
            | StoryId::OtpInput
            | StoryId::EmptyStates
            | StoryId::PageHeader
            | StoryId::ComparisonTable
            | StoryId::ChangelogFeed) => {
                let index = match story {
                    StoryId::NotificationCenter => 0,
                    StoryId::FileUpload => 1,
                    StoryId::OtpInput => 2,
                    StoryId::EmptyStates => 3,
                    StoryId::PageHeader => 4,
                    StoryId::ComparisonTable => 5,
                    StoryId::ChangelogFeed => 6,
                    _ => unreachable!(),
                };
                div()
                    .w_full()
                    .max_w(px(880.0))
                    .mx_auto()
                    .pb(Spacing::S12)
                    .child(self.p7_block_stories[index].clone())
            }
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
            .test_support()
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
            .id("gallery-root")
            .test_support()
            .track_focus(&self.shell_focus)
            .capture_key_down(
                cx.listener(|this, event: &gpui_kit::KeyDownEvent, window, cx| {
                    let key = &event.keystroke;
                    if key.key.eq_ignore_ascii_case("k")
                        && (key.modifiers.control || key.modifiers.platform)
                    {
                        this.sidebar_query
                            .update(cx, |input, cx| input.focus(window, cx));
                        cx.stop_propagation();
                    } else if key.key == "escape"
                        && this
                            .sidebar_query
                            .read(cx)
                            .focus_handle(cx)
                            .is_focused(window)
                    {
                        this.sidebar_query
                            .update(cx, |input, cx| input.clean(window, cx));
                        cx.stop_propagation();
                    }
                }),
            )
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
                    .child(
                        div()
                            .id("gallery-announcement-region")
                            .test_support()
                            .flex_none()
                            .child(announcement),
                    )
                    .child(toolbar.flex_none())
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
                                    .child(
                                        div().min_w_full().p(Spacing::S6).child(
                                            div()
                                                .id("gallery-page-transition")
                                                .test_support()
                                                .relative()
                                                .top(Spacing::S3 * (1.0 - page_progress))
                                                .opacity(page_progress)
                                                .child(stage),
                                        ),
                                    ),
                            )
                            .when(active_story != StoryId::Home, |s| s.child(inspector)),
                    ),
            )
            .into_any_element()
    }
}

/// 显式启用的首页原生截图：仅修改本进程状态，不注入系统键鼠。
#[cfg(all(debug_assertions, target_os = "windows"))]
pub(crate) fn start_home_preview(view: Entity<GalleryApp>, window: &Window, cx: &gpui_kit::App) {
    let Ok(directory) = std::env::var("ARC_GALLERY_HOME_SHOTS") else {
        return;
    };
    let directory = std::path::PathBuf::from(directory);
    // 调用方预先建好目录，避免普通启动产生文件。
    if !directory.is_dir() {
        return;
    }
    window
        .spawn(cx, async move |cx| {
            let mut records = Vec::new();
            for (name, mode, locale, fraction, wait_ms) in [
                ("home-light", ThemeMode::Light, Locale::ZhCn, 0.0, 700),
                ("home-dark", ThemeMode::Dark, Locale::ZhCn, 0.0, 700),
                ("home-english", ThemeMode::Light, Locale::EnUs, 0.0, 700),
                // 中途采样：证明区块是逐段淡入，而不是瞬间出现。
                ("home-reveal-mid", ThemeMode::Light, Locale::ZhCn, 0.18, 160),
                (
                    "home-capabilities",
                    ThemeMode::Light,
                    Locale::ZhCn,
                    0.30,
                    700,
                ),
                ("home-playground", ThemeMode::Light, Locale::ZhCn, 0.57, 700),
                ("home-install", ThemeMode::Light, Locale::ZhCn, 1.0, 700),
            ] {
                if cx
                    .update(|window, cx| {
                        view.update(cx, |app, cx| {
                            app.active_story = StoryId::Home;
                            app.set_mode(mode, cx);
                            app.locale = locale;
                            set_locale(locale, cx);
                            app.stage_scroll_handle.set_offset(point(
                                px(0.0),
                                -app.stage_scroll_handle.max_offset().y * fraction,
                            ));
                            cx.notify();
                        });
                        window.refresh();
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(wait_ms))
                    .await;
                // 采样真实运行时的入场进度：中途步骤应处于 0..1 之间。
                let reveal = cx
                    .update(|_, cx| {
                        let app = view.read(cx);
                        app.home_reveal[1].progress(cx.reduce_motion())
                    })
                    .unwrap_or(-1.0);
                let path = directory.join(format!("{name}.png"));
                let capture = cx
                    .background_executor()
                    .spawn(async move {
                        std::process::Command::new("python")
                            .arg(
                                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                                    .join("../../.workbuddy/shots/shot.py"),
                            )
                            .arg(path)
                            .arg(std::process::id().to_string())
                            .output()
                    })
                    .await;
                let ok = capture.as_ref().is_ok_and(|o| o.status.success());
                records.push(serde_json::json!({
                    "step": name,
                    "screenshot_ok": ok,
                    "reveal": reveal,
                }));
                if !ok {
                    break;
                }
            }
            let _ = std::fs::write(
                directory.join("home-results.json"),
                serde_json::to_string_pretty(&records).unwrap(),
            );
            let _ = cx.update(|_, cx| cx.quit());
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use arc_motion::{is_reduced_motion, time_scale};
    use gpui_kit::{ElementId, SharedString, TestAppContext, test::TestWindowExt as _};

    use super::*;

    #[gpui_kit::test]
    fn home_is_default_and_links_return_without_losing_component_state(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        let slider = cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).active_story, StoryId::Home);
            // 首页是独立产品壳层：没有组件侧栏、搜索、调试工具条与参数面板。
            assert!(window.try_find("gallery-home-root").is_some());
            assert!(
                window.try_find("home-topbar").is_none(),
                "首页不应再有多余顶栏"
            );
            // 首屏光瀑必须真实挂载，而不是只有一张静态背景。
            assert!(window.try_find("home-hero-lightfall").is_some());
            assert!(window.try_find("gallery-home-content").is_some());
            for chrome in [
                "gallery-sidebar",
                "gallery-debug-toolbar",
                "gallery-inspector-scroll",
            ] {
                assert!(window.try_find(chrome).is_none(), "{chrome} 不应出现在首页");
            }
            view.read(cx).elastic_slider_story.clone()
        });
        cx.update(|window, cx| {
            window.click("home-explore", cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).active_story, StoryId::Button);
            // 进入画廊后，完整组件壳层恢复；首页壳层不再渲染。
            for chrome in ["gallery-sidebar", "gallery-debug-toolbar"] {
                assert!(window.try_find(chrome).is_some(), "{chrome} 应出现在画廊");
            }
            assert!(window.try_find("gallery-home-root").is_none());
            window.click("gallery-home-nav", cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).active_story, StoryId::Home);
            assert!(window.try_find("gallery-home-root").is_some());
            assert!(window.try_find("gallery-sidebar").is_none());
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("gallery-home-content").is_some());
            window.click("home-motion", cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).active_story, StoryId::P0Motion);
            window.click("gallery-brand-home", cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).active_story, StoryId::Home);
            assert_eq!(
                view.read(cx).elastic_slider_story,
                slider,
                "往返首页不得丢失组件状态"
            );
        });
    }

    #[gpui_kit::test]
    fn home_sections_reveal_only_after_entering_viewport(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1200.0), px(700.0)));
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            let reveal = view.read(cx).home_reveal.clone();
            assert!(reveal[0].entered(), "首屏下方的统计区应立即入场");
            assert!(!reveal[5].entered(), "页脚在滚动前不应入场");
        });
        cx.update(|window, cx| {
            let scroll = view.read(cx).stage_scroll_handle.clone();
            scroll.set_offset(point(px(0.0), -scroll.max_offset().y));
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(
                view.read(cx).home_reveal[5].entered(),
                "滚动到底应触发页脚入场"
            );
        });
    }

    #[gpui_kit::test]
    fn heavy_pages_are_lazy_and_preserve_entities_across_navigation(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, vcx) = cx.add_window_view(GalleryApp::new);
        view.read_with(vcx, |app, _| {
            assert!(app.flow_canvas_story.is_none());
            assert!(app.graph_canvas_story.is_none());
            assert!(app.viewport3d_story.is_none());
        });
        vcx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::FlowCanvas;
                app.sync_page_resources(window, cx);
            });
        });
        let first = view.read_with(vcx, |app, _| {
            app.flow_canvas_story.clone().unwrap().entity_id()
        });
        for story in [StoryId::Home, StoryId::FlowCanvas] {
            vcx.update(|window, cx| {
                view.update(cx, |app, cx| {
                    app.active_story = story;
                    app.sync_page_resources(window, cx);
                })
            });
        }
        view.read_with(vcx, |app, _| {
            assert_eq!(app.flow_canvas_story.as_ref().unwrap().entity_id(), first);
            assert!(app.graph_canvas_story.is_none());
            assert!(app.viewport3d_story.is_none());
        });
    }

    #[gpui_kit::test]
    #[ignore = "性能基准：cargo test -p arc-gallery benchmark_story_frames -- --ignored --nocapture"]
    fn benchmark_story_frames(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1440.0), px(900.0)));
        let mut timings = Vec::new();
        for story in StoryId::ALL.iter().copied() {
            let elapsed = cx.update(|window, cx| {
                view.update(cx, |app, cx| {
                    app.active_story = story;
                    cx.notify();
                });
                window.render_frame(cx);
                let start = std::time::Instant::now();
                window.render_frame(cx);
                start.elapsed()
            });
            timings.push((story, elapsed));
        }
        timings.sort_by_key(|(_, elapsed)| std::cmp::Reverse(*elapsed));
        let total: f64 = timings.iter().map(|(_, d)| d.as_secs_f64()).sum();
        eprintln!(
            "story frames: {} total {:.1} ms, avg {:.2} ms",
            timings.len(),
            total * 1000.0,
            total * 1000.0 / timings.len() as f64
        );
        for (story, elapsed) in timings.iter().take(15) {
            eprintln!("{:>9.2} ms  {:?}", elapsed.as_secs_f64() * 1000.0, story);
        }
    }

    #[gpui_kit::test]
    fn home_playground_slider_switch_and_copy_are_interactive(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1200.0), px(800.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| app.set_reduced_motion(true, cx));
            window.render_frame(cx);
            let target = window.find("home-playground").bounds();
            view.read(cx)
                .stage_scroll_handle
                .set_offset(point(px(0.0), -(target.origin.y - px(180.0))));
            window.render_frame(cx);
            assert_eq!(window.find("home-demo-switch").checked(), Some(true));
            window.click("home-demo-switch", cx);
            window.render_frame(cx);
            assert_eq!(window.find("home-demo-switch").checked(), Some(false));
            let thumb =
                ElementId::NamedChild(ElementId::from("home-demo-slider").into(), "thumb".into());
            window.click(thumb.clone(), cx);
            window.press("end", cx);
            window.render_frame(cx);
            assert_eq!(window.find(thumb).value(), Some("100"));
            window.click("home-copy-install", cx);
            assert_eq!(
                cx.read_from_clipboard().and_then(|item| item.text()),
                Some(crate::home::install_command())
            );
        });
    }

    #[gpui_kit::test]
    fn home_sections_scroll_and_render_in_both_locales_and_theme_roundtrip(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        for (width, mode, locale) in [
            (1200.0, ThemeMode::Light, Locale::ZhCn),
            (1200.0, ThemeMode::Dark, Locale::EnUs),
            (800.0, ThemeMode::Light, Locale::ZhCn),
            (640.0, ThemeMode::Dark, Locale::EnUs),
            (1200.0, ThemeMode::Light, Locale::ZhCn),
        ] {
            cx.simulate_resize(gpui_kit::size(px(width), px(800.0)));
            cx.update(|window, cx| {
                view.update(cx, |app, cx| {
                    app.set_mode(mode, cx);
                    app.locale = locale;
                    set_locale(locale, cx);
                    app.set_reduced_motion(true, cx);
                });
                window.render_frame(cx);
                let home = window.find("gallery-home-content").bounds();
                let hero = window.find("home-hero").bounds();
                let stats = window.find("home-statistics").bounds();
                let install = window.find("home-installation").bounds();
                assert!(hero.size.width > px(0.0));
                assert!(hero.size.width <= home.size.width);
                assert!(stats.origin.y >= hero.bottom());
                assert!(install.origin.y > stats.bottom());
                // 公告栏根据换行后的内容测量高度，先完成测量回写帧。
                window.render_frame(cx);
                window.render_frame(cx);
                let banner = window.find("gallery-announcement-region").bounds();
                let scroll = view.read(cx).stage_scroll_handle.clone();
                assert!(scroll.max_offset().y > px(0.0));
                scroll.set_offset(point(px(0.0), -scroll.max_offset().y));
                window.render_frame(cx);
                assert_eq!(window.find("gallery-announcement-region").bounds(), banner);
                scroll.set_offset(point(px(0.0), px(0.0)));
            });
        }
    }

    #[gpui_kit::test]
    fn page_transition_enters_restarts_and_preserves_story_state(cx: &mut TestAppContext) {
        use std::time::Duration;

        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            // 默认页是独立首页，先进画廊再验证组件页切能动效。
            window.click("home-explore", cx);
            window.render_frame(cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        let (slider, entering_y) = cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 1.0);
            let slider = view.read(cx).elastic_slider_story.clone();
            // 进入画廊落在 Button 页；切换到 ActionButton 验证入场动效。
            window.click(StoryId::ActionButton.id(), cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).active_story, StoryId::ActionButton);
            assert_eq!(view.read(cx).page_transition_progress, 0.0);
            let entering_y = window.find("gallery-page-transition").bounds().origin.y;
            (slider, entering_y)
        });
        cx.executor().advance_clock(Duration::from_millis(60));
        cx.update(|window, cx| {
            window.render_frame(cx);
            let app = view.read(cx);
            assert!(app.page_transition_progress > 0.0 && app.page_transition_progress < 1.0);
            let generation = app.page_transition_generation;
            assert!(window.find("gallery-page-transition").bounds().origin.y < entering_y);
            // 同页点击不重播，动画途中跳到下一页则立即以新 channel 入场。
            window.click(StoryId::ActionButton.id(), cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_generation, generation);
            window.click(StoryId::Button.id(), cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 0.0);
            window.click(StoryId::ActionButton.id(), cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 0.0);
            assert_eq!(view.read(cx).page_transition_generation, generation + 2);
            assert_eq!(view.read(cx).elastic_slider_story, slider);
        });
        cx.executor().advance_clock(Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 1.0);
        });
    }

    #[gpui_kit::test]
    fn page_transition_honors_slow_motion_and_reduced_motion(cx: &mut TestAppContext) {
        use std::time::Duration;

        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            // 默认页是独立首页，先进画廊再验证慢放与减弱动画。
            window.click("home-explore", cx);
            window.render_frame(cx);
            view.update(cx, |app, cx| app.set_slow_mo(true, cx));
            window.click(StoryId::Button.id(), cx);
            window.render_frame(cx);
        });
        cx.executor().advance_clock(Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            let progress = view.read(cx).page_transition_progress;
            assert!(
                progress > 0.0 && progress < 1.0,
                "慢放不应在300ms内结束: {progress}"
            );
            view.update(cx, |app, cx| app.set_reduced_motion(true, cx));
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 1.0);
            window.click(StoryId::ActionButton.id(), cx);
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 1.0);
            view.update(cx, |app, cx| {
                app.set_slow_mo(false, cx);
                app.set_reduced_motion(false, cx);
            });
            window.render_frame(cx);
            // 关闭减弱动画后，已经显示的页面不应倒退到入场起点。
            assert_eq!(view.read(cx).page_transition_progress, 1.0);
        });
    }

    #[test]
    fn sidebar_search_matches_both_languages_ids_and_multiple_terms() {
        assert_eq!(GalleryApp::matching_stories("  ").len(), StoryId::ALL.len());
        for query in [
            "弹性滑块",
            "ELASTIC SLIDER",
            "elastic-slider",
            "elastic_slider",
            "弹性 slider",
        ] {
            assert_eq!(
                GalleryApp::matching_stories(query),
                vec![StoryId::ElasticSlider]
            );
        }
        assert!(GalleryApp::matching_stories("slider").len() >= 3);
        assert!(GalleryApp::matching_stories("不存在的组件xyz").is_empty());
    }

    #[gpui_kit::test]
    fn sidebar_search_filters_navigates_clears_and_stays_fixed(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            // 默认页是独立首页，先进画廊再验证侧栏快捷搜索。
            window.click("home-explore", cx);
            window.render_frame(cx);
            window.render_frame(cx);
            window.press("ctrl-k", cx);
            let query = view.read(cx).sidebar_query.clone();
            assert!(query.read(cx).focus_handle(cx).is_focused(window));
            query.update(cx, |input, cx| {
                input.set_value("elastic-slider", window, cx)
            });
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
        });
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(300));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find(StoryId::Button.id()).is_none());
            window.click(StoryId::ElasticSlider.id(), cx);
            assert_eq!(view.read(cx).active_story, StoryId::ElasticSlider);
            window.click(
                ElementId::NamedChild(
                    ElementId::from("gallery-component-search").into(),
                    "clear-btn".into(),
                ),
                cx,
            );
            assert!(view.read(cx).sidebar_query.read(cx).value().is_empty());
            let query = view.read(cx).sidebar_query.clone();
            query.update(cx, |input, cx| input.set_value("no-match-xyz", window, cx));
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(window.try_find("gallery-search-empty").is_some());
            let query = view.read(cx).sidebar_query.clone();
            query.update(cx, |input, cx| input.set_value("开关", window, cx));
            window.press("ctrl-k", cx);
            window.press("enter", cx);
        });
        cx.update(|window, cx| {
            assert_eq!(view.read(cx).active_story, StoryId::Switch);
            window.render_frame(cx);
            assert_eq!(view.read(cx).page_transition_progress, 0.0);
            window.press("escape", cx);
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(view.read(cx).sidebar_query.read(cx).value().is_empty());
            assert!(window.try_find(StoryId::Button.id()).is_some());
            let header = window.find("gallery-search-header").bounds();
            view.read(cx)
                .sidebar_scroll_handle
                .set_offset(point(px(0.0), px(-800.0)));
            window.render_frame(cx);
            assert_eq!(window.find("gallery-search-header").bounds(), header);
        });
    }

    #[test]
    fn sidebar_registry_has_unique_localized_entries_in_functional_groups() {
        let mut seen = std::collections::HashSet::new();
        for group in SidebarGroup::ALL {
            let entries: Vec<_> = StoryId::ALL
                .iter()
                .copied()
                .filter(|story| story.sidebar_group() == *group)
                .collect();
            assert!(!entries.is_empty(), "empty sidebar group: {group:?}");
            for story in entries {
                assert!(seen.insert(story), "duplicate sidebar entry: {story:?}");
                let label = story.sidebar_label(Locale::ZhCn);
                assert!(!label.is_empty());
                assert!(!label.chars().any(|ch| ch.is_ascii_alphabetic()), "{label}");
                assert!(!label.contains('·'));
                assert_eq!(story.sidebar_label(Locale::EnUs), story.title(Locale::EnUs));
            }
        }
        assert_eq!(seen.len(), StoryId::ALL.len());
        assert_eq!(StoryId::Button.sidebar_label(Locale::ZhCn), "按钮");
        assert_eq!(
            StoryId::EmptyStates.sidebar_label(Locale::ZhCn),
            "空状态区块"
        );
        assert_eq!(StoryId::Switch.sidebar_group(), SidebarGroup::FormControls);
        assert_eq!(
            StoryId::ToastStack.sidebar_group(),
            SidebarGroup::TextFeedback
        );
    }

    #[gpui_kit::test]
    fn sidebar_grouped_navigation_scrolls_and_switches_story(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            window.render_frame(cx);
            // 默认页是独立首页，先进画廊再验证侧栏分组导航。
            window.click("home-explore", cx);
            window.render_frame(cx);
            window.render_frame(cx);
            let button = window.find(StoryId::Button.id()).bounds();
            let action = window.find(StoryId::ActionButton.id()).bounds();
            assert!(action.origin.y > button.origin.y);
            assert!((action.size.height - button.size.height).abs() < px(0.5));
            let target = window.find(StoryId::EmptyStates.id()).bounds();
            let scroll = view.read(cx).sidebar_scroll_handle.clone();
            assert!(scroll.max_offset().y > px(0.0));
            scroll.set_offset(point(px(0.0), -(target.origin.y - px(120.0))));
            window.render_frame(cx);
            window.click(StoryId::EmptyStates.id(), cx);
            assert_eq!(view.read(cx).active_story, StoryId::EmptyStates);
        });
    }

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
            // 默认页是独立首页，先进画廊再验证调试工具条。
            window.click("home-explore", cx);
            window.render_frame(cx);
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
    fn p7_pages_render_in_both_locales_and_theme_roundtrip(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Violet, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Light] {
            for locale in [Locale::ZhCn, Locale::EnUs] {
                for story in [
                    StoryId::NotificationCenter,
                    StoryId::FileUpload,
                    StoryId::OtpInput,
                    StoryId::EmptyStates,
                    StoryId::PageHeader,
                    StoryId::ComparisonTable,
                    StoryId::ChangelogFeed,
                ] {
                    view.update(cx, |app, cx| {
                        app.active_story = story;
                        app.set_mode(mode, cx);
                        set_locale(locale, cx);
                        cx.notify();
                    });
                    cx.update(|w, cx| w.render_frame(cx));
                }
            }
        }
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
            // 分组后侧边栏条目大多在首屏折叠区外，侧边栏交互由
            // `sidebar_grouped_navigation_scrolls_and_switches_story` 专门覆盖；
            // 这里直接切换到 Switch 验证文档页往返与全量渲染不崩溃。
            view.update(cx, |app, cx| {
                app.active_story = StoryId::Switch;
                cx.notify();
            });
            window.render_frame(cx);
            // Toggle Preview <-> Code tab on Switch doc page and back to Preview
            window.click("doc-tab-code-switch", cx);
            window.click("doc-copy-preview-switch", cx);
            window.click("doc-tab-preview-switch", cx);

            // Switch through every story (including items scrolled below the fold) to verify
            // none panic on render.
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
