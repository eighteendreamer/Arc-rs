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
pub mod bottom_sheet;
pub mod breadcrumb;
pub mod button;
pub mod button_group;
pub mod checkbox;
pub mod context_menu;
pub mod copy_button;
pub mod dialog;
pub mod drawer;
pub mod dropdown_menu;
pub mod elastic_slider;
pub mod expandable_card;
pub mod expandable_text;
pub mod expanding_button_group;
pub mod floating_button_group;
pub mod hover_card;
pub mod icon_morph;
pub mod in_view_title;
pub mod input;
pub mod p0_motion;
pub mod pagination;
pub mod password_field;
pub mod popover;
pub mod progress;
pub mod radio_cards;
pub mod radio_group;
pub mod resizable_panels;
pub mod scroll_area;
pub mod search_field;
pub mod segmented_control;
pub mod skeleton;
pub mod slot_text;
pub mod split_button;
pub mod switch;
pub mod tabs;
pub mod text_morph;
pub mod text_reveal;
pub mod text_shimmer;
pub mod textarea;
pub mod theme_switch;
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
}

impl StoryId {
    pub const ALL: &'static [StoryId] = &[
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
        }
    }
}
