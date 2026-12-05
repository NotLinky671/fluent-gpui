//! Fluent styling over the published NSH base controls.

use std::rc::Rc;

use nsh_base::{ContextMenuEvents, context_menu, menu_item};
use nsh_core::{
    element::{ImageSrc, KeyOptions, StyleRefinement, after_render, on_key_with, overlay, svg},
    keymap::When,
    prelude::*,
};

mod drop_down_chevron;

use self::drop_down_chevron::ChevronMotion;
use crate::{
    material::{ACRYLIC_FALLBACK, acrylic_style, acrylic_texture, transparency_enabled},
    theme::{FluentTheme, Palette},
};

/// Visual treatment of a button, named the way WinUI names its button styles.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonAppearance {
    /// `DefaultButtonStyle`: the standard button.
    #[default]
    Default,
    /// `AccentButtonStyle`: the emphasized button, on the accent fill.
    Accent,
    /// `SubtleButtonStyle`: no fill until the pointer is on it.
    Subtle,
}

const CLEAR: AdaptiveColor = AdaptiveColor::TRANSPARENT;

const FILL_TRANSITION_MS: f32 = 83.0;
const BUTTON_RADIUS: f32 = 4.0;
const BUTTON_FILL_GROUP: &str = "fluent-button-fill";
const LINK_GROUP: &str = "fluent-link-fill";

fn focus(style: StyleRefinement, palette: Palette) -> StyleRefinement {
    style
        .outline(px(2.0))
        .outline_offset(px(2.0))
        .outline_color(if palette.high_contrast {
            palette.focus
        } else {
            palette.ink
        })
}

/// A text button with a constant or reactive label shared by its text and accessible name.
/// Native NSH owns pointer and keyboard activation.
pub fn fluent_button(
    label: impl Into<Prop<SharedString>>,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_base::ButtonElement {
    let label = label.into();
    button_padding(button_shell(
        FluentTheme::current(),
        appearance,
        disabled.into(),
        Prop::bind(move || Some(label.get())),
    ))
    .on_press(press)
    .child(button_text(label))
}

/// A button with custom content and an optional accessible name override.
/// Supply a name when the content does not provide one. Native NSH owns
/// activation, and the shell shares its appearance and states with [`fluent_button`].
///
/// The content owns its size and its padding: the shell leaves both to the
/// caller (a graphic button sets `size`, a long-text button `max_w` or
/// `w_full` and `px_*`), so the same call serves a 50 DIP icon tile and a
/// stretched sentence. It keeps a 32 DIP minimum height, the default Fluent
/// button height.
///
/// The accessible name can be a constant or a reactive value.
pub fn fluent_button_with(
    accessibility_label: Prop<Option<SharedString>>,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
    content: impl IntoElement,
) -> nsh_base::ButtonElement {
    button_shell(
        FluentTheme::current(),
        appearance,
        disabled.into(),
        accessibility_label,
    )
    .on_press(press)
    .child(content)
}

/// An icon-only button whose accessible name is supplied by the caller.
/// The icon is decorative and the caller sets the icon and button dimensions.
pub fn fluent_icon_button(
    accessibility_label: impl Into<Prop<SharedString>>,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
    icon: impl IntoElement,
) -> nsh_base::ButtonElement {
    let label = accessibility_label.into();
    fluent_button_with(
        Prop::bind(move || Some(label.get())),
        appearance,
        disabled,
        press,
        view()
            .pointer_events(PointerEvents::None)
            .accessibility_elements_hidden(true)
            .child(icon),
    )
}

// WinUI's 11/5/11/6 content padding for text buttons.
fn button_padding(button: nsh_base::ButtonElement) -> nsh_base::ButtonElement {
    button.px(px(11.0)).pt(px(5.0)).pb(px(6.0))
}

fn button_text(label: Prop<SharedString>) -> nsh_core::element::Text {
    text(label)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(14.0))
        .accessibility_elements_hidden(true)
}

// Regular and drop-down buttons share the native Button shell.
fn button_shell(
    theme: FluentTheme,
    appearance: ButtonAppearance,
    disabled: Prop<bool>,
    accessibility_label: Prop<Option<SharedString>>,
) -> nsh_base::ButtonElement {
    use ButtonAppearance::*;
    let palette = theme.palette;
    let accent = appearance == Accent;
    let subtle = appearance == Subtle;
    // WinUI's fills are translucent layers, not solid colours: the button keeps
    // one fill and swaps to `ControlFillColorSecondary` / `…Tertiary` under the
    // pointer and while pressed, so whatever sits behind it shows through.
    let resting = if accent {
        palette.accent_fill
    } else if subtle && !palette.high_contrast {
        CLEAR
    } else {
        palette.control_fill
    };
    // WinUI paints the border as a vertical gradient over a three-pixel band:
    // `ControlStrokeColorSecondary` (16% black in the light theme) inside the
    // band, `ControlStrokeColorDefault` (6%) everywhere else. The light theme
    // dictionary flips that brush with `ScaleTransform ScaleY="-1"`, so in the
    // light theme the band lands on the bottom edge; the dark dictionary leaves
    // it alone, so there it stays on top. The accent brush carries the flip in
    // both dictionaries, so an accent button always has its 40% edge below.
    // NSH borders take one colour per side, so the strong end gets its own side
    // and the other three take the soft end; the three-pixel fade is not drawn.
    let soft = if palette.high_contrast {
        if accent { palette.action } else { CLEAR }
    } else {
        match appearance {
            Accent => Palette::ACCENT_EDGE,
            Default => Palette::CONTROL_EDGE,
            Subtle => CLEAR,
        }
    };
    let elevated = !palette.high_contrast && !subtle;
    // Light first: the standard button has the soft end up and the strong end
    // down, the accent one keeps its strong end down either way.
    let (top_edge, bottom_edge) = if accent {
        (Palette::ACCENT_EDGE, Palette::ACCENT_EDGE_STRONG)
    } else if elevated {
        (Palette::CONTROL_EDGE, Palette::CONTROL_EDGE_STRONG)
    } else {
        (soft, soft)
    };
    let flipped = elevated && !accent;
    // `ControlFillColorSecondary` / `…Tertiary`, `SubtleFillColorSecondary` /
    // `…Tertiary`, or the accent at 90% / 80% — one layer each, over the page.
    let hover = match appearance {
        Accent => palette.accent_fill_hover,
        Subtle => palette.subtle_fill_hover,
        Default => palette.control_fill_hover,
    };
    let pressed = match appearance {
        Accent => palette.accent_fill_pressed,
        Subtle => palette.subtle_fill_pressed,
        Default => palette.control_fill_pressed,
    };
    let ink = if accent {
        palette.on_accent
    } else if palette.high_contrast {
        // Accent's high-contrast hover fill also uses the system ButtonText color.
        palette.accent_fill_hover
    } else {
        palette.ink
    };
    let ink_hover = if palette.high_contrast {
        if accent {
            palette.control_fill
        } else {
            palette.action
        }
    } else {
        ink
    };
    let ink_pressed = if accent {
        palette.on_accent_pressed
    } else if palette.high_contrast {
        palette.action
    } else {
        palette.muted
    };
    let disabled_fill = if accent {
        palette.accent_fill_disabled
    } else if subtle && !palette.high_contrast {
        CLEAR
    } else {
        palette.control_fill_disabled
    };
    let disabled_ink = if accent {
        palette.on_accent_disabled
    } else {
        palette.disabled_text
    };

    // WinUI fills from the inner border edge and animates only its background.
    // The absolute child follows the native button state and takes no input.
    let disabled_background = format!(
        "group-disabled/{BUTTON_FILL_GROUP}:bg-[{}]! dark:group-disabled/{BUTTON_FILL_GROUP}:bg-[{}]!",
        disabled_fill.light.to_hex(),
        disabled_fill.dark.to_hex(),
    );
    let fill = view()
        .absolute()
        .inset_0()
        .rounded(px(BUTTON_RADIUS - 1.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .bg(resting)
        .group_hover_named(BUTTON_FILL_GROUP, move |style| style.bg(hover))
        .group_active_named(BUTTON_FILL_GROUP, move |style| style.bg(pressed))
        .app_class(Some(disabled_background.into()))
        .transition_colors()
        .duration(move || {
            if theme.reduced_motion() {
                0.0
            } else {
                FILL_TRANSITION_MS
            }
        })
        .ease_linear();
    let mut shell = nsh_base::button()
        .disabled(disabled)
        .accessibility_label(accessibility_label)
        .relative()
        .group_named(BUTTON_FILL_GROUP)
        .min_h(px(32.0))
        .items_center()
        .justify_center()
        .rounded(px(BUTTON_RADIUS))
        .border_1()
        .border_color(soft)
        .text_color(ink)
        .hover(move |style| {
            let style = style.text_color(ink_hover);
            if palette.high_contrast {
                style.border_color(palette.action)
            } else if subtle {
                style.border_color(hover)
            } else {
                style
            }
        })
        .active(move |style| {
            let style = style.text_color(ink_pressed);
            if accent {
                style.border_color(CLEAR)
            } else if palette.high_contrast {
                style.border_color(palette.action_text)
            } else if subtle {
                style.border_color(pressed)
            } else {
                // Pressing collapses the gradient: every side takes the soft end.
                style.border_t_color(soft).border_b_color(soft)
            }
        })
        .focus_visible(move |style| focus(style, palette))
        .disabled_style(move |style| {
            style.text_color(disabled_ink).border_color(
                if accent || subtle || palette.high_contrast {
                    CLEAR
                } else {
                    Palette::CONTROL_EDGE
                },
            )
        })
        .child(fill);
    if elevated {
        let disabled_edges = disabled;
        shell = shell
            .border_t_color(move || if disabled.get() { soft } else { top_edge })
            .border_b_color(move || if disabled.get() { soft } else { bottom_edge });
        if flipped {
            // The dark dictionary leaves the gradient unflipped, so the band
            // climbs back to the top there.
            shell = shell.dark(move |style| {
                style
                    .border_t_color(move || {
                        if disabled_edges.get() {
                            soft
                        } else {
                            bottom_edge
                        }
                    })
                    .border_b_color(move || if disabled_edges.get() { soft } else { top_edge })
            });
        }
    }
    shell
}

/// A checkbox's controlled value. Activating a mixed box requests Checked.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CheckboxState {
    #[default]
    Unchecked,
    Checked,
    Mixed,
}

/// A three-state checkbox. The callback proposes a value; the caller owns it.
pub fn fluent_checkbox(
    label: &'static str,
    state: impl Into<Prop<CheckboxState>>,
    disabled: impl Into<Prop<bool>>,
    change: impl Fn(CheckboxState) + 'static,
) -> impl IntoElement {
    let palette = FluentTheme::current().palette;
    let state = state.into();
    let disabled = disabled.into();
    let mark = move || {
        if disabled.get() {
            palette.disabled_text
        } else {
            palette.action_text
        }
    };
    let guide = move || {
        view()
            .size(px(12.0))
            .relative()
            .child(
                view()
                    .absolute()
                    .left(px(0.5))
                    .top(px(6.5))
                    .w(px(5.0))
                    .h(px(1.5))
                    .rounded_full()
                    .rotate(nsh_core::geometry::deg(45.0))
                    .bg(mark),
            )
            .child(
                view()
                    .absolute()
                    .left(px(3.3))
                    .top(px(5.1))
                    .w(px(8.5))
                    .h(px(1.5))
                    .rounded_full()
                    .rotate(nsh_core::geometry::deg(-49.0))
                    .bg(mark),
            )
    };

    nsh_base::checkbox()
        .accessibility_label(label)
        .checked(move || state.get() == CheckboxState::Checked)
        .indeterminate(move || state.get() == CheckboxState::Mixed)
        .disabled(disabled)
        .on_change(move |checked: &bool| {
            change(if *checked {
                CheckboxState::Checked
            } else {
                CheckboxState::Unchecked
            })
        })
        .min_h(px(32.0))
        .flex_row()
        .items_center()
        .gap_2()
        .px_1()
        .rounded(px(4.0))
        .focus_visible(move |s| focus(s, palette))
        .indicator_style(move |s| {
            s.size(px(16.0))
                .flex_shrink_0()
                .rounded(px(3.0))
                .border_1()
                .items_center()
                .justify_center()
                .bg(move || {
                    if disabled.get() {
                        palette.disabled_surface
                    } else if state.get() != CheckboxState::Unchecked {
                        palette.action
                    } else {
                        CLEAR
                    }
                })
                .border_color(move || {
                    if disabled.get() {
                        palette.disabled_text
                    } else if state.get() != CheckboxState::Unchecked {
                        palette.action
                    } else {
                        palette.muted
                    }
                })
        })
        .indicator(
            view()
                .size(px(12.0))
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .child(when(move || state.get() == CheckboxState::Checked, guide))
                .child(when(
                    move || state.get() == CheckboxState::Mixed,
                    move || view().w(px(8.0)).h(px(2.0)).rounded(px(1.0)).bg(mark),
                )),
        )
        .child(control_label(label, palette, disabled))
}

/// Groups radios without taking ownership of their selected value.
pub fn fluent_radio_group(label: &'static str, children: impl IntoElement) -> impl IntoElement {
    nsh_base::radio_group()
        .accessibility_label(label)
        .child(children)
}

/// A default-size radio option. Use it inside a Fluent radio group for arrow-key navigation.
pub fn fluent_radio(
    label: &'static str,
    checked: impl Into<Prop<bool>>,
    disabled: impl Into<Prop<bool>>,
    select: impl Fn() + 'static,
) -> impl IntoElement {
    let palette = FluentTheme::current().palette;
    let checked = checked.into();
    let disabled = disabled.into();
    let ring = move || {
        if disabled.get() {
            palette.disabled_text
        } else if checked.get() {
            palette.action
        } else {
            palette.muted
        }
    };
    nsh_base::radio()
        .accessibility_label(label)
        .checked(checked)
        .disabled(disabled)
        .on_change(move |checked: &bool| {
            if *checked {
                select();
            }
        })
        .min_h(px(32.0))
        .flex_row()
        .items_center()
        .gap_2()
        .px_1()
        .rounded(px(4.0))
        .focus_visible(move |s| focus(s, palette))
        .child(
            view()
                .size(px(16.0))
                .flex_shrink_0()
                .rounded_full()
                .border_1()
                .border_color(ring)
                .items_center()
                .justify_center()
                .child(
                    view()
                        .size(px(8.0))
                        .rounded_full()
                        .bg(ring)
                        .opacity(move || f32::from(checked.get())),
                ),
        )
        .child(control_label(label, palette, disabled))
}

/// A default-size switch. The callback requests the opposite of the supplied value.
pub fn fluent_switch(
    label: &'static str,
    checked: impl Into<Prop<bool>>,
    disabled: impl Into<Prop<bool>>,
    change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    let palette = FluentTheme::current().palette;
    let checked = checked.into();
    let disabled = disabled.into();
    nsh_base::switch()
        .accessibility_label(label)
        .checked(checked)
        .disabled(disabled)
        .on_change(move |checked: &bool| change(*checked))
        .min_h(px(32.0))
        .flex_row()
        .items_center()
        .gap_2()
        .px_1()
        .rounded(px(4.0))
        .focus_visible(move |s| focus(s, palette))
        .track_style(move |s| {
            s.w(px(40.0))
                .h(px(20.0))
                .flex_shrink_0()
                .rounded_full()
                .border_1()
                .p(px(2.0))
                .bg(move || {
                    if disabled.get() {
                        palette.disabled_surface
                    } else if checked.get() {
                        palette.action
                    } else {
                        CLEAR
                    }
                })
                .border_color(move || {
                    if disabled.get() {
                        palette.disabled_text
                    } else if checked.get() {
                        palette.action
                    } else {
                        palette.muted
                    }
                })
        })
        .thumb_style(move |s| {
            s.size(px(14.0))
                .flex_shrink_0()
                .rounded_full()
                .bg(move || {
                    if disabled.get() {
                        palette.disabled_text
                    } else if checked.get() {
                        palette.action_text
                    } else {
                        palette.muted
                    }
                })
                .checked(|s| s.translate_x(px(20.0)))
        })
        .child(control_label(label, palette, disabled))
}

fn control_label(label: &'static str, palette: Palette, disabled: Prop<bool>) -> impl IntoElement {
    text(label)
        .text_size(px(14.0))
        .text_color(move || {
            if disabled.get() {
                palette.disabled_text
            } else {
                palette.ink
            }
        })
        .accessibility_elements_hidden(true)
}

const MENU_RADIUS: f32 = 8.0;
const MENU_SHADOW_DEPTH: f32 = 32.0;
const MENU_SHADOW_BLEED: f32 = 32.0;
const MENU_GAP: f32 = 4.0;
// WinUI's FlyoutThemeMinWidth is 96 DIP, inside the presenter border.
const MENU_MIN_CONTENT_WIDTH: f32 = 96.0;
// WinUI MenuPopupThemeTransition: 250 ms reveal, 83 ms linear fade out.
const MENU_OPEN_MS: f32 = 250.0;
const MENU_CLOSE_MS: f32 = 83.0;
const MENU_CLOSED_RATIO: f32 = 0.5;
const CHEVRON_SIZE: f32 = 12.0;
const CHEVRON_GAP: f32 = 8.0;
const CHEVRON_DOWN_ICON: &str = include_str!("../assets/drop-down-chevron.svg");

/// What a drop-down button shows: its own words, or an icon the caller names.
///
/// AnyElement is far larger than a Prop, but it has to stay direct: the
/// variants are consumed as children, and a box would have to be unwrapped at
/// every call site.
#[allow(clippy::large_enum_variant)]
enum DropDownContent {
    Label(Prop<SharedString>),
    Icon(AnyElement),
}

/// A text row in a menu flyout, WinUI's `MenuFlyoutItem`.
pub fn fluent_menu_item(
    label: impl Into<Prop<SharedString>>,
    disabled: impl Into<Prop<bool>>,
    select: impl Fn() + 'static,
) -> nsh_base::MenuItemElement {
    let label = label.into();
    menu_item_shell(label, disabled.into(), select)
        .child(text(label).accessibility_elements_hidden(true))
}

/// A menu row with a decorative leading icon. Size the icon for the 16 DIP slot.
/// The label alone supplies the row's accessible name.
pub fn fluent_menu_item_with_icon(
    label: impl Into<Prop<SharedString>>,
    disabled: impl Into<Prop<bool>>,
    select: impl Fn() + 'static,
    icon: impl IntoElement,
) -> nsh_base::MenuItemElement {
    let label = label.into();
    menu_item_shell(label, disabled.into(), select)
        // WinUI reserves 28 DIP before the text, including the 16 DIP icon.
        .gap(px(12.0))
        .child(
            view()
                .size(px(16.0))
                .flex_none()
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .child(icon),
        )
        .child(text(label).accessibility_elements_hidden(true))
}

fn menu_item_shell(
    label: Prop<SharedString>,
    disabled: Prop<bool>,
    select: impl Fn() + 'static,
) -> nsh_base::MenuItemElement {
    let palette = FluentTheme::current().palette;
    menu_item()
        .accessibility_label(Prop::bind(move || Some(label.get())))
        .disabled(disabled)
        .flex_row()
        .items_center()
        .mx(px(4.0))
        .my(px(2.0))
        // MenuFlyoutItemThemePaddingNarrow for desktop input.
        .px(px(11.0))
        .pt(px(4.0))
        .pb(px(5.0))
        .rounded(px(BUTTON_RADIUS))
        .text_size(px(14.0))
        // The 18 DIP line box matches the measured WinUI desktop row on NSH.
        .line_height(px(18.0))
        .text_color(move || {
            if disabled.get() {
                palette.disabled_text
            } else {
                palette.ink
            }
        })
        .hover(move |style| style.bg(palette.subtle_fill_hover))
        .active(move |style| style.bg(palette.subtle_fill_pressed))
        .focus_visible(move |style| focus(style, palette))
        .on_select(select)
}

/// The sliding menu surface, clipped by NSH's popup.
fn menu_surface(
    theme: FluentTheme,
    offset: &impl Animated,
    visible: impl Fn() -> bool + 'static,
    acrylic: Signal<bool>,
    items: impl IntoElement,
) -> nsh_core::element::View {
    let palette = theme.palette;
    let border = if palette.high_contrast { 2.0 } else { 1.0 };
    view()
        .relative()
        .flex_col()
        .min_w(px(MENU_MIN_CONTENT_WIDTH + 2.0 * border))
        .rounded(px(MENU_RADIUS))
        .border(px(border))
        .border_color(palette.flyout_edge())
        // WinUI supplies a separate system backdrop underneath the stroke.
        // In the in-window popup, cover the border box with our material so
        // the translucent stroke composites over blur instead of page text.
        .child(
            view()
                .absolute()
                .left(px(-border))
                .right(px(-border))
                .top(px(-border))
                .bottom(px(-border))
                .rounded(px(MENU_RADIUS))
                .bg(move || {
                    if palette.high_contrast {
                        palette.surface
                    } else if acrylic.get() {
                        CLEAR
                    } else {
                        ACRYLIC_FALLBACK
                    }
                })
                .style_when(move || acrylic.get(), acrylic_style)
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .child(when(
                    move || acrylic.get(),
                    || {
                        image(acrylic_texture())
                            .size_full()
                            .object_fit(ResizeMode::Stretch)
                            .pointer_events(PointerEvents::None)
                            .accessibility_elements_hidden(true)
                    },
                )),
        )
        // MenuFlyoutPresenterThemePadding: 0,2,0,2.
        .py(px(2.0))
        // The overlay stays anchored and clips this translated child. Move
        // its contents and border together, without scaling text.
        .bind_translate_y(offset)
        .opacity(move || f32::from(visible() || theme.reduced_motion()))
        .child(items)
}

fn menu_exit(style: StyleRefinement) -> StyleRefinement {
    style
        .opacity(0.0)
        .transition_opacity()
        .duration(MENU_CLOSE_MS)
        .ease_linear()
}

fn menu_shadow(
    theme: FluentTheme,
    placement: Signal<Option<(Placement, Bounds<Points>)>>,
    offset: &impl Animated,
    open: impl Fn() -> bool + 'static,
) -> nsh_core::element::View {
    let pad = MENU_SHADOW_BLEED;
    // Clip the moving shadow on the trigger side. The other three sides
    // leave room for the blur outside the popup's clip.
    view()
        .absolute()
        .overflow_hidden()
        .pointer_events(PointerEvents::None)
        .style_with(move |style| {
            let Some((side, bounds)) = placement.get() else {
                return style.size_0();
            };
            let top = if side == Placement::Top {
                pad
            } else {
                MENU_GAP
            };
            style
                .left(px(bounds.origin.x.0 - pad))
                .top(px(bounds.origin.y.0 - top))
                .w(px(bounds.size.width.0 + 2.0 * pad))
                .h(px(bounds.size.height.0 + pad + MENU_GAP))
        })
        .style_with(move |style| {
            if open() {
                style
            } else if theme.reduced_motion() {
                style.opacity(0.0)
            } else {
                menu_exit(style)
            }
        })
        .child(
            view()
                .absolute()
                .left(px(pad))
                .style_with(move |style| {
                    let Some((side, bounds)) = placement.get() else {
                        return style.size_0();
                    };
                    let top = if side == Placement::Top {
                        pad
                    } else {
                        MENU_GAP
                    };
                    style
                        .top(px(top))
                        .w(bounds.size.width)
                        .h(bounds.size.height)
                })
                .style_when(true, move |style| {
                    theme
                        .palette
                        .theme_shadow(style.rounded(px(MENU_RADIUS)), MENU_SHADOW_DEPTH)
                })
                .pointer_events(PointerEvents::None)
                .bind_translate_y(offset),
        )
}

fn drop_down_trigger(
    theme: FluentTheme,
    content: DropDownContent,
    name: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
    pressed: Signal<bool>,
    motion: ChevronMotion,
) -> nsh_base::ButtonElement {
    let palette = theme.palette;
    let (chevron_ink, chevron_hot) = if palette.high_contrast {
        (palette.accent_fill_hover, palette.action)
    } else {
        (palette.muted, palette.ink_tertiary)
    };
    let disabled_chevron = format!(
        "group-disabled/{BUTTON_FILL_GROUP}:text-[{}]! dark:group-disabled/{BUTTON_FILL_GROUP}:text-[{}]!",
        palette.disabled_text.light.to_hex(),
        palette.disabled_text.dark.to_hex(),
    );
    let chevron = view()
        .ml(px(CHEVRON_GAP))
        .flex_none()
        .pointer_events(PointerEvents::None)
        .text_color(chevron_ink)
        .group_hover_named(BUTTON_FILL_GROUP, move |style| {
            style.text_color(chevron_hot)
        })
        .group_active_named(BUTTON_FILL_GROUP, move |style| {
            style.text_color(chevron_hot)
        })
        .app_class(Some(disabled_chevron.into()))
        .accessibility_elements_hidden(true)
        .child(
            view()
                .size(px(CHEVRON_SIZE))
                .bind_translate_y(&motion.offset)
                .child(svg(ImageSrc::svg_markup(CHEVRON_DOWN_ICON)).size_full()),
        );

    let trigger = button_shell(theme, ButtonAppearance::Default, disabled, name)
        .flex_row()
        .h(px(32.0))
        .on_press_down(move || pressed.set(true))
        .on_press_up(move || pressed.set(false));
    let trigger = match content {
        DropDownContent::Label(label) => button_padding(trigger).child(button_text(label)),
        DropDownContent::Icon(icon) => trigger.px(px(11.0)).child(
            view()
                .size(px(20.0))
                .flex_none()
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::None)
                .accessibility_elements_hidden(true)
                .child(icon),
        ),
    };
    trigger.child(chevron)
}

#[derive(Clone, PartialEq, Props)]
struct FlyoutButtonSlotProps {
    button: Prop<Option<Slot>>,
    open: Prop<bool>,
    disabled: Prop<bool>,
}

#[derive(Clone, Event)]
enum FlyoutButtonSlotEvent {
    Open,
    KeyboardPress,
}

#[component]
fn FlyoutButtonSlot(
    props: FlyoutButtonSlotProps,
    cx: Scope<FlyoutButtonSlotEvent>,
) -> impl IntoElement {
    let focused = signal(false);
    effect(move || {
        if focused.get() && !props.open.get() && !props.disabled.get() {
            for key in ["down", "up"] {
                on_key_with(
                    key,
                    KeyOptions {
                        when: When::NotEditing,
                        repeat: false,
                        for_focus: true,
                        ..Default::default()
                    },
                    move |_| cx.emit(FlyoutButtonSlotEvent::Open),
                );
            }
        }
    });
    props.button.place(move |button| {
        button
            .accessibility_state(move || AccessibilityState {
                expanded: Some(props.open.get()),
                has_popup: true,
                ..AccessibilityState::default()
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .when(cfg!(windows), |button| {
                // Windows NSH activates a focused Button on key down without
                // PressDown/PressUp. Observe the key without consuming it.
                button.on_key_down(move |key: &nsh_core::KeyEvent| {
                    if !key.repeat
                        && !key.default_prevented
                        && !key.modifiers.ctrl
                        && !key.modifiers.alt
                        && !key.modifiers.cmd
                        && matches!(key.key.as_str(), "Enter" | " ")
                        && !props.disabled.get_untracked()
                    {
                        cx.emit(FlyoutButtonSlotEvent::KeyboardPress);
                    }
                })
            })
            // Keep secondary clicks on the Button and the popup anchored below it.
            .on_context_menu(|_: &ContextMenuEvent| {})
    })
}

fn drop_down(
    content: DropDownContent,
    name: Prop<Option<SharedString>>,
    disabled: Prop<bool>,
    open: Prop<Option<bool>>,
    default_open: bool,
    on_open_change: impl Fn(bool) + 'static,
    items: impl IntoElement,
) -> impl IntoElement {
    let theme = FluentTheme::current();
    let local_open = signal(default_open);
    let is_open = computed(move || open.get().unwrap_or_else(|| local_open.get()));
    let request = stored(Rc::new(on_open_change));
    let change = move |next| {
        if next == is_open.get_untracked() || (next && disabled.get_untracked()) {
            return;
        }
        request.get()(next);
        if open.get_untracked().is_none() {
            local_open.set(next);
        }
    };
    let trigger_ref = element_ref();
    let surface_ref = element_ref();
    let was_open = stored(false);
    effect(move || {
        let open = is_open.get();
        if was_open.replace(open) && !open {
            after_render(move || trigger_ref.focus_back(surface_ref));
        }
    });
    let pressed = signal(false);
    let chevron = ChevronMotion::new(theme, disabled, pressed);
    let trigger = drop_down_trigger(theme, content, name, disabled, pressed, chevron)
        .element_ref(&trigger_ref)
        .on_press(move || change(!is_open.get_untracked()));
    let trigger = flyout_button_slot()
        .open(is_open)
        .disabled(disabled)
        .on_open(move || change(true))
        .on_keyboard_press(move || {
            if !pressed.get_untracked() {
                chevron.tap();
            }
        })
        .button(trigger);
    let offset = animated_value(0.0);
    let placement = signal(None);
    let positioned = move || placement.get().is_some();
    let acrylic = signal(!theme.palette.high_contrast && transparency_enabled());
    let generation = stored(0_u64);
    effect(move || {
        if theme.reduced_motion() {
            // Cancel an in-flight entrance if the system preference changes.
            generation.replace(generation.get().wrapping_add(1));
            offset.set(0.0);
        }
    });
    // The native ContextMenu focuses its first enabled item on an app-driven
    // opening. The Button supplies activation and the expanded state.
    let mut menu = context_menu()
        .disabled(true)
        .popup_style(|style| style.rounded(px(MENU_RADIUS)));
    if !theme.app_reduced_motion() {
        menu = menu.popup_ending_style(menu_exit);
    }
    let menu = menu
        .on_position(move |event: &ContextMenuEvents| {
            if let ContextMenuEvents::Position(side, bounds, _) = event {
                let first_position = placement.get_untracked().is_none();
                if first_position {
                    acrylic.set(!theme.palette.high_contrast && transparency_enabled());
                }
                if first_position && !theme.reduced_motion() {
                    // Measure the actual placed viewport, including a possible
                    // flip above the trigger. The first visible frame is offset.
                    let direction = if *side == Placement::Top { 1.0 } else { -1.0 };
                    offset.set(direction * bounds.size.height.0 * MENU_CLOSED_RATIO);
                    let id = generation.get();
                    request_animation_frame(move |_| {
                        if generation.get() == id {
                            offset.timing(0.0, MENU_OPEN_MS, Easing::Bezier(0.0, 0.0, 0.0, 1.0));
                        }
                    });
                }
                placement.set(Some((*side, *bounds)));
            }
        })
        .on_close(move || {
            generation.replace(generation.get().wrapping_add(1));
            offset.set(0.0);
            placement.set(None);
        })
        .open(move || Some(is_open.get()))
        .offset(px(MENU_GAP))
        .trigger(view().child(trigger))
        .on_open_change(move |event: &ContextMenuEvents| {
            if let ContextMenuEvents::OpenChange(false, _) = event {
                change(false);
            }
        })
        .child(menu_surface(theme, &offset, positioned, acrylic, items).element_ref(&surface_ref));

    // Mount the transparent hit target below the menu so NSH's native
    // outside-press listener can dismiss it without activating the page.
    view()
        .child(when(
            move || is_open.get() || positioned(),
            move || {
                overlay()
                    .pointer_events(move || {
                        if is_open.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .inset_0()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .on_context_menu(|_: &ContextMenuEvent| {})
                    .on_press(|| {})
                    .when(!theme.palette.high_contrast, move |shield| {
                        shield.child(menu_shadow(theme, placement, &offset, move || {
                            is_open.get()
                        }))
                    })
            },
        ))
        .child(menu)
}

/// A button that opens a menu flyout, WinUI's `DropDownButton` with a label.
///
/// `label` is both the visible text and the accessible name. `open` is the
/// controlled value: `None` lets the button keep its own state, while `Some`
/// sends every request — a click, a key, a menu item, assistive technology —
/// to `on_open_change` before anything becomes visible. `items` is the menu
/// content, usually a column of [`fluent_menu_item`] rows.
pub fn fluent_drop_down_button(
    label: impl Into<Prop<SharedString>>,
    disabled: impl Into<Prop<bool>>,
    open: impl Into<Prop<Option<bool>>>,
    default_open: bool,
    on_open_change: impl Fn(bool) + 'static,
    items: impl IntoElement,
) -> impl IntoElement {
    let label = label.into();
    let name = Prop::bind(move || Some(label.get()));
    drop_down(
        DropDownContent::Label(label),
        name,
        disabled.into(),
        open.into(),
        default_open,
        on_open_change,
        items,
    )
}

/// A button that opens a menu flyout and shows only an icon.
///
/// `accessibility_label` names the button. The icon factory supplies the
/// decorative content, which is hidden from assistive technology along with
/// the chevron.
pub fn fluent_drop_down_icon_button(
    accessibility_label: impl Into<Prop<SharedString>>,
    icon: impl Fn() -> AnyElement + 'static,
    disabled: impl Into<Prop<bool>>,
    open: impl Into<Prop<Option<bool>>>,
    default_open: bool,
    on_open_change: impl Fn(bool) + 'static,
    items: impl IntoElement,
) -> impl IntoElement {
    let label = accessibility_label.into();
    let name = Prop::bind(move || Some(label.get()));
    drop_down(
        DropDownContent::Icon(icon()),
        name,
        disabled.into(),
        open.into(),
        default_open,
        on_open_change,
        items,
    )
}

fn link_text(label: Prop<SharedString>) -> nsh_core::element::Text {
    text(label)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(14.0))
        .accessibility_elements_hidden(true)
}

// WinUI's `HyperlinkButton`: the native Link owns the behaviour (the link role,
// the pointing hand, Return and Space, the disabled state and the focus stop)
// and this owns the look.
//
// The link carries no `href`: `Link` shows the destination in a hint bubble
// while the pointer rests on it, and WinUI's HyperlinkButton does not. A press
// therefore opens the URL here, in the order WinUI uses: the app's handler
// first, then the shell. `Link`'s own `href` would also hand the URL to a
// terminal or a web view as a platform hyperlink, which a desktop window has no
// use for.
fn hyperlink_shell(
    theme: FluentTheme,
    disabled: Prop<bool>,
    accessibility_label: Prop<Option<SharedString>>,
) -> nsh_base::LinkElement {
    let palette = theme.palette;
    // WinUI animates only the background: a `BrushTransition` of 83 ms on the
    // content presenter, while the foreground swaps through a discrete key
    // frame at time 0. The fill is therefore a child layer of its own, and the
    // label keeps its colour out of any transition.
    //
    // WinUI checks `!IsEnabled` first in `ChangeVisualState`, so a disabled
    // hyperlink never reaches the PointerOver or Pressed state: no fill and no
    // text change. The group states still fire under the pointer, so the
    // disabled state overrides both fills.
    let disabled_background = format!(
        "group-disabled/{LINK_GROUP}:bg-[{}]! dark:group-disabled/{LINK_GROUP}:bg-[{}]!",
        CLEAR.light.to_hex(),
        CLEAR.dark.to_hex(),
    );
    let fill = view()
        .absolute()
        .inset_0()
        .rounded(px(BUTTON_RADIUS - 1.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .bg(CLEAR)
        .group_hover_named(LINK_GROUP, move |style| style.bg(palette.subtle_fill_hover))
        .group_active_named(LINK_GROUP, move |style| {
            style.bg(palette.subtle_fill_pressed)
        })
        .app_class(Some(disabled_background.into()))
        .transition_colors()
        .duration(move || {
            if theme.reduced_motion() {
                0.0
            } else {
                FILL_TRANSITION_MS
            }
        })
        .ease_linear();
    nsh_base::link()
        .disabled(disabled)
        .accessibility_label(accessibility_label)
        .relative()
        .group_named(LINK_GROUP)
        .min_h(px(32.0))
        .px(px(11.0))
        .pt(px(5.0))
        .pb(px(6.0))
        .rounded(px(BUTTON_RADIUS))
        // WinUI's `HyperlinkButtonBorderThemeThickness` is 1 in every state and
        // every theme, with a transparent brush: the border keeps the content
        // off the edge, and nothing draws.
        .border_1()
        .border_color(CLEAR)
        .text_color(palette.link)
        .hover(move |style| style.text_color(palette.link_hover))
        .active(move |style| style.text_color(palette.link_pressed))
        .focus_visible(move |style| focus(style, palette))
        .disabled_style(move |style| style.text_color(palette.link_disabled))
        .child(fill)
}

/// A hyperlink that looks and measures like WinUI's `HyperlinkButton`.
///
/// `label` is both the visible text and the accessible name. `href` is where a
/// press goes: `None` keeps it a link that goes nowhere, which is what a
/// `HyperlinkButton` without a `NavigateUri` is. `press` runs first, before the
/// shell is asked to open the URL, as WinUI raises `Click` before it calls the
/// launcher. A URL the platform refuses (`javascript:`, a `file:` path, a bare
/// `C:/…`) opens nothing and says nothing, which is also WinUI's behaviour.
pub fn fluent_hyperlink(
    label: impl Into<Prop<SharedString>>,
    href: impl Into<Prop<Option<SharedString>>>,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_base::LinkElement {
    let label = label.into();
    let href = href.into();
    let name = Prop::bind(move || Some(label.get()));
    hyperlink_shell(FluentTheme::current(), disabled.into(), name)
        .on_press(move || {
            press();
            if let Some(href) = href.get_untracked() {
                drop(open_url(href.to_string()));
            }
        })
        .child(link_text(label))
}

/// A hyperlink with custom content, for an icon or a label with an icon.
///
/// `accessibility_label` names it: the content is the app's, so the name cannot
/// be derived from it.
pub fn fluent_hyperlink_with(
    accessibility_label: impl Into<Prop<SharedString>>,
    href: impl Into<Prop<Option<SharedString>>>,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
    content: impl IntoElement,
) -> nsh_base::LinkElement {
    let label = accessibility_label.into();
    let href = href.into();
    let name = Prop::bind(move || Some(label.get()));
    hyperlink_shell(FluentTheme::current(), disabled.into(), name)
        .on_press(move || {
            press();
            if let Some(href) = href.get_untracked() {
                drop(open_url(href.to_string()));
            }
        })
        .child(content)
}
