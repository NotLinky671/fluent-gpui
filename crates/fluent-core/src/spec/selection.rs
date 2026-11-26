//! Checkbox and Radio spec.
//!
//! Ported from
//! `react-checkbox/.../useCheckboxStyles.styles.ts` and
//! `react-radio/.../useRadioStyles.styles.ts`.

use fluent_theme::FluentTheme;
use gpui::{Hsla, Pixels, px};

use crate::spec::ControlSize;

/// The semantic state a checkbox presents.
///
/// Fluent React models this as `checked: boolean | 'mixed'`; `Mixed` means some
/// but not all of a checkbox's children are selected and never means "checked".
/// The component layer maps this onto `gpui-base`'s typed `CheckboxState`
/// (`Mixed` → `Indeterminate`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxState {
    #[default]
    Unchecked,
    Checked,
    /// Some, but not all, of the checkbox's dependent checkboxes are checked.
    Mixed,
}

impl CheckboxState {
    /// Whether the box shows a checkmark, i.e. the two-state "on" value.
    ///
    /// `Mixed` is deliberately not checked: the boolean change handler reports
    /// this value, so a partly selected group never reads as fully selected.
    pub fn is_checked(self) -> bool {
        matches!(self, Self::Checked)
    }

    /// The state for a two-state value: `true` is `Checked`, `false` is
    /// `Unchecked`. `Mixed` is never produced, so the `bool` convenience
    /// constructors cannot invent a mixed state.
    pub fn from_checked(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// Checkbox state that affects visuals.
///
/// This is the original two-state shape: [`checkbox`] reads `checked`. For the
/// third state, keep these props and call [`checkbox_with_state`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CheckboxProps {
    pub size: ControlSize,
    pub checked: bool,
    pub disabled: bool,
}

/// Resolved checkbox colours and geometry.
///
/// Label colours live here because Fluent colours the label by state: the
/// unchecked label is `neutralForeground3` and darkens on hover and press,
/// while checked and mixed labels are `neutralForeground1`. The component
/// paints the label with these colours instead of inheriting a fixed one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckboxSpec {
    pub box_size: Pixels,
    pub mark_size: Pixels,
    /// Side of the solid square drawn for [`CheckboxState::Mixed`]: Fluent's
    /// `Square12Filled`/`Square16Filled` artwork is inset 4px in its box.
    pub mixed_mark_size: Pixels,
    pub mixed_mark_radius: Pixels,
    pub label_gap: Pixels,
    pub radius: Pixels,
    pub border_width: Pixels,
    pub border: Hsla,
    pub hover_border: Hsla,
    pub pressed_border: Hsla,
    pub background: Hsla,
    pub hover_background: Hsla,
    pub pressed_background: Hsla,
    pub mark: Hsla,
    pub hover_mark: Hsla,
    pub pressed_mark: Hsla,
    pub label: Hsla,
    pub hover_label: Hsla,
    pub pressed_label: Hsla,
    pub focus_ring: Hsla,
    pub focus_width: Pixels,
    pub focus_radius: Pixels,
}

/// Radio state that affects visuals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RadioProps {
    pub size: ControlSize,
    pub checked: bool,
    pub disabled: bool,
}

/// Resolved radio colours and geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadioSpec {
    pub circle: Pixels,
    pub label_gap: Pixels,
    pub radius: Pixels,
    pub dot: Pixels,
    pub border_width: Pixels,
    pub border: Hsla,
    pub hover_border: Hsla,
    pub pressed_border: Hsla,
    pub dot_color: Hsla,
    pub hover_dot: Hsla,
    pub pressed_dot: Hsla,
    pub label: Hsla,
}

/// Resolves a checkbox from its two-state props.
///
/// A `Checked` box fills with the compound brand background; see
/// [`checkbox_with_state`] for the third, mixed state.
pub fn checkbox(theme: &FluentTheme, props: &CheckboxProps) -> CheckboxSpec {
    checkbox_with_state(theme, props, CheckboxState::from_checked(props.checked))
}

/// Resolves a checkbox with a typed [`CheckboxState`].
///
/// `state` decides the visuals and wins over `props.checked`; `props` only
/// supplies the size and the disabled flag.
pub fn checkbox_with_state(
    theme: &FluentTheme,
    props: &CheckboxProps,
    state: CheckboxState,
) -> CheckboxSpec {
    let t = theme.tokens();
    let c = &t.color;

    let box_size = match props.size {
        ControlSize::Large => px(20.),
        _ => px(16.),
    };
    // `Square16Filled`/`Square12Filled` draw a solid square inset 4px inside
    // the 16/20px box: 8px at radius 2 and 12px at radius 2.5.
    let mixed_mark_size = box_size - px(8.);
    let mixed_mark_radius = match props.size {
        ControlSize::Large => px(2.5),
        _ => px(2.),
    };

    let (border, hover_border, pressed_border) = match (props.disabled, state) {
        (true, _) => (
            c.neutral_stroke_disabled,
            c.neutral_stroke_disabled,
            c.neutral_stroke_disabled,
        ),
        (false, CheckboxState::Checked) => (
            c.compound_brand_background,
            c.compound_brand_background_hover,
            c.compound_brand_background_pressed,
        ),
        // A mixed box keeps the transparent background and only strokes the
        // box with the brand stroke, exactly like the React styles.
        (false, CheckboxState::Mixed) => (
            c.compound_brand_stroke,
            c.compound_brand_stroke_hover,
            c.compound_brand_stroke_pressed,
        ),
        (false, CheckboxState::Unchecked) => (
            c.neutral_stroke_accessible,
            c.neutral_stroke_accessible_hover,
            c.neutral_stroke_accessible_pressed,
        ),
    };

    let (background, hover_background, pressed_background) = match (props.disabled, state) {
        (true, CheckboxState::Checked) => (
            c.neutral_background_disabled,
            c.neutral_background_disabled,
            c.neutral_background_disabled,
        ),
        (true, _) | (false, CheckboxState::Unchecked | CheckboxState::Mixed) => (
            c.transparent_background,
            c.transparent_background,
            c.transparent_background,
        ),
        (false, CheckboxState::Checked) => (
            c.compound_brand_background,
            c.compound_brand_background_hover,
            c.compound_brand_background_pressed,
        ),
    };

    let (mark, hover_mark, pressed_mark) = match (props.disabled, state) {
        (true, _) => (
            c.neutral_foreground_disabled,
            c.neutral_foreground_disabled,
            c.neutral_foreground_disabled,
        ),
        (false, CheckboxState::Checked) => (
            c.neutral_foreground_inverted,
            c.neutral_foreground_inverted,
            c.neutral_foreground_inverted,
        ),
        // The mixed square is brand-coloured ink on the transparent box, so it
        // darkens through the three compound foreground steps.
        (false, CheckboxState::Mixed) => (
            c.compound_brand_foreground_1,
            c.compound_brand_foreground_1_hover,
            c.compound_brand_foreground_1_pressed,
        ),
        (false, CheckboxState::Unchecked) => (
            c.transparent_background,
            c.transparent_background,
            c.transparent_background,
        ),
    };

    let (label, hover_label, pressed_label) = match (props.disabled, state) {
        (true, _) => (
            c.neutral_foreground_disabled,
            c.neutral_foreground_disabled,
            c.neutral_foreground_disabled,
        ),
        (false, CheckboxState::Checked | CheckboxState::Mixed) => (
            c.neutral_foreground_1,
            c.neutral_foreground_1,
            c.neutral_foreground_1,
        ),
        // An unchecked label sits at foreground 3 and darkens to 1 as the
        // pointer hovers and presses, matching `useCheckboxStyles`' root colour.
        (false, CheckboxState::Unchecked) => (
            c.neutral_foreground_3,
            c.neutral_foreground_2,
            c.neutral_foreground_1,
        ),
    };

    CheckboxSpec {
        box_size,
        mark_size: box_size - px(4.),
        mixed_mark_size,
        mixed_mark_radius,
        label_gap: t.spacing.horizontal.s,
        radius: t.radius.small,
        border_width: t.stroke_width.thin,
        border,
        hover_border,
        pressed_border,
        background,
        hover_background,
        pressed_background,
        mark,
        hover_mark,
        pressed_mark,
        label,
        hover_label,
        pressed_label,
        focus_ring: c.stroke_focus_2,
        focus_width: t.stroke_width.thick,
        focus_radius: t.radius.medium,
    }
}

/// Resolves a radio button.
pub fn radio(theme: &FluentTheme, props: &RadioProps) -> RadioSpec {
    let t = theme.tokens();
    let c = &t.color;
    let circle = if props.size == ControlSize::Large {
        px(20.)
    } else {
        px(16.)
    };
    // Fluent paints the dot as a 16px box scaled to 0.625, i.e. 10px. Keep the
    // gap between the two diameters an even number of pixels: a fractional dot
    // (9.5) leaves a 0.5px inset that the renderer snaps to a whole pixel, so
    // the dot lands visibly off-centre on both 1x and 2x displays.
    let dot = if props.size == ControlSize::Large {
        px(12.)
    } else {
        px(10.)
    };

    if props.disabled {
        return RadioSpec {
            circle,
            label_gap: t.spacing.horizontal.s,
            radius: t.radius.circular,
            dot,
            border_width: t.stroke_width.thin,
            border: c.neutral_stroke_disabled,
            hover_border: c.neutral_stroke_disabled,
            pressed_border: c.neutral_stroke_disabled,
            dot_color: c.neutral_foreground_disabled,
            hover_dot: c.neutral_foreground_disabled,
            pressed_dot: c.neutral_foreground_disabled,
            label: c.neutral_foreground_disabled,
        };
    }

    if props.checked {
        RadioSpec {
            circle,
            label_gap: t.spacing.horizontal.s,
            radius: t.radius.circular,
            dot,
            border_width: t.stroke_width.thin,
            border: c.compound_brand_stroke,
            hover_border: c.compound_brand_stroke_hover,
            pressed_border: c.compound_brand_stroke_pressed,
            dot_color: c.compound_brand_foreground_1,
            hover_dot: c.compound_brand_foreground_1_hover,
            pressed_dot: c.compound_brand_foreground_1_pressed,
            label: c.neutral_foreground_1,
        }
    } else {
        RadioSpec {
            circle,
            label_gap: t.spacing.horizontal.s,
            radius: t.radius.circular,
            dot,
            border_width: t.stroke_width.thin,
            border: c.neutral_stroke_accessible,
            hover_border: c.neutral_stroke_accessible_hover,
            pressed_border: c.neutral_stroke_accessible_pressed,
            dot_color: c.transparent_background,
            hover_dot: c.transparent_background,
            pressed_dot: c.transparent_background,
            label: c.neutral_foreground_1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_tokens::Tokens;

    #[test]
    fn large_selection_geometry_scales_without_fractional_insets() {
        let theme = FluentTheme::web_light();
        let cb = checkbox(
            &theme,
            &CheckboxProps {
                size: ControlSize::Large,
                ..Default::default()
            },
        );
        assert_eq!(cb.mark_size, px(16.));
        let radio = radio(
            &theme,
            &RadioProps {
                size: ControlSize::Large,
                ..Default::default()
            },
        );
        assert_eq!((radio.circle, radio.dot), (px(20.), px(12.)));
    }

    #[test]
    fn checkbox_sizes_match_fluent() {
        let theme = FluentTheme::web_light();
        assert_eq!(
            checkbox(&theme, &CheckboxProps::default()).box_size,
            px(16.)
        );
        assert_eq!(
            checkbox(
                &theme,
                &CheckboxProps {
                    size: ControlSize::Large,
                    ..Default::default()
                }
            )
            .box_size,
            px(20.)
        );
    }

    #[test]
    fn checked_checkbox_uses_the_compound_brand_fill() {
        let t = Tokens::web_light();
        let spec = checkbox(
            &FluentTheme::web_light(),
            &CheckboxProps {
                checked: true,
                ..Default::default()
            },
        );
        assert_eq!(spec.background, t.color.compound_brand_background);
        assert_eq!(spec.mark, t.color.neutral_foreground_inverted);
        assert_eq!(
            spec.hover_background,
            t.color.compound_brand_background_hover
        );
    }

    #[test]
    fn mixed_checkbox_is_transparent_with_brand_stroke_and_square() {
        let t = Tokens::web_light();
        let theme = FluentTheme::web_light();
        let props = CheckboxProps::default();
        let spec = checkbox_with_state(&theme, &props, CheckboxState::Mixed);
        // A mixed box is not filled: only the stroke and the square are brand
        // coloured, and the background stays transparent on every interaction.
        assert_eq!(spec.background, t.color.transparent_background);
        assert_eq!(spec.hover_background, t.color.transparent_background);
        assert_eq!(spec.pressed_background, t.color.transparent_background);
        assert_eq!(spec.border, t.color.compound_brand_stroke);
        assert_eq!(spec.hover_border, t.color.compound_brand_stroke_hover);
        assert_eq!(spec.pressed_border, t.color.compound_brand_stroke_pressed);
        assert_eq!(spec.mark, t.color.compound_brand_foreground_1);
        assert_eq!(spec.hover_mark, t.color.compound_brand_foreground_1_hover);
        assert_eq!(
            spec.pressed_mark,
            t.color.compound_brand_foreground_1_pressed
        );
        // Square16Filled / Square12Filled artwork: 8px/12px, inset 4px.
        assert_eq!(spec.mixed_mark_size, px(8.));
        assert_eq!(spec.mixed_mark_radius, px(2.));
        let large = checkbox_with_state(
            &theme,
            &CheckboxProps {
                size: ControlSize::Large,
                ..Default::default()
            },
            CheckboxState::Mixed,
        );
        assert_eq!(large.mixed_mark_size, px(12.));
        assert_eq!(large.mixed_mark_radius, px(2.5));
        assert_eq!(
            large.box_size - large.mixed_mark_size,
            px(8.),
            "the square stays inset 4px on both sides"
        );
    }

    #[test]
    fn mixed_is_not_checked_but_checked_is() {
        assert!(!CheckboxState::Mixed.is_checked());
        assert!(CheckboxState::Checked.is_checked());
        assert!(!CheckboxState::Unchecked.is_checked());
        assert_eq!(
            CheckboxState::from_checked(true),
            CheckboxState::Checked,
            "a two-state value never invents a mixed state"
        );
    }

    #[test]
    fn disabled_mixed_checkbox_uses_disabled_ink_without_a_fill() {
        let t = Tokens::web_light();
        let spec = checkbox_with_state(
            &FluentTheme::web_light(),
            &CheckboxProps {
                disabled: true,
                ..Default::default()
            },
            CheckboxState::Mixed,
        );
        assert_eq!(spec.border, t.color.neutral_stroke_disabled);
        assert_eq!(spec.background, t.color.transparent_background);
        assert_eq!(spec.mark, t.color.neutral_foreground_disabled);
        assert_eq!(spec.label, t.color.neutral_foreground_disabled);
    }

    #[test]
    fn unchecked_checkbox_uses_the_accessible_stroke() {
        let t = Tokens::web_light();
        let spec = checkbox(&FluentTheme::web_light(), &CheckboxProps::default());
        assert_eq!(spec.border, t.color.neutral_stroke_accessible);
        assert_eq!(spec.background, t.color.transparent_background);
    }

    #[test]
    fn disabled_checkbox_never_uses_brand_colors() {
        let t = Tokens::web_light();
        let spec = checkbox(
            &FluentTheme::web_light(),
            &CheckboxProps {
                checked: true,
                disabled: true,
                ..Default::default()
            },
        );
        assert_eq!(spec.border, t.color.neutral_stroke_disabled);
        assert_eq!(spec.background, t.color.neutral_background_disabled);
        assert_eq!(spec.mark, t.color.neutral_foreground_disabled);
    }

    #[test]
    fn radio_dot_is_five_eighths_of_the_circle() {
        let spec = radio(&FluentTheme::web_light(), &RadioProps::default());
        assert_eq!(spec.circle, px(16.));
        // 16px × 0.625. Both diameters are even, so the 3px inset the flex
        // centring produces lands on a whole pixel; a 9.5px dot would be
        // snapped and sit half a pixel off-centre.
        assert_eq!(spec.dot, px(10.));
    }

    #[test]
    fn checked_radio_uses_compound_brand_stroke_and_dot() {
        let t = Tokens::web_light();
        let spec = radio(
            &FluentTheme::web_light(),
            &RadioProps {
                checked: true,
                ..Default::default()
            },
        );
        assert_eq!(spec.border, t.color.compound_brand_stroke);
        assert_eq!(spec.dot_color, t.color.compound_brand_foreground_1);
    }

    #[test]
    fn label_colors_follow_state_and_interaction() {
        let t = Tokens::web_light();
        let theme = FluentTheme::web_light();
        // Fluent colours the root (and therefore the label) from the state:
        // unchecked sits at foreground 3 and darkens to 1, checked/mixed are 1.
        let unchecked = checkbox(&theme, &CheckboxProps::default());
        assert_eq!(unchecked.label, t.color.neutral_foreground_3);
        assert_eq!(unchecked.hover_label, t.color.neutral_foreground_2);
        assert_eq!(unchecked.pressed_label, t.color.neutral_foreground_1);
        for state in [CheckboxState::Checked, CheckboxState::Mixed] {
            let spec = checkbox_with_state(&theme, &CheckboxProps::default(), state);
            assert_eq!(
                (spec.label, spec.hover_label, spec.pressed_label),
                (
                    t.color.neutral_foreground_1,
                    t.color.neutral_foreground_1,
                    t.color.neutral_foreground_1
                ),
                "{state:?} keeps the label at foreground 1"
            );
        }
        assert_eq!(
            checkbox(
                &theme,
                &CheckboxProps {
                    checked: true,
                    disabled: true,
                    ..Default::default()
                }
            )
            .label,
            t.color.neutral_foreground_disabled
        );
    }

    #[test]
    fn focus_ring_uses_the_focus_stroke() {
        let t = Tokens::web_light();
        let spec = checkbox(&FluentTheme::web_light(), &CheckboxProps::default());
        assert_eq!(spec.focus_ring, t.color.stroke_focus_2);
        assert_eq!(spec.focus_width, t.stroke_width.thick);
        assert_eq!(spec.focus_radius, t.radius.medium);
    }
}
