//! Fluent styling over the published NSH base controls.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::theme::{FluentTheme, Palette};

/// Visual treatment of a text button at the default (medium) size.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ButtonAppearance {
    Primary,
    #[default]
    Secondary,
    Outline,
    Subtle,
    Transparent,
}

const CLEAR: AdaptiveColor = AdaptiveColor::TRANSPARENT;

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
    let ink = if appearance == ButtonAppearance::Primary {
        palette.action_text
    } else {
        palette.ink
    };
    button_shell(palette, appearance, disabled, label.into(), press)
        .min_w(px(96.0))
        .min_h(px(32.0))
        .px_3()
        .child(
            text(label)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.0))
                .text_color(move || {
                    if disabled.get() {
                        palette.disabled_text
                    } else {
                        ink
                    }
                })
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
/// The accessible name may be reactive, so a disclosure trigger can carry the
/// state it opens (`NSH 0.7.2`'s button has no `expanded` state of its own).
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
    let primary = appearance == Primary;
    let filled = matches!(appearance, Primary | Secondary);
    let outlined = matches!(appearance, Secondary | Outline);
    let resting = if primary {
        palette.action
    } else if filled {
        palette.surface
    } else {
        CLEAR
    };
    let stroke = if outlined { palette.border } else { CLEAR };
    let hover = if primary {
        palette.action_hover
    } else if appearance == Transparent {
        CLEAR
    } else {
        palette.hover
    };
    let pressed = if palette.high_contrast || appearance == Transparent {
        hover
    } else if primary {
        AdaptiveColor::rgb(0x0f548c, 0x0c3b5e)
    } else {
        AdaptiveColor::rgb(0xe0e0e0, 0x454545)
    };
    let ink = if primary {
        palette.action_text
    } else {
        palette.ink
    };

    nsh_base::button()
        .disabled(disabled)
        .accessibility_label(accessibility_label)
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(stroke)
        .bg(resting)
        .text_color(move || {
            if disabled.get() {
                palette.disabled_text
            } else {
                ink
            }
        })
        .hover(move |style| {
            let style = style.bg(hover);
            if palette.high_contrast {
                style.border_color(palette.focus)
            } else {
                style
            }
        })
        .active(move |style| {
            let style = style.bg(pressed);
            if palette.high_contrast {
                style.border_color(palette.focus)
            } else {
                style
            }
        })
        .focus_visible(move |style| focus(style, palette))
        .disabled_style(move |style| {
            style
                .bg(if filled {
                    palette.disabled_surface
                } else {
                    CLEAR
                })
                .border_color(if outlined || palette.high_contrast {
                    palette.disabled_text
                } else {
                    CLEAR
                })
        })
        .on_press(press)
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
