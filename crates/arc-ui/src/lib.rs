//! Ported from Arc (MIT) © 2026 Elia Kuratli
//! Arc UI components for GPUI Kit, organized by Arc category.

pub mod actions;
pub mod data;
pub mod disclosure;
pub mod feedback;
pub mod inputs;
pub mod overlay;
pub mod text;

pub use actions::action_button::{ActionButton, ActionButtonState};
pub use actions::action_swap::{ActionSwap, ActionSwapSize, ActionSwapState, ActionSwapTone};
pub use actions::button::{Button, ButtonSize, ButtonVariant};
pub use actions::button_group::{
    ButtonGroup, ButtonGroupItem, ButtonGroupMenu, ButtonGroupMenuItem, ButtonGroupOrientation,
    ButtonGroupSize, ButtonGroupVariant,
};
pub use actions::copy_button::{CopyButton, CopyButtonVariant, CopyFeedbackState};
pub use actions::expanding_button_group::{
    EBG_DEFAULT_CONFIRM_SECS, EBG_HYSTERESIS_PX, ExpandingButtonGroup, ExpandingButtonGroupItem,
    ExpandingButtonGroupSize, ExpandingButtonGroupTone, ExpandingButtonMetrics,
    ebg_item_target_width, ebg_resolve_expanded_id, ebg_slot_text_width,
};
pub use actions::floating_button_group::{
    FBG_APPEAR_SCALE, FBG_PRESS_SCALE, FloatingButtonGroup, FloatingButtonGroupAction,
    FloatingButtonGroupItem, FloatingButtonGroupOrientation, FloatingButtonGroupSize,
    FloatingButtonGroupVariant, fbg_highlight_target_scale, fbg_reserved_content_width,
};
pub use actions::hold_to_confirm::{
    HOLD_TO_CONFIRM_POINTER_SLACK_PX, HoldToConfirm, HoldToConfirmTone, hold_check_draw_sample,
    hold_linear_progress,
};
pub use actions::icon_morph::{ChevronPointing, IconMorph, IconMorphName};
pub use actions::shortcut_recorder::{
    Shortcut, ShortcutBinding, ShortcutPlatform, ShortcutRecorder, ShortcutToken, format_shortcut,
    normalize_shortcut, shortcut_from_event, shortcut_reserved_bindings, shortcut_tokens,
};
pub use actions::split_button::{SplitButton, SplitButtonAction, SplitButtonVariant};
pub use actions::theme_switch::{ThemeSwitch, ThemeSwitchVariant};
pub use data::avatar::{Avatar, AvatarSize, AvatarStatus, initials_for};
pub use data::avatar_group::{AvatarGroup, AvatarGroupMember};
pub use disclosure::accordion::{
    Accordion, AccordionItem, AccordionSize, accordion_content_sample,
};
pub use disclosure::breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use disclosure::expandable_card::{
    CARD_CLOSE_HOLD_SECS, CARD_OPEN_CONTENT_DELAY_SECS, CARD_SETTLE_TIME_SECS, ExpandableCard,
    expandable_card_box_target, expandable_card_content_opacity,
};
pub use disclosure::expandable_text::{
    EXPANDABLE_TEXT_LINE_HEIGHT, ExpandableText, expandable_text_close_duration,
    expandable_text_ease, expandable_text_fade_strength, expandable_text_label_sample,
    expandable_text_open_duration,
};
pub use disclosure::pagination::{Pagination, window_start};
pub use disclosure::resizable_panels::{
    DividerCollapseMode, PANEL_DEFAULT_MIN, PANEL_KEY_BIG_STEP, PANEL_KEY_STEP,
    PANEL_STRETCH_LIMIT, ResizablePanel, ResizablePanels, panel_band, panel_collapse_threshold,
    panel_rubber, resolve_panel_boundary,
};
pub use disclosure::scroll_area::{
    SCROLL_AREA_DEFAULT_FADE, SCROLL_AREA_DEFAULT_HIDE_DELAY_SECS, SCROLL_AREA_MIN_THUMB,
    ScrollArea, ScrollAreaEdges, ScrollAreaOrientation, ScrollbarsVisibility,
    scroll_area_edge_fades, scroll_area_thumb_metrics,
};
pub use disclosure::tabs::{TabItem, Tabs};
pub use feedback::alert::{Alert, AlertTone};
pub use feedback::badge::{Badge, BadgeColor, BadgeSize, BadgeTone};
pub use feedback::progress::{Progress, progress_percentage};
pub use feedback::skeleton::{Skeleton, pulse_opacity};
pub use feedback::toast::{
    TOAST_DEFAULT_DURATION_SECS, TOAST_MAX_WIDTH, TOAST_SWIPE_DISTANCE, TOAST_SWIPE_VELOCITY,
    Toast, resolve_toast_swipe_release, toast_copy_target_height,
};
pub use feedback::toast_stack::{
    ToastAction, ToastOptions, ToastPatch, ToastPosition, ToastRecord, ToastStack, ToastStackStore,
    ToastType,
};
pub use gpui_kit::component::input::{InputState, TextareaState};
pub use inputs::billing_toggle::{
    BILLING_CLIP_SPRING, BILLING_GLIDE_SPRING, BillingPrice, BillingToggle, BillingToggleOption,
    BillingToggleSize, billing_default_options, billing_next_index,
};
pub use inputs::calendar::{
    Calendar, CalendarDate, calendar_add_days, calendar_add_months, calendar_date_key,
    calendar_days_in_month, calendar_from_epoch_days, calendar_month_label, calendar_month_start,
    calendar_same_day, calendar_same_month, calendar_strip_spring, calendar_to_epoch_days,
    calendar_weekday, calendar_weeks,
};
pub use inputs::checkbox::{Checkbox, CheckboxState};
pub use inputs::chip_group::{
    CHIP_CHECK_SLOT_PX, CHIP_REVEAL_MAX_DELAY_SECS, CHIP_REVEAL_STAGGER_SECS, ChipGroup,
    ChipOption, chip_check_metrics, chip_more_swap_sample, chip_reveal_progress,
    toggle_chip_group_value,
};
pub use inputs::color_picker::{
    ColorFormat, ColorPicker, ColorSwatch, ContrastGrade, Hsva, RgbaColor, color_to_hex,
    contrast_grade, contrast_ratio, format_color, hsl_to_rgb, hsv_to_rgb, oklch_to_rgb,
    parse_color, rgb_to_hsl, rgb_to_hsv, rgb_to_oklch, rgba_to_hsla,
};
pub use inputs::combobox::{
    COMBOBOX_EMPTY_HEIGHT_PX, COMBOBOX_MAX_LISTBOX_HEIGHT_PX, COMBOBOX_OPTION_HEIGHT_PX,
    COMBOBOX_TEXT_EM_PX, Combobox, ComboboxOption, combobox_empty_sample, combobox_settle_sample,
    combobox_target_height, filter_combobox_options, next_enabled_combobox_match,
};
pub use inputs::date_picker::{DATE_PICKER_CLOSE_DELAY_SECS, DatePicker};
pub use inputs::date_range_picker::{
    DateRange, DateRangePicker, date_range_slide_spring, date_range_stretch_spring,
};
pub use inputs::elastic_slider::{ElasticSlider, ElasticSliderMark};
pub use inputs::expanding_search::{
    EXPANDING_SEARCH_COLLAPSED_PX, EXPANDING_SEARCH_EXPANDED_PX, EXPANDING_SEARCH_MAX_RESULTS,
    ExpandingSearch, ExpandingSearchItem, expanding_search_group_by, expanding_search_morph_spring,
    expanding_search_rank,
};
pub use inputs::file_dropzone::{
    FileDropzone, FileDropzoneItem, FileDropzoneListPlacement, FileDropzoneStatus,
    file_dropzone_add, format_file_size,
};
pub use inputs::inline_edit::{
    INLINE_EDIT_FAIL_FLASH_SECS, INLINE_EDIT_SAVED_HOLD_SECS, InlineEdit, InlineEditPhase,
    inline_edit_clean,
};
pub use inputs::input::Input;
pub use inputs::mention_input::{
    Mention, MentionChannel, MentionInput, MentionKind, MentionPerson, MentionSuggestion,
    MentionTrigger, MentionValue, mention_find_trigger, mention_rank, mention_reconcile,
    mention_text,
};
pub use inputs::money_input::{
    MONEY_LIMIT_FLASH_SECS, MONEY_MAX_INTEGER_DIGITS, MoneyCurrencyInfo, MoneyInput,
    MoneyInputDetails, MoneyPart, MoneyValueEvent, format_money_minor, format_money_whole_major,
    money_bump_x_offset, money_convert_draft, money_currency_info, money_draft_to_minor,
    money_glide_spring, money_kick_spring, money_minor_to_draft, money_parse_pasted,
    money_parts_of, sanitize_money_draft,
};
pub use inputs::morph_select::{
    MORPH_SELECT_DEFAULT_MAX_LIST_H, MORPH_SELECT_DEFAULT_PANEL_W, MORPH_SELECT_GROUP_HEADER_H,
    MORPH_SELECT_LID_H, MORPH_SELECT_OPTION_H, MorphSearchable, MorphSelect, MorphSelectAlign,
    MorphSelectGroup, MorphSelectItem, MorphSelectOption, MorphSelectSection,
    estimate_morph_trigger_width, morph_select_fly_spring, morph_select_glide_spring,
    morph_select_grow_spring, morph_select_list_face_sample, morph_select_shrink_spring,
    morph_select_width_spring, normalize_morph_select_items,
};
pub use inputs::multi_select::{
    MULTI_SELECT_CHIP_EM_PX, MULTI_SELECT_CHIP_GAP_PX, MULTI_SELECT_CHIP_MAX_W_PX, MultiSelect,
    MultiSelectOption, estimate_multi_select_slot_width, multi_select_count_roll_sample,
    next_enabled_multi_select_option, toggle_multi_select_value,
};
pub use inputs::number_field::{
    NUMBER_FIELD_LIMIT_HINT_SECS, NUMBER_FIELD_PUSH_CAP, NUMBER_FIELD_PUSH_GAIN,
    NUMBER_FIELD_PUSH_WINDOW_SECS, NUMBER_FIELD_RUBBER_LIMIT_PX, NUMBER_FIELD_SCRUB_PX,
    NumberField, NumberFieldAffix, NumberFieldSize, number_field_bump_offset,
    number_field_icon_shake_x, number_field_rubber, number_field_step_from,
};
pub use inputs::password_field::PasswordField;
pub use inputs::password_strength::{
    PasswordRule, PasswordStrength, PasswordStrengthLevels, PasswordStrengthResult,
    password_strength_default_rules, password_strength_estimate,
};
pub use inputs::phone_input::{
    PHONE_CLOSED_RADIUS, PHONE_COUNTRIES, PHONE_LIST_MAX_H, PHONE_OPEN_RADIUS, PHONE_PAGE,
    PHONE_PANEL_MAX, PhoneCountry, PhoneInput, PhoneInputDetails, PhoneStatus, PhoneValueEvent,
    phone_cap_digits, phone_country_by_iso, phone_flag_of, phone_format_e164,
    phone_format_national, phone_glide_spring, phone_grow_spring, phone_matches_query,
    phone_parse_number, phone_shrink_spring, phone_status_of, phone_to_e164, phone_width_spring,
};
pub use inputs::radio_cards::{RadioCardOption, RadioCards, RadioCardsLayout};
pub use inputs::radio_group::{RadioGroup, RadioOption};
pub use inputs::range_histogram_slider::{
    RANGE_HISTOGRAM_BIN_SNAP_PX, RANGE_HISTOGRAM_BUMP_PX, RANGE_HISTOGRAM_STRETCH_PX,
    RangeHistogramSlider, range_histogram, range_histogram_format_default, range_histogram_pct_of,
    range_histogram_project, range_histogram_snap, range_histogram_thumb_spring,
};
pub use inputs::rating::{
    RATING_POP_VELOCITY, RATING_WAVE_GAP_SECS, Rating, RatingSize, rating_pop_spring,
};
pub use inputs::rich_text_editor::{
    RICH_TEXT_GLIDE_SPRING, RICH_TEXT_TOOLBAR_MORPH_SPRING, RichTextBlockType, RichTextEditor,
    RichTextHistoryState, RichTextInlineMark, RichTextValue, apply_block_to_markdown,
    filter_slash_items, html_to_markdown, is_safe_rich_url, markdown_to_html, normalize_rich_url,
    rich_text_value_from_markdown, toggle_inline_mark_in_markdown,
};
pub use inputs::ruler_slider::{
    RULER_POWER, RULER_STRETCH_PX, RULER_TAP_SLOP_PX, RULER_TIME_CONSTANT_MS,
    RULER_WHEEL_SETTLE_SECS, RulerSlider, ruler_format_default, ruler_glide_spring, ruler_snap,
};
pub use inputs::scrub_input::{
    SCRUB_INPUT_OVERSHOOT_CAP_PX, SCRUB_INPUT_SLOP_PX, SCRUB_INPUT_STRAIN_LIMIT_PX, ScrubInput,
    ScrubInputSize, evaluate_scrub_expression, format_scrub_number, scrub_input_rubber,
    scrub_input_settle_spring, scrub_round_to, scrub_unit_swap_sample,
};
pub use inputs::search_field::SearchField;
pub use inputs::segmented_control::{Segment, SegmentedControl};
pub use inputs::select::{
    SELECT_INDICATOR_DELAY_SECS, SELECT_TEXT_EM_PX, Select, SelectOption,
    next_enabled_select_option, select_indicator_sample, select_value_roll_sample,
};
pub use inputs::signature_pad::{
    InkColor, InkOption, InkPoint, InkStroke, InkStrokeDrawn, InkWidth, SIGNATURE_PAD_HEIGHT,
    SIGNATURE_PAD_WIDTH, SignaturePad, signature_outline_to_path, signature_stroke_outline,
    signature_stroke_path, signature_to_svg,
};
pub use inputs::slider::{
    SLIDER_BUMP_PX, SLIDER_LINGER_SECS, SLIDER_SNAP_PX, SLIDER_STRETCH_PX, Slider, SliderMark,
    SliderValue, slider_format_default, slider_glyph_opacity, slider_pct_of,
    slider_project_velocity, slider_snap, slider_thumb_spring,
};
pub use inputs::switch::Switch;
pub use inputs::tag_input::{
    TAG_DUPLICATE_PULSE_SECS, TAG_INPUT_MIN_CONTENT_H_PX, TagInput, tag_duplicate_pulse_scale,
    tag_placeholder_sample, try_add_tag,
};
pub use inputs::textarea::Textarea;
pub use inputs::time_picker::{TimePicker, time_picker_display, time_picker_to_minutes};
pub use inputs::toggle_group::{ToggleGroup, ToggleGroupItem, ToggleGroupSize, ToggleGroupType};
pub use overlay::bottom_sheet::{
    BottomSheet, SHEET_CLOSED_GAP, SHEET_EXTENSION, SHEET_FLICK_VELOCITY, SHEET_LOW_DIM,
    SHEET_MAX_WIDTH, SHEET_PROJECTION_SECS, SHEET_STRETCH_LIMIT, SheetStop, normalize_detents,
    resolve_sheet_release, sheet_backdrop_dim, sheet_rubber, sheet_stop_offset, sheet_unrubber,
};
pub use overlay::context_menu::{ContextMenu, ContextMenuItem};
pub use overlay::dialog::{
    ArcDialog, DIALOG_MAX_WIDTH, DIALOG_VIEWPORT_MARGIN, dialog_card_y_offset, swap_text_sample,
};
pub use overlay::drawer::{
    DRAWER_CONTAINED_WIDTH, DRAWER_FLING_VELOCITY, DRAWER_INNER_RADIUS, DRAWER_MAX_VERTICAL_SIZE,
    DRAWER_WIDTH, Drawer, DrawerSide, drawer_exit_opacity, drawer_pan_offset,
    drawer_should_dismiss,
};
pub use overlay::dropdown_menu::{DropdownItem, DropdownMenu};
pub use overlay::hover_card::{
    ArcHoverCard, HoverCardAlign, HoverCardProfile, HoverCardSide, HoverCardStat,
};
pub use overlay::install as install_overlay_layer;
pub use overlay::popover::{ArcPopover, PopoverSide};
pub use overlay::tooltip::{ArcOverlay, ArcTooltip, TooltipMachine, TooltipSide, TooltipVisual};
pub use overlay::user_menu::{
    ThemePreference, UserMenu, UserMenuAlign, UserMenuItem, UserMenuUser, UserStatus,
};
pub use text::animated_counter::{
    AnimatedCounter, CounterPart, counter_parts, counter_text, glyph_alpha, wheel_offset,
};
pub use text::in_view_title::{
    InViewTitle, InViewTitleLevel, InViewTitleVariant, TitleTracks, track_progress, word_step,
};
pub use text::slot_text::{SlotAlign, SlotText, SlotValue, group_en_us, reel_keys, strip_for};
pub use text::text_morph::{TextMorph, estimated_width, glyph_keys, glyph_positions};
pub use text::text_reveal::{RevealSample, TextReveal, TextRevealLevel, stagger_step, word_delay};
pub use text::text_shimmer::{
    BAND_EM, TextShimmer, bell_strength, glyph_advance, shimmer_base, shimmer_glyph_color,
    sweep_position,
};
