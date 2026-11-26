//! Single-component fixtures for pixel baselines.
//!
//! Each fixture renders exactly one component on a fixed canvas so the resulting
//! PNG can be compared against a stored baseline. Keep the canvas small: a diff
//! should point at the component, not at surrounding chrome.

use fluent_ui::gpui::AppContext as _;
use fluent_ui::gpui::{
    AnyElement, App, FocusHandle, IntoElement, ParentElement, Styled, Window, div, px,
};
use fluent_ui::gpui_base::input::InputState;
use fluent_ui::{
    Avatar, AvatarActive, AvatarColor, AvatarGroup, AvatarGroupLayout, AvatarShape, AvatarSize,
    Badge, BadgeAppearance, BadgeColor, BadgeIconPosition, BadgeShape, BadgeSize, Breadcrumb,
    BreadcrumbItem, BreadcrumbSize, Button, ButtonAppearance, Card, CardFooter, CardHeader,
    Carousel, CarouselNavType, Checkbox, CheckboxState, ControlSize, CounterBadge, Dialog, Divider,
    Field, FluentIcon, FluentTheme, Link, Menu, MenuHeader, MenuItem, Popover, Presence,
    ProgressBar, Radio, Sheet, SheetSide, Spinner, SpinnerSize, SplitButton, Switch, TabItem,
    TabList, TextInput,
};

/// One baseline fixture.
pub struct Fixture {
    /// Stable name; it is also the baseline file name.
    pub name: &'static str,
    /// Logical canvas width.
    pub width: f32,
    /// Logical canvas height.
    pub height: f32,
}

const W: f32 = 240.0;

/// Every fixture, in baseline order.
pub const FIXTURES: &[Fixture] = &[
    Fixture {
        name: "button-primary",
        width: W,
        height: 60.0,
    },
    Fixture {
        name: "button-secondary",
        width: W,
        height: 60.0,
    },
    Fixture {
        name: "button-subtle",
        width: W,
        height: 60.0,
    },
    Fixture {
        name: "card-medium",
        width: 320.0,
        height: 220.0,
    },
    Fixture {
        name: "card-selectable",
        width: 320.0,
        height: 220.0,
    },
    Fixture {
        name: "carousel-steps",
        width: 400.0,
        height: 220.0,
    },
    Fixture {
        name: "carousel-gallery",
        width: 400.0,
        height: 220.0,
    },
    Fixture {
        name: "split-button",
        width: W,
        height: 60.0,
    },
    Fixture {
        name: "split-button-open",
        width: 364.0,
        height: 240.0,
    },
    Fixture {
        name: "split-button-multiline",
        width: 360.0,
        height: 240.0,
    },
    Fixture {
        name: "checkbox-unchecked",
        width: W,
        height: 50.0,
    },
    Fixture {
        name: "checkbox-checked",
        width: W,
        height: 50.0,
    },
    Fixture {
        name: "checkbox-checkmark",
        width: W,
        height: 190.0,
    },
    Fixture {
        name: "checkbox-mixed",
        width: W,
        height: 130.0,
    },
    Fixture {
        name: "radio-checked",
        width: W,
        height: 50.0,
    },
    Fixture {
        name: "selection-geometry",
        width: 320.0,
        height: 160.0,
    },
    Fixture {
        name: "switch-on",
        width: W,
        height: 50.0,
    },
    Fixture {
        name: "switch-off",
        width: W,
        height: 50.0,
    },
    Fixture {
        name: "input-outline",
        width: W,
        height: 56.0,
    },
    Fixture {
        name: "field-with-hint",
        width: W,
        height: 96.0,
    },
    Fixture {
        name: "link-default",
        width: W,
        height: 40.0,
    },
    Fixture {
        name: "divider-horizontal",
        width: W,
        height: 40.0,
    },
    Fixture {
        name: "badge-danger",
        width: W,
        height: 40.0,
    },
    Fixture {
        name: "counter-badge-overflow",
        width: W,
        height: 40.0,
    },
    // Badge carries so many variants (appearance × color × size × shape,
    // plus icons and counters) that one matrix fixture guards them all.
    Fixture {
        name: "badges-matrix",
        width: 520.0,
        height: 300.0,
    },
    Fixture {
        name: "progress-40",
        width: W,
        height: 40.0,
    },
    Fixture {
        name: "tabs-horizontal",
        width: 340.0,
        height: 60.0,
    },
    Fixture {
        name: "tabs-vertical",
        width: 220.0,
        height: 140.0,
    },
    Fixture {
        name: "breadcrumb-medium",
        width: 420.0,
        height: 96.0,
    },
    Fixture {
        name: "menu-panel",
        width: 240.0,
        height: 220.0,
    },
    Fixture {
        name: "dialog-open",
        width: 420.0,
        height: 260.0,
    },
    Fixture {
        name: "avatar-medium",
        width: W,
        height: 60.0,
    },
    Fixture {
        name: "avatar-sizes",
        width: 700.0,
        height: 260.0,
    },
    Fixture {
        name: "avatar-presence",
        width: 660.0,
        height: 100.0,
    },
    Fixture {
        name: "avatar-active",
        width: 440.0,
        height: 110.0,
    },
    Fixture {
        name: "avatar-group-spread",
        width: 400.0,
        height: 100.0,
    },
    Fixture {
        name: "avatar-group-stack",
        width: 320.0,
        height: 100.0,
    },
    Fixture {
        name: "avatar-group-overflow",
        width: 440.0,
        height: 300.0,
    },
    Fixture {
        name: "dialog-sheet-open",
        width: 640.0,
        height: 420.0,
    },
    Fixture {
        name: "sheet-right-open",
        width: 460.0,
        height: 300.0,
    },
    Fixture {
        name: "spinner-medium",
        width: 240.0,
        height: 60.0,
    },
    Fixture {
        name: "progress-indeterminate",
        width: 240.0,
        height: 40.0,
    },
    Fixture {
        name: "popover-open",
        width: 320.0,
        height: 220.0,
    },
];

/// Canvas size of a fixture, in logical pixels.
pub fn size(name: &str) -> Option<(f32, f32)> {
    FIXTURES
        .iter()
        .find(|fixture| fixture.name == name)
        .map(|fixture| (fixture.width, fixture.height))
}

/// Four named people: enough to stack, spread or overflow.
fn group_members() -> Vec<Avatar> {
    [
        "Ada Lovelace",
        "Grace Hopper",
        "Alan Turing",
        "Katherine Johnson",
    ]
    .into_iter()
    .map(Avatar::new)
    .collect()
}

/// A tab-stop focus handle that survives redraws.
///
/// Fixtures are rendered as `RenderOnce` trees, so a fresh `cx.focus_handle()`
/// each frame would replace the strip's stop every paint. The keyed state keeps
/// one handle for the fixture's lifetime.
fn tab_focus(window: &mut Window, cx: &mut App, key: &'static str) -> FocusHandle {
    let state = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true));
    state.read(cx).clone()
}

/// Renders one fixture, or `None` when the name is unknown.
pub fn render(name: &str, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let element = match name {
        "button-primary" => Button::new("fx-button-primary")
            .appearance(ButtonAppearance::Primary)
            .accessibility_label("Save")
            .child("Save")
            .into_any_element(),
        "button-secondary" => Button::new("fx-button-secondary")
            .appearance(ButtonAppearance::Secondary)
            .accessibility_label("Cancel")
            .child("Cancel")
            .into_any_element(),
        "button-subtle" => Button::new("fx-button-subtle")
            .appearance(ButtonAppearance::Subtle)
            .accessibility_label("Subtle")
            .child("Subtle")
            .into_any_element(),
        "carousel-steps" => {
            let theme = FluentTheme::global(cx);
            let t = theme.tokens();
            let slide = |index: usize, label: &'static str, background, foreground| {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .p(px(12.))
                    .rounded(t.radius.medium)
                    .bg(background)
                    .child(
                        div()
                            .text_size(t.font_size.base_300)
                            .font_weight(t.font_weight.semibold)
                            .text_color(foreground)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(foreground)
                            .child(format!("Slide {}", index + 1)),
                    )
            };
            Carousel::new("fx-carousel-steps")
                .slide(slide(
                    0,
                    "Hero banner",
                    t.color.brand_background,
                    t.color.neutral_foreground_on_brand,
                ))
                .slide(slide(
                    1,
                    "Release notes",
                    t.color.neutral_background_3,
                    t.color.neutral_foreground_1,
                ))
                .slide(slide(
                    2,
                    "Get started",
                    t.color.neutral_background_5,
                    t.color.neutral_foreground_1,
                ))
                .nav(CarouselNavType::Steps)
                .w(px(360.))
                .h(px(180.))
                .into_any_element()
        }
        "carousel-gallery" => {
            let theme = FluentTheme::global(cx);
            let t = theme.tokens();
            Carousel::new("fx-carousel-gallery")
                .slide(
                    div()
                        .size_full()
                        .rounded(t.radius.medium)
                        .bg(t.color.brand_background),
                )
                .slide(
                    div()
                        .size_full()
                        .rounded(t.radius.medium)
                        .bg(t.color.neutral_background_3),
                )
                .thumbnail(div().size_full().bg(t.color.brand_background))
                .thumbnail(div().size_full().bg(t.color.neutral_background_3))
                .nav(CarouselNavType::Gallery)
                .w(px(360.))
                .h(px(180.))
                .into_any_element()
        }
        "card-medium" => {
            let theme = FluentTheme::global(cx);
            let t = theme.tokens();
            Card::new("fx-card-medium")
                .w(px(280.))
                .header(
                    CardHeader::new()
                        .title(
                            div()
                                .text_size(t.font_size.base_300)
                                .child("Presentation deck"),
                        )
                        .description(
                            div()
                                .text_size(t.font_size.base_200)
                                .text_color(t.color.neutral_foreground_2)
                                .child("Mona Kane"),
                        ),
                )
                .child(
                    div()
                        .text_size(t.font_size.base_200)
                        .text_color(t.color.neutral_foreground_2)
                        .child("Quarterly review"),
                )
                .footer(
                    CardFooter::new()
                        .child(Button::new("fx-card-action").child("Action"))
                        .action(
                            Button::new("fx-card-more")
                                .appearance(ButtonAppearance::Subtle)
                                .icon(FluentIcon::MoreHorizontal)
                                .icon_only()
                                .accessibility_label("More actions"),
                        ),
                )
                .into_any_element()
        }
        "card-selectable" => {
            let theme = FluentTheme::global(cx);
            let t = theme.tokens();
            Card::new("fx-card-selectable")
                .w(px(280.))
                .selectable(true)
                .selected(true)
                .header(
                    CardHeader::new()
                        .title(div().text_size(t.font_size.base_300).child("App Name"))
                        .description(
                            div()
                                .text_size(t.font_size.base_200)
                                .text_color(t.color.neutral_foreground_2)
                                .child("Developer"),
                        ),
                )
                .child(
                    div()
                        .text_size(t.font_size.base_200)
                        .text_color(t.color.neutral_foreground_2)
                        .child("Bring your team together."),
                )
                .into_any_element()
        }
        "split-button" => SplitButton::new(
            "fx-split-button",
            "Accept",
            Menu::new("fx-split-menu")
                .item(MenuItem::new("fx-split-in-person", "Accept in person")),
        )
        .accessibility_label("Accept")
        .into_any_element(),
        "split-button-open" => SplitButton::new(
            "fx-split-open",
            "Accept",
            Menu::new("fx-split-open-menu")
                .item(MenuItem::new("fx-split-open-in-person", "Accept in person"))
                .item(MenuItem::new("fx-split-open-virtually", "Accept virtually")),
        )
        .accessibility_label("Accept")
        .open(true)
        .into_any_element(),
        "split-button-multiline" => SplitButton::new(
            "fx-split-multiline",
            "Accept\nNow",
            Menu::new("fx-split-multiline-menu")
                .item(MenuItem::new("fx-split-multiline-later", "Accept later")),
        )
        .accessibility_label("Accept now")
        .open(true)
        .into_any_element(),
        "checkbox-unchecked" => Checkbox::new("fx-checkbox-unchecked")
            .label("Send updates")
            .into_any_element(),
        "checkbox-checked" => Checkbox::new("fx-checkbox-checked")
            .checked(true)
            .label("Send updates")
            .into_any_element(),
        // The checkmark is separate artwork per box size, so the four
        // combinations Fluent distinguishes are captured together.
        "checkbox-checkmark" => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Checkbox::new("fx-checkmark-medium")
                    .checked(true)
                    .label("Send updates"),
            )
            .child(
                Checkbox::new("fx-checkmark-large")
                    .size(ControlSize::Large)
                    .checked(true)
                    .label("Large"),
            )
            .child(
                Checkbox::new("fx-checkmark-disabled")
                    .checked(true)
                    .disabled(true)
                    .label("Disabled and checked"),
            )
            .child(
                Checkbox::new("fx-checkmark-disabled-large")
                    .size(ControlSize::Large)
                    .checked(true)
                    .disabled(true)
                    .label("Large, disabled and checked"),
            )
            .into_any_element(),
        "checkbox-mixed" => div()
            .w(px(200.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Checkbox::new("fx-checkbox-mixed")
                    .state(CheckboxState::Mixed)
                    .label("Send email and text updates"),
            )
            .child(
                Checkbox::new("fx-checkbox-mixed-large")
                    .size(ControlSize::Large)
                    .state(CheckboxState::Mixed)
                    .label("同步工作区通知及团队共享的更新"),
            )
            .child(
                Checkbox::new("fx-checkbox-mixed-disabled")
                    .state(CheckboxState::Mixed)
                    .disabled(true)
                    .label("Sync team preferences"),
            )
            .into_any_element(),
        "radio-checked" => Radio::new("fx-radio-checked")
            .checked(true)
            .label("Option B")
            .into_any_element(),
        "selection-geometry" => div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(
                        Radio::new("fx-radio-default")
                            .checked(true)
                            .label("Default"),
                    )
                    .child(
                        Radio::new("fx-radio-large")
                            .size(ControlSize::Large)
                            .checked(true)
                            .label("Large"),
                    )
                    .child(Radio::new("fx-radio-disabled").checked(true).disabled(true)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(Switch::new("fx-medium-off").checked(false))
                    .child(Switch::new("fx-medium-on").checked(true).label("Default")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(
                        Switch::new("fx-small-off")
                            .size(ControlSize::Small)
                            .checked(false),
                    )
                    .child(
                        Switch::new("fx-small-on")
                            .size(ControlSize::Small)
                            .checked(true)
                            .label("Small"),
                    )
                    .child(
                        Switch::new("fx-small-disabled")
                            .size(ControlSize::Small)
                            .checked(true)
                            .disabled(true),
                    ),
            )
            .into_any_element(),
        "switch-on" => Switch::new("fx-switch-on")
            .checked(true)
            .label("Wi-Fi")
            .into_any_element(),
        "switch-off" => Switch::new("fx-switch-off")
            .checked(false)
            .label("Wi-Fi")
            .into_any_element(),
        "input-outline" => {
            let state = cx.new(|cx| InputState::new(window, cx).placeholder("Placeholder"));
            div()
                .w(px(200.))
                .child(TextInput::new(&state).accessibility_label("Input"))
                .into_any_element()
        }
        "field-with-hint" => {
            let state = cx.new(|cx| InputState::new(window, cx));
            div()
                .w(px(200.))
                .child(
                    Field::new("Display name")
                        .required(true)
                        .hint("Shown to other people.")
                        .child(TextInput::new(&state).accessibility_label("Display name")),
                )
                .into_any_element()
        }
        "link-default" => Link::new("fx-link", "Learn more").into_any_element(),
        "divider-horizontal" => div().w(px(200.)).child(Divider::new()).into_any_element(),
        "badge-danger" => Badge::new("Danger")
            .color(BadgeColor::Danger)
            .into_any_element(),
        "badges-matrix" => div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(10.))
            .p(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Badge::new("Brand"))
                    .child(Badge::new("Danger").color(BadgeColor::Danger))
                    .child(Badge::new("Important").color(BadgeColor::Important))
                    .child(Badge::new("Informative").color(BadgeColor::Informative))
                    .child(Badge::new("Severe").color(BadgeColor::Severe))
                    .child(Badge::new("Subtle").color(BadgeColor::Subtle))
                    .child(Badge::new("Success").color(BadgeColor::Success))
                    .child(Badge::new("Warning").color(BadgeColor::Warning)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Badge::new("Filled"))
                    .child(Badge::new("Ghost").appearance(BadgeAppearance::Ghost))
                    .child(Badge::new("Outline").appearance(BadgeAppearance::Outline))
                    .child(Badge::new("Tint").appearance(BadgeAppearance::Tint))
                    .child(
                        Badge::new("Ghost danger")
                            .appearance(BadgeAppearance::Ghost)
                            .color(BadgeColor::Danger),
                    )
                    .child(
                        Badge::new("Tint success")
                            .appearance(BadgeAppearance::Tint)
                            .color(BadgeColor::Success),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Badge::dot())
                    .child(Badge::dot().color(BadgeColor::Success))
                    .child(Badge::new("Small").size(BadgeSize::Small))
                    .child(Badge::new("Medium"))
                    .child(Badge::new("Large").size(BadgeSize::Large))
                    .child(Badge::new("Extra large").size(BadgeSize::ExtraLarge)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Badge::new("Circular"))
                    .child(Badge::new("Rounded").shape(BadgeShape::Rounded))
                    .child(
                        Badge::new("Square")
                            .shape(BadgeShape::Square)
                            .appearance(BadgeAppearance::Tint),
                    )
                    .child(
                        Badge::new("Small rounded")
                            .size(BadgeSize::Small)
                            .shape(BadgeShape::Rounded),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Badge::new("New").icon(FluentIcon::Checkmark))
                    .child(
                        Badge::new("New")
                            .icon(FluentIcon::Add)
                            .icon_position(BadgeIconPosition::After),
                    )
                    .child(
                        Badge::new("")
                            .icon(FluentIcon::Info)
                            .appearance(BadgeAppearance::Outline)
                            .label("Information"),
                    )
                    .child(
                        Badge::new("Tiny")
                            .icon(FluentIcon::Checkmark)
                            .size(BadgeSize::Small),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(CounterBadge::new(0))
                    .child(CounterBadge::new(5))
                    .child(CounterBadge::new(0).show_zero(true))
                    .child(CounterBadge::new(120))
                    .child(CounterBadge::new(7).dot(true))
                    .child(CounterBadge::new(9).color(BadgeColor::Success)),
            )
            .into_any_element(),
        // Exceeds the default 99 overflow, so the label renders "99+".
        "counter-badge-overflow" => div()
            .flex()
            .items_center()
            .justify_center()
            .w_full()
            .child(CounterBadge::new(120).color(BadgeColor::Danger))
            .into_any_element(),
        "progress-40" => div()
            .w(px(200.))
            .child(ProgressBar::new(40.))
            .into_any_element(),
        // Both of these are loops. The gallery holds them still for
        // screenshots (`FLUENT_GALLERY_REDUCE_MOTION`), so the baseline records
        // the reduced-motion shape: the spinner's static two-thirds arc and the
        // parked indeterminate segment.
        "spinner-medium" => div()
            .w(px(240.))
            .h(px(60.))
            .flex()
            .items_center()
            .justify_center()
            .child(Spinner::new().size(SpinnerSize::Medium))
            .into_any_element(),
        "progress-indeterminate" => div()
            .w(px(200.))
            .child(ProgressBar::new(0.).indeterminate())
            .into_any_element(),
        // The panel is deferred, so the fixture must open it explicitly; the
        // trigger itself is what the flex parent lays out.
        "popover-open" => div()
            .w(px(288.))
            .h(px(180.))
            .p(px(16.))
            .flex()
            .flex_col()
            .items_start()
            .child(
                Popover::new("fx-popover")
                    .trigger(
                        Button::new("fx-popover-trigger")
                            .appearance(ButtonAppearance::Secondary)
                            .accessibility_label("Open")
                            .child("Open"),
                    )
                    .content(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child("Rename the file")
                            .child(
                                Button::new("fx-popover-action")
                                    .appearance(ButtonAppearance::Primary)
                                    .accessibility_label("Apply")
                                    .child("Apply"),
                            ),
                    )
                    .default_open(true),
            )
            .into_any_element(),
        "avatar-medium" => Avatar::new("Ada Lovelace")
            .size(AvatarSize::Medium)
            .into_any_element(),
        "avatar-sizes" => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div().flex().items_end().gap(px(12.)).children(
                    AvatarSize::ALL[..7]
                        .iter()
                        .map(|size| Avatar::new("Ada Lovelace").size(*size)),
                ),
            )
            .child(
                div().flex().items_end().gap(px(16.)).children(
                    AvatarSize::ALL[7..]
                        .iter()
                        .map(|size| Avatar::new("Ada Lovelace").size(*size)),
                ),
            )
            .into_any_element(),
        "avatar-presence" => div()
            .flex()
            .items_center()
            .gap(px(12.))
            .children(
                [
                    (Presence::Available, "Ada Lovelace"),
                    (Presence::Away, "Grace Hopper"),
                    (Presence::Busy, "Alan Turing"),
                    (Presence::DoNotDisturb, "Katherine Johnson"),
                    (Presence::Offline, "Edsger Dijkstra"),
                    (Presence::OutOfOffice, "Barbara Liskov"),
                    (Presence::Unknown, "Donald Knuth"),
                    (Presence::Blocked, "Margaret Hamilton"),
                ]
                .into_iter()
                .map(|(presence, name)| {
                    Avatar::new(name)
                        .size(AvatarSize::ExtraLarge)
                        .presence(presence)
                }),
            )
            .into_any_element(),
        "avatar-active" => div()
            .flex()
            .items_center()
            .gap(px(24.))
            .child(
                Avatar::new("Ada Lovelace")
                    .size(AvatarSize::ExtraLarge)
                    .active(AvatarActive::Active),
            )
            .child(
                Avatar::new("Grace Hopper")
                    .size(AvatarSize::ExtraLarge)
                    .active(AvatarActive::Inactive),
            )
            .child(
                Avatar::new("Alan Turing")
                    .size(AvatarSize::ExtraLarge)
                    .shape(AvatarShape::Square),
            )
            .child(
                Avatar::new("Katherine Johnson")
                    .size(AvatarSize::ExtraLarge)
                    .color(AvatarColor::Brand),
            )
            .child(
                Avatar::new("Edsger Dijkstra")
                    .size(AvatarSize::ExtraLarge)
                    .color(AvatarColor::Colorful),
            )
            .into_any_element(),

        "avatar-group-spread" => AvatarGroup::new(group_members())
            .size(AvatarSize::ExtraLarge)
            .layout(AvatarGroupLayout::Spread)
            .into_any_element(),
        "avatar-group-stack" => AvatarGroup::new(group_members())
            .size(AvatarSize::ExtraLarge)
            .layout(AvatarGroupLayout::Stack)
            .into_any_element(),
        "avatar-group-overflow" => AvatarGroup::new(group_members())
            .size(AvatarSize::ExtraLarge)
            .max_inline_items(3)
            .default_open(true)
            .into_any_element(),

        "tabs-horizontal" => TabList::new("fx-tabs")
            .track_focus(&tab_focus(window, cx, "fx-tabs-focus"))
            .default_selected(0)
            .tab(TabItem::new("fx-tab-a", "Overview"))
            .tab(TabItem::new("fx-tab-b", "Activity"))
            .tab(TabItem::new("fx-tab-c", "Archived").disabled(true))
            .into_any_element(),
        "tabs-vertical" => TabList::new("fx-tabs-vertical")
            .track_focus(&tab_focus(window, cx, "fx-tabs-vertical-focus"))
            .vertical()
            .default_selected(1)
            .tab(TabItem::new("fx-vtab-a", "Overview"))
            .tab(TabItem::new("fx-vtab-b", "Activity"))
            .tab(TabItem::new("fx-vtab-c", "Settings"))
            .into_any_element(),
        "breadcrumb-medium" => div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Breadcrumb::new("fx-breadcrumb")
                    .item(BreadcrumbItem::new("Home").on_click(|_, _| ()))
                    .item(
                        BreadcrumbItem::new("Projects")
                            .icon(FluentIcon::Home)
                            .on_click(|_, _| ()),
                    )
                    .item(BreadcrumbItem::new("Fluent design").current()),
            )
            .child(
                Breadcrumb::new("fx-breadcrumb-small")
                    .size(BreadcrumbSize::Small)
                    .item(BreadcrumbItem::new("Home").on_click(|_, _| ()))
                    .item(BreadcrumbItem::new("Archive").disabled(true))
                    .item(BreadcrumbItem::new("Report").current()),
            )
            .into_any_element(),
        "menu-panel" => Menu::new("fx-menu")
            .header(MenuHeader::new("Actions"))
            .item(MenuItem::new("fx-menu-rename", "Rename"))
            .item(MenuItem::new("fx-menu-copy", "Copy"))
            .separator()
            .item(MenuItem::new("fx-menu-archive", "Archive").disabled(true))
            .item(MenuItem::new("fx-menu-delete", "Delete").danger(true))
            .into_any_element(),
        "dialog-open" => Dialog::new("fx-dialog")
            .title("Edit details")
            .open(true)
            .child("Dialogs dim the page and take focus.")
            .footer_child(
                Button::new("fx-dialog-cancel")
                    .appearance(ButtonAppearance::Secondary)
                    .accessibility_label("Cancel")
                    .child("Cancel"),
            )
            .into_any_element(),
        "dialog-sheet-open" => Dialog::new("fx-parent-dialog")
            .title("Parent dialog")
            .open(true)
            .child("The child sheet must paint above this card and its scrim.")
            .child(
                Sheet::new("fx-child-sheet")
                    .title("Child sheet")
                    .size(px(260.))
                    .open(true)
                    .child("This panel stays above the parent dialog.")
                    .footer_child(Button::new("fx-child-action").child("Child action")),
            )
            .into_any_element(),
        "sheet-right-open" => Sheet::new("fx-sheet-right")
            .side(SheetSide::Right)
            .default_open(true)
            .title("Filters")
            .child("Narrow the list to what you need.")
            .footer_child(
                Button::new("fx-sheet-cancel")
                    .appearance(ButtonAppearance::Secondary)
                    .accessibility_label("Cancel")
                    .child("Cancel"),
            )
            .footer_child(
                Button::new("fx-sheet-apply")
                    .appearance(ButtonAppearance::Primary)
                    .accessibility_label("Apply")
                    .child("Apply"),
            )
            .into_any_element(),
        _ => return None,
    };
    Some(element)
}
