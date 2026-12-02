//! Fluent styling over the published NSH base controls.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::theme::{FluentTheme, Palette};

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

/// WinUI's `Button_themeresources.xaml` runs `<BrushTransition Duration="0:0:0.083" />`
/// on the content presenter, so the fill fades to its new value in 83 ms instead
/// of snapping. Upstream transitions the background alone; the border and the
/// focus ring switch at once. NSH's `TransitionProps::COLORS` is one group, so
/// those two fade with it — see `docs/winui-style-guide.md` for the deviation.
const FILL_TRANSITION_MS: f32 = 83.0;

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

/// A text button; native NSH owns pointer and keyboard activation.
pub fn fluent_button(
    label: &'static str,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_base::ButtonElement {
    let palette = FluentTheme::current().palette;
    let disabled = disabled.into();
    button_shell(palette, appearance, disabled, label.into(), press)
        // WinUI's Button style: `Padding="11,5,11,6"` and no minimum width —
        // the button is as wide as its text plus that padding.
        .min_h(px(32.0))
        .px(px(11.0))
        .pt(px(5.0))
        .pb(px(6.0))
        .child(
            text(label)
                // WinUI's Button style sets FontWeight="Normal" (with
                // ControlContentThemeFontSize, 14 DIP) for every appearance.
                .font_weight(FontWeight::NORMAL)
                .text_size(px(14.0))
                // No colour of its own: the label takes the shell's, so it
                // steps with the states the way WinUI's `Foreground` does —
                // primary while resting or hovered, `TextFillColorSecondary`
                // while pressed, the accent's own pair on an accent button.
                .accessibility_elements_hidden(true),
        )
}

/// A button whose content is any element — an icon, a picture, a row of text —
/// with an accessible name of its own. Native NSH owns pointer and keyboard
/// activation, exactly as for [`fluent_button`], and the look and the states
/// are the same.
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
    let palette = FluentTheme::current().palette;
    button_shell(
        palette,
        appearance,
        disabled.into(),
        accessibility_label,
        press,
    )
    .min_h(px(32.0))
    .child(content)
}

/// The look and the behavior both round button entries share. The content
/// belongs to the caller.
fn button_shell(
    palette: Palette,
    appearance: ButtonAppearance,
    disabled: Prop<bool>,
    accessibility_label: Prop<Option<SharedString>>,
    press: impl Fn() + 'static,
) -> nsh_base::ButtonElement {
    use ButtonAppearance::*;
    let accent = appearance == Accent;
    let subtle = appearance == Subtle;
    // WinUI's fills are translucent layers, not solid colours: the button keeps
    // one fill and swaps to `ControlFillColorSecondary` / `…Tertiary` under the
    // pointer and while pressed, so whatever sits behind it shows through.
    let resting = if accent {
        palette.accent_fill
    } else if subtle {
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
        if accent || subtle { CLEAR } else { palette.ink }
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
    // WinUI keeps the label at `TextFillColorPrimary` while the pointer is on
    // the button and only steps it down to `…Secondary` while pressed; the
    // accent button wears `TextOnAccentFillColorPrimary` throughout.
    let ink = if accent {
        palette.on_accent
    } else {
        palette.ink
    };
    let ink_pressed = if accent {
        palette.on_accent_pressed
    } else {
        palette.muted
    };
    let disabled_fill = if accent {
        palette.accent_fill_disabled
    } else if subtle {
        CLEAR
    } else {
        palette.control_fill_disabled
    };
    let disabled_ink = if accent {
        palette.on_accent_disabled
    } else {
        palette.disabled_text
    };

    let mut shell = nsh_base::button()
        .disabled(disabled)
        .accessibility_label(accessibility_label)
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(soft)
        .bg(resting)
        // The fill cross-fades over 83 ms, the way WinUI's `BrushTransition`
        // does. The transition covers this element's own colour properties;
        // the label inherits the state colour rather than carrying one, so it
        // still steps at once, as upstream's `Foreground` does.
        .transition_colors()
        .duration(FILL_TRANSITION_MS)
        .text_color(move || if disabled.get() { disabled_ink } else { ink })
        .hover(move |style| {
            let style = style.bg(hover);
            if palette.high_contrast {
                style.border_color(palette.focus)
            } else {
                style
            }
        })
        .active(move |style| {
            let style = style.bg(pressed).text_color(ink_pressed);
            if palette.high_contrast {
                style.border_color(palette.focus)
            } else if accent {
                // The accent border is transparent while pressed, so the strong
                // bottom line goes with it.
                style.border_color(CLEAR)
            } else if elevated {
                // Pressing collapses the gradient: every side takes the soft end.
                style.border_t_color(soft).border_b_color(soft)
            } else {
                style
            }
        })
        .focus_visible(move |style| focus(style, palette))
        .disabled_style(move |style| {
            let style = style.bg(disabled_fill).border_color(if accent || subtle {
                CLEAR
            } else if palette.high_contrast {
                palette.ink
            } else {
                // A disabled standard button falls back to the solid 6% edge.
                Palette::CONTROL_EDGE
            });
            if accent {
                style.border_color(CLEAR)
            } else {
                style
            }
        })
        .on_press(press);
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
