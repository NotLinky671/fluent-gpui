//! Fluent styling over the published NSH base controls.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::accessibility::{Accessibility, Palette};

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

const CLEAR: Hsla = hsla(0.0, 0.0, 0.0, 0.0);

fn focus(style: StyleRefinement, palette: Palette) -> StyleRefinement {
    style
        .outline(px(2.0))
        .outline_offset(px(2.0))
        .outline_color(rgb(if palette.high_contrast {
            palette.focus
        } else {
            palette.ink
        }))
}

/// A text button; native NSH owns pointer and keyboard activation.
pub fn fluent_button(
    label: &'static str,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> impl IntoElement {
    use ButtonAppearance::*;
    let palette = Accessibility::current().palette;
    let disabled = disabled.into();
    let primary = appearance == Primary;
    let filled = matches!(appearance, Primary | Secondary);
    let outlined = matches!(appearance, Secondary | Outline);
    let resting = if primary {
        rgb(palette.action).to_hsla()
    } else if filled {
        rgb(palette.surface).to_hsla()
    } else {
        CLEAR
    };
    let stroke = if outlined {
        rgb(palette.border).to_hsla()
    } else {
        CLEAR
    };
    let hover = if primary {
        rgb(palette.action_hover).to_hsla()
    } else if appearance == Transparent {
        CLEAR
    } else {
        rgb(palette.hover).to_hsla()
    };
    let pressed = if palette.high_contrast || appearance == Transparent {
        hover
    } else if primary {
        rgb(0x0f548c).to_hsla()
    } else {
        rgb(0xe0e0e0).to_hsla()
    };
    let ink = if primary {
        palette.action_text
    } else {
        palette.ink
    };

    nsh_base::button()
        .disabled(disabled)
        .accessibility_label(label)
        .min_w(px(96.0))
        .min_h(px(32.0))
        .px_3()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(stroke)
        .bg(resting)
        .hover(move |style| {
            let style = style.bg(hover);
            if palette.high_contrast {
                style.border_color(rgb(palette.focus))
            } else {
                style
            }
        })
        .active(move |style| {
            let style = style.bg(pressed);
            if palette.high_contrast {
                style.border_color(rgb(palette.focus))
            } else {
                style
            }
        })
        .focus_visible(move |style| focus(style, palette))
        .disabled_style(move |style| {
            style
                .bg(if filled {
                    rgb(palette.disabled_surface).to_hsla()
                } else {
                    CLEAR
                })
                .border_color(if outlined || palette.high_contrast {
                    rgb(palette.disabled_text).to_hsla()
                } else {
                    CLEAR
                })
        })
        .on_press(press)
        .child(
            text(label)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.0))
                .text_color(move || {
                    rgb(if disabled.get() {
                        palette.disabled_text
                    } else {
                        ink
                    })
                })
                .accessibility_elements_hidden(true),
        )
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
    let palette = Accessibility::current().palette;
    let state = state.into();
    let disabled = disabled.into();
    let mark = move || {
        rgb(if disabled.get() {
            palette.disabled_text
        } else {
            palette.action_text
        })
    };
    let mark_color = move || mark().to_hsla();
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
                    .bg(mark_color),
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
                    .bg(mark_color),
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
                        rgb(palette.disabled_surface).to_hsla()
                    } else if state.get() != CheckboxState::Unchecked {
                        rgb(palette.action).to_hsla()
                    } else {
                        CLEAR
                    }
                })
                .border_color(move || {
                    rgb(if disabled.get() {
                        palette.disabled_text
                    } else if state.get() != CheckboxState::Unchecked {
                        palette.action
                    } else {
                        palette.muted
                    })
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
    let palette = Accessibility::current().palette;
    let checked = checked.into();
    let disabled = disabled.into();
    let ring = move || {
        rgb(if disabled.get() {
            palette.disabled_text
        } else if checked.get() {
            palette.action
        } else {
            palette.muted
        })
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
    let palette = Accessibility::current().palette;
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
                        rgb(palette.disabled_surface).to_hsla()
                    } else if checked.get() {
                        rgb(palette.action).to_hsla()
                    } else {
                        CLEAR
                    }
                })
                .border_color(move || {
                    rgb(if disabled.get() {
                        palette.disabled_text
                    } else if checked.get() {
                        palette.action
                    } else {
                        palette.muted
                    })
                })
        })
        .thumb_style(move |s| {
            s.size(px(14.0))
                .flex_shrink_0()
                .rounded_full()
                .bg(move || {
                    rgb(if disabled.get() {
                        palette.disabled_text
                    } else if checked.get() {
                        palette.action_text
                    } else {
                        palette.muted
                    })
                })
                .checked(|s| s.translate_x(px(20.0)))
        })
        .child(control_label(label, palette, disabled))
}

fn control_label(label: &'static str, palette: Palette, disabled: Prop<bool>) -> impl IntoElement {
    text(label)
        .text_size(px(14.0))
        .text_color(move || {
            rgb(if disabled.get() {
                palette.disabled_text
            } else {
                palette.ink
            })
        })
        .accessibility_elements_hidden(true)
}
