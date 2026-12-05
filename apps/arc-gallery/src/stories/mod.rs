//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Story registry for `arc-gallery` with bilingual `zh-CN` / `en-US` metadata.

use arc_tokens::Locale;

/// 面板展示实际生效的主题颜色，但不把缺省值写成固定覆盖。
fn theme_color_value(
    value: &gpui_kit::SharedString,
    fallback: gpui_kit::Hsla,
) -> gpui_kit::SharedString {
    if !value.is_empty() {
        return value.clone();
    }
    let rgb = fallback.to_rgb();
    arc_ui::color_to_hex(arc_ui::rgb_to_hsv(
        arc_ui::RgbaColor {
            r: rgb.r,
            g: rgb.g,
            b: rgb.b,
            a: rgb.a,
        },
        0.0,
    ))
    .into()
}

pub mod accordion;
pub mod accordion_gallery;
pub mod action_button;
pub mod action_swap;
pub mod activity_heatmap;
pub mod ai_orb;
pub mod alert;
pub mod animated_counter;
pub mod announcement_bar;
pub mod avatar;
pub mod avatar_group;
pub mod badge;
pub mod bar_chart;
pub mod billing_toggle;
pub mod bottom_sheet;
pub mod branched_menu;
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
pub mod commit;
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
pub mod fold_text;
pub mod folder;
pub mod folder_float;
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
pub mod lattice_loader;
pub mod line_chart;
pub mod mention_input;
pub mod metric_card;
pub mod money_input;
pub mod morph_select;
pub mod multi_select;
pub mod music_player;
pub mod number_field;
pub mod onboarding_checklist;
pub mod option_wheel;
pub mod p0_motion;
pub mod p7_blocks;
pub mod pagination;
pub mod password_field;
pub mod password_strength;
pub mod phone_input;
pub mod popover;
pub mod progress;
pub mod pulse_heart;
pub mod radio_cards;
pub mod radio_group;
pub mod range_histogram_slider;
pub mod rating;
pub mod reactions;
pub mod reflective_card;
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
pub mod slide_commit;
pub mod slider;
pub mod slope_chart;
pub mod slot_text;
pub mod sortable_data_table;
pub mod sparkline;
pub mod split_button;
pub mod spring_check;
pub mod stepper;
pub mod streamgraph;
pub mod stroke_text;
pub mod swipe_actions;
pub mod swipe_row;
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
    MusicPlayer,
    OptionWheel,
    ReflectiveCard,
    BranchedMenu,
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
    FoldText,
    StrokeText,
    InViewTitle,
    FlowCanvas,
    Tooltip,
    Popover,
    FolderFloat,
    Folder,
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
    SwipeRow,
    SlideCommit,
    Reactions,
    ConfirmMorph,
    Stepper,
    Countdown,
    LatticeLoader,
    UsageMeter,
    OnboardingChecklist,
    AnnouncementBar,
    CookieConsent,
    PulseHeart,
    SpringCheck,
    AiOrb,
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
    Commit,
    JsonViewer,
    ImageCompare,
    Carousel,
    AccordionGallery,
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
        StoryId::MusicPlayer,
        StoryId::OptionWheel,
        StoryId::ReflectiveCard,
        StoryId::BranchedMenu,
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
        StoryId::FoldText,
        StoryId::StrokeText,
        StoryId::InViewTitle,
        StoryId::Tooltip,
        StoryId::Popover,
        StoryId::FolderFloat,
        StoryId::Folder,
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
        StoryId::SwipeRow,
        StoryId::SlideCommit,
        StoryId::Reactions,
        StoryId::ConfirmMorph,
        StoryId::Stepper,
        StoryId::Countdown,
        StoryId::LatticeLoader,
        StoryId::UsageMeter,
        StoryId::OnboardingChecklist,
        StoryId::AnnouncementBar,
        StoryId::CookieConsent,
        StoryId::PulseHeart,
        StoryId::SpringCheck,
        StoryId::AiOrb,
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
        StoryId::Commit,
        StoryId::JsonViewer,
        StoryId::ImageCompare,
        StoryId::Carousel,
        StoryId::AccordionGallery,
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
            Self::MusicPlayer => "story-music-player",
            Self::OptionWheel => "story-option-wheel",
            Self::ReflectiveCard => "story-reflective-card",
            Self::BranchedMenu => "story-branched-menu",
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
            Self::FoldText => "story-fold-text",
            Self::StrokeText => "story-stroke-text",
            Self::InViewTitle => "story-in-view-title",
            Self::FlowCanvas => "story-flow-canvas-page",
            Self::GraphCanvas => "story-graph-canvas-page",
            Self::Viewport3d => "story-viewport3d",
            Self::Tooltip => "story-tooltip",
            Self::Popover => "story-popover",
            Self::FolderFloat => "story-folder-float",
            Self::Folder => "story-folder",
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
            Self::SwipeRow => "story-swipe-row",
            Self::SlideCommit => "story-slide-commit",
            Self::Reactions => "story-reactions",
            Self::ConfirmMorph => "story-confirm-morph",
            Self::Stepper => "story-stepper",
            Self::Countdown => "story-countdown",
            Self::LatticeLoader => "story-lattice-loader",
            Self::UsageMeter => "story-usage-meter",
            Self::OnboardingChecklist => "story-onboarding-checklist",
            Self::AnnouncementBar => "story-announcement-bar",
            Self::CookieConsent => "story-cookie-consent",
            Self::PulseHeart => "story-pulse-heart",
            Self::SpringCheck => "story-spring-check",
            Self::AiOrb => "story-ai-orb",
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
            Self::Commit => "story-commit",
            Self::JsonViewer => "story-json-viewer",
            Self::ImageCompare => "story-image-compare",
            Self::Carousel => "story-carousel",
            Self::AccordionGallery => "story-accordion-gallery",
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
            Self::MusicPlayer => "P4",
            Self::OptionWheel => "P4",
            Self::ReflectiveCard => "P6",
            Self::BranchedMenu => "P6",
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
            Self::FoldText => "P2",
            Self::StrokeText => "P2",
            Self::InViewTitle => "P2",
            Self::FlowCanvas => "Flow",
            Self::GraphCanvas => "Graph",
            Self::Viewport3d => "3D",
            Self::Tooltip => "P3",
            Self::Popover => "P3",
            Self::FolderFloat => "P3",
            Self::Folder => "P6",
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
            Self::SwipeRow => "P5",
            Self::SlideCommit => "P5",
            Self::Reactions => "P5",
            Self::ConfirmMorph => "P5",
            Self::Stepper => "P5",
            Self::Countdown => "P5",
            Self::LatticeLoader => "P5",
            Self::UsageMeter => "P5",
            Self::OnboardingChecklist => "P5",
            Self::AnnouncementBar => "P5",
            Self::CookieConsent => "P5",
            Self::PulseHeart => "P5",
            Self::SpringCheck => "P5",
            Self::AiOrb => "P5",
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
            Self::Commit => "P6",
            Self::JsonViewer => "P6",
            Self::ImageCompare => "P6",
            Self::Carousel => "P6",
            Self::AccordionGallery => "P6",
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
            | Self::FoldText
            | Self::StrokeText
            | Self::InViewTitle => SidebarGroup::TextFeedback,
            Self::Tabs
            | Self::Breadcrumb
            | Self::Pagination
            | Self::Tooltip
            | Self::Popover
            | Self::FolderFloat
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
            | Self::MusicPlayer
            | Self::OptionWheel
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
            | Self::SwipeRow
            | Self::SlideCommit
            | Self::Reactions
            | Self::ConfirmMorph
            | Self::Stepper
            | Self::Countdown
            | Self::LatticeLoader
            | Self::UsageMeter
            | Self::OnboardingChecklist
            | Self::AnnouncementBar
            | Self::CookieConsent
            | Self::PulseHeart
            | Self::SpringCheck
            | Self::AiOrb => SidebarGroup::Actions,
            Self::Card
            | Self::Folder
            | Self::ReflectiveCard
            | Self::BranchedMenu
            | Self::MetricCard
            | Self::EmptyState
            | Self::TreeView
            | Self::TreeTable
            | Self::SortableDataTable
            | Self::FilterToolbar
            | Self::ReorderableList
            | Self::Timeline
            | Self::CodeBlock
            | Self::Commit
            | Self::JsonViewer
            | Self::ImageCompare
            | Self::Carousel
            | Self::AccordionGallery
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
            Self::PulseHeart => "脉冲爱心",
            Self::SpringCheck => "弹簧勾选",
            Self::AiOrb => "状态光球",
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
            Self::MusicPlayer => locale.text("音乐播放器", "Music player"),
            Self::OptionWheel => locale.text("选项滚轮 Option wheel", "Option wheel"),
            Self::ReflectiveCard => locale.text("金属反光卡片 Reflective card", "Reflective card"),
            Self::BranchedMenu => locale.text("分支菜单 Branched menu", "Branched menu"),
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
            Self::FoldText => locale.text("折纸文字 Fold text", "Fold text"),
            Self::StrokeText => locale.text("描边文字 Stroke text", "Stroke text"),
            Self::InViewTitle => locale.text("入场标题 In-view title", "In-view title"),
            Self::FlowCanvas => locale.text("工作流画布 Flow canvas", "Flow canvas"),
            Self::GraphCanvas => locale.text("知识图谱 Knowledge graph", "Knowledge graph"),
            Self::Viewport3d => locale.text("三维视口 Viewport 3D", "3D viewport"),
            Self::Tooltip => locale.text("工具提示 Tooltip", "Tooltip"),
            Self::Popover => locale.text("弹出面板 Popover", "Popover"),
            Self::FolderFloat => locale.text("漂浮文件夹 Folder float", "Folder float"),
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
            Self::SwipeRow => locale.text("侧滑操作行 Swipe row", "Swipe row"),
            Self::SlideCommit => locale.text("滑动确认胶囊 Slide commit", "Slide commit"),
            Self::Reactions => locale.text("表情回应栏 Reactions", "Reactions"),
            Self::ConfirmMorph => locale.text("原地变形确认胶囊 Confirm morph", "Confirm morph"),
            Self::Stepper => locale.text("步骤指示器 Stepper", "Stepper"),
            Self::Countdown => locale.text("倒计时牌 Countdown", "Countdown"),
            Self::LatticeLoader => locale.text("点阵加载状态 Lattice loader", "Lattice loader"),
            Self::UsageMeter => locale.text("配额用量计 Usage meter", "Usage meter"),
            Self::OnboardingChecklist => {
                locale.text("新手引导清单 Onboarding checklist", "Onboarding checklist")
            }
            Self::AnnouncementBar => locale.text("顶部公告栏 Announcement bar", "Announcement bar"),
            Self::CookieConsent => {
                locale.text("隐私与 Cookie 授权 Cookie consent", "Cookie consent")
            }
            Self::PulseHeart => locale.text("脉冲爱心 Pulse heart", "Pulse heart"),
            Self::SpringCheck => locale.text("弹簧勾选 Spring check", "Spring check"),
            Self::AiOrb => locale.text("AI 状态光球 AiOrb", "AI orb"),
            Self::Folder => locale.text("交互文件夹 Folder", "Folder"),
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
            Self::Commit => locale.text("变更摘要卡片 Commit", "Commit summary card"),
            Self::JsonViewer => locale.text("JSON 查看器 JSON viewer", "JSON viewer"),
            Self::ImageCompare => locale.text("图像对比 Image compare", "Image compare"),
            Self::Carousel => locale.text("轮播图 Carousel", "Carousel"),
            Self::AccordionGallery => {
                locale.text("手风琴画廊 Accordion gallery", "Accordion gallery")
            }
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
}
