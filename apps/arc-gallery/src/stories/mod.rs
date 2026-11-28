//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Story registry for `arc-gallery` with bilingual `zh-CN` / `en-US` metadata.

use arc_tokens::Locale;

pub mod accordion;
pub mod action_button;
pub mod action_swap;
pub mod alert;
pub mod animated_counter;
pub mod avatar;
pub mod avatar_group;
pub mod badge;
pub mod billing_toggle;
pub mod bottom_sheet;
pub mod breadcrumb;
pub mod button;
pub mod button_group;
pub mod calendar;
pub mod checkbox;
pub mod chip_group;
pub mod color_picker;
pub mod combobox;
pub mod context_menu;
pub mod copy_button;
pub mod date_picker;
pub mod date_range_picker;
pub mod dialog;
pub mod drawer;
pub mod dropdown_menu;
pub mod elastic_slider;
pub mod expandable_card;
pub mod expandable_text;
pub mod expanding_button_group;
pub mod expanding_search;
pub mod file_dropzone;
pub mod floating_button_group;
pub mod flow_canvas;
pub mod hover_card;
pub mod icon_morph;
pub mod in_view_title;
pub mod inline_edit;
pub mod input;
pub mod mention_input;
pub mod money_input;
pub mod morph_select;
pub mod multi_select;
pub mod number_field;
pub mod p0_motion;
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
pub mod resizable_panels;
pub mod rich_text_editor;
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
pub mod slot_text;
pub mod split_button;
pub mod switch;
pub mod tabs;
pub mod tag_input;
pub mod text_morph;
pub mod text_reveal;
pub mod text_shimmer;
pub mod textarea;
pub mod theme_switch;
pub mod time_picker;
pub mod toast;
pub mod toast_stack;
pub mod toggle_group;
pub mod tooltip;
pub mod user_menu;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum StoryId {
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
}

impl StoryId {
    pub const ALL: &'static [StoryId] = &[
        StoryId::FlowCanvas,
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
    ];

    pub const fn id(self) -> &'static str {
        match self {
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
        }
    }

    pub const fn stage(self) -> &'static str {
        match self {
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
        }
    }

    pub const fn title(self, locale: Locale) -> &'static str {
        match self {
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
        }
    }

    pub const fn summary(self, locale: Locale) -> &'static str {
        match self {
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
        }
    }
}
