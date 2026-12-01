//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Story registry for `arc-gallery` with bilingual `zh-CN` / `en-US` metadata.

use arc_tokens::Locale;

pub mod accordion;
pub mod action_button;
pub mod action_swap;
pub mod activity_heatmap;
pub mod alert;
pub mod animated_counter;
pub mod announcement_bar;
pub mod avatar;
pub mod avatar_group;
pub mod badge;
pub mod bar_chart;
pub mod billing_toggle;
pub mod bottom_sheet;
pub mod breadcrumb;
pub mod brush_chart;
pub mod button;
pub mod button_group;
pub mod calendar;
pub mod card;
pub mod card_stack;
pub mod carousel;
pub mod chat_thread;
pub mod checkbox;
pub mod chip_group;
pub mod code_block;
pub mod color_picker;
pub mod combobox;
pub mod command_palette;
pub mod comment_thread;
pub mod confirm_morph;
pub mod context_menu;
pub mod cookie_consent;
pub mod copy_button;
pub mod countdown;
pub mod date_picker;
pub mod date_range_picker;
pub mod dialog;
pub mod donut_chart;
pub mod drawer;
pub mod dropdown_menu;
pub mod elastic_slider;
pub mod empty_state;
pub mod expandable_card;
pub mod expandable_text;
pub mod expanding_button_group;
pub mod expanding_search;
pub mod file_dropzone;
pub mod filter_toolbar;
pub mod floating_button_group;
pub mod flow_canvas;
pub mod gauge;
pub mod graph_canvas;
pub mod graph_gpu;
pub mod hold_to_confirm;
pub mod hover_card;
pub mod icon_morph;
pub mod image_compare;
pub mod in_view_title;
pub mod inline_edit;
pub mod input;
pub mod json_viewer;
pub mod line_chart;
pub mod mention_input;
pub mod metric_card;
pub mod money_input;
pub mod morph_select;
pub mod multi_select;
pub mod number_field;
pub mod onboarding_checklist;
pub mod p0_motion;
pub mod p7_blocks;
pub mod pagination;
pub mod password_field;
pub mod password_strength;
pub mod phone_input;
pub mod popover;
pub mod progress;
pub mod radio_cards;
pub mod radio_group;
pub mod range_histogram_slider;
pub mod rating;
pub mod reactions;
pub mod reorderable_list;
pub mod resizable_panels;
pub mod rich_text_editor;
pub mod ridgeline;
pub mod ruler_slider;
pub mod scroll_area;
pub mod scrub_input;
pub mod search_field;
pub mod segmented_control;
pub mod select;
pub mod shortcut_recorder;
pub mod signature_pad;
pub mod skeleton;
pub mod slider;
pub mod slope_chart;
pub mod slot_text;
pub mod sortable_data_table;
pub mod sparkline;
pub mod split_button;
pub mod stepper;
pub mod streamgraph;
pub mod swipe_actions;
pub mod switch;
pub mod tabs;
pub mod tag_input;
pub mod text_morph;
pub mod text_reveal;
pub mod text_shimmer;
pub mod textarea;
pub mod theme_switch;
pub mod time_picker;
pub mod timeline;
pub mod toast;
pub mod toast_stack;
pub mod toggle_group;
pub mod tooltip;
pub mod tree_table;
pub mod tree_view;
pub mod treemap;
pub mod usage_meter;
pub mod user_menu;
pub mod viewport3d;
pub mod waffle_chart;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum StoryId {
    /// Gallery 页面，不计入组件注册表和组件数量。
    Home,
    P0Motion,
    Switch,
    Tabs,
    ElasticSlider,
    ToastStack,
    Button,
    ActionButton,
    CopyButton,
    SplitButton,
    ButtonGroup,
    IconMorph,
    ActionSwap,
    ThemeSwitch,
    Checkbox,
    RadioGroup,
    RadioCards,
    Input,
    Textarea,
    PasswordField,
    SearchField,
    SegmentedControl,
    ToggleGroup,
    Badge,
    Avatar,
    AvatarGroup,
    Progress,
    Skeleton,
    Alert,
    Breadcrumb,
    Pagination,
    AnimatedCounter,
    SlotText,
    TextReveal,
    TextShimmer,
    TextMorph,
    InViewTitle,
    FlowCanvas,
    Tooltip,
    Popover,
    HoverCard,
    DropdownMenu,
    ContextMenu,
    UserMenu,
    Dialog,
    Drawer,
    BottomSheet,
    Accordion,
    ExpandableCard,
    ExpandableText,
    ScrollArea,
    ResizablePanels,
    FloatingButtonGroup,
    ExpandingButtonGroup,
    Toast,
    Select,
    Combobox,
    MultiSelect,
    MorphSelect,
    TagInput,
    ChipGroup,
    NumberField,
    ScrubInput,
    MoneyInput,
    PhoneInput,
    MentionInput,
    PasswordStrength,
    ExpandingSearch,
    InlineEdit,
    DateRangePicker,
    TimePicker,
    DatePicker,
    Calendar,
    Rating,
    RulerSlider,
    RangeHistogramSlider,
    Slider,
    ShortcutRecorder,
    FileDropzone,
    SignaturePad,
    ColorPicker,
    BillingToggle,
    RichTextEditor,
    HoldToConfirm,
    SwipeActions,
    Reactions,
    ConfirmMorph,
    Stepper,
    Countdown,
    UsageMeter,
    OnboardingChecklist,
    AnnouncementBar,
    CookieConsent,
    Card,
    MetricCard,
    EmptyState,
    TreeView,
    TreeTable,
    SortableDataTable,
    FilterToolbar,
    ReorderableList,
    Timeline,
    CodeBlock,
    JsonViewer,
    ImageCompare,
    Carousel,
    CardStack,
    ChatThread,
    CommentThread,
    Sparkline,
    Gauge,
    BarChart,
    LineChart,
    DonutChart,
    Streamgraph,
    BrushChart,
    Ridgeline,
    Treemap,
    WaffleChart,
    SlopeChart,
    ActivityHeatmap,
    CommandPalette,
    NotificationCenter,
    FileUpload,
    OtpInput,
    EmptyStates,
    PageHeader,
    ComparisonTable,
    ChangelogFeed,
    GraphCanvas,
    Viewport3d,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SidebarGroup {
    Foundation,
    Controls,
    TextFeedback,
    Overlays,
    FormControls,
    Actions,
    Data,
    Charts,
    Blocks,
}

impl SidebarGroup {
    pub const ALL: &'static [SidebarGroup] = &[
        Self::Foundation,
        Self::Controls,
        Self::TextFeedback,
        Self::Overlays,
        Self::FormControls,
        Self::Actions,
        Self::Data,
        Self::Charts,
        Self::Blocks,
    ];

    pub const fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Foundation => locale.text("基础能力", "Foundation"),
            Self::Controls => locale.text("按钮与交互", "Controls"),
            Self::TextFeedback => locale.text("文本与反馈", "Text & feedback"),
            Self::Overlays => locale.text("浮层与导航", "Overlays & navigation"),
            Self::FormControls => locale.text("表单与选择", "Forms & selection"),
            Self::Actions => locale.text("动作与流程", "Actions & flows"),
            Self::Data => locale.text("内容与数据", "Content & data"),
            Self::Charts => locale.text("图表与可视化", "Charts & visualization"),
            Self::Blocks => locale.text("页面区块", "Page blocks"),
        }
    }
}

impl StoryId {
    pub const ALL: &'static [StoryId] = &[
        StoryId::FlowCanvas,
        StoryId::GraphCanvas,
        StoryId::Viewport3d,
        StoryId::P0Motion,
        StoryId::Switch,
        StoryId::Tabs,
        StoryId::ElasticSlider,
        StoryId::ToastStack,
        StoryId::Button,
        StoryId::ActionButton,
        StoryId::CopyButton,
        StoryId::SplitButton,
        StoryId::ButtonGroup,
        StoryId::IconMorph,
        StoryId::ActionSwap,
        StoryId::ThemeSwitch,
        StoryId::Checkbox,
        StoryId::RadioGroup,
        StoryId::RadioCards,
        StoryId::Input,
        StoryId::Textarea,
        StoryId::PasswordField,
        StoryId::SearchField,
        StoryId::SegmentedControl,
        StoryId::ToggleGroup,
        StoryId::Badge,
        StoryId::Avatar,
        StoryId::AvatarGroup,
        StoryId::Progress,
        StoryId::Skeleton,
        StoryId::Alert,
        StoryId::Breadcrumb,
        StoryId::Pagination,
        StoryId::AnimatedCounter,
        StoryId::SlotText,
        StoryId::TextReveal,
        StoryId::TextShimmer,
        StoryId::TextMorph,
        StoryId::InViewTitle,
        StoryId::Tooltip,
        StoryId::Popover,
        StoryId::HoverCard,
        StoryId::DropdownMenu,
        StoryId::ContextMenu,
        StoryId::UserMenu,
        StoryId::Dialog,
        StoryId::Drawer,
        StoryId::BottomSheet,
        StoryId::Accordion,
        StoryId::ExpandableCard,
        StoryId::ExpandableText,
        StoryId::ScrollArea,
        StoryId::ResizablePanels,
        StoryId::FloatingButtonGroup,
        StoryId::ExpandingButtonGroup,
        StoryId::Toast,
        StoryId::Select,
        StoryId::Combobox,
        StoryId::MultiSelect,
        StoryId::MorphSelect,
        StoryId::TagInput,
        StoryId::ChipGroup,
        StoryId::NumberField,
        StoryId::ScrubInput,
        StoryId::MoneyInput,
        StoryId::PhoneInput,
        StoryId::MentionInput,
        StoryId::PasswordStrength,
        StoryId::ExpandingSearch,
        StoryId::InlineEdit,
        StoryId::DateRangePicker,
        StoryId::TimePicker,
        StoryId::DatePicker,
        StoryId::Calendar,
        StoryId::Rating,
        StoryId::RulerSlider,
        StoryId::RangeHistogramSlider,
        StoryId::Slider,
        StoryId::ShortcutRecorder,
        StoryId::FileDropzone,
        StoryId::SignaturePad,
        StoryId::ColorPicker,
        StoryId::BillingToggle,
        StoryId::RichTextEditor,
        StoryId::HoldToConfirm,
        StoryId::SwipeActions,
        StoryId::Reactions,
        StoryId::ConfirmMorph,
        StoryId::Stepper,
        StoryId::Countdown,
        StoryId::UsageMeter,
        StoryId::OnboardingChecklist,
        StoryId::AnnouncementBar,
        StoryId::CookieConsent,
        StoryId::Card,
        StoryId::MetricCard,
        StoryId::EmptyState,
        StoryId::TreeView,
        StoryId::TreeTable,
        StoryId::SortableDataTable,
        StoryId::FilterToolbar,
        StoryId::ReorderableList,
        StoryId::Timeline,
        StoryId::CodeBlock,
        StoryId::JsonViewer,
        StoryId::ImageCompare,
        StoryId::Carousel,
        StoryId::CardStack,
        StoryId::ChatThread,
        StoryId::CommentThread,
        StoryId::Sparkline,
        StoryId::Gauge,
        StoryId::BarChart,
        StoryId::LineChart,
        StoryId::DonutChart,
        StoryId::Streamgraph,
        StoryId::BrushChart,
        StoryId::Ridgeline,
        StoryId::Treemap,
        StoryId::WaffleChart,
        StoryId::SlopeChart,
        StoryId::ActivityHeatmap,
        StoryId::CommandPalette,
        StoryId::NotificationCenter,
        StoryId::FileUpload,
        StoryId::OtpInput,
        StoryId::EmptyStates,
        StoryId::PageHeader,
        StoryId::ComparisonTable,
        StoryId::ChangelogFeed,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Home => "gallery-home",
            Self::P0Motion => "story-p0-motion",
            Self::Switch => "story-switch",
            Self::Tabs => "story-tabs",
            Self::ElasticSlider => "story-elastic-slider",
            Self::ToastStack => "story-toast-stack",
            Self::Button => "story-button",
            Self::ActionButton => "story-action-button",
            Self::CopyButton => "story-copy-button",
            Self::SplitButton => "story-split-button",
            Self::ButtonGroup => "story-button-group",
            Self::IconMorph => "story-icon-morph",
            Self::ActionSwap => "story-action-swap",
            Self::ThemeSwitch => "story-theme-switch",
            Self::Checkbox => "story-checkbox",
            Self::RadioGroup => "story-radio-group",
            Self::RadioCards => "story-radio-cards",
            Self::Input => "story-input",
            Self::Textarea => "story-textarea",
            Self::PasswordField => "story-password-field",
            Self::SearchField => "story-search-field",
            Self::SegmentedControl => "story-segmented-control",
            Self::ToggleGroup => "story-toggle-group",
            Self::Badge => "story-badge",
            Self::Avatar => "story-avatar",
            Self::AvatarGroup => "story-avatar-group",
            Self::Progress => "story-progress",
            Self::Skeleton => "story-skeleton",
            Self::Alert => "story-alert",
            Self::Breadcrumb => "story-breadcrumb",
            Self::Pagination => "story-pagination",
            Self::AnimatedCounter => "story-animated-counter",
            Self::SlotText => "story-slot-text",
            Self::TextReveal => "story-text-reveal",
            Self::TextShimmer => "story-text-shimmer",
            Self::TextMorph => "story-text-morph",
            Self::InViewTitle => "story-in-view-title",
            Self::FlowCanvas => "story-flow-canvas-page",
            Self::GraphCanvas => "story-graph-canvas-page",
            Self::Viewport3d => "story-viewport3d",
            Self::Tooltip => "story-tooltip",
            Self::Popover => "story-popover",
            Self::HoverCard => "story-hover-card",
            Self::DropdownMenu => "story-dropdown-menu",
            Self::ContextMenu => "story-context-menu",
            Self::UserMenu => "story-user-menu",
            Self::Dialog => "story-dialog",
            Self::Drawer => "story-drawer",
            Self::BottomSheet => "story-bottom-sheet",
            Self::Accordion => "story-accordion",
            Self::ExpandableCard => "story-expandable-card",
            Self::ExpandableText => "story-expandable-text",
            Self::ScrollArea => "story-scroll-area",
            Self::ResizablePanels => "story-resizable-panels",
            Self::FloatingButtonGroup => "story-floating-button-group",
            Self::ExpandingButtonGroup => "story-expanding-button-group",
            Self::Toast => "story-toast",
            Self::Select => "story-select",
            Self::Combobox => "story-combobox",
            Self::MultiSelect => "story-multi-select",
            Self::MorphSelect => "story-morph-select",
            Self::TagInput => "story-tag-input",
            Self::ChipGroup => "story-chip-group",
            Self::NumberField => "story-number-field",
            Self::ScrubInput => "story-scrub-input",
            Self::MoneyInput => "story-money-input",
            Self::PhoneInput => "story-phone-input",
            Self::MentionInput => "story-mention_input",
            Self::PasswordStrength => "story-password_strength",
            Self::ExpandingSearch => "story-expanding_search",
            Self::InlineEdit => "story-inline_edit",
            Self::DateRangePicker => "story-date_range_picker",
            Self::TimePicker => "story-time_picker",
            Self::DatePicker => "story-date_picker",
            Self::Calendar => "story-calendar",
            Self::Rating => "story-rating",
            Self::RulerSlider => "story-ruler_slider",
            Self::RangeHistogramSlider => "story-range_histogram_slider",
            Self::Slider => "story-slider",
            Self::ShortcutRecorder => "story-shortcut-recorder",
            Self::FileDropzone => "story-file-dropzone",
            Self::SignaturePad => "story-signature-pad",
            Self::ColorPicker => "story-color-picker",
            Self::BillingToggle => "story-billing-toggle",
            Self::RichTextEditor => "story-rich-text-editor",
            Self::HoldToConfirm => "story-hold-to-confirm",
            Self::SwipeActions => "story-swipe-actions",
            Self::Reactions => "story-reactions",
            Self::ConfirmMorph => "story-confirm-morph",
            Self::Stepper => "story-stepper",
            Self::Countdown => "story-countdown",
            Self::UsageMeter => "story-usage-meter",
            Self::OnboardingChecklist => "story-onboarding-checklist",
            Self::AnnouncementBar => "story-announcement-bar",
            Self::CookieConsent => "story-cookie-consent",
            Self::Card => "story-card",
            Self::MetricCard => "story-metric-card",
            Self::EmptyState => "story-empty-state",
            Self::TreeView => "story-tree-view",
            Self::TreeTable => "story-tree-table",
            Self::SortableDataTable => "story-sortable-data-table",
            Self::FilterToolbar => "story-filter-toolbar",
            Self::ReorderableList => "story-reorderable-list",
            Self::Timeline => "story-timeline",
            Self::CodeBlock => "story-code-block",
            Self::JsonViewer => "story-json-viewer",
            Self::ImageCompare => "story-image-compare",
            Self::Carousel => "story-carousel",
            Self::CardStack => "story-card-stack",
            Self::ChatThread => "story-chat-thread",
            Self::CommentThread => "story-comment-thread",
            Self::Sparkline => "story-sparkline",
            Self::Gauge => "story-gauge",
            Self::BarChart => "story-bar-chart",
            Self::LineChart => "story-line-chart",
            Self::DonutChart => "story-donut-chart",
            Self::Streamgraph => "story-streamgraph",
            Self::BrushChart => "story-brush-chart",
            Self::Ridgeline => "story-ridgeline",
            Self::Treemap => "story-treemap",
            Self::WaffleChart => "story-waffle-chart",
            Self::SlopeChart => "story-slope-chart",
            Self::ActivityHeatmap => "story-activity-heatmap",
            Self::CommandPalette => "story-command-palette",
            Self::NotificationCenter => "story-notification-center",
            Self::FileUpload => "story-file-upload",
            Self::OtpInput => "story-otp-input",
            Self::EmptyStates => "story-empty-states",
            Self::PageHeader => "story-page-header",
            Self::ComparisonTable => "story-comparison-table",
            Self::ChangelogFeed => "story-changelog-feed",
        }
    }

    pub const fn stage(self) -> &'static str {
        match self {
            Self::Home => "Gallery",
            Self::P0Motion => "P0",
            Self::Switch => "P1",
            Self::Tabs => "P1",
            Self::ElasticSlider => "P1",
            Self::ToastStack => "P1",
            Self::Button => "P2",
            Self::ActionButton => "P2",
            Self::CopyButton => "P2",
            Self::SplitButton => "P2",
            Self::ButtonGroup => "P2",
            Self::IconMorph => "P2",
            Self::ActionSwap => "P2",
            Self::ThemeSwitch => "P2",
            Self::Checkbox => "P2",
            Self::RadioGroup => "P2",
            Self::RadioCards => "P2",
            Self::Input => "P2",
            Self::Textarea => "P2",
            Self::PasswordField => "P2",
            Self::SearchField => "P2",
            Self::SegmentedControl => "P2",
            Self::ToggleGroup => "P2",
            Self::Badge => "P2",
            Self::Avatar => "P2",
            Self::AvatarGroup => "P2",
            Self::Progress => "P2",
            Self::Skeleton => "P2",
            Self::Alert => "P2",
            Self::Breadcrumb => "P2",
            Self::Pagination => "P2",
            Self::AnimatedCounter => "P2",
            Self::SlotText => "P2",
            Self::TextReveal => "P2",
            Self::TextShimmer => "P2",
            Self::TextMorph => "P2",
            Self::InViewTitle => "P2",
            Self::FlowCanvas => "Flow",
            Self::GraphCanvas => "Graph",
            Self::Viewport3d => "3D",
            Self::Tooltip => "P3",
            Self::Popover => "P3",
            Self::HoverCard => "P3",
            Self::DropdownMenu => "P3",
            Self::ContextMenu => "P3",
            Self::UserMenu => "P3",
            Self::Dialog => "P3",
            Self::Drawer => "P3",
            Self::BottomSheet => "P3",
            Self::Accordion => "P3",
            Self::ExpandableCard => "P3",
            Self::ExpandableText => "P3",
            Self::ScrollArea => "P3",
            Self::ResizablePanels => "P3",
            Self::FloatingButtonGroup => "P3",
            Self::ExpandingButtonGroup => "P3",
            Self::Toast => "P3",
            Self::Select => "P4",
            Self::Combobox => "P4",
            Self::MultiSelect => "P4",
            Self::MorphSelect => "P4",
            Self::TagInput => "P4",
            Self::ChipGroup => "P4",
            Self::NumberField => "P4",
            Self::ScrubInput => "P4",
            Self::MoneyInput => "P4",
            Self::PhoneInput => "P4",
            Self::MentionInput => "P4",
            Self::PasswordStrength => "P4",
            Self::ExpandingSearch => "P4",
            Self::InlineEdit => "P4",
            Self::DateRangePicker => "P4",
            Self::TimePicker => "P4",
            Self::DatePicker => "P4",
            Self::Calendar => "P4",
            Self::Rating => "P4",
            Self::RulerSlider => "P4",
            Self::RangeHistogramSlider => "P4",
            Self::Slider => "P4",
            Self::ShortcutRecorder => "P4",
            Self::FileDropzone => "P4",
            Self::SignaturePad => "P4",
            Self::ColorPicker => "P4",
            Self::BillingToggle => "P4",
            Self::RichTextEditor => "P4",
            Self::HoldToConfirm => "P5",
            Self::SwipeActions => "P5",
            Self::Reactions => "P5",
            Self::ConfirmMorph => "P5",
            Self::Stepper => "P5",
            Self::Countdown => "P5",
            Self::UsageMeter => "P5",
            Self::OnboardingChecklist => "P5",
            Self::AnnouncementBar => "P5",
            Self::CookieConsent => "P5",
            Self::Card => "P6",
            Self::MetricCard => "P6",
            Self::EmptyState => "P6",
            Self::TreeView => "P6",
            Self::TreeTable => "P6",
            Self::SortableDataTable => "P6",
            Self::FilterToolbar => "P6",
            Self::ReorderableList => "P6",
            Self::Timeline => "P6",
            Self::CodeBlock => "P6",
            Self::JsonViewer => "P6",
            Self::ImageCompare => "P6",
            Self::Carousel => "P6",
            Self::CardStack => "P6",
            Self::ChatThread => "P6",
            Self::CommentThread => "P6",
            Self::Sparkline => "P6",
            Self::Gauge => "P6",
            Self::BarChart => "P6",
            Self::LineChart => "P6",
            Self::DonutChart => "P6",
            Self::Streamgraph => "P6",
            Self::BrushChart => "P6",
            Self::Ridgeline => "P6",
            Self::Treemap => "P6",
            Self::WaffleChart => "P6",
            Self::SlopeChart => "P6",
            Self::ActivityHeatmap => "P6",
            Self::CommandPalette
            | Self::NotificationCenter
            | Self::FileUpload
            | Self::OtpInput
            | Self::EmptyStates
            | Self::PageHeader
            | Self::ComparisonTable
            | Self::ChangelogFeed => "P7",
        }
    }

    /// 功能分类独立于移植阶段；新增条目必须显式归类，避免落入兜底分组。
    pub const fn sidebar_group(self) -> SidebarGroup {
        match self {
            Self::Home
            | Self::P0Motion
            | Self::FlowCanvas
            | Self::GraphCanvas
            | Self::Viewport3d => SidebarGroup::Foundation,
            Self::Button
            | Self::ActionButton
            | Self::CopyButton
            | Self::SplitButton
            | Self::ButtonGroup
            | Self::IconMorph
            | Self::ActionSwap
            | Self::ThemeSwitch
            | Self::FloatingButtonGroup
            | Self::ExpandingButtonGroup => SidebarGroup::Controls,
            Self::Badge
            | Self::Avatar
            | Self::AvatarGroup
            | Self::Progress
            | Self::Skeleton
            | Self::Alert
            | Self::Toast
            | Self::ToastStack
            | Self::AnimatedCounter
            | Self::SlotText
            | Self::TextReveal
            | Self::TextShimmer
            | Self::TextMorph
            | Self::InViewTitle => SidebarGroup::TextFeedback,
            Self::Tabs
            | Self::Breadcrumb
            | Self::Pagination
            | Self::Tooltip
            | Self::Popover
            | Self::HoverCard
            | Self::DropdownMenu
            | Self::ContextMenu
            | Self::UserMenu
            | Self::Dialog
            | Self::Drawer
            | Self::BottomSheet
            | Self::Accordion
            | Self::ExpandableCard
            | Self::ExpandableText
            | Self::ScrollArea
            | Self::ResizablePanels
            | Self::CommandPalette => SidebarGroup::Overlays,
            Self::Switch
            | Self::Checkbox
            | Self::RadioGroup
            | Self::RadioCards
            | Self::Input
            | Self::Textarea
            | Self::PasswordField
            | Self::SearchField
            | Self::SegmentedControl
            | Self::ToggleGroup
            | Self::Select
            | Self::Combobox
            | Self::MultiSelect
            | Self::MorphSelect
            | Self::TagInput
            | Self::ChipGroup
            | Self::NumberField
            | Self::ScrubInput
            | Self::MoneyInput
            | Self::PhoneInput
            | Self::MentionInput
            | Self::PasswordStrength
            | Self::ExpandingSearch
            | Self::InlineEdit
            | Self::DateRangePicker
            | Self::TimePicker
            | Self::DatePicker
            | Self::Calendar
            | Self::Rating
            | Self::ElasticSlider
            | Self::RulerSlider
            | Self::RangeHistogramSlider
            | Self::Slider
            | Self::ShortcutRecorder
            | Self::FileDropzone
            | Self::SignaturePad
            | Self::ColorPicker
            | Self::BillingToggle
            | Self::RichTextEditor => SidebarGroup::FormControls,
            Self::HoldToConfirm
            | Self::SwipeActions
            | Self::Reactions
            | Self::ConfirmMorph
            | Self::Stepper
            | Self::Countdown
            | Self::UsageMeter
            | Self::OnboardingChecklist
            | Self::AnnouncementBar
            | Self::CookieConsent => SidebarGroup::Actions,
            Self::Card
            | Self::MetricCard
            | Self::EmptyState
            | Self::TreeView
            | Self::TreeTable
            | Self::SortableDataTable
            | Self::FilterToolbar
            | Self::ReorderableList
            | Self::Timeline
            | Self::CodeBlock
            | Self::JsonViewer
            | Self::ImageCompare
            | Self::Carousel
            | Self::CardStack
            | Self::ChatThread
            | Self::CommentThread => SidebarGroup::Data,
            Self::Sparkline
            | Self::Gauge
            | Self::BarChart
            | Self::LineChart
            | Self::DonutChart
            | Self::Streamgraph
            | Self::BrushChart
            | Self::Ridgeline
            | Self::Treemap
            | Self::WaffleChart
            | Self::SlopeChart
            | Self::ActivityHeatmap => SidebarGroup::Charts,
            Self::NotificationCenter
            | Self::FileUpload
            | Self::OtpInput
            | Self::EmptyStates
            | Self::PageHeader
            | Self::ComparisonTable
            | Self::ChangelogFeed => SidebarGroup::Blocks,
        }
    }

    /// 侧栏使用精简本地化名称，文档标题仍保留完整术语。
    pub fn sidebar_label(self, locale: Locale) -> &'static str {
        if locale == Locale::EnUs {
            return self.title(locale);
        }
        match self {
            Self::CookieConsent => "隐私授权",
            Self::JsonViewer => "结构化数据查看器",
            _ => self
                .title(locale)
                .split_once(' ')
                .map_or(self.title(locale), |(name, _)| name),
        }
    }

    pub const fn title(self, locale: Locale) -> &'static str {
        match self {
            Self::Home => locale.text("首页", "Home"),
            Self::P0Motion => locale.text("动效原语", "Motion Primitives"),
            Self::Switch => locale.text("开关 Switch", "Switch"),
            Self::Tabs => locale.text("标签页 Tabs", "Tabs"),
            Self::ElasticSlider => locale.text("弹性滑块 Elastic slider", "Elastic slider"),
            Self::ToastStack => locale.text("通知堆叠 Toast stack", "Toast stack"),
            Self::Button => locale.text("按钮 Button", "Button"),
            Self::ActionButton => locale.text("动作按钮 Action button", "Action button"),
            Self::CopyButton => locale.text("复制按钮 Copy button", "Copy button"),
            Self::SplitButton => locale.text("分裂按钮 Split button", "Split button"),
            Self::ButtonGroup => locale.text("按钮组 Button group", "Button group"),
            Self::IconMorph => locale.text("图标变形 Icon morph", "Icon morph"),
            Self::ActionSwap => locale.text("状态切换胶囊 Action swap", "Action swap"),
            Self::ThemeSwitch => locale.text("主题切换 Theme switch", "Theme switcher"),
            Self::Checkbox => locale.text("复选框 Checkbox", "Checkbox"),
            Self::RadioGroup => locale.text("单选框组 Radio group", "Radio group"),
            Self::RadioCards => locale.text("单选卡片 Radio cards", "Radio cards"),
            Self::Input => locale.text("单行输入框 Input", "Input"),
            Self::Textarea => locale.text("多行文本框 Textarea", "Textarea"),
            Self::PasswordField => locale.text("密码输入框 Password field", "Password field"),
            Self::SearchField => locale.text("搜索框 Search field", "Search field"),
            Self::SegmentedControl => {
                locale.text("分段控制器 Segmented control", "Segmented control")
            }
            Self::ToggleGroup => locale.text("切换按钮组 Toggle group", "Toggle group"),
            Self::Badge => locale.text("徽章 Badge", "Badge"),
            Self::Avatar => locale.text("头像 Avatar", "Avatar"),
            Self::AvatarGroup => locale.text("头像组 Avatar group", "Avatar group"),
            Self::Progress => locale.text("进度条 Progress", "Progress"),
            Self::Skeleton => locale.text("骨架屏 Skeleton", "Skeleton"),
            Self::Alert => locale.text("提示条 Alert", "Alert"),
            Self::Breadcrumb => locale.text("面包屑 Breadcrumb", "Breadcrumb"),
            Self::Pagination => locale.text("分页 Pagination", "Pagination"),
            Self::AnimatedCounter => locale.text("数字滚动 Animated counter", "Animated counter"),
            Self::SlotText => locale.text("老虎机文字 Slot text", "Slot text"),
            Self::TextReveal => locale.text("文字揭示 Text reveal", "Text reveal"),
            Self::TextShimmer => locale.text("状态扫光 Text shimmer", "Text shimmer"),
            Self::TextMorph => locale.text("文字形变 Text morph", "Text morph"),
            Self::InViewTitle => locale.text("入场标题 In-view title", "In-view title"),
            Self::FlowCanvas => locale.text("工作流画布 Flow canvas", "Flow canvas"),
            Self::GraphCanvas => locale.text("知识图谱 Knowledge graph", "Knowledge graph"),
            Self::Viewport3d => locale.text("三维视口 Viewport 3D", "3D viewport"),
            Self::Tooltip => locale.text("工具提示 Tooltip", "Tooltip"),
            Self::Popover => locale.text("弹出面板 Popover", "Popover"),
            Self::HoverCard => locale.text("悬停卡片 Hover card", "Hover card"),
            Self::DropdownMenu => locale.text("下拉菜单 Dropdown menu", "Dropdown menu"),
            Self::ContextMenu => locale.text("上下文菜单 Context menu", "Context menu"),
            Self::UserMenu => locale.text("用户菜单 User menu", "User menu"),
            Self::Dialog => locale.text("对话框 Dialog", "Dialog"),
            Self::Drawer => locale.text("抽屉面板 Drawer", "Drawer"),
            Self::BottomSheet => locale.text("底部多挡面板 Bottom sheet", "Bottom sheet"),
            Self::Accordion => locale.text("手风琴折叠面板 Accordion", "Accordion"),
            Self::ExpandableCard => {
                locale.text("可展开形变卡片 Expandable card", "Expandable card")
            }
            Self::ExpandableText => {
                locale.text("可展开段落文本 Expandable text", "Expandable text")
            }
            Self::ScrollArea => locale.text("边缘渐隐滚动区 Scroll area", "Scroll area"),
            Self::ResizablePanels => {
                locale.text("可调分栏面板 Resizable panels", "Resizable panels")
            }
            Self::FloatingButtonGroup => {
                locale.text("浮动按钮组 Floating button group", "Floating button group")
            }
            Self::ExpandingButtonGroup => locale.text(
                "可展开按钮组 Expanding button group",
                "Expanding button group",
            ),
            Self::Toast => locale.text("独立通知卡片 Toast", "Toast"),
            Self::Select => locale.text("下拉选择器 Select", "Select"),
            Self::Combobox => locale.text("可搜索下拉框 Combobox", "Combobox"),
            Self::MultiSelect => locale.text("多选标签选择器 Multi-select", "Multi-select"),
            Self::MorphSelect => locale.text("形变选择器 Morph select", "Morph select"),
            Self::TagInput => locale.text("标签输入框 Tag input", "Tag input"),
            Self::ChipGroup => locale.text("可筛选标签胶囊组 Chip group", "Chip group"),
            Self::NumberField => locale.text("步进数字输入框 Number field", "Number field"),
            Self::ScrubInput => locale.text("拖拽搓动数值框 Scrub input", "Scrub input"),
            Self::MoneyInput => locale.text("多币种金额输入框 Money input", "Money input"),
            Self::PhoneInput => locale.text("电话号码输入框 Phone input", "Phone input"),
            Self::MentionInput => locale.text("提及输入框 Mention input", "Mention input"),
            Self::PasswordStrength => {
                locale.text("密码强度 Password strength", "Password strength")
            }
            Self::ExpandingSearch => locale.text("展开式搜索 Expanding search", "Expanding search"),
            Self::InlineEdit => locale.text("就地编辑 Inline edit", "Inline edit"),
            Self::DateRangePicker => {
                locale.text("日期区间选择器 Date range picker", "Date range picker")
            }
            Self::TimePicker => locale.text("时间选择器 Time picker", "Time picker"),
            Self::DatePicker => locale.text("日期选择器 Date picker", "Date picker"),
            Self::Calendar => locale.text("日历 Calendar", "Calendar"),
            Self::Rating => locale.text("评分 Rating", "Rating"),
            Self::RulerSlider => locale.text("标尺滑块 Ruler slider", "Ruler slider"),
            Self::RangeHistogramSlider => locale.text(
                "直方图区间滑块 Range histogram slider",
                "Range histogram slider",
            ),
            Self::Slider => locale.text("滑块 Slider", "Slider"),
            Self::ShortcutRecorder => {
                locale.text("快捷键录制 Shortcut recorder", "Shortcut recorder")
            }
            Self::FileDropzone => locale.text("文件拖拽上传区 File dropzone", "File dropzone"),
            Self::SignaturePad => locale.text("手写签名板 Signature pad", "Signature pad"),
            Self::ColorPicker => locale.text("取色器 Color picker", "Color picker"),
            Self::BillingToggle => locale.text("计费周期切换 Billing toggle", "Billing toggle"),
            Self::RichTextEditor => {
                locale.text("富文本编辑器 Rich text editor", "Rich text editor")
            }
            Self::HoldToConfirm => locale.text("长按确认按钮 Hold to confirm", "Hold to confirm"),
            Self::SwipeActions => locale.text("滑动操作列表 Swipe actions", "Swipe actions"),
            Self::Reactions => locale.text("表情回应栏 Reactions", "Reactions"),
            Self::ConfirmMorph => locale.text("原地变形确认胶囊 Confirm morph", "Confirm morph"),
            Self::Stepper => locale.text("步骤指示器 Stepper", "Stepper"),
            Self::Countdown => locale.text("倒计时牌 Countdown", "Countdown"),
            Self::UsageMeter => locale.text("配额用量计 Usage meter", "Usage meter"),
            Self::OnboardingChecklist => {
                locale.text("新手引导清单 Onboarding checklist", "Onboarding checklist")
            }
            Self::AnnouncementBar => locale.text("顶部公告栏 Announcement bar", "Announcement bar"),
            Self::CookieConsent => {
                locale.text("隐私与 Cookie 授权 Cookie consent", "Cookie consent")
            }
            Self::Card => locale.text("信息卡片 Card", "Card"),
            Self::MetricCard => locale.text("指标卡片 Metric card", "Metric card"),
            Self::EmptyState => locale.text("空状态 Empty state", "Empty state"),
            Self::TreeView => locale.text("树形视图 Tree view", "Tree view"),
            Self::TreeTable => locale.text("树形表格 Tree table", "Tree table"),
            Self::SortableDataTable => {
                locale.text("可排序数据表 Sortable data table", "Sortable data table")
            }
            Self::FilterToolbar => locale.text("筛选工具栏 Filter toolbar", "Filter toolbar"),
            Self::ReorderableList => {
                locale.text("可拖拽排序列表 Reorderable list", "Reorderable list")
            }
            Self::Timeline => locale.text("时间轴 Timeline", "Timeline"),
            Self::CodeBlock => locale.text("代码块 Code block", "Code block"),
            Self::JsonViewer => locale.text("JSON 查看器 JSON viewer", "JSON viewer"),
            Self::ImageCompare => locale.text("图像对比 Image compare", "Image compare"),
            Self::Carousel => locale.text("轮播图 Carousel", "Carousel"),
            Self::CardStack => locale.text("堆叠卡片 Card stack", "Card stack"),
            Self::ChatThread => locale.text("聊天消息流 Chat thread", "Chat thread"),
            Self::CommentThread => locale.text("嵌套评论串 Comment thread", "Comment thread"),
            Self::Sparkline => locale.text("迷你趋势图 Sparkline", "Sparkline"),
            Self::Gauge => locale.text("仪表盘 Gauge", "Gauge"),
            Self::BarChart => locale.text("柱状图 Bar chart", "Bar chart"),
            Self::LineChart => locale.text("折线图 Line chart", "Line chart"),
            Self::DonutChart => locale.text("环形图 Donut chart", "Donut chart"),
            Self::Streamgraph => locale.text("河流图 Streamgraph", "Streamgraph"),
            Self::BrushChart => locale.text("刷选时序图 Brush chart", "Brush chart"),
            Self::Ridgeline => locale.text("山脊图 Ridgeline", "Ridgeline"),
            Self::Treemap => locale.text("矩形树图 Treemap", "Treemap"),
            Self::WaffleChart => locale.text("华夫饼图 Waffle chart", "Waffle chart"),
            Self::SlopeChart => locale.text("斜率图 Slope chart", "Slope chart"),
            Self::ActivityHeatmap => locale.text("活动热力图 Activity heatmap", "Activity heatmap"),
            Self::CommandPalette => locale.text("命令面板 Command palette", "Command palette"),
            Self::NotificationCenter => {
                locale.text("通知中心 Notification center", "Notification center")
            }
            Self::FileUpload => locale.text("文件上传 File upload", "File upload"),
            Self::OtpInput => locale.text("验证码输入 Otp input", "OTP input"),
            Self::EmptyStates => locale.text("空状态区块 Empty states", "Empty states"),
            Self::PageHeader => locale.text("页面头部 Page header", "Page header"),
            Self::ComparisonTable => locale.text("对比表 Comparison table", "Comparison table"),
            Self::ChangelogFeed => locale.text("更新日志 Changelog feed", "Changelog feed"),
        }
    }

    pub const fn summary(self, locale: Locale) -> &'static str {
        match self {
            Self::Home => locale.text(
                "原生 Rust 组件、统一动效与画布能力的起点。",
                "A starting point for native Rust components, motion, and canvases.",
            ),
            Self::P0Motion => locale.text(
                "验证弹簧物理、路径截断绘制与 Presence/模糊降级原语。",
                "Verifies spring physics, pathLength slicing, and Presence + blur fallback.",
            ),
            Self::Switch => locale.text(
                "临界阻尼 0.30s 滑行、按住 +5px 伸长与非按压切换形变。",
                "Critically damped 0.30s glide, +5px held stretch, and programmatic scaleX pulse.",
            ),
            Self::Tabs => locale.text(
                "作用域 FLIP 共享布局高亮、方向面板切换、高度变形与溢出边缘渐隐。",
                "Scoped FLIP highlight pill, directional panel motion, height morph, and edge fade.",
            ),
            Self::ElasticSlider => locale.text(
                "26px 橡胶越界拉伸、7px 刻度磁吸脉冲、速度摆动气泡与键盘边界回弹。",
                "26px rubber-band overscroll, 7px detent pulse, swaying bubble, and wall bump.",
            ),
            Self::ToastStack => locale.text(
                "底部升起入场、堆叠折叠/悬停展开、右滑抛掷关闭与原地 Morph 更新。",
                "Bottom-edge rise, tucked/expanded stack, swipe-right dismiss, and in-place morph.",
            ),
            Self::Button => locale.text(
                "按宽度自适应按压缩放、spring.morph 文案宽度变形与保焦点加载指示器。",
                "Adaptive press scale, spring.morph width transitions, and focus-preserving loader.",
            ),
            Self::ActionButton => locale.text(
                "三态流转（箭头 → 旋转弧 → 手绘勾选）、0.24s 临界阻尼宽度变形与自动复位。",
                "Idle -> Pending -> DrawnCheck cycle with 0.24s width morph and auto-reset.",
            ),
            Self::CopyButton => locale.text(
                "系统剪贴板写入、0.22s 零过冲宽度收放、手绘绿色勾选与 1.9s 自动复位。",
                "OS clipboard write, 0.22s width spring, drawn success checkmark, and 1.9s reset.",
            ),
            Self::SplitButton => locale.text(
                "主动作 + 下拉菜单合体胶囊：主区缩放变形、锚定菜单错层展开与键盘导航。",
                "Joined primary + dropdown pill with morphing primary half and staggered floating menu.",
            ),
            Self::ButtonGroup => locale.text(
                "共享表面按钮组：单枚弹簧滑行高亮胶囊、相邻分隔线退让与尾部溢出菜单。",
                "Shared-surface group with travelling FLIP highlight pill, quiet dividers, and overflow menu.",
            ),
            Self::IconMorph => locale.text(
                "8 组矢量变形图标：Menu、Play、Plus、Copy、Theme、Chevron、Bell 响铃与 Heart 火花。",
                "8 vector morphing icons including Play quad-morph, Bell ring, and Heart burst.",
            ),
            Self::ActionSwap => locale.text(
                "多状态形变胶囊：宽度/内边距折叠为圆形加载器、色调图标切换与定时复位。",
                "Multi-state morphing pill folding into a circle spinner with tone swaps and hold timers.",
            ),
            Self::ThemeSwitch => locale.text(
                "统一 4 变体（Reveal / Eclipse / Split / Rise）太阳新月变形主题切换按钮。",
                "Unified 4-variant (Reveal / Eclipse / Split / Rise) sun/moon theme switcher.",
            ),
            Self::Checkbox => locale.text(
                "三态复选框：勾选与半选横杠三顶点平滑变形、44px 热区与 18px 独立按压微缩。",
                "Tri-state checkbox with 3-vertex check/dash morph and snappy spring fill.",
            ),
            Self::RadioGroup => locale.text(
                "滑行高亮单选框组：单枚高亮边框沿 spring.morph 跟随，按压预览 22% 圆点。",
                "Radio list with FLIP travelling highlight ring and snappy inner dot.",
            ),
            Self::RadioCards => locale.text(
                "网格/列表单选卡片：1.5px 选中环沿 physical(0.42, 0) 跨卡片平滑滑行。",
                "Grid/list option cards with a travelling 1.5px selection ring and snappy indicator dot.",
            ),
            Self::Input => locale.text(
                "单行输入框：基于 GPUI Kit InputState，零抖动聚焦描边与弹簧展开错误提示。",
                "Single-line text input with border focus response and spring-animated helper/error copy.",
            ),
            Self::Textarea => locale.text(
                "多行文本框：110px 最小高度、软换行编辑与共享 FieldMessage 弹簧提示行。",
                "Multi-line textarea with 110px default height, soft wrap, and animated field messages.",
            ),
            Self::PasswordField => locale.text(
                "密码输入框：矢量 EyeMorph 眼睛斜线切穿变形与明文/密文切换。",
                "Masked password field with EyeMorph vector slash reveal toggle.",
            ),
            Self::SearchField => locale.text(
                "搜索框：前置高对比放大镜与预留 24px 槽位的弹簧清空按钮。",
                "Search input with adaptive magnifier icon and spring-animated clear slot.",
            ),
            Self::SegmentedControl => locale.text(
                "分段控制器：沉降轨道上的 FLIP 抬升高亮胶囊、悬停预加载与边缘渐隐。",
                "Segmented control with FLIP gliding pill, hover intent preloading, and overflow fade.",
            ),
            Self::ToggleGroup => locale.text(
                "切换按钮组：单选滑行填充与多选相邻连体融合。",
                "Toggle group with gliding single fill or neighbor-joining multiple fills.",
            ),
            Self::Badge => locale.text(
                "徽章：统一 Oklab 混色公式、6 分类色、状态圆点与动态宽度变形。",
                "Oklab-tinted semantic & categorical badge with spring width morphing.",
            ),
            Self::Avatar => locale.text(
                "头像：四档尺寸、图片与首字母回退、弹簧在线状态点。",
                "Circular avatar with initials fallback, image support, and spring status dot.",
            ),
            Self::AvatarGroup => locale.text(
                "头像组：-6px 叠放团队栈、零位移悬停姓名胶囊与方向性 +N 溢出计数。",
                "Overlapping avatar stack with hover tooltips and directional +N overflow count.",
            ),
            Self::Progress => locale.text(
                "进度条：单弹簧同时驱动填充与计数，完成时渐变为成功色并落下对勾。",
                "Progress bar: one spring drives fill and count; turns success-green with a check on completion.",
            ),
            Self::Skeleton => locale.text(
                "骨架屏：逐块错开 90ms 的有限呼吸占位，加载结束淡入真实内容。",
                "Skeleton: finite staggered pulse placeholder that crossfades into real content.",
            ),
            Self::Alert => locale.text(
                "提示条：语义色图标、可关闭并以弹簧折叠高度，内容平滑补位。",
                "Alert: tone icon with a dismiss that springs its height closed so content reflows smoothly.",
            ),
            Self::Breadcrumb => locale.text(
                "面包屑：当前页强调、可点击回溯，新增层级从左滑入。",
                "Breadcrumb: accented current page, clickable ancestors, and left-sliding new crumbs.",
            ),
            Self::Pagination => locale.text(
                "分页：五页窗口跟随当前页，共享标记以 spring.morph 在页码间滑行。",
                "Pagination: a five-page window follows the current page while one mark glides between slots.",
            ),
            Self::AnimatedCounter => locale.text(
                "数字滚动：里程表式数字轮，按变化方向转动并在首位滚起。",
                "Animated counter: odometer digit wheels that turn in the direction the number moved.",
            ),
            Self::SlotText => locale.text(
                "老虎机文字：逐字符滚轮，数字循环、字母洗牌，从左到右依次停稳。",
                "Slot text: per-character reels that count, shuffle letters, and land left to right.",
            ),
            Self::TextReveal => locale.text(
                "文字揭示：逐词从裁剪框升起、淡入并变清晰，一次性入场。",
                "Text reveal: words rise out of their clips, fade in and sharpen once on mount.",
            ),
            Self::TextShimmer => locale.text(
                "状态扫光：光带扫过状态行，结束后落回实色。",
                "Text shimmer: a calm band sweeps the status line, then settles to solid.",
            ),
            Self::TextMorph => locale.text(
                "文字形变：共有字母留场、新字母依次变清晰、消失字母模糊淡出。",
                "Text morph: shared letters stay, new letters sharpen in, removed letters blur away.",
            ),
            Self::InViewTitle => locale.text(
                "入场标题：滚动到 45% 可见时按 5 种方式揭示一次。",
                "In-view title: reveals once at 45% visibility in five styles.",
            ),
            Self::FlowCanvas => locale.text(
                "工作流画布（arc-flow F2–F5）：平移缩放、选择与框选、拖拽吸附与对齐参考线、连线校验与重新连接、小地图与控件栏、剪贴板与撤销。",
                "Flow canvas (arc-flow F2–F5): pan and zoom, selection, snapping drag with alignment guides, validated connect and reconnect, minimap and controls, clipboard and undo.",
            ),
            Self::GraphCanvas => locale.text(
                "知识图谱（arc-graph G3）：后台力导向布局 + 坐标快照、LOD 三级渲染（点 / 外壳 / 卡片）、度数优先标签碰撞剔除与视口裁剪。",
                "Knowledge graph (arc-graph G3): background force layout with snapshot polling, three LOD levels (dots / shells / cards), degree-ranked label collision culling and viewport culling.",
            ),
            Self::Viewport3d => locale.text(
                "三维视口（arc-graphics3d 第四轮，本地设计）：新增 OBJ 几何子集导入与多网格场景，内建金字塔/八面体示例；沿用精确拾取、金色选择、TRS 编辑、重置和取景。仅几何，不支持 MTL/纹理、glTF、PBR 或刚体物理。",
                "3D viewport (arc-graphics3d round 4, local design): OBJ geometry subset and multi-mesh scenes, with bundled pyramid/octahedron assets; precise picking, gold selection, TRS editing, reset and framing. Geometry only: no MTL/textures, glTF, PBR or physics.",
            ),
            Self::Tooltip => locale.text(
                "工具提示：悬停 250ms 浮起，相邻触发器共享 300ms 预热窗口。",
                "Tooltip: lifts after a 250ms hover; neighbours share a 300ms warm window.",
            ),
            Self::Popover => locale.text(
                "弹出面板：点击展开可交互面板，外部按下或 Esc 关闭。",
                "Popover: a click-anchored interactive panel dismissed by an outside press or Escape.",
            ),
            Self::HoverCard => locale.text(
                "悬停卡片：悬停 500ms 展开人物/链接预览，4 行 40ms 错层入场。",
                "Hover card: rich preview after a 500ms hover with a 40ms four-row stagger.",
            ),
            Self::DropdownMenu => locale.text(
                "下拉菜单：触发器宽度弹簧、180° 尖角旋转与指针滑行高亮胶囊。",
                "Dropdown menu: morphing trigger label, 180° chevron, and gliding highlight pill.",
            ),
            Self::ContextMenu => locale.text(
                "上下文菜单：右键指针处展开、视口 8px 夹取与 34px 错层行。",
                "Context menu: opens at the pointer, clamped 8px inside the viewport with staggered rows.",
            ),
            Self::UserMenu => locale.text(
                "用户菜单：颜色+形状变形状态点、内联状态/主题三段切换与退出登录状态。",
                "User menu: shape+colour presence dot, inline status/theme switches, and sign-out loader.",
            ),
            Self::Dialog => locale.text(
                "对话框：220ms 遮罩渐显、spring.smooth 8px 浮起卡片与 SwapText 标题切换。",
                "Dialog: 220ms backdrop fade, spring.smooth 8px card rise, and SwapText header morph.",
            ),
            Self::Drawer => locale.text(
                "抽屉面板：四边临界阻尼滑入、头部拖拽橡胶阻尼与退场 65% 延迟阴影淡出。",
                "Drawer: 4-side edge slide, header drag with rubber-band, and late 65% shadow fade.",
            ),
            Self::BottomSheet => locale.text(
                "底部多挡面板：多挡位高度吸附、位置派生连续遮罩与 120px 渐近橡胶越界拉伸。",
                "Bottom sheet: multi-detent snap stops, position-driven dim, and 120px asymptotic rubber stretch.",
            ),
            Self::Accordion => locale.text(
                "手风琴折叠面板：零过冲高度弹簧、-6px 焦点拉升落位与 180° 尖角旋转。",
                "Accordion: zero-overshoot height spring, -6px focus-pull answer settle, and 180° chevron rotation.",
            ),
            Self::ExpandableCard => locale.text(
                "可展开形变卡片：宽高双轴真实尺寸弹簧、60ms 收起保持与固定内宽防重排。",
                "Expandable card: 2-axis pixel width+height spring, 60ms close hold, and fixed inner layout.",
            ),
            Self::ExpandableText => locale.text(
                "可展开段落文本：多行截断柔和渐隐、距离自适应缓动与等宽双标签交叉切换。",
                "Expandable text: line-clamped soft fade, distance-scaled ease, and fixed-slot label crossfade.",
            ),
            Self::ScrollArea => locale.text(
                "边缘渐隐滚动区：比例边缘渐隐遮罩、900ms 延迟隐藏细胶囊滚动条与横向滚轮。",
                "Scroll area: proportional edge fades, 900ms lingering thin pill scrollbars, and horizontal wheel.",
            ),
            Self::ResizablePanels => locale.text(
                "可调分栏面板：1:1 分隔线拖拽、44px 越界橡胶阻力、可折叠恢复舌片与双击重置。",
                "Resizable panels: 1:1 divider drag, 44px rubber resistance, collapsible restore tabs, and double-click reset.",
            ),
            Self::FloatingButtonGroup => locale.text(
                "浮动按钮组：有间距轻柔托盘、共享 spring.morph 滑行高亮、按压 0.965 微缩与固定宽度文案切换。",
                "Floating button group: spaced tray with shared spring.morph highlight, 0.965 press scale, and fixed-slot label swap.",
            ),
            Self::ExpandingButtonGroup => locale.text(
                "可展开按钮组：常驻单枚展开胶囊、悬停 spring.morph 宽度交替与原地手绘对勾确认。",
                "Expanding button group: one action always expanded, hover width morphing, and inline drawn-check confirmation.",
            ),
            Self::Toast => locale.text(
                "独立通知卡片：120ms 手绘对勾徽章、HeightFrame 高度弹簧变形与双向滑动抛掷关闭。",
                "Standalone toast: 120ms drawn-check badge, HeightFrame smooth height morph, and bidirectional swipe-to-throw dismissal.",
            ),
            Self::Select => locale.text(
                "下拉选择器：方向性文本滚轮 (valueRoll)、180° 尖角弹簧旋转与 40ms 延迟对勾浮现。",
                "Select: directional valueRoll label transition, 180° snappy chevron, and 40ms delayed check indicator.",
            ),
            Self::Combobox => locale.text(
                "可搜索下拉框：关键词过滤、AutoHeight 弹簧高度跟随、静音占位保留与选中落位。",
                "Combobox: keyword filtering, AutoHeight spring listbox, muted placeholder retention, and settled label rise.",
            ),
            Self::MultiSelect => locale.text(
                "多选标签选择器：spring.smooth 胶囊槽位伸缩、方向性 +N 溢出滚轮与手绘勾选动画。",
                "Multi-select: spring.smooth chip slots, directional +N count roll, and self-drawing option checkmarks.",
            ),
            Self::MorphSelect => locale.text(
                "形变选择器：触发器原地膨胀为选项面板、跨分组滑行高亮与选中项腾空飞入顶盖。",
                "Morph select: trigger grows into the options surface with a gliding highlight and lifted label flight.",
            ),
            Self::TagInput => locale.text(
                "标签输入框：两步退格选中环滑行、重复标签缩放脉冲与折行高度弹簧。",
                "Tag input: gliding selection ring, two-step Backspace removal, duplicate pulse, and wrapped row height spring.",
            ),
            Self::ChipGroup => locale.text(
                "可筛选标签胶囊组：18px 联动勾选槽位手绘、+N more 错层展开与 HeightFrame 高度弹簧。",
                "Chip group: 18px coupled check-slot growth, +N more staggered reveal, and HeightFrame row spring.",
            ),
            Self::NumberField => locale.text(
                "步进数字输入框：按位值里程表滚轮、标签拖拽 10px 橡胶阻力与边界吃力回弹。",
                "Number field: place-value odometer wheels, label scrubbing with 10px rubber resistance, and limit strain.",
            ),
            Self::ScrubInput => locale.text(
                "拖拽搓动数值框：四则运算表达式解析、多单位循环、比例轨道填充与 12px 外壳越界拉伸。",
                "Scrub input: arithmetic expression evaluation, unit cycling, proportion fill track, and 12px shell rubber strain.",
            ),
            Self::MoneyInput => locale.text(
                "多币种金额输入框：幽灵分位预占位、按位值翻滚、8 币种菜单与快捷加额胶囊。",
                "Money input: ghost cent placeholders, place-value digit rolls, 8-currency switcher, and quick-add chips.",
            ),
            Self::PhoneInput => locale.text(
                "电话号码输入框：国家面板变形展开、实时分组与形状引导、国际粘贴自动识别、E.164 输出。",
                "Phone input: morphing country panel, live grouping with a shape guide, international paste parsing, and E.164 output.",
            ),
            Self::Slider => locale.text(
                "滑块：1:1 拖拽、橡皮筋越界、释放动量步进、按压轨道滑移与里程表气泡。",
                "Slider: 1:1 drag, rubber limits, momentum stepping, pressed-track glide, and an odometer bubble.",
            ),
            Self::RangeHistogramSlider => locale.text(
                "直方图区间滑块：柱条点亮裁切、柱边缘吸附、动量单柱步进、逐柱键盘行走。",
                "Range histogram slider: lit bar clipping, bin-edge snapping, one-bar momentum, and bar-by-bar keyboard.",
            ),
            Self::RulerSlider => locale.text(
                "标尺滑块：刻度带惯性滑动、点击滑移、逐位滚动读数与触控板横滚。",
                "Ruler slider: inertial tick tape, tap glide, per-digit rolling readout, and trackpad scroll.",
            ),
            Self::Rating => locale.text(
                "评分：三层星形扫入、错峰弹跳波、洗刷预览与词语滚动读数。",
                "Rating: three-layer star sweeps, staggered pop wave, scrub preview, and a rolling word readout.",
            ),
            Self::Calendar => locale.text(
                "日历：月份条带滑动、选中圆盘直线滑移、键盘网格导航与 Today。",
                "Calendar: sliding month strip, straight-line disc glide, keyboard grid nav, and Today.",
            ),
            Self::DatePicker => locale.text(
                "日期选择器：触发器 + 弹层、按部分滚动读数、Calendar 集成与 Clear 页脚。",
                "Date picker: trigger + popover, per-part rolling readout, Calendar integration, and a Clear footer.",
            ),
            Self::TimePicker => locale.text(
                "时间选择器：固定刻度列表、表盘滚动读数、循环高亮与 12h/24h 格式。",
                "Time picker: fixed tick list, clock-face rolling readout, wrapping highlight, and 12h/24h formats.",
            ),
            Self::DateRangePicker => locale.text(
                "日期区间选择器：快捷区间栏 + 双月网格、区间条拉伸、端点滑移与两次点击应用。",
                "Date range picker: preset rail + two month grids, stretching range bars, gliding endpoints, two-click apply.",
            ),
            Self::InlineEdit => locale.text(
                "就地编辑：同尺寸切换输入态、乐观保存对勾、失败回滚与校验揭示。",
                "Inline edit: same-metric edit switch, optimistic saved check, failed rollback, and inline validation.",
            ),
            Self::ExpandingSearch => locale.text(
                "展开式搜索：图标按钮变形为搜索框、分组结果与键盘遍历。",
                "Expanding search: icon button morphs into a grouped search field with keyboard traversal.",
            ),
            Self::PasswordStrength => locale.text(
                "密码强度：四段强度计、规则错峰打勾、滚动剩余计数与单眼形变。",
                "Password strength: four meter segments, staggered rule checks, rolling counts, and a one-eye morph.",
            ),
            Self::MentionInput => locale.text(
                "提及输入框：@/# 触发、排序建议、原子提及调和与值结构输出。",
                "Mention input: @/# triggers, ranked suggestions, atomic mention reconciliation, structured output.",
            ),
            Self::ShortcutRecorder => locale.text(
                "快捷键录制：冲突确认、系统保留组合提醒、平台键帽格式化与裸键拦截。",
                "Shortcut recorder: conflict confirmation, reserved-combo warning, platform key caps, and bare-key guard.",
            ),
            Self::FileDropzone => locale.text(
                "文件拖拽上传区：多状态文件行、进度条、数量上限与去重过滤。",
                "File dropzone: staged file rows with upload progress, caps, and duplicate filtering.",
            ),
            Self::SignaturePad => locale.text(
                "手写签名板：速度可变笔宽轮廓、三色三宽工具栏、60 步撤销重做、笔迹回放与 SVG 导出。",
                "Signature pad: speed-thinned stroke outlines, 3 inks/widths, 60-step undo/redo, replay, and SVG export.",
            ),
            Self::ColorPicker => locale.text(
                "取色器：2D 饱和度明度画布、色相/透明度滑块、四格式 TextMorph 读数、WCAG 对比度与色板保存。",
                "Color picker: 2D saturation-brightness canvas, hue/alpha sliders, 4-format TextMorph readout, WCAG contrast, and swatches.",
            ),
            Self::BillingToggle => locale.text(
                "计费周期切换：0.34s 临界阻尼滑行胶囊、省钱徽章语义着色与 AnimatedCounter 联动报价。",
                "Billing toggle: 0.34s critically damped gliding pill, semantic savings badge, and AnimatedCounter price roll.",
            ),
            Self::RichTextEditor => locale.text(
                "富文本编辑器：Markdown/HTML 双向转换、格式与链接双面工具栏、/ 斜杠块菜单与 300 步历史栈。",
                "Rich text editor: bilateral Markdown/HTML conversion, 2-face format/link toolbar, / slash block menu, and 300-step undo/redo.",
            ),
            Self::HoldToConfirm => locale.text(
                "长按确认按钮：线性填充推进、spring.smooth 释放倒带、双层遮罩颜色翻转与手绘对勾完成态。",
                "Hold to confirm: linear fill progression, spring.smooth release rewind, dual-layer clip color flip, and self-drawing checkmark.",
            ),
            Self::SwipeActions => locale.text(
                "滑动操作列表：收件箱式左右横滑揭示、多动作均分与长滑拉伸提交、0.55 橡胶阻力及无障碍 ⋯ 菜单。",
                "Swipe actions: inbox-style leading/trailing swipe reveal, even action sharing, full-swipe stretch commit, 0.55 rubber band, and accessible ⋯ menu.",
            ),
            Self::Reactions => locale.text(
                "表情回应栏：冲量图标弹跳、方向性计数滚轮、位数宽度弹簧变形与共享高亮浮动选择器。",
                "Reactions: additive icon kick impulse, directional rolling counts, morphing digit width, and floating picker with gliding highlight.",
            ),
            Self::ConfirmMorph => locale.text(
                "原地变形确认胶囊：Press / Hold / Countdown 三模式、280ms 防误触保护期、手绘对勾与内联 Undo 恢复。",
                "Confirm morph: in-place Press / Hold / Countdown confirmation pill, 280ms arming guard, drawn tick, and inline Undo recovery.",
            ),
            Self::Stepper => locale.text(
                "步骤指示器：水平/垂直布局、45ms 级联连接线弹簧、抵达延迟光晕环、手绘对勾与告警叹号及已完成步骤回跳。",
                "Stepper: horizontal/vertical layouts, 45ms cascading connectors, arrival halo ring, drawn check/alert glyphs, and completed step revisit.",
            ),
            Self::Countdown => locale.text(
                "倒计时牌：6/3/10 定制进制最短路径滚轮、最大单位溢出吸收、Large/Compact 双变体与归零呼吸绿点变形。",
                "Countdown: shortest-path base-6/3/10 modular digit wheels, largest-unit overflow absorption, Large/Compact variants, and pulsing live morph.",
            ),
            Self::UsageMeter => locale.text(
                "配额用量计：单色调四阶分段、2px 缝隙联动挤压、超额 45° 斜线阴影与标尺线及图例聚焦滚轮联动。",
                "Usage meter: monochromatic 4-step segments, 2px coupled reflow, 45° overage hatch with limit line, and spotlight legend ticker.",
            ),
            Self::OnboardingChecklist => locale.text(
                "新手引导清单：40px 圆环进度与手绘中心对勾、720ms 删除线停留归档、自动展开下一项与已完成折叠组。",
                "Onboarding checklist: 40px progress ring with center tick, 720ms strikethrough settle, auto-advance panel, and completed disclosure row.",
            ),
            Self::AnnouncementBar => locale.text(
                "顶部公告栏：多消息垂直轮播、20px 环形悬停暂停时钟、内联倒计时与反色横幅活动持久化关闭。",
                "Announcement bar: vertical rotating banner with 20px pause ring clock, live countdown, inverted tone, and remembered dismissal.",
            ),
            Self::CookieConsent => locale.text(
                "隐私与 Cookie 授权：单表面三态弹簧形变（660px 底部横条 ↔ 420px 分类面板 ↔ 44px 角落重开圆钮）与版本化持久化。",
                "Cookie consent: single-surface 3-mode spring morph (660px bar ↔ 420px preferences panel ↔ 44px corner reopen chip) with versioned persistence.",
            ),
            Self::Card => locale.text(
                "信息卡片：悬停 -2px 抬升与媒体微缩放、词级 40ms 状态切换及 480px 快速查看模态详情面板。",
                "Card: -2px hover lift, subtle media zoom, 40ms word-staggered status swap, and 480px quick-look modal.",
            ),
            Self::MetricCard => locale.text(
                "指标卡片：内置 AnimatedCounter 滚轮数字、语义涨跌胶囊自动着色与数值方向升降替换。",
                "Metric card: AnimatedCounter rolling digits, semantic delta badge tinting, and numeric-direction text swap.",
            ),
            Self::EmptyState => locale.text(
                "空状态：图标缩放交叉淡入、文案垂直替换与 spring.smooth 实测高度平滑形变。",
                "Empty state: icon scale cross-fade, copy vertical swap, and spring.smooth measured height morph.",
            ),
            Self::TreeView => locale.text(
                "树形视图：祖先参考线、后缀着色文件图标、旋转箭头、35ms 子节点错层与滑动选中胶囊及完整键盘树导航。",
                "Tree view: ancestor guides, extension-colored file icons, rotating chevrons, 35ms child stagger, gliding selection pill, and full tree keyboard navigation.",
            ),
            Self::TreeTable => locale.text(
                "树形表格：44px 行高、20px 缩进参考线、兄弟级不破层级排序、三态父子联动复选框与 treegrid 键盘导航。",
                "Tree table: 44px rows, 20px ancestor rails, sibling-only sorting, tri-state parent/child checkboxes, and treegrid keyboard navigation.",
            ),
            Self::SortableDataTable => locale.text(
                "可排序数据表：空值固定沉底稳定排序、排序列底色与旋转箭头、Shift 范围多选、Esc 清空与底部计数升降替换。",
                "Sortable data table: stable empty-last sorting, tinted sorted column, rotating sort arrow, Shift range selection, Escape clear, and rolling footer count.",
            ),
            Self::FilterToolbar => locale.text(
                "筛选工具栏：活动筛选胶囊条、Clear all、Field -> Value 两步浮层菜单与同字段原地替换。",
                "Filter toolbar: active filter chips, clear-all button, two-step Field -> Value floating menu, and in-place field chip upsert.",
            ),
            Self::ReorderableList => locale.text(
                "可拖拽排序列表：6 点抓握把手跨行中点拖拽交换、键盘 Up/Down 微调、抬升阴影与 01..NN 方向性滚轮序号。",
                "Reorderable list: 6-dot grip midpoint drag swaps, ArrowUp/ArrowDown nudges, raised lift shadow, and directional 01..NN rank rolls.",
            ),
            Self::Timeline => locale.text(
                "时间轴：按日倒序分组、语义节点与自绘连接线、60ms 错层显露与原地可展开详情。",
                "Timeline: day-grouped reverse-chronological feed with semantic markers, animated rails, and expandable details.",
            ),
            Self::CodeBlock => locale.text(
                "代码块：零依赖轻量词法高亮、文件名与语言角标、内置 CopyButton 剪贴板写入与长代码折叠条。",
                "Code block: lightweight syntax highlighting, filename/language header, integrated CopyButton, and collapsible footer.",
            ),
            Self::JsonViewer => locale.text(
                "JSON 查看器：按类型着色、搜索自动展开祖先分支、大数组分页、单行复制值/路径与完整键盘树导航。",
                "JSON viewer: type-colored tree, search with ancestor auto-open, pagination, value/path copy, and keyboard tree nav.",
            ),
            Self::ImageCompare => locale.text(
                "图像对比：水平/垂直双方向裁切、1:1 拖拽与 9px 边界橡胶阻力、胶囊延展、标签渐隐与双击复位 50%。",
                "Image compare: horizontal/vertical split, 1:1 drag with 9px rubber edges, morphing handle, fading labels, and double-click reset.",
            ),
            Self::Carousel => locale.text(
                "轮播图：居中窥视轨道、动量轻甩与边缘橡皮筋阻力、连续缩放淡化、圆点-胶囊形变与自动轮播暂停。",
                "Carousel: centered peek track, momentum flick with rubber edges, continuous scale/fade, dot-to-pill morph, and auto-play pause.",
            ),
            Self::CardStack => locale.text(
                "堆叠卡片：四层透视叠卡、拖拽抬升与方向印章、橡胶阻尼垂直偏移、轻甩提交及撤销恢复。",
                "Card stack: 4-card deck with drag lift, directional stamps, vertical rubber damping, flick commit, and undo recovery.",
            ),
            Self::ChatThread => locale.text(
                "聊天消息流：UTC 日期分组、5 分钟作者聚簇气泡、附件与表情回应、送达状态、打字呼吸点与圆角输入栏。",
                "Chat thread: UTC day dividers, 5-minute author clustering, attachments, reactions, delivery ticks, typing dots, and composer.",
            ),
            Self::CommentThread => locale.text(
                "嵌套评论串：左侧导轨嵌套、可折叠子回复与头像堆叠、@提及自动补全、原地编辑删除与 Resolve 折叠芯片。",
                "Comment thread: nested rail replies, collapsible branches with avatar stacks, @mention autocomplete, inline edit/delete, and Resolve chip.",
            ),
            Self::Sparkline => locale.text(
                "迷你趋势图：单调三次曲线、左至右笔触绘制、静默面积铺底、指针/键盘搓动游标与暗淡尾迹。",
                "Sparkline: monotone cubic trend line, pen-draw entrance, area wash, pointer/keyboard scrub, and dimmed trail.",
            ),
            Self::Gauge => locale.text(
                "仪表盘：270° 底部开口圆弧、无过冲弹簧扫弧、实时百分比读数与阈值色带状态标签。",
                "Gauge: 270° open-bottom arc meter, spring sweep, synced readout, and threshold-driven tone/status labels.",
            ),
            Self::BarChart => locale.text(
                "柱状图：整洁刻度网格、顶部圆角柱体、虚线均值参考线、区间切换弹簧重排与搓动高亮。",
                "Bar chart: clean gridlines, rounded-top bars, dashed average line, animated range transitions, and scrubbing.",
            ),
            Self::LineChart => locale.text(
                "折线图：多序列平滑/折线模式、虚线对照序列、可开关图例与纵轴重算、弹簧十字准星与自动翻边浮窗。",
                "Line chart: multi-series smooth/linear curves, dashed baseline, interactive legend rescaling, spring crosshair, and flipping tooltip.",
            ),
            Self::DonutChart => locale.text(
                "环形图：自动归并细小分片为 Other、等宽扇区缝隙、悬停/选中径向抬升、中心读数与联动图例。",
                "Donut chart: auto Other grouping, uniform gaps, radial lift on hover/select, center readout, and interactive legend.",
            ),
            Self::Streamgraph => locale.text(
                "河流图：Wiggle/Silhouette/Zero 三基线、97 点单调三次重采样、中心膨出动画与可隐藏图例。",
                "Streamgraph: Wiggle/Silhouette/Zero baselines, 97-point monotone resampling, swell-in reveal, and interactive legend.",
            ),
            Self::BrushChart => locale.text(
                "刷选时序图：焦点+总览双联动、7 点平滑包络带、放大渐显原始线、事件标注防碰撞与拖拽缩放。",
                "Brush chart: focus-overview zoom, 7-point smoothed band, raw detail on zoom-in, event callouts, and interactive brushing.",
            ),
            Self::Ridgeline => locale.text(
                "山脊图：纵向重叠高斯核密度分布、Silverman 自动带宽、中位数色阶、顶层透镜与 Q1–Q3 四分位带。",
                "Ridgeline: overlapping Gaussian KDE rows, Silverman bandwidth, median tinting, elevated lens, and Q1–Q3 band.",
            ),
            Self::Treemap => locale.text(
                "矩形树图：Squarified 层级矩形布局、点击下钻仿射缩放、面包屑导航、第二指标 5 阶着色与方向键聚焦。",
                "Treemap: squarified hierarchy, click drill-down with affine morphing, breadcrumbs, 5-step metric shading, and spatial keys.",
            ),
            Self::WaffleChart => locale.text(
                "华夫饼图：10×10 单位网格、最大余数法无偏分配、最小移动重排、无色差次级形状编码与交互图例。",
                "Waffle chart: 10×10 unit grid, largest-remainder allocation, minimal cell reassignment, secondary shapes, and interactive legend.",
            ),
            Self::SlopeChart => locale.text(
                "斜率图：双时刻数值与排名对比、一维标签防重叠扩散、细引导线、排名升降徽标与最近斜线命中。",
                "Slope chart: two-moment rank/value shift, 1D collision-free labels, leader lines, rank-delta badges, and nearest-line hit.",
            ),
            Self::ActivityHeatmap => locale.text(
                "活动热力图：GitHub 风格贡献日历、自动四分位 0–4 级强度着色、对角线波浪入场与等级筛选图例。",
                "Activity heatmap: GitHub-style calendar grid, automatic quartile levels, diagonal wave reveal, and level filter legend.",
            ),
            Self::NotificationCenter => locale.text("通知中心：已读筛选、详情、批量标记与清理。", "Notification center: read filters, details, bulk marking, and cleanup."),
            Self::FileUpload => locale.text("文件上传：类型大小验证、进度、取消与失败重试。", "File upload: type/size validation, progress, cancellation, and retry."),
            Self::OtpInput => locale.text("验证码：逐槽输入、粘贴、方向键和错误状态。", "OTP: per-slot input, paste, arrows, and errors."),
            Self::EmptyStates => locale.text("四种空状态、三阶段独立插画及本地加载/完成流程。", "Four scenes with phase-specific artwork and local loading/completion."),
            Self::PageHeader => locale.text("项目头部：页签、归档、问题完成与滚动收紧。", "Project header: tabs, archive, issue completion, and scroll condensation."),
            Self::ComparisonTable => locale.text("对比表：只看差异、窄布局竞品切换与行动按钮。", "Comparison: differences, narrow competitor picker, and CTA."),
            Self::ChangelogFeed => locale.text("更新日志：月份、多类型筛选与详情折叠。", "Changelog: months, multi-kind filters, and collapsible details."),
            Self::CommandPalette => locale.text(
                "命令面板：多词加权搜索、最佳命中分组、高亮与不循环键盘导航。",
                "Command palette: weighted multi-word search, best-match groups, highlights, and non-wrapping keyboard navigation.",
            ),
        }
    }
}
