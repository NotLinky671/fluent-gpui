//! Fluent 2 `Checkbox`, `Radio`, `RadioGroup` and `CheckboxGroup`.

mod checkbox_group;
mod checkmark;
mod group;
pub use checkbox_group::CheckboxGroup;
pub use group::RadioGroup;
#[cfg(test)]
mod checkbox_tests;
#[cfg(test)]
mod geometry_tests;
#[cfg(test)]
mod group_tests;

use fluent_core::gpui_compat::StyledExt as _;
use fluent_core::gpui_compat::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, svg,
};
use fluent_core::spec::ControlSize;
use fluent_core::spec::selection::{self, CheckboxProps, CheckboxState, RadioProps};
use fluent_theme::FluentTheme;
use gpui::prelude::FluentBuilder as _;
use gpui::{BoxShadow, point, px};
use gpui_base::Checkbox as BaseCheckbox;
use gpui_base::CheckboxState as BaseCheckboxState;
use gpui_base::Radio as BaseRadio;

/// Change handler shape shared by the selection controls.
pub type ChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Reports the state the control activates into.
///
/// The handler runs on activation, not on every render: setting a state in
/// code, including [`CheckboxState::Mixed`], never calls it. A
/// [`CheckboxState::Mixed`] box activates into [`CheckboxState::Checked`], so
/// `Mixed` is an input state here, not a reported one.
pub type StateChangeHandler = Box<dyn Fn(&CheckboxState, &mut Window, &mut App) + 'static>;

/// A Fluent 2 checkbox.
///
/// Uncontrolled by default: the checkbox keeps its own state and re-renders
/// itself when activated. Use [`Checkbox::state`] for a controlled value, or
/// [`Checkbox::default_state`] for an uncontrolled checkbox with an initial
/// value. [`Checkbox::checked`] and [`Checkbox::default_checked`] are the
/// two-state conveniences and keep the `bool`-only API working.
///
/// Fluent's activation rule is used for pointer clicks and <kbd>Space</kbd>:
/// an unchecked box becomes checked, a checked box clears, and a
/// [`CheckboxState::Mixed`] box becomes checked.
///
/// Both handlers report the state the control moves to, never the state it came
/// from: activating a mixed box reports [`CheckboxState::Checked`] to
/// [`Checkbox::on_state_change`] and `true` to [`Checkbox::on_change`]. A
/// controlled checkbox still emits the request and keeps rendering the value
/// the caller passes, so the caller decides when the new value applies.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    controlled: bool,
    state: CheckboxState,
    default_state: CheckboxState,
    disabled: bool,
    size: ControlSize,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    on_state_change: Option<StateChangeHandler>,
    style: StyleRefinement,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            controlled: false,
            state: CheckboxState::Unchecked,
            default_state: CheckboxState::Unchecked,
            disabled: false,
            size: ControlSize::Medium,
            label: None,
            accessibility_label: None,
            on_change: None,
            on_state_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Controlled state: the caller owns the value.
    ///
    /// Pass [`CheckboxState::Mixed`] to show a partly selected parent; the
    /// control is still interactive and moves to [`CheckboxState::Checked`] on
    /// activation, so the caller is expected to update the value it passes.
    pub fn state(mut self, state: CheckboxState) -> Self {
        self.controlled = true;
        self.state = state;
        self
    }

    /// Uncontrolled initial state: the control keeps its own value.
    pub fn default_state(mut self, state: CheckboxState) -> Self {
        self.controlled = false;
        self.default_state = state;
        self
    }

    /// Controlled two-state convenience: `true` is
    /// [`CheckboxState::Checked`], `false` is [`CheckboxState::Unchecked`].
    pub fn checked(self, checked: bool) -> Self {
        self.state(CheckboxState::from_checked(checked))
    }

    /// Uncontrolled two-state convenience; see [`Checkbox::default_state`].
    pub fn default_checked(self, checked: bool) -> Self {
        self.default_state(CheckboxState::from_checked(checked))
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Visible label. It is also the accessible name of the checkbox, so a
    /// single checkbox is announced with the text the user can see.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Accessible name for a checkbox that draws no visible text.
    ///
    /// Use this for controls such as a table's row-selection checkbox.
    /// When both names are supplied, [`Checkbox::label`] provides the accessible
    /// name so it matches the visible text.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Reports the checked value the control activates into.
    ///
    /// This is the two-state view of [`Checkbox::on_state_change`]: activating
    /// a mixed box reports `true` here, because activation selects it fully.
    /// `Mixed` is therefore never reported, and setting a value in code never
    /// calls this handler.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Reports the state the control activates into; see the type docs.
    ///
    /// A controlled checkbox still emits the request while it keeps rendering
    /// the [`Checkbox::state`] it was given, so update that value to apply it.
    pub fn on_state_change(
        mut self,
        handler: impl Fn(&CheckboxState, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_state_change = Some(Box::new(handler));
        self
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let store = window.use_keyed_state(
            SharedString::from(format!("checkbox-state-{:?}", self.id)),
            cx,
            |_, _| self.default_state,
        );
        let state = if self.controlled {
            self.state
        } else {
            *store.read(cx)
        };

        let spec = selection::checkbox_with_state(
            &theme,
            &CheckboxProps {
                size: self.size,
                disabled: self.disabled,
                ..Default::default()
            },
            state,
        );

        // Hover and press are tracked per control and animated, so the colour
        // eases over Fluent's 100 ms instead of snapping. Fluent colours the
        // border, the mark and the label together, including the unchecked
        // label's foreground3 → foreground2 → foreground1 progression.
        let hovered_key = SharedString::from(format!("cb-hovered-{:?}", self.id));
        let pressed_key = SharedString::from(format!("cb-pressed-{:?}", self.id));
        let hovered_state = crate::interaction::flag(hovered_key, window, cx);
        let pressed_state = crate::interaction::flag(pressed_key, window, cx);
        let hovered = *hovered_state.read(cx) && !self.disabled;
        let pressed = *pressed_state.read(cx) && !self.disabled;

        let (target_background, target_border, target_mark, target_label) = match (pressed, hovered)
        {
            (true, _) => (
                spec.pressed_background,
                spec.pressed_border,
                spec.pressed_mark,
                spec.pressed_label,
            ),
            (_, true) => (
                spec.hover_background,
                spec.hover_border,
                spec.hover_mark,
                spec.hover_label,
            ),
            _ => (spec.background, spec.border, spec.mark, spec.label),
        };
        let background = crate::motion::state_color(
            SharedString::from(format!("cb-bg-{:?}", self.id)),
            target_background,
            window,
            cx,
        );
        let border = crate::motion::state_color(
            SharedString::from(format!("cb-border-{:?}", self.id)),
            target_border,
            window,
            cx,
        );
        let mark = crate::motion::state_color(
            SharedString::from(format!("cb-mark-{:?}", self.id)),
            target_mark,
            window,
            cx,
        );
        // The spec colours the label by state; an explicit `text_color` from
        // the caller is a deliberate override and wins over that default.
        let label_color = match self.style.text.color {
            Some(color) => color,
            None => crate::motion::state_color(
                SharedString::from(format!("cb-label-{:?}", self.id)),
                target_label,
                window,
                cx,
            ),
        };

        let indicator = div()
            .flex_shrink_0()
            .size(spec.box_size)
            .rounded(spec.radius)
            .border(spec.border_width)
            .border_color(border)
            .bg(background)
            .flex()
            .items_center()
            .justify_center()
            .when(state == CheckboxState::Checked, |el| {
                el.child(
                    svg()
                        .data(checkmark::checkmark_filled(self.size))
                        .w(spec.mark_size)
                        .h(spec.mark_size)
                        .text_color(mark),
                )
            })
            // Fluent draws Square12Filled/Square16Filled for a mixed box: a
            // solid square inset 4px in the box, not a dash.
            .when(state == CheckboxState::Mixed, |el| {
                el.child(
                    div()
                        .size(spec.mixed_mark_size)
                        .rounded(spec.mixed_mark_radius)
                        .bg(mark),
                )
            });

        let mut content = div().flex().items_start().gap(spec.label_gap);
        if let Some(label) = self.label.clone() {
            use gpui::Refineable as _;

            let mut text_style = window.text_style();
            text_style.refine(&self.style.text);
            let line_height = text_style.line_height_in_pixels(window.rem_size());
            let offset = (line_height - spec.box_size) / 2.;
            // Center the box on the first line, even when the label wraps.
            content = content.child(indicator.mt(offset.max(px(0.)))).child(
                div()
                    .min_w_0()
                    .mt((-offset).max(px(0.)))
                    .text_color(label_color)
                    .child(label),
            );
        } else {
            content = content.child(indicator);
        }

        let controlled = self.controlled;
        let handler = self.on_change;
        let state_handler = self.on_state_change;
        let store_for_click = store.clone();

        let mut base = BaseCheckbox::new(self.id);
        crate::interaction::hover(base.interactivity(), hovered_state);
        crate::interaction::press(base.interactivity(), pressed_state.clone());
        // `press` only hears the release while the pointer is still inside, so a
        // press that is dragged out and released elsewhere would otherwise keep
        // the pressed colours. Checkbox clears its own flag on an outside
        // release; Radio and Switch keep their existing behaviour.
        let released_outside = pressed_state.clone();
        base.interactivity()
            .on_mouse_up_out(gpui::MouseButton::Left, move |_, _, cx| {
                crate::interaction::set(&released_outside, false, cx);
            });
        base = base
            .state(match state {
                CheckboxState::Unchecked => BaseCheckboxState::Unchecked,
                CheckboxState::Checked => BaseCheckboxState::Checked,
                CheckboxState::Mixed => BaseCheckboxState::Indeterminate,
            })
            .disabled(self.disabled)
            .child(content)
            .on_change(move |next, _, window, cx| {
                let next = match next {
                    BaseCheckboxState::Unchecked => CheckboxState::Unchecked,
                    BaseCheckboxState::Checked => CheckboxState::Checked,
                    BaseCheckboxState::Indeterminate => CheckboxState::Mixed,
                };
                if !controlled {
                    store_for_click.update(cx, |value, cx| {
                        *value = next;
                        cx.notify();
                    });
                }
                if let Some(handler) = state_handler.as_ref() {
                    handler(&next, window, cx);
                }
                if let Some(handler) = handler.as_ref() {
                    handler(&next.is_checked(), window, cx);
                }
            });

        // Fluent ties the visible label to the control, so the accessible name
        // is the text the user can see rather than the caller's element id. An
        // icon-only or table-row checkbox can name itself explicitly instead.
        if let Some(label) = self.label.or(self.accessibility_label) {
            base = base.accessibility_label(label);
        }

        // Fluent's focus indicator is a 2px strokeFocus2 outline just outside
        // the control, radius medium. GPUI has no CSS outline, so it is drawn
        // as an outer box shadow: shadows never affect layout, so focus never
        // moves or resizes the checkbox.
        if !self.disabled {
            let ring = spec.focus_ring;
            let ring_width = spec.focus_width;
            let ring_radius = spec.focus_radius;
            base = base.focus_visible(move |style| {
                style.rounded(ring_radius).shadow(vec![BoxShadow {
                    color: ring,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: ring_width,
                    inset: false,
                }])
            });
        }

        // One interactive root, so `Styled` keeps its usual meaning for the
        // caller (`w_full`, `flex_1`, margins) and the whole row stays clickable
        // exactly as it did before. The focus ring is painted as a shadow, which
        // never participates in layout.
        base.refine_style(&self.style)
    }
}

/// A Fluent 2 radio button.
#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    group_focus: Option<gpui::FocusHandle>,
    tab_stop: bool,
    position_in_set: Option<(usize, usize)>,
    controlled: bool,
    checked: bool,
    default_checked: bool,
    disabled: bool,
    size: ControlSize,
    label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Radio {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            group_focus: None,
            tab_stop: true,
            position_in_set: None,
            controlled: false,
            checked: false,
            default_checked: false,
            disabled: false,
            size: ControlSize::Medium,
            label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Controlled value: the caller owns the state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.controlled = true;
        self.checked = checked;
        self
    }

    /// Uncontrolled initial value: the control keeps its own state.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.controlled = false;
        self.default_checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the visual size; small/medium use a 16px ring, large uses 20px.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Styled for Radio {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let store = window.use_keyed_state(
            SharedString::from(format!("radio-state-{:?}", self.id)),
            cx,
            |_, _| self.default_checked,
        );
        let checked = if self.controlled {
            self.checked
        } else {
            *store.read(cx)
        };

        let spec = selection::radio(
            &theme,
            &RadioProps {
                size: self.size,
                checked,
                disabled: self.disabled,
            },
        );

        // Same animated treatment as the checkbox.
        let hovered_state = crate::interaction::flag(
            SharedString::from(format!("radio-hovered-{:?}", self.id)),
            window,
            cx,
        );
        let pressed_state = crate::interaction::flag(
            SharedString::from(format!("radio-pressed-{:?}", self.id)),
            window,
            cx,
        );
        let hovered = *hovered_state.read(cx) && !self.disabled;
        let pressed = *pressed_state.read(cx) && !self.disabled;
        let target_border = match (pressed, hovered) {
            (true, _) => spec.pressed_border,
            (_, true) => spec.hover_border,
            _ => spec.border,
        };
        let target_dot = match (pressed, hovered) {
            (true, _) => spec.pressed_dot,
            (_, true) => spec.hover_dot,
            _ => spec.dot_color,
        };
        let border = crate::motion::state_color(
            SharedString::from(format!("radio-border-{:?}", self.id)),
            target_border,
            window,
            cx,
        );
        let dot_color = crate::motion::state_color(
            SharedString::from(format!("radio-dot-{:?}", self.id)),
            target_dot,
            window,
            cx,
        );
        // Use the final snapped ring bounds as the dot's reference. A flex child
        // would independently round its edges at fractional display scales.
        let indicator = gpui::canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                if checked {
                    crate::circle::paint_circle(bounds.center(), spec.dot, dot_color, window);
                }
            },
        )
        .flex_shrink_0()
        .size(spec.circle)
        .rounded(spec.radius)
        .border(spec.border_width)
        .border_color(border);

        let content = div()
            .flex()
            .items_center()
            .gap(spec.label_gap)
            .child(indicator)
            .when_some(self.label.clone(), |el, label| el.child(label));

        let controlled = self.controlled;
        let handler = self.on_change;
        let store_for_click = store.clone();

        let mut base = BaseRadio::new(self.id.clone()).tab_stop(self.tab_stop);
        if let Some(focus) = self.group_focus {
            base = base.track_focus(&focus);
        }
        if let Some((position, count)) = self.position_in_set {
            base = base.set_position(position, count);
        }
        if let Some(label) = &self.label {
            base = base.accessibility_label(label.clone());
        }
        crate::interaction::hover(base.interactivity(), hovered_state);
        crate::interaction::press(base.interactivity(), pressed_state);
        base.checked(checked)
            .disabled(self.disabled)
            .child(content)
            .on_change(move |value, _, window, cx| {
                if !controlled {
                    store_for_click.update(cx, |state, cx| {
                        *state = value;
                        cx.notify();
                    });
                }
                if let Some(handler) = handler.as_ref() {
                    handler(&value, window, cx);
                }
            })
            .refine_style(&self.style)
    }
}
