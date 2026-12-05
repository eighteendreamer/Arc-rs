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
    Styled, TestSupportExt as _, Window, assets::IconName, base::StyledExt as _, div, point,
    prelude::*, px,
};

use crate::stories::{
    SidebarGroup, StoryId,
    accordion::AccordionStory,
    accordion_gallery::AccordionGalleryStory,
    action_button::ActionButtonStory,
    action_swap::ActionSwapStory,
    activity_heatmap::ActivityHeatmapStory,
    ai_orb::AiOrbStory,
    alert::AlertStory,
    animated_counter::AnimatedCounterStory,
    announcement_bar::AnnouncementBarStory,
    avatar::AvatarStory,
    avatar_group::AvatarGroupStory,
    badge::BadgeStory,
    bar_chart::BarChartStory,
    billing_toggle::BillingToggleStory,
    bottom_sheet::BottomSheetStory,
    branched_menu::BranchedMenuStory,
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
    commit::CommitStory,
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
    fold_text::FoldTextStory,
    folder::FolderStory,
    folder_float::FolderFloatStory,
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
    lattice_loader::LatticeLoaderStory,
    line_chart::LineChartStory,
    mention_input::MentionInputStory,
    metric_card::MetricCardStory,
    money_input::MoneyInputStory,
    morph_select::MorphSelectStory,
    multi_select::MultiSelectStory,
    music_player::MusicPlayerStory,
    number_field::NumberFieldStory,
    onboarding_checklist::OnboardingChecklistStory,
    option_wheel::OptionWheelStory,
    p0_motion::P0MotionStory,
    p7_blocks::{P7Block, P7BlockStory},
    pagination::PaginationStory,
    password_field::PasswordFieldStory,
    password_strength::PasswordStrengthStory,
    phone_input::PhoneInputStory,
    popover::PopoverStory,
    progress::ProgressStory,
    pulse_heart::PulseHeartStory,
    radio_cards::RadioCardsStory,
    radio_group::RadioGroupStory,
    range_histogram_slider::RangeHistogramSliderStory,
    rating::RatingStory,
    reactions::ReactionsStory,
    reflective_card::ReflectiveCardStory,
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
    slide_commit::SlideCommitStory,
    slider::SliderStory,
    slope_chart::SlopeChartStory,
    slot_text::SlotTextStory,
    sortable_data_table::SortableDataTableStory,
    sparkline::SparklineStory,
    split_button::SplitButtonStory,
    spring_check::SpringCheckStory,
    stepper::StepperStory,
    streamgraph::StreamgraphStory,
    stroke_text::StrokeTextStory,
    swipe_actions::SwipeActionsStory,
    swipe_row::SwipeRowStory,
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
    pub music_player_story: Entity<MusicPlayerStory>,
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
    pub stroke_text_story: Entity<StrokeTextStory>,
    pub fold_text_story: Entity<FoldTextStory>,
    pub folder_float_story: Entity<FolderFloatStory>,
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
    pub swipe_row_story: Entity<SwipeRowStory>,
    pub slide_commit_story: Entity<SlideCommitStory>,
    pub reactions_story: Entity<ReactionsStory>,
    pub confirm_morph_story: Entity<ConfirmMorphStory>,
    pub stepper_story: Entity<StepperStory>,
    pub countdown_story: Entity<CountdownStory>,
    pub lattice_loader_story: Entity<LatticeLoaderStory>,
    pub usage_meter_story: Entity<UsageMeterStory>,
    pub onboarding_checklist_story: Entity<OnboardingChecklistStory>,
    pub announcement_bar_story: Entity<AnnouncementBarStory>,
    pub cookie_consent_story: Entity<CookieConsentStory>,
    pub pulse_heart_story: Entity<PulseHeartStory>,
    pub spring_check_story: Entity<SpringCheckStory>,
    pub ai_orb_story: Entity<AiOrbStory>,
    pub folder_story: Entity<FolderStory>,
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
    pub commit_story: Entity<CommitStory>,
    pub json_viewer_story: Entity<JsonViewerStory>,
    pub image_compare_story: Entity<ImageCompareStory>,
    pub carousel_story: Entity<CarouselStory>,
    pub accordion_gallery_story: Entity<AccordionGalleryStory>,
    pub option_wheel_story: Entity<OptionWheelStory>,
    pub reflective_card_story: Entity<ReflectiveCardStory>,
    pub branched_menu_story: Entity<BranchedMenuStory>,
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
            music_player_story: cx.new(|_| MusicPlayerStory::new()),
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
            stroke_text_story: cx.new(|cx| StrokeTextStory::new(window, cx)),
            fold_text_story: cx.new(|cx| FoldTextStory::new(window, cx)),
            folder_float_story: cx.new(|cx| FolderFloatStory::new(window, cx)),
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
            swipe_row_story: cx.new(|_| SwipeRowStory::new()),
            slide_commit_story: cx.new(|_| SlideCommitStory::new()),
            reactions_story: cx.new(|_| ReactionsStory::new()),
            confirm_morph_story: cx.new(|_| ConfirmMorphStory::new()),
            stepper_story: cx.new(|_| StepperStory::new()),
            countdown_story: cx.new(|_| CountdownStory::new()),
            lattice_loader_story: cx.new(|_| LatticeLoaderStory::new()),
            usage_meter_story: cx.new(|_| UsageMeterStory::new()),
            onboarding_checklist_story: cx.new(OnboardingChecklistStory::new),
            announcement_bar_story: cx.new(AnnouncementBarStory::new),
            cookie_consent_story: cx.new(CookieConsentStory::new),
            pulse_heart_story: cx.new(|_| PulseHeartStory::new()),
            spring_check_story: cx.new(|_| SpringCheckStory::new()),
            ai_orb_story: cx.new(|_| AiOrbStory::new()),
            folder_story: cx.new(|cx| FolderStory::new(window, cx)),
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
            commit_story: cx.new(|_| CommitStory::new()),
            json_viewer_story: cx.new(JsonViewerStory::new),
            image_compare_story: cx.new(ImageCompareStory::new),
            carousel_story: cx.new(CarouselStory::new),
            accordion_gallery_story: cx.new(|_| AccordionGalleryStory::new()),
            option_wheel_story: cx.new(|_| OptionWheelStory::new()),
            reflective_card_story: cx.new(|_| ReflectiveCardStory::new()),
            branched_menu_story: cx.new(|_| BranchedMenuStory::new()),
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
            .flex()
            .items_center()
            .h(px(28.0))
            .px(Spacing::S3)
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

    /// 强调色色点：颜色本身就是标签，当前色由外圈描边表示。
    fn render_accent_dot(
        accent: Accent,
        active: bool,
        id: &'static str,
        mode: ThemeMode,
        cx: &mut Context<Self>,
    ) -> gpui_kit::AnyElement {
        let colors = cx.arc_theme().colors;
        // 色点使用该强调色在「当前模式」下的实色，切换主题后仍然准确。
        let swatch = arc_tokens::ArcColors::resolve(mode, accent).accent_strong;
        let hover_bg = colors.surface_muted;
        div()
            .id(id)
            .test_support()
            .flex()
            .items_center()
            .justify_center()
            .size(px(24.0))
            .flex_none()
            .rounded(Radii::PILL)
            .border_1()
            .border_color(if active {
                colors.foreground
            } else {
                gpui_kit::Hsla::transparent_black()
            })
            .hover(move |s| s.bg(hover_bg))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.set_accent(accent, cx)))
            .child(div().size(px(12.0)).rounded(Radii::PILL).bg(swatch))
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
        // 键值行靠间距分组，不再每行描一条线：六条横线把窄面板切成了表格，
        // 反而比内容更显眼。
        div()
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap(Spacing::S3)
            .text_size(Typography::TEXT_XS)
            .child(div().flex_none().text_color(colors.text_muted).child(key))
            .child(
                div()
                    .min_w_0()
                    .text_color(colors.foreground)
                    .child(val.into()),
            )
            .into_any_element()
    }
}

impl Render for GalleryApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_page_resources(window, cx);
        let page_progress = self.sample_page_transition(window, cx);
        self.update_fps();
        // 组件演示（如主题切换器）会直接安装全局主题；工具栏与检查器
        // 以主题令牌为准同步，避免标签还写着“浅色”而界面已经变暗。
        self.mode = cx.arc_theme().mode;
        let colors = cx.arc_theme().colors;
        let locale = self.locale;
        let active_story = self.active_story;
        // 窄窗口先收起参数面板、再收窄侧栏：三栏硬挤会把文档压成一列
        // 200px 宽的字条，滚动和点击都变得难受。
        let window_width = f32::from(window.viewport_size().width);
        let show_inspector = active_story != StoryId::Home && window_width >= 1120.0;
        let sidebar_width = if window_width < 1000.0 {
            px(208.0)
        } else {
            px(244.0)
        };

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
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .gap(Spacing::S1)
                    // 顶部不再重新加 16px：首页行已经用同一内边距收口，
                    // 两段留白叠在一起会让搜索区与列表之间空出一个小洞。
                    .px(Spacing::S4)
                    .pt(Spacing::S2)
                    .pb(Spacing::S6)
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
                                                    .flex()
                                                    .items_center()
                                                    .h(px(34.0))
                                                    .px(Spacing::S3)
                                                    .rounded(Radii::CONTROL)
                                                    // 选中用强调色淡底，悬停用白色底：
                                                    // 两者不再共用同一个颜色，扫一眼就能分清
                                                    // “我点过它”和“鼠标在这里”。
                                                    .bg(if selected {
                                                        colors.accent_subtle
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
                                                    .when(selected, |this| this.font_medium())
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
            .w(sidebar_width)
            .flex_none()
            .h_full()
            // 分隔线放在整个侧栏上，而不是只放滚动列表：否则品牌与搜索区
            // 旁边缺一条线，看上去像侧栏在这半截“断开”了。
            .border_r_1()
            .border_color(colors.border)
            .flex()
            .flex_col()
            .bg(colors.surface_muted)
            .child(
                div()
                    .id("gallery-search-header")
                    .test_support()
                    .flex_none()
                    .px(Spacing::S4)
                    .pt(Spacing::S4)
                    .pb(Spacing::S3)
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
                    // 标签与快捷键同一行：原来“搜索组件”在输入框上方、
                    // “Ctrl/⌘ K”在下方，两条提示夹着一个控件，读起来很散。
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("搜索组件", "Search components"))
                            .child("Ctrl/⌘ K"),
                    )
                    .child(
                        SearchField::new(
                            "gallery-component-search",
                            locale.text("中文 / English / ID", "Chinese / English / ID"),
                            &self.sidebar_query,
                        )
                        .clear_label(locale.text("清空组件搜索", "Clear component search")),
                    )
                    .when(searching, |this| {
                        this.child(
                            div()
                                .text_size(Typography::TEXT_XS)
                                .text_color(colors.text_muted)
                                .child(format!(
                                    "{} {}",
                                    matched.len(),
                                    locale.text("个结果 · Enter 打开", "results · Enter to open")
                                )),
                        )
                    }),
            )
            .child(
                div().flex_none().px(Spacing::S4).pb(Spacing::S2).child(
                    // 首页与组件条目使用同一行度量，避免它看起来像一个
                    // 混进导航列表里的按钮。
                    div()
                        .id("gallery-home-nav")
                        .test_support()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(Spacing::S2)
                        .h(px(34.0))
                        .px(Spacing::S3)
                        .rounded(Radii::CONTROL)
                        .bg(if active_story == StoryId::Home {
                            colors.accent_subtle
                        } else {
                            gpui_kit::Hsla::transparent_black()
                        })
                        .when(active_story != StoryId::Home, |this| {
                            this.hover(move |s| s.bg(colors.surface))
                        })
                        .text_size(Typography::TEXT_SM)
                        .text_color(if active_story == StoryId::Home {
                            colors.accent_strong
                        } else {
                            colors.text_secondary
                        })
                        .when(active_story == StoryId::Home, |this| this.font_medium())
                        .cursor_pointer()
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.active_story = StoryId::Home;
                            cx.notify();
                        }))
                        .child(gpui_kit::component::Icon::new(IconName::House).text_size(px(16.0)))
                        .child(locale.text("首页", "Home")),
                ),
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
        // 浅底细条：公告是背景信息，不该比页面内容更抢眼；深色反白条会让
        // 窗口顶部出现一条比标题栏还重的黑带。
        .tone(AnnouncementBarTone::Neutral)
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
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(Spacing::S3)
            .px(Spacing::S6)
            .py(px(6.0))
            .bg(colors.surface)
            .border_b_1()
            .border_color(colors.border)
            // 左：界面状态（语言 / 主题 / 动效）。主题与语言是「值切换」，
            // 状态写在标签上，不再高亮成一片胶囊；慢放与减弱动画是「开关」，
            // 才使用强调色激活态，避免整条工具栏都在抢注意力。
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(Self::render_pill_button(
                        "toggle-locale",
                        locale.toggle_label(),
                        false,
                        |this, _, cx| this.toggle_locale(cx),
                        cx,
                    ))
                    .child(Self::render_pill_button(
                        "toggle-theme",
                        if self.mode.is_dark() {
                            locale.text("深色", "Dark")
                        } else {
                            locale.text("浅色", "Light")
                        },
                        false,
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
                        locale.text("减弱动画", "Reduce Motion"),
                        self.reduced_motion,
                        |this, _, cx| this.set_reduced_motion(!this.reduced_motion, cx),
                        cx,
                    )),
            )
            // 右：强调色。色点比八个颜色名更好扫读，当前色名放在组标签里，
            // 既保留语义又不把工具栏撑成两行。
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(Spacing::S2)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .text_size(Typography::TEXT_XS)
                            .text_color(colors.text_muted)
                            .child(locale.text("强调色", "Accent"))
                            .child(
                                div()
                                    .text_color(colors.foreground)
                                    .child(Self::accent_label(self.accent, locale)),
                            ),
                    )
                    .child(div().flex().items_center().gap(px(2.0)).children(
                        Accent::ALL.iter().copied().map(|accent| {
                            let active = accent == self.accent;
                            Self::render_accent_dot(accent, active, accent.name(), self.mode, cx)
                        }),
                    ))
                    .when(
                        cfg!(debug_assertions) && std::env::var_os("ARC_GALLERY_FPS_LOG").is_some(),
                        |this| {
                            this.child(
                                div()
                                    .pl(Spacing::S2)
                                    .text_size(Typography::TEXT_XS)
                                    .text_color(colors.text_muted)
                                    .child(format!("{:.0} FPS", self.fps_ema)),
                            )
                        },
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
            StoryId::MusicPlayer => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.music_player_story.clone()),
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
            StoryId::FolderFloat => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.folder_float_story.clone()),
            StoryId::FoldText => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.fold_text_story.clone()),
            StoryId::StrokeText => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.stroke_text_story.clone()),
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
            StoryId::SwipeRow => div().w_full().min_w_0().child(self.swipe_row_story.clone()),
            StoryId::SlideCommit => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.slide_commit_story.clone()),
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
            StoryId::LatticeLoader => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.lattice_loader_story.clone()),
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
            StoryId::PulseHeart => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.pulse_heart_story.clone()),
            StoryId::SpringCheck => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.spring_check_story.clone()),
            StoryId::AiOrb => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.ai_orb_story.clone()),
            StoryId::Folder => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.folder_story.clone()),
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
            StoryId::Commit => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.commit_story.clone()),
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
            StoryId::AccordionGallery => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.accordion_gallery_story.clone()),
            StoryId::OptionWheel => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.option_wheel_story.clone()),
            StoryId::ReflectiveCard => div()
                .w_full()
                .max_w(px(880.0))
                .mx_auto()
                .pb(Spacing::S12)
                .child(self.reflective_card_story.clone()),
            StoryId::BranchedMenu => div()
                .w_full()
                .min_w_0()
                .child(self.branched_menu_story.clone()),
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
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_size(Typography::TEXT_XS)
                                    .font_semibold()
                                    .text_color(colors.text_muted)
                                    .child(locale.text("页面结构", "Page structure"))
                                    .child(format!("{}", toc_items.len())),
                            )
                            // 静态结构概览：编号 + 文字，不再画一条左侧导轨——
                            // 那看起来像可点击的目录，点下去却没有反应。
                            .child(div().flex().flex_col().gap(px(5.0)).children(
                                toc_items.into_iter().enumerate().map(|(index, label)| {
                                    div()
                                        .flex()
                                        .items_baseline()
                                        .gap(Spacing::S2)
                                        .child(
                                            div()
                                                .w(px(16.0))
                                                .flex_none()
                                                .text_size(px(10.0))
                                                .text_color(colors.border_strong)
                                                .child(format!("{:02}", index + 1)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(Typography::TEXT_XS)
                                                .text_color(colors.text_secondary)
                                                .child(label),
                                        )
                                }),
                            )),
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
            .flex_col()
            .bg(colors.background)
            .text_color(colors.foreground)
            // 公告条横跨整个窗口，而不是只压在内容区上：宽度不一致会在
            // 侧栏与内容之间切出一道断口，看起来像两条不同的顶栏拼在一起。
            .child(
                div()
                    .id("gallery-announcement-region")
                    .test_support()
                    .flex_none()
                    .w_full()
                    .child(announcement),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_row()
                    .child(sidebar)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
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
                                    .when(show_inspector, |s| s.child(inspector)),
                            ),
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
    fn reported_pages_do_not_keep_animating_initial_layout(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(1100.0)));
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for (story, id) in [
                (StoryId::MultiSelect, "story-multi-select-features"),
                (StoryId::MorphSelect, "story-morph-select-status"),
                (StoryId::TagInput, "story-tag-input-topics"),
                (StoryId::ChipGroup, "story-chip-group-topics"),
                (StoryId::MoneyInput, "story-money-input-pledge"),
                (StoryId::PhoneInput, "story-phone-input-main"),
                (StoryId::DatePicker, "story-date-picker"),
                (StoryId::AnnouncementBar, "story-announcement-bar-main"),
            ] {
                view.update(cx, |app, cx| {
                    app.active_story = story;
                    app.set_mode(mode, cx);
                    app.set_reduced_motion(false, cx);
                    cx.notify();
                });
                // 允许自然尺寸测量落位，但不推进时钟。只比较相对预览位置，排除宿主导航位移。
                let first = cx.update(|w, cx| {
                    w.render_frame(cx);
                    w.render_frame(cx);
                    w.render_frame(cx);
                    let b = w.find(id).bounds();
                    (
                        b.size,
                        b.origin - w.find("gallery-page-transition").bounds().origin,
                    )
                });
                for _ in 0..24 {
                    cx.executor()
                        .advance_clock(std::time::Duration::from_millis(16));
                    cx.update(|w, cx| {
                        w.render_frame(cx);
                        let b = w.find(id).bounds();
                        assert_eq!(
                            (
                                b.size,
                                b.origin - w.find("gallery-page-transition").bounds().origin
                            ),
                            first,
                            "{story:?} 挂载后不应继续追逐估算尺寸"
                        );
                    });
                }
            }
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
            let expected = vec![StoryId::ElasticSlider];
            assert_eq!(GalleryApp::matching_stories(query), expected);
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

    #[gpui_kit::test]
    fn command_palette_sidebar_navigation_open_select_and_return(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
            arc_ui::install_overlay_layer(cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            cx.update(|window, cx| {
                install_arc_theme(mode, Accent::Neutral, cx);
                view.update(cx, |app, cx| {
                    app.active_story = StoryId::Tooltip;
                    cx.notify();
                });
                window.render_frame(cx);
                let query = view.read(cx).sidebar_query.clone();
                query.update(cx, |input, cx| input.set_value("命令面板", window, cx));
                window.render_frame(cx);
                window.click(StoryId::CommandPalette.id(), cx);
                window.render_frame(cx);
                window.simulate_next_frame(cx);
                window.render_frame(cx);
                assert_eq!(view.read(cx).active_story, StoryId::CommandPalette);
                window.click("open-command-palette", cx);
                window.render_frame(cx);
                window.simulate_next_frame(cx);
                window.render_frame(cx);
            });
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(700));
            cx.update(|window, cx| {
                window.render_frame(cx);
                window.input("settings", cx);
                window.render_frame(cx);
            });
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(700));
            cx.update(|window, cx| {
                window.render_frame(cx);
                window.press("enter", cx);
                window.render_frame(cx);
                // 命令只回传选择，不关闭宿主画廊。
                assert_eq!(view.read(cx).active_story, StoryId::CommandPalette);
            });
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(400));
            cx.update(|window, cx| {
                window.render_frame(cx);
                window.click("open-command-palette", cx);
                window.render_frame(cx);
                window.simulate_next_frame(cx);
                window.render_frame(cx);
                window.press("escape", cx);
                window.render_frame(cx);
            });
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(400));
            cx.update(|window, cx| window.render_frame(cx));
        }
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
    fn gallery_chrome_spans_window_and_accent_dots_switch_palette(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1200.0), px(900.0)));
        cx.update(|window, cx| {
            window.render_frame(cx);
            // 首页没有调试工具条，先进画廊。
            window.click("home-explore", cx);
            window.render_frame(cx);
            window.render_frame(cx);

            // 公告条必须横跨整个窗口，并且压在侧栏上方，而不是只盖住内容区。
            let banner = window.find("gallery-announcement-region").bounds();
            let root = window.find("gallery-root").bounds();
            assert!(
                (banner.size.width - root.size.width).abs() <= px(1.0),
                "公告条应铺满窗口：banner={banner:?} root={root:?}"
            );
            let sidebar = window.find("gallery-sidebar").bounds();
            assert!(banner.bottom() <= sidebar.top());

            // 工具条在 1200 宽下保持单行，强调色色点全部落在工具条内。
            let toolbar = window.find("gallery-debug-toolbar").bounds();
            assert!(
                toolbar.size.height <= px(56.0),
                "工具条不应换行：{toolbar:?}"
            );
            for accent in Accent::ALL {
                let dot = window.find(SharedString::from(accent.name())).bounds();
                assert!(
                    dot.top() >= toolbar.top() && dot.bottom() <= toolbar.bottom(),
                    "{accent:?} 色点应位于工具条内：{dot:?}"
                );
            }

            // 色点就是强调色开关。
            window.click("violet", cx);
            window.render_frame(cx);
        });
        cx.read(|cx| assert_eq!(view.read(cx).accent, Accent::Violet));

        // 窄窗口先收起参数面板、缩窄侧栏，把宽度留给文档本身。
        cx.simulate_resize(gpui_kit::size(px(760.0), px(900.0)));
        cx.update(|window, cx| {
            window.render_frame(cx);
            assert!(
                window.try_find("gallery-inspector-scroll").is_none(),
                "窄窗口应收起参数面板"
            );
            assert_eq!(
                window.find("gallery-sidebar").bounds().size.width,
                px(208.0)
            );
            let frame = window.find("doc-preview-frame-button").bounds();
            assert!(
                frame.size.width >= px(400.0),
                "文档区不应被三栏挤成窄条：{frame:?}"
            );
        });
    }

    #[gpui_kit::test]
    fn graph_page_shows_one_canvas_and_stress_levels_render(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::GraphCanvas;
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(
                window.try_find("graph-canvas-container").is_some(),
                "图谱页应有主画布容器"
            );
            assert!(
                window.try_find("graph-gpu-container").is_none(),
                "GPU 对照面板默认不显示，避免出现第二个空容器"
            );
            // 画布必须完整落在固定预览框内，不能像之前那样被裁成一条空带。
            let frame = window.find("doc-preview-frame-graph-canvas").bounds();
            let canvas = window.find("graph-canvas-container").bounds();
            assert!(
                canvas.bottom() <= frame.bottom() && canvas.top() >= frame.top(),
                "主画布应完整位于预览框内：canvas={canvas:?} frame={frame:?}"
            );
            // 三档压力图逐级切换并渲染，确保布局线程与画布重建不崩。
            for _ in 0..2 {
                window.click("story-graph-stress", cx);
                window.render_frame(cx);
                window.render_frame(cx);
                let canvas = window.find("graph-canvas-container").bounds();
                assert!(
                    canvas.bottom() <= frame.bottom(),
                    "切换压力图后画布仍应完整"
                );
            }
            window.click("story-graph-stress", cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn action_swap_page_renders_all_three_pills_inside_preview(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ActionSwap;
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-action-swap").bounds();
            for id in ["story-swap-fold", "story-swap-labelled", "story-swap-quiet"] {
                let bounds = window.find(id).bounds();
                assert!(
                    bounds.size.width > px(40.0) && bounds.size.height > px(20.0),
                    "{id} 应有可见尺寸：{bounds:?}"
                );
                assert!(
                    bounds.top() >= frame.top() && bounds.bottom() <= frame.bottom(),
                    "{id} 应位于预览框内：{bounds:?} frame={frame:?}"
                );
            }
        });
    }

    #[gpui_kit::test]
    fn elastic_slider_demo_has_room_to_breathe(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ElasticSlider;
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-elastic-slider").bounds();
            assert_eq!(frame.size.height, px(560.0), "弹性滑块应使用 Large 档");
            let demo = window.find("elastic-slider-demo").bounds();
            assert!(demo.size.width >= px(400.0), "滑块不应被压成窄条：{demo:?}");
            assert!(
                demo.top() >= frame.top() && demo.bottom() <= frame.bottom(),
                "演示卡应完整落在预览框内：{demo:?} frame={frame:?}"
            );
        });
    }

    #[gpui_kit::test]
    fn toast_stack_demo_uses_one_surface_for_controls_and_toasts(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ToastStack;
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            assert!(
                window
                    .try_find("doc-preview-controls-toast-stack")
                    .is_none(),
                "控制区不应再单独占一条"
            );
            let surface = window.find("toast-stack-surface").bounds();
            let frame = window.find("doc-preview-frame-toast-stack").bounds();
            assert!(
                surface.top() >= frame.top() && surface.bottom() <= frame.bottom(),
                "展示容器应在预览框内：{surface:?} frame={frame:?}"
            );
            // 操作按钮必须落在展示容器里，而不是另一条独立的控制条。
            let button = window.find("toast-push-success").bounds();
            assert!(
                button.top() >= surface.top()
                    && button.bottom() <= surface.bottom()
                    && button.left() >= surface.left()
                    && button.right() <= surface.right(),
                "操作按钮应与通知区同处一个容器：{button:?} surface={surface:?}"
            );
        });
    }

    #[gpui_kit::test]
    fn theme_switch_demo_switches_the_gallery_theme(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ThemeSwitch;
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            // 演示开关必须切换整个画廊的主题，而不是只翻自己的图标。
            window.click("story-ts-theme-switch", cx);
            window.render_frame(cx);
            window.render_frame(cx);
            assert_eq!(cx.arc_theme().mode, ThemeMode::Dark);
            assert_eq!(
                view.read(cx).mode,
                ThemeMode::Dark,
                "工具栏主题标签应跟随全局主题"
            );
            // 图标按钮同样作用于全局主题。
            window.click("story-ts-icon-only", cx);
            window.render_frame(cx);
            window.render_frame(cx);
            assert_eq!(cx.arc_theme().mode, ThemeMode::Light);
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
    fn all_document_previews_keep_fixed_bounds_across_sizes_themes_and_locales(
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
            (760.0, ThemeMode::Dark, Locale::EnUs),
            (1200.0, ThemeMode::Light, Locale::ZhCn),
        ] {
            cx.simulate_resize(gpui_kit::size(px(width), px(1100.0)));
            for story in StoryId::ALL
                .iter()
                .copied()
                .filter(|s| !matches!(s, StoryId::Viewport3d | StoryId::Home))
            {
                cx.update(|window, cx| {
                    view.update(cx, |app, cx| {
                        app.active_story = story;
                        app.set_mode(mode, cx);
                        app.set_reduced_motion(true, cx);
                        set_locale(locale, cx);
                        app.stage_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                        cx.notify();
                    });
                    window.render_frame(cx);
                    window.render_frame(cx);
                    // Story 标识与文档标识并非逐字一致：`story-date_picker` 对应
                    // `date-picker`，`story-flow-canvas-page` 对应 `flow-canvas`。
                    let id = story
                        .id()
                        .strip_prefix("story-")
                        .unwrap()
                        .trim_end_matches("-page")
                        .replace('_', "-");
                    let frame_id = SharedString::from(format!("doc-preview-frame-{id}"));
                    let bounds = window.find(frame_id.clone()).bounds();
                    assert!(
                        [px(360.0), px(560.0), px(720.0)].contains(&bounds.size.height),
                        "{story:?}: {bounds:?}"
                    );
                    assert!(
                        bounds.size.width > px(0.0) && bounds.size.width <= px(width),
                        "{story:?}: {bounds:?}"
                    );
                    window.render_frame(cx);
                    assert_eq!(
                        window.find(frame_id).bounds(),
                        bounds,
                        "静止帧不应改变 {story:?} 的展示区域"
                    );
                });
            }
        }
    }

    /// 固定预览框必须能在真实外壳里独立上下滚动：滚轮落在框内只移动框内内容，
    /// 展示框与整页文档都不跟着动，超出的内容也不能被永久裁掉。
    /// 折纸文字的参数同样多：预览框尺寸不变，面板在框下方且与框同宽。
    #[gpui_kit::test]
    fn fold_text_page_keeps_config_panel_below_the_fixed_preview(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::FoldText;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);

            let frame = window.find("doc-preview-frame-fold-text").bounds();
            let panel = window.find("fold-text-panel").bounds();
            let wordmark = window.find("fold-text-wordmark").bounds();
            assert!(
                frame.size.height >= px(500.0),
                "预览框应保持 Large 档位：{frame:?}"
            );
            assert!(
                panel.top() >= frame.bottom(),
                "配置面板必须位于预览框下方：frame={frame:?} panel={panel:?}"
            );
            assert!(
                wordmark.size.width > px(200.0) && wordmark.size.height > px(60.0),
                "预览内应为文字留出可折叠的空间：{wordmark:?}"
            );
            assert!(
                wordmark.top() >= frame.top() && wordmark.bottom() <= frame.bottom(),
                "文字不得被挤出预览框：frame={frame:?} wordmark={wordmark:?}"
            );
            assert!(
                panel.right() <= frame.right() + px(1.0)
                    && panel.right() >= frame.right() - px(1.0),
                "面板应与预览框同宽：frame={frame:?} panel={panel:?}"
            );
        });
    }

    #[gpui_kit::test]
    fn swipe_row_panel_below_preview_and_three_columns(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::SwipeRow;
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-swipe-row").bounds();
            let panel = window.find("swipe-row-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let a = window.find("sr-config-radius").bounds();
            let b = window.find("sr-config-action_width").bounds();
            let c = window.find("sr-direction").bounds();
            assert!((a.top() - b.top()).abs() < px(2.0));
            assert!(a.left() < b.left() && b.left() < c.left());
            assert!(c.right() <= panel.right());
            for query in ["侧滑操作行", "swipe row", "swipe-row", "swipe_row"] {
                assert_eq!(GalleryApp::matching_stories(query), vec![StoryId::SwipeRow]);
            }
            install_arc_theme(ThemeMode::Dark, Accent::Neutral, cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn branched_menu_panel_below_preview_and_three_columns(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::BranchedMenu;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-branched-menu").bounds();
            let panel = window.find("branched-menu-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let a = window.find("bm-config-width").bounds();
            let b = window.find("bm-config-row_height").bounds();
            let c = window.find("bm-config-font_size").bounds();
            assert!((a.top() - b.top()).abs() < px(2.0));
            assert!(a.left() < b.left() && b.left() < c.left());
            assert!(c.right() <= panel.right());
            for query in [
                "分支菜单",
                "branched menu",
                "branched-menu",
                "branched_menu",
            ] {
                assert_eq!(
                    GalleryApp::matching_stories(query),
                    vec![StoryId::BranchedMenu]
                );
            }
            install_arc_theme(ThemeMode::Dark, Accent::Neutral, cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn lattice_loader_panel_below_preview_and_three_columns(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::LatticeLoader;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-lattice-loader").bounds();
            let panel = window.find("lattice-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let a = window.find("ll-cell_size").bounds();
            let b = window.find("ll-gap").bounds();
            let c = window.find("ll-font_size").bounds();
            assert!((a.top() - b.top()).abs() < px(2.0));
            assert!(a.left() < b.left() && b.left() < c.left());
            assert!(c.right() <= panel.right());
            for query in [
                "点阵加载",
                "lattice loader",
                "lattice-loader",
                "lattice_loader",
            ] {
                assert_eq!(
                    GalleryApp::matching_stories(query),
                    vec![StoryId::LatticeLoader]
                );
            }
            install_arc_theme(ThemeMode::Dark, Accent::Neutral, cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn reflective_card_panel_below_preview_and_three_columns(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ReflectiveCard;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-reflective-card").bounds();
            let panel = window.find("reflective-card-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let a = window.find("rc-config-roughness").bounds();
            let b = window.find("rc-config-blur_strength").bounds();
            let c = window.find("rc-config-grayscale").bounds();
            assert!((a.top() - b.top()).abs() < px(2.0));
            assert!(a.left() < b.left() && b.left() < c.left());
            assert!(c.right() <= panel.right());
            for query in [
                "金属反光卡片",
                "reflective card",
                "reflective-card",
                "reflective_card",
            ] {
                assert_eq!(
                    GalleryApp::matching_stories(query),
                    vec![StoryId::ReflectiveCard]
                );
            }
            install_arc_theme(ThemeMode::Dark, Accent::Neutral, cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn option_wheel_panel_below_preview_and_three_columns(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::OptionWheel;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-option-wheel").bounds();
            let panel = window.find("option-wheel-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let a = window.find("ow-config-font_size").bounds();
            let b = window.find("ow-config-spacing").bounds();
            let c = window.find("ow-config-curve").bounds();
            assert!((a.top() - b.top()).abs() < px(2.0));
            assert!(a.left() < b.left() && b.left() < c.left());
            assert!(c.right() <= panel.right());
            for query in ["选项滚轮", "option wheel", "option-wheel", "option_wheel"] {
                assert_eq!(
                    GalleryApp::matching_stories(query),
                    vec![StoryId::OptionWheel]
                );
            }
            view.read(cx)
                .stage_scroll_handle
                .set_offset(point(px(0.0), px(-650.0)));
            window.refresh();
            window.render_frame(cx);
            window.click("ow-loop", cx);
            window.render_frame(cx);
            window.click("ow-draggable", cx);
            window.render_frame(cx);
            assert_eq!(
                window.find("option-wheel-demo").role(),
                Some(gpui_kit::Role::ListBox)
            );
            install_arc_theme(ThemeMode::Dark, Accent::Neutral, cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn accordion_gallery_panel_below_preview_and_three_columns(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::AccordionGallery;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-accordion-gallery").bounds();
            let panel = window.find("accordion-gallery-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let parallax = window.find("ag-config-parallax").bounds();
            let tilt = window.find("ag-config-tilt").bounds();
            let stagger = window.find("ag-config-stagger").bounds();
            assert!((parallax.top() - tilt.top()).abs() < px(2.0));
            assert!(parallax.left() < tilt.left() && tilt.left() < stagger.left());
            assert!(stagger.right() <= panel.right());
            assert!(
                GalleryApp::matching_stories("accordion gallery")
                    .contains(&StoryId::AccordionGallery)
            );
            install_arc_theme(ThemeMode::Dark, Accent::Neutral, cx);
            window.render_frame(cx);
        });
    }

    #[gpui_kit::test]
    fn music_player_is_independent_and_panel_has_three_columns(cx: &mut TestAppContext) {
        use gpui_kit::test::TestQueryExt as _;
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            let old = view.read(cx).elastic_slider_story.clone();
            view.update(cx, |app, cx| {
                app.active_story = StoryId::MusicPlayer;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-music-player").bounds();
            let panel = window.find("music-player-panel").bounds();
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let stretch = window.find("rb-config-max_stretch").bounds();
            let bounce = window.find("rb-config-bounce").bounds();
            let disabled = window.find("music-player-disabled").bounds();
            assert!((stretch.top() - bounce.top()).abs() < px(2.0));
            assert!(stretch.left() < bounce.left() && bounce.left() < disabled.left());
            assert!(disabled.right() <= panel.right());
            assert!(
                window.try_find("rb-demo").is_none(),
                "播放器不再提供滑块模式"
            );
            assert!(window.find_by_label("播放").bounds().size.width > px(0.0));
            assert!(window.find_by_label("上一首").bounds().size.width > px(0.0));
            assert!(window.find_by_label("下一首").bounds().size.width > px(0.0));
            assert!(window.find_by_label("播放进度").bounds().size.width > px(0.0));
            assert!(window.try_find("elastic-slider-demo").is_none());
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ElasticSlider;
                cx.notify();
            });
            window.render_frame(cx);
            assert!(window.try_find("elastic-slider-demo").is_some());
            assert_eq!(view.read(cx).elastic_slider_story, old);
            for query in ["音乐播放器", "music player", "music-player", "music_player"] {
                assert_eq!(
                    GalleryApp::matching_stories(query),
                    vec![StoryId::MusicPlayer]
                );
            }
        });
    }

    #[gpui_kit::test]
    fn folder_float_page_keeps_controls_below_fixed_preview(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::FolderFloat;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-folder-float").bounds();
            let panel = window.find("folder-float-panel").bounds();
            assert!(frame.size.height >= px(500.0));
            assert!(panel.top() >= frame.bottom());
            assert!((panel.right() - frame.right()).abs() <= px(1.0));
            let width = window.find("folder-config-width").bounds();
            let height = window.find("folder-config-height").bounds();
            assert!((width.top() - height.top()).abs() < px(2.0));
            assert!(height.left() > width.left());
        });
    }

    /// 描边文字的配置项多，必须留在固定预览框之外：预览不被挤压，面板也不越界。
    #[gpui_kit::test]
    fn stroke_text_page_keeps_config_panel_below_the_fixed_preview(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::StrokeText;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);

            let frame = window.find("doc-preview-frame-stroke-text").bounds();
            let panel = window.find("stroke-text-panel").bounds();
            let wordmark = window.find("stroke-text-wordmark").bounds();
            assert!(
                frame.size.height >= px(500.0),
                "预览框应保持 Large 档位：{frame:?}"
            );
            assert!(
                panel.top() >= frame.bottom(),
                "配置面板必须位于预览框下方：frame={frame:?} panel={panel:?}"
            );
            assert!(
                wordmark.size.width > px(200.0) && wordmark.size.height > px(120.0),
                "预览内应渲染出字标：{wordmark:?}"
            );
            assert!(
                wordmark.top() >= frame.top() && wordmark.bottom() <= frame.bottom(),
                "字标不得被挤出预览框：frame={frame:?} wordmark={wordmark:?}"
            );
            // 三列布局：面板宽度应与内容列一致，不出现被单个控件撑爆的情况。
            assert!(
                panel.right() <= frame.right() + px(1.0)
                    && panel.right() >= frame.right() - px(1.0),
                "面板应与预览框同宽：frame={frame:?} panel={panel:?}"
            );
        });
    }

    #[gpui_kit::test]
    fn chat_preview_nested_wheel_does_not_scroll_document(cx: &mut TestAppContext) {
        use gpui_kit::{
            InputEvent as _, ScrollDelta, ScrollEvent, TouchPhase, test::TestEventExt as _,
        };
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, window) = cx.add_window_view(GalleryApp::new);
        window.simulate_resize(gpui_kit::size(px(1400.0), px(1000.0)));
        window.update(|w, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::ChatThread;
                app.set_reduced_motion(true, cx);
                cx.notify();
            });
            w.render_frame(cx);
            w.render_frame(cx);
            let log = ElementId::Name(
                format!(
                    "arc-chat-thread-log-{:?}",
                    ElementId::from("story-chat-thread-demo")
                )
                .into(),
            );
            let bounds = w.find(log).bounds();
            let position = bounds.center();
            w.pointer_move(position, None, cx);
            let wheel = |dy| ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.0), px(dy))),
                modifiers: Default::default(),
                touch_phase: TouchPhase::Moved,
                source: Default::default(),
            };
            let stage = view.read(cx).stage_scroll_handle.clone();
            let frame = w.find("doc-preview-frame-chat-thread").bounds();
            for dy in [-30.0, -10000.0] {
                w.dispatch_event(wheel(dy).to_platform_input(), cx);
                w.render_frame(cx);
                assert_eq!(stage.offset().y, px(0.0), "聊天列表滚动不能带走文档");
                assert_eq!(w.find("doc-preview-frame-chat-thread").bounds(), frame);
            }
            // 两级内层都到底后，后续事件才允许交给文档。
            w.dispatch_event(wheel(-60.0).to_platform_input(), cx);
            w.render_frame(cx);
            assert!(stage.offset().y < px(0.0), "聊天列表到底后应交还滚动链");
        });
    }

    #[gpui_kit::test]
    fn doc_preview_frame_scrolls_vertically_inside_the_app_shell(cx: &mut TestAppContext) {
        use gpui_kit::{
            InputEvent as _, ScrollDelta, ScrollEvent, TouchPhase, point, test::TestEventExt as _,
        };
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        cx.simulate_resize(gpui_kit::size(px(1400.0), px(900.0)));
        cx.update(|window, cx| {
            view.update(cx, |app, cx| {
                app.active_story = StoryId::Stepper;
                app.set_reduced_motion(true, cx);
                app.stage_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                cx.notify();
            });
            window.render_frame(cx);
            window.render_frame(cx);
            let frame = window.find("doc-preview-frame-stepper").bounds();
            let content_id = ElementId::NamedChild(
                ElementId::Name("doc-preview-frame-stepper".into()).into(),
                "content".into(),
            );
            let content_before = window.find(content_id.clone()).bounds();
            // 内容确实高于可视区，才有“必须支持滚动”的前提。
            assert!(
                content_before.size.height > frame.size.height,
                "Stepper 预览内容应溢出展示框：frame={frame:?} content={content_before:?}"
            );
            // 首屏内容必须从框顶开始排，而不是被居中后顶掉上半截。
            assert!(
                content_before.top() >= frame.top(),
                "预览内容顶部被裁掉：frame={frame:?} content={content_before:?}"
            );

            window.pointer_move(frame.center(), None, cx);
            window.dispatch_event(
                ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(-240.0))),
                    modifiers: Default::default(),
                    touch_phase: TouchPhase::Moved,
                    source: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);

            let content_after = window.find(content_id).bounds();
            let frame_after = window.find("doc-preview-frame-stepper").bounds();
            let inside_before = content_before.top() - frame.top();
            let inside_after = content_after.top() - frame_after.top();
            assert_eq!(
                inside_after,
                inside_before - px(240.0),
                "滚轮应滚动框内内容：frame {frame:?} -> {frame_after:?}, content {content_before:?} -> {content_after:?}"
            );
            assert_eq!(frame_after, frame, "预览框滚动时外框不应移动");

            // 滚到框内底部后不再拦截：滚动链回落到文档页，预览不会变成"死区"。
            window.dispatch_event(
                ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(-400.0))),
                    modifiers: Default::default(),
                    touch_phase: TouchPhase::Moved,
                    source: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
            let at_bottom = window
                .find(ElementId::NamedChild(
                    ElementId::Name("doc-preview-frame-stepper".into()).into(),
                    "content".into(),
                ))
                .bounds();
            assert!(at_bottom.top() < frame.top(), "内容应已滚到框内底部");

            window.dispatch_event(
                ScrollEvent {
                    position: frame.center(),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(-120.0))),
                    modifiers: Default::default(),
                    touch_phase: TouchPhase::Moved,
                    source: Default::default(),
                }
                .to_platform_input(),
                cx,
            );
            window.render_frame(cx);
            assert!(
                window.find("doc-preview-frame-stepper").bounds().top() < frame.top(),
                "框内到底后滚轮应继续滚动文档页"
            );
        });
    }

    /// 这三页把演示控制条移到了固定预览之外：控制按钮必须整体位于展示框上方，
    /// 且展示框高度仍为标准档位，避免“移出去”只是视觉遮挡。
    #[gpui_kit::test]
    fn toolbar_pages_keep_demo_controls_outside_the_fixed_preview(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            set_locale(Locale::ZhCn, cx);
            install_arc_theme(ThemeMode::Light, Accent::Neutral, cx);
        });
        let (view, cx) = cx.add_window_view(GalleryApp::new);
        for width in [1200.0, 760.0] {
            cx.simulate_resize(gpui_kit::size(px(width), px(1100.0)));
            for (story, doc_id, control_id) in [
                (
                    StoryId::AnnouncementBar,
                    "announcement-bar",
                    "story-ann-tone-btn",
                ),
                (
                    StoryId::CookieConsent,
                    "cookie-consent",
                    "story-cc-pos-center",
                ),
                (
                    StoryId::OnboardingChecklist,
                    "onboarding-checklist",
                    "onboarding-sim-err-btn",
                ),
            ] {
                cx.update(|window, cx| {
                    view.update(cx, |app, cx| {
                        app.active_story = story;
                        cx.notify();
                    });
                    window.render_frame(cx);
                    window.render_frame(cx);
                    let frame = window
                        .find(SharedString::from(format!("doc-preview-frame-{doc_id}")))
                        .bounds();
                    let control = window.find(control_id).bounds();
                    assert!(
                        [px(360.0), px(560.0), px(720.0)].contains(&frame.size.height),
                        "{story:?} 应使用固定档位：{frame:?}"
                    );
                    assert!(
                        control.bottom() <= frame.top(),
                        "{story:?} 的控制条应位于展示框之外：control={control:?} frame={frame:?}"
                    );
                });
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
