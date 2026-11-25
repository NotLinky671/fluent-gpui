//! Button spec.
//!
//! Ported from
//! `packages/react-components/react-button/library/src/components/Button/useButtonStyles.styles.ts`
//! (measured against the Fluent UI React v9 style table).

use std::time::Duration;

use crate::gpui_compat::{FontWeight, Hsla, Pixels, px};
use fluent_theme::FluentTheme;
use fluent_tokens::CubicBezier;

use crate::spec::ControlSize;

/// Fluent `ButtonAppearance`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonAppearance {
    /// Filled neutral surface with a visible border. Fluent's default.
    #[default]
    Secondary,
    /// Brand-filled.
    Primary,
    /// Transparent surface, visible border.
    Outline,
    /// Transparent surface and border, secondary foreground.
    Subtle,
    /// Transparent surface and border, brand foreground on interaction.
    Transparent,
}

/// Fluent `ButtonShape`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonShape {
    #[default]
    Rounded,
    Circular,
    Square,
}

/// Where an icon sits relative to the label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconPosition {
    Before,
    After,
}

/// Everything the button needs to resolve its look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonProps {
    pub appearance: ButtonAppearance,
    pub size: ControlSize,
    pub shape: ButtonShape,
    pub disabled: bool,
    pub icon: Option<IconPosition>,
    /// Icon without a label: square button sized to the icon.
    pub icon_only: bool,
    /// Toggle state. Fluent's `ToggleButton` keeps the appearance's layout and
    /// swaps in its `*Selected` palette while checked.
    pub checked: bool,
    /// Two-line button: a title plus a secondary line (Fluent's compound
    /// button). Changes the block padding and the secondary text size.
    pub compound: bool,
}

/// The three colours of one visual state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonColors {
    pub background: Hsla,
    pub foreground: Hsla,
    pub border: Hsla,
}

/// Focus indicator, expressed as the inset rings Fluent draws for buttons.
///
/// Fluent uses a custom focus indicator for buttons rather than the generic
/// outline: a 1px inset ring in `colorStrokeFocus2`, plus — for the primary
/// appearance — a 2px inset ring in `colorNeutralForegroundOnBrand` at the edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusStyle {
    pub radius: Pixels,
    pub border_color: Hsla,
    pub inner_ring_color: Hsla,
    pub inner_ring_width: Pixels,
    pub outer_ring_color: Option<Hsla>,
    pub outer_ring_width: Pixels,
}

/// Size-dependent geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonMetrics {
    pub min_width: Pixels,
    pub padding_x: Pixels,
    pub padding_y: Pixels,
    pub radius: Pixels,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub font_weight: FontWeight,
    pub icon_size: Pixels,
    pub icon_gap: Pixels,
    pub border_width: Pixels,
    pub transition_duration: Duration,
    pub transition_curve: CubicBezier,
}

/// Resolved button appearance for one set of props.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonSpec {
    pub rest: ButtonColors,
    pub hover: ButtonColors,
    pub pressed: ButtonColors,
    pub disabled: ButtonColors,
    pub focus: FocusStyle,
    pub metrics: ButtonMetrics,
    /// The icon's colour while the pointer is over the button, or while it is
    /// held down.
    ///
    /// Fluent colours the glyph separately from the label in exactly one place:
    /// `subtle` buttons brand the icon on hover and press while the label only
    /// steps to the neutral hover colour
    /// (`useButtonStyles.styles.js`: `:hover .fui-Button__icon { color:
    /// colorNeutralForeground2BrandHover }`). Every other appearance tints the
    /// icon with the label, so these two equal `hover.foreground` and
    /// `pressed.foreground` and the icon can keep inheriting the text colour.
    pub icon_hover: Hsla,
    pub icon_pressed: Hsla,
    /// Present for a compound button: the second line and its geometry.
    pub compound: Option<CompoundStyle>,
}

/// Geometry and text colours for Fluent's compound button.
///
/// Measured from `@fluentui/react-button@9.11.3`
/// `lib/components/CompoundButton/useCompoundButtonStyles.styles.js`: the root
/// becomes `height: auto`, gains asymmetric block padding, and the secondary
/// line is smaller and dimmer than the title.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompoundStyle {
    pub padding_top: Pixels,
    pub padding_bottom: Pixels,
    /// The title line grows to base300 at small, where a plain button is
    /// base200, so it cannot reuse [`ButtonMetrics::font_size`].
    pub title_font_size: Pixels,
    pub title_line_height: Pixels,
    pub secondary_font_size: Pixels,
    pub secondary_line_height: Pixels,
    pub secondary_rest: Hsla,
    pub secondary_hover: Hsla,
    pub secondary_pressed: Hsla,
    pub secondary_disabled: Hsla,
    /// Compound icons sit in a 40px box with a 12px gap, whatever the size.
    pub icon_size: Pixels,
    pub icon_gap: Pixels,
}

fn colors(background: Hsla, foreground: Hsla, border: Hsla) -> ButtonColors {
    ButtonColors {
        background,
        foreground,
        border,
    }
}

/// Resolves the button's colours and geometry.
///
/// Reads only [`fluent_tokens::Tokens`] fields; no hard-coded colours.
pub fn resolve(theme: &FluentTheme, props: &ButtonProps) -> ButtonSpec {
    let t = theme.tokens();
    let c = &t.color;
    let transparent = c.transparent_stroke;

    // Rest / hover / pressed for the unchecked button. Secondary is Fluent's
    // base style: filled neutral surface + border.
    let base = match props.appearance {
        ButtonAppearance::Secondary => (
            colors(
                c.neutral_background_1,
                c.neutral_foreground_1,
                c.neutral_stroke_1,
            ),
            colors(
                c.neutral_background_1_hover,
                c.neutral_foreground_1_hover,
                c.neutral_stroke_1_hover,
            ),
            colors(
                c.neutral_background_1_pressed,
                c.neutral_foreground_1_pressed,
                c.neutral_stroke_1_pressed,
            ),
        ),
        // Outline keeps the border but drops the fill.
        ButtonAppearance::Outline => (
            colors(
                c.transparent_background,
                c.neutral_foreground_1,
                c.neutral_stroke_1,
            ),
            colors(
                c.transparent_background,
                c.neutral_foreground_1_hover,
                c.neutral_stroke_1_hover,
            ),
            colors(
                c.transparent_background,
                c.neutral_foreground_1_pressed,
                c.neutral_stroke_1_pressed,
            ),
        ),
        ButtonAppearance::Primary => (
            colors(
                c.brand_background,
                c.neutral_foreground_on_brand,
                transparent,
            ),
            colors(
                c.brand_background_hover,
                c.neutral_foreground_on_brand,
                transparent,
            ),
            colors(
                c.brand_background_pressed,
                c.neutral_foreground_on_brand,
                transparent,
            ),
        ),
        ButtonAppearance::Subtle => (
            colors(c.subtle_background, c.neutral_foreground_2, transparent),
            colors(
                c.subtle_background_hover,
                c.neutral_foreground_2_hover,
                transparent,
            ),
            colors(
                c.subtle_background_pressed,
                c.neutral_foreground_2_pressed,
                transparent,
            ),
        ),
        ButtonAppearance::Transparent => (
            colors(
                c.transparent_background,
                c.neutral_foreground_2,
                transparent,
            ),
            colors(
                c.transparent_background,
                c.neutral_foreground_2_brand_hover,
                transparent,
            ),
            colors(
                c.transparent_background,
                c.neutral_foreground_2_brand_pressed,
                transparent,
            ),
        ),
    };

    // A checked toggle keeps the appearance's geometry but swaps in the
    // `*Selected` palette (Fluent's `useRootCheckedStyles`).
    let (rest, hover, pressed) = if props.checked {
        resolve_checked(c, props.appearance)
    } else {
        base
    };

    // Disabled starts from the shared disabled palette; each appearance then
    // overrides the surface or border it owns.
    let disabled_base = colors(
        c.neutral_background_disabled,
        c.neutral_foreground_disabled,
        c.neutral_stroke_disabled,
    );
    let disabled = match props.appearance {
        ButtonAppearance::Secondary => disabled_base,
        ButtonAppearance::Outline => ButtonColors {
            background: c.transparent_background,
            ..disabled_base
        },
        ButtonAppearance::Primary => ButtonColors {
            border: transparent,
            ..disabled_base
        },
        ButtonAppearance::Subtle | ButtonAppearance::Transparent => ButtonColors {
            background: c.transparent_background,
            border: transparent,
            ..disabled_base
        },
    };

    // Only `subtle` brands the glyph on its own; the rest follow the label.
    let (icon_hover, icon_pressed) = match props.appearance {
        ButtonAppearance::Subtle => (
            c.neutral_foreground_2_brand_hover,
            c.neutral_foreground_2_brand_pressed,
        ),
        _ => (hover.foreground, pressed.foreground),
    };

    ButtonSpec {
        rest,
        hover,
        pressed,
        disabled,
        icon_hover,
        icon_pressed,
        focus: resolve_focus(theme, props),
        metrics: resolve_metrics(theme, props),
        compound: props.compound.then(|| resolve_compound(theme, props)),
    }
}

/// Resting colours of an expanded Fluent MenuButton. Pointer states still use
/// the ordinary hover / pressed palettes; disabled still wins over all three.
pub fn expanded_menu_colors(theme: &FluentTheme, appearance: ButtonAppearance) -> ButtonColors {
    let c = &theme.tokens().color;
    let mut selected = resolve_checked(c, appearance).0;
    if matches!(
        appearance,
        ButtonAppearance::Secondary | ButtonAppearance::Outline
    ) {
        selected.border = c.neutral_stroke_1_selected;
    }
    selected
}

/// A split button's arrow is a MenuButton, not a general-purpose icon button.
pub fn split_arrow_metrics(size: ControlSize) -> (Pixels, Pixels) {
    let chevron = match size {
        ControlSize::Small | ControlSize::Medium => px(12.),
        ControlSize::Large => px(16.),
    };
    (px(24.), chevron)
}

/// Colour of the primary half’s trailing edge, where it meets the arrow.
pub fn split_divider(
    theme: &FluentTheme,
    appearance: ButtonAppearance,
    disabled: bool,
) -> Option<Hsla> {
    let c = &theme.tokens().color;
    if disabled {
        Some(c.neutral_stroke_disabled)
    } else if appearance == ButtonAppearance::Primary {
        Some(c.neutral_stroke_on_brand)
    } else {
        None
    }
}

/// Rest / hover / pressed for a checked toggle.
///
/// Source: `@fluentui/react-button@9.11.3`
/// `lib/components/ToggleButton/useToggleButtonStyles.styles.js`
/// (`useRootCheckedStyles`). The colours are the appearance's `*Selected`
/// tokens; hover and pressed then move to that appearance's ordinary hover and
/// pressed tokens, which is what the stylesheet emits for
/// `:hover` / `:hover:active`.
fn resolve_checked(
    c: &fluent_tokens::ColorTokens,
    appearance: ButtonAppearance,
) -> (ButtonColors, ButtonColors, ButtonColors) {
    match appearance {
        ButtonAppearance::Secondary => (
            colors(
                c.neutral_background_1_selected,
                c.neutral_foreground_1_selected,
                c.neutral_stroke_1,
            ),
            colors(
                c.neutral_background_1_hover,
                c.neutral_foreground_1_hover,
                c.neutral_stroke_1_hover,
            ),
            colors(
                c.neutral_background_1_pressed,
                c.neutral_foreground_1_pressed,
                c.neutral_stroke_1_pressed,
            ),
        ),
        // Outline keeps its transparent surface and its stroke, and only the
        // text colour moves to the selected token.
        ButtonAppearance::Outline => (
            colors(
                c.transparent_background_selected,
                c.neutral_foreground_1_selected,
                c.neutral_stroke_1,
            ),
            colors(
                c.transparent_background,
                c.neutral_foreground_1_hover,
                c.neutral_stroke_1_hover,
            ),
            colors(
                c.transparent_background,
                c.neutral_foreground_1_pressed,
                c.neutral_stroke_1_pressed,
            ),
        ),
        ButtonAppearance::Primary => (
            colors(
                c.brand_background_selected,
                c.neutral_foreground_on_brand,
                c.transparent_stroke,
            ),
            colors(
                c.brand_background_hover,
                c.neutral_foreground_on_brand,
                c.transparent_stroke,
            ),
            colors(
                c.brand_background_pressed,
                c.neutral_foreground_on_brand,
                c.transparent_stroke,
            ),
        ),
        ButtonAppearance::Subtle => (
            colors(
                c.subtle_background_selected,
                c.neutral_foreground_2_selected,
                c.transparent_stroke,
            ),
            colors(
                c.subtle_background_hover,
                c.neutral_foreground_2_hover,
                c.transparent_stroke,
            ),
            colors(
                c.subtle_background_pressed,
                c.neutral_foreground_2_pressed,
                c.transparent_stroke,
            ),
        ),
        ButtonAppearance::Transparent => (
            colors(
                c.transparent_background_selected,
                c.neutral_foreground_2_brand_selected,
                c.transparent_stroke,
            ),
            colors(
                c.transparent_background_hover,
                c.neutral_foreground_2_brand_hover,
                c.transparent_stroke,
            ),
            colors(
                c.transparent_background_pressed,
                c.neutral_foreground_2_brand_pressed,
                c.transparent_stroke,
            ),
        ),
    }
}

/// Compound-button geometry and secondary-line colours.
fn resolve_compound(theme: &FluentTheme, props: &ButtonProps) -> CompoundStyle {
    let t = theme.tokens();
    let c = &t.color;
    let h = &t.spacing.horizontal;

    // Block padding is asymmetric in the stylesheet (`padding: top x bottom x`),
    // so a compound button cannot reuse the single `padding_y` the other
    // buttons share.
    let (padding_top, padding_bottom, title_font_size, secondary_font_size) = match props.size {
        ControlSize::Small => (h.s, h.m_nudge, t.font_size.base_300, t.font_size.base_200),
        ControlSize::Medium => (px(14.), h.l, t.font_size.base_300, t.font_size.base_200),
        ControlSize::Large => (px(18.), h.xl, t.font_size.base_400, t.font_size.base_300),
    };
    let title_line_height = match props.size {
        ControlSize::Large => t.line_height.base_400,
        ControlSize::Small | ControlSize::Medium => t.line_height.base_300,
    };

    // Primary writes its secondary line in the on-brand colour; subtle and
    // transparent only brand the line while the pointer is on the button.
    let (secondary_rest, secondary_hover, secondary_pressed) = match props.appearance {
        ButtonAppearance::Primary => (
            c.neutral_foreground_on_brand,
            c.neutral_foreground_on_brand,
            c.neutral_foreground_on_brand,
        ),
        ButtonAppearance::Transparent => (
            c.neutral_foreground_2,
            c.neutral_foreground_2_brand_hover,
            c.neutral_foreground_2_brand_pressed,
        ),
        ButtonAppearance::Secondary | ButtonAppearance::Outline | ButtonAppearance::Subtle => (
            c.neutral_foreground_2,
            c.neutral_foreground_2_hover,
            c.neutral_foreground_2_pressed,
        ),
    };

    CompoundStyle {
        padding_top,
        padding_bottom,
        title_font_size,
        title_line_height,
        secondary_font_size,
        // The stylesheet sets `line-height: 100%` on the secondary line.
        secondary_line_height: secondary_font_size,
        secondary_rest,
        secondary_hover,
        secondary_pressed,
        secondary_disabled: c.neutral_foreground_disabled,
        icon_size: px(40.),
        icon_gap: h.m,
    }
}

fn resolve_focus(theme: &FluentTheme, props: &ButtonProps) -> FocusStyle {
    let t = theme.tokens();
    let c = &t.color;

    // The ring radius follows size, then shape — matching the order in which
    // `useRootFocusStyles` merges `rootFocusStyles[size]` and `[shape]`.
    let size_radius = match props.size {
        ControlSize::Small => t.radius.small,
        ControlSize::Medium => t.radius.medium,
        ControlSize::Large => t.radius.large,
    };
    let radius = match props.shape {
        ButtonShape::Rounded => size_radius,
        ButtonShape::Circular => t.radius.circular,
        ButtonShape::Square => t.radius.none,
    };

    FocusStyle {
        radius,
        border_color: c.stroke_focus_2,
        inner_ring_color: c.stroke_focus_2,
        inner_ring_width: t.stroke_width.thin,
        // Primary buttons add an on-brand ring so the indicator stays visible
        // against the brand fill.
        outer_ring_color: match props.appearance {
            ButtonAppearance::Primary => Some(c.neutral_foreground_on_brand),
            _ => None,
        },
        outer_ring_width: match props.appearance {
            ButtonAppearance::Primary => t.stroke_width.thick,
            _ => px(0.),
        },
    }
}

fn resolve_metrics(theme: &FluentTheme, props: &ButtonProps) -> ButtonMetrics {
    let t = theme.tokens();
    let s = &t.spacing.horizontal;

    let (min_width, padding_x, padding_y, font_size, line_height, weight, icon_size, icon_gap) =
        match props.size {
            ControlSize::Small => (
                px(64.),
                s.s,
                px(3.),
                t.font_size.base_200,
                t.line_height.base_200,
                t.font_weight.regular,
                px(20.),
                s.xs,
            ),
            ControlSize::Medium => (
                px(96.),
                s.m,
                px(5.),
                t.font_size.base_300,
                t.line_height.base_300,
                t.font_weight.semibold,
                px(20.),
                s.s_nudge,
            ),
            ControlSize::Large => (
                px(96.),
                s.l,
                px(8.),
                t.font_size.base_400,
                t.line_height.base_400,
                t.font_weight.semibold,
                px(24.),
                s.s_nudge,
            ),
        };

    // With an icon the block padding tightens to keep the control height.
    let padding_y = match (props.icon, props.size) {
        (Some(_), ControlSize::Small) => px(1.),
        (Some(_), ControlSize::Large) => px(7.),
        _ => padding_y,
    };

    // Icon-only buttons are square and sized to the icon box.
    let (min_width, padding_x, padding_y) = if props.icon_only {
        match props.size {
            ControlSize::Small => (px(24.), px(1.), px(1.)),
            ControlSize::Medium => (px(32.), px(5.), px(5.)),
            ControlSize::Large => (px(40.), px(7.), px(7.)),
        }
    } else {
        (min_width, padding_x, padding_y)
    };

    let radius = match props.shape {
        ButtonShape::Rounded => t.radius.medium,
        ButtonShape::Circular => t.radius.circular,
        ButtonShape::Square => t.radius.none,
    };

    ButtonMetrics {
        min_width,
        padding_x,
        padding_y,
        radius,
        font_size,
        line_height,
        font_weight: weight,
        icon_size,
        icon_gap,
        border_width: t.stroke_width.thin,
        transition_duration: t.duration.faster,
        transition_curve: t.curve.easy_ease,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpui_compat::rgba;
    use fluent_tokens::Tokens;

    fn theme() -> FluentTheme {
        FluentTheme::web_light()
    }

    fn props(appearance: ButtonAppearance) -> ButtonProps {
        ButtonProps {
            appearance,
            ..Default::default()
        }
    }

    #[test]
    fn secondary_is_fluent_base_style() {
        let t = Tokens::web_light();
        let spec = resolve(&theme(), &props(ButtonAppearance::Secondary));
        assert_eq!(spec.rest.background, t.color.neutral_background_1);
        assert_eq!(spec.rest.foreground, t.color.neutral_foreground_1);
        assert_eq!(spec.rest.border, t.color.neutral_stroke_1);
        assert_eq!(spec.hover.background, t.color.neutral_background_1_hover);
        assert_eq!(
            spec.pressed.background,
            t.color.neutral_background_1_pressed
        );
        assert_eq!(spec.hover.border, t.color.neutral_stroke_1_hover);
    }

    #[test]
    fn primary_uses_brand_and_on_brand_foreground() {
        let t = Tokens::web_light();
        let spec = resolve(&theme(), &props(ButtonAppearance::Primary));
        assert_eq!(spec.rest.background, t.color.brand_background);
        assert_eq!(spec.rest.foreground, t.color.neutral_foreground_on_brand);
        assert_eq!(spec.rest.border, t.color.transparent_stroke);
        assert_eq!(spec.hover.background, t.color.brand_background_hover);
        assert_eq!(spec.pressed.background, t.color.brand_background_pressed);
    }

    #[test]
    fn outline_keeps_border_but_drops_fill() {
        let t = Tokens::web_light();
        let spec = resolve(&theme(), &props(ButtonAppearance::Outline));
        assert_eq!(spec.rest.background, t.color.transparent_background);
        assert_eq!(spec.rest.border, t.color.neutral_stroke_1);
        assert_eq!(spec.hover.background, t.color.transparent_background);
        assert_eq!(spec.hover.border, t.color.neutral_stroke_1_hover);
    }

    /// Fluent's `useButtonStyles.styles.js` brands the *icon* of a subtle
    /// button on hover and press while the label only steps to the neutral
    /// hover colour; every other appearance tints both the same way.
    #[test]
    fn only_a_subtle_button_brands_its_icon() {
        let t = Tokens::web_light();
        let subtle = resolve(&theme(), &props(ButtonAppearance::Subtle));
        assert_eq!(subtle.hover.foreground, t.color.neutral_foreground_2_hover);
        assert_eq!(subtle.icon_hover, t.color.neutral_foreground_2_brand_hover);
        assert_eq!(
            subtle.pressed.foreground,
            t.color.neutral_foreground_2_pressed
        );
        assert_eq!(
            subtle.icon_pressed,
            t.color.neutral_foreground_2_brand_pressed
        );

        for appearance in [
            ButtonAppearance::Secondary,
            ButtonAppearance::Outline,
            ButtonAppearance::Primary,
            ButtonAppearance::Transparent,
        ] {
            let spec = resolve(&theme(), &props(appearance));
            assert_eq!(
                spec.icon_hover, spec.hover.foreground,
                "{appearance:?} tints its icon with the label"
            );
            assert_eq!(spec.icon_pressed, spec.pressed.foreground);
        }
    }

    #[test]
    fn subtle_and_transparent_differ_only_in_hover_foreground() {
        let t = Tokens::web_light();
        let subtle = resolve(&theme(), &props(ButtonAppearance::Subtle));
        let transparent = resolve(&theme(), &props(ButtonAppearance::Transparent));

        assert_eq!(subtle.rest, transparent.rest);
        assert_eq!(subtle.hover.background, t.color.subtle_background_hover);
        assert_eq!(transparent.hover.background, t.color.transparent_background);
        assert_eq!(subtle.hover.foreground, t.color.neutral_foreground_2_hover);
        assert_eq!(
            transparent.hover.foreground,
            t.color.neutral_foreground_2_brand_hover
        );
    }

    #[test]
    fn disabled_follows_appearance_overrides() {
        let t = Tokens::web_light();
        let secondary = resolve(&theme(), &props(ButtonAppearance::Secondary)).disabled;
        assert_eq!(secondary.background, t.color.neutral_background_disabled);
        assert_eq!(secondary.border, t.color.neutral_stroke_disabled);

        let outline = resolve(&theme(), &props(ButtonAppearance::Outline)).disabled;
        assert_eq!(outline.background, t.color.transparent_background);
        assert_eq!(outline.border, t.color.neutral_stroke_disabled);

        let primary = resolve(&theme(), &props(ButtonAppearance::Primary)).disabled;
        assert_eq!(primary.background, t.color.neutral_background_disabled);
        assert_eq!(primary.border, t.color.transparent_stroke);

        let subtle = resolve(&theme(), &props(ButtonAppearance::Subtle)).disabled;
        assert_eq!(subtle.background, t.color.transparent_background);
        assert_eq!(subtle.border, t.color.transparent_stroke);

        for spec in [secondary, outline, primary, subtle] {
            assert_eq!(spec.foreground, t.color.neutral_foreground_disabled);
        }
    }

    #[test]
    fn size_metrics_match_fluent_table() {
        let t = Tokens::web_light();
        let small = resolve(
            &theme(),
            &ButtonProps {
                size: ControlSize::Small,
                ..Default::default()
            },
        )
        .metrics;
        assert_eq!(small.min_width, px(64.));
        assert_eq!(small.padding_x, px(8.));
        assert_eq!(small.padding_y, px(3.));
        assert_eq!(small.font_size, px(12.));
        assert_eq!(small.line_height, px(16.));
        assert_eq!(small.font_weight, t.font_weight.regular);
        assert_eq!(small.icon_gap, px(4.));

        let medium = resolve(&theme(), &ButtonProps::default()).metrics;
        assert_eq!(medium.min_width, px(96.));
        assert_eq!(medium.padding_x, px(12.));
        assert_eq!(medium.padding_y, px(5.));
        assert_eq!(medium.font_size, px(14.));
        assert_eq!(medium.font_weight, t.font_weight.semibold);

        let large = resolve(
            &theme(),
            &ButtonProps {
                size: ControlSize::Large,
                ..Default::default()
            },
        )
        .metrics;
        assert_eq!(large.padding_x, px(16.));
        assert_eq!(large.padding_y, px(8.));
        assert_eq!(large.font_size, px(16.));
        assert_eq!(large.line_height, px(22.));
        assert_eq!(large.icon_size, px(24.));
    }

    #[test]
    fn icon_tightens_block_padding() {
        let small = resolve(
            &theme(),
            &ButtonProps {
                size: ControlSize::Small,
                icon: Some(IconPosition::Before),
                ..Default::default()
            },
        )
        .metrics;
        assert_eq!(small.padding_y, px(1.));

        let large = resolve(
            &theme(),
            &ButtonProps {
                size: ControlSize::Large,
                icon: Some(IconPosition::After),
                ..Default::default()
            },
        )
        .metrics;
        assert_eq!(large.padding_y, px(7.));
    }

    #[test]
    fn icon_only_is_square() {
        for (size, expected) in [
            (ControlSize::Small, px(24.)),
            (ControlSize::Medium, px(32.)),
            (ControlSize::Large, px(40.)),
        ] {
            let m = resolve(
                &theme(),
                &ButtonProps {
                    size,
                    icon: Some(IconPosition::Before),
                    icon_only: true,
                    ..Default::default()
                },
            )
            .metrics;
            assert_eq!(m.min_width, expected, "icon-only width for {size:?}");
        }
    }

    #[test]
    fn shape_overrides_radius() {
        let rounded = resolve(&theme(), &ButtonProps::default()).metrics.radius;
        assert_eq!(rounded, px(4.));

        let square = resolve(
            &theme(),
            &ButtonProps {
                shape: ButtonShape::Square,
                ..Default::default()
            },
        )
        .metrics;
        assert_eq!(square.radius, px(0.));

        let circular = resolve(
            &theme(),
            &ButtonProps {
                shape: ButtonShape::Circular,
                ..Default::default()
            },
        )
        .metrics;
        assert_eq!(circular.radius, px(10000.));
    }

    #[test]
    fn focus_radius_follows_size_then_shape() {
        let small = resolve(
            &theme(),
            &ButtonProps {
                size: ControlSize::Small,
                ..Default::default()
            },
        )
        .focus;
        assert_eq!(small.radius, px(2.));

        let large = resolve(
            &theme(),
            &ButtonProps {
                size: ControlSize::Large,
                ..Default::default()
            },
        )
        .focus;
        assert_eq!(large.radius, px(6.));

        let circular = resolve(
            &theme(),
            &ButtonProps {
                shape: ButtonShape::Circular,
                ..Default::default()
            },
        )
        .focus;
        assert_eq!(circular.radius, px(10000.));
    }

    #[test]
    fn primary_focus_adds_on_brand_ring() {
        let t = Tokens::web_light();
        let primary = resolve(&theme(), &props(ButtonAppearance::Primary)).focus;
        assert_eq!(
            primary.outer_ring_color,
            Some(t.color.neutral_foreground_on_brand)
        );
        assert_eq!(primary.outer_ring_width, px(2.));
        assert_eq!(primary.inner_ring_width, px(1.));
        assert_eq!(primary.inner_ring_color, t.color.stroke_focus_2);

        let secondary = resolve(&theme(), &props(ButtonAppearance::Secondary)).focus;
        assert_eq!(secondary.outer_ring_color, None);
        assert_eq!(secondary.outer_ring_width, px(0.));
    }

    #[test]
    fn dark_theme_resolves_dark_tokens() {
        let t = Tokens::web_dark();
        let spec = resolve(
            &FluentTheme::web_dark(),
            &props(ButtonAppearance::Secondary),
        );
        assert_eq!(spec.rest.background, t.color.neutral_background_1);
        assert_eq!(spec.rest.background, Hsla::from(rgba(0x292929ff)));
        assert_eq!(spec.focus.inner_ring_color, t.color.stroke_focus_2);
    }

    #[test]
    fn computed_height_matches_fluent_control_heights() {
        // Fluent control heights: small 24, medium 32, large 40.
        // height = padding_y * 2 + line_height + border * 2
        for (size, expected) in [
            (ControlSize::Small, 24.0f32),
            (ControlSize::Medium, 32.0f32),
            (ControlSize::Large, 40.0f32),
        ] {
            let m = resolve(
                &theme(),
                &ButtonProps {
                    size,
                    ..Default::default()
                },
            )
            .metrics;
            let height = m.padding_y * 2.0 + m.line_height + m.border_width * 2.0;
            assert_eq!(height, px(expected), "control height for {size:?}");
        }
    }

    #[test]
    fn transition_uses_faster_and_easy_ease() {
        let t = Tokens::web_light();
        let m = resolve(&theme(), &ButtonProps::default()).metrics;
        assert_eq!(m.transition_duration, Duration::from_millis(100));
        assert_eq!(m.transition_curve, t.curve.easy_ease);
    }

    #[test]
    fn a_checked_toggle_moves_to_the_selected_palette() {
        // `useRootCheckedStyles` maps each appearance onto its `*Selected`
        // tokens; the unchecked button stays on the ordinary ones.
        let t = Tokens::web_light();
        let c = &t.color;
        let expected = [
            (
                ButtonAppearance::Secondary,
                c.neutral_background_1_selected,
                c.neutral_foreground_1_selected,
            ),
            (
                ButtonAppearance::Primary,
                c.brand_background_selected,
                c.neutral_foreground_on_brand,
            ),
            (
                ButtonAppearance::Subtle,
                c.subtle_background_selected,
                c.neutral_foreground_2_selected,
            ),
            (
                ButtonAppearance::Transparent,
                c.transparent_background_selected,
                c.neutral_foreground_2_brand_selected,
            ),
            (
                ButtonAppearance::Outline,
                c.transparent_background_selected,
                c.neutral_foreground_1_selected,
            ),
        ];
        for (appearance, background, foreground) in expected {
            let props = ButtonProps {
                appearance,
                ..Default::default()
            };
            let off = resolve(&theme(), &props);
            let on = resolve(
                &theme(),
                &ButtonProps {
                    checked: true,
                    ..props
                },
            );
            assert_eq!(
                on.rest.background, background,
                "{appearance:?} checked fill"
            );
            assert_eq!(
                on.rest.foreground, foreground,
                "{appearance:?} checked label"
            );
            // Transparent has no fill to change (`transparent_background_selected`
            // is fully transparent too), so only its label moves. Outline's
            // selected tokens coincide with the plain ones in this theme, and
            // the stylesheet's only other cue is a thicker border, which the
            // spec does not model yet — so it is the one appearance whose
            // checked state is not visible without also swapping its icon.
            let turned_checked = (on.rest.background, on.rest.foreground)
                != (off.rest.background, off.rest.foreground);
            if appearance == ButtonAppearance::Outline {
                assert!(!turned_checked, "outline has nothing to change here");
            } else {
                assert!(
                    turned_checked,
                    "{appearance:?} must look different while checked"
                );
            }
            if appearance == ButtonAppearance::Transparent {
                assert_eq!(on.rest.background, off.rest.background);
                assert_ne!(on.rest.foreground, off.rest.foreground);
            }
            // Hover and pressed move to the ordinary interaction tokens, as the
            // stylesheet's `:hover` / `:hover:active` rules do.
            assert_eq!(on.hover.background, off.hover.background, "{appearance:?}");
            assert_eq!(
                on.pressed.background, off.pressed.background,
                "{appearance:?}"
            );
        }
    }

    #[test]
    fn a_compound_button_pads_two_lines_like_the_stylesheet() {
        // `useCompoundButtonStyles`: padding is `top x bottom x` per size, and
        // the secondary line drops to base200 except at large.
        let t = Tokens::web_light();
        let h = &t.spacing.horizontal;
        for (size, top, bottom, title, secondary) in [
            (
                ControlSize::Small,
                h.s,
                h.m_nudge,
                t.font_size.base_300,
                t.font_size.base_200,
            ),
            (
                ControlSize::Medium,
                px(14.),
                h.l,
                t.font_size.base_300,
                t.font_size.base_200,
            ),
            (
                ControlSize::Large,
                px(18.),
                h.xl,
                t.font_size.base_400,
                t.font_size.base_300,
            ),
        ] {
            let style = resolve(
                &theme(),
                &ButtonProps {
                    size,
                    compound: true,
                    ..Default::default()
                },
            )
            .compound
            .unwrap_or_else(|| panic!("{size:?} must resolve a compound style"));
            assert_eq!(style.padding_top, top, "{size:?} top padding");
            assert_eq!(style.padding_bottom, bottom, "{size:?} bottom padding");
            assert_eq!(style.title_font_size, title, "{size:?} title size");
            assert_eq!(
                style.secondary_font_size, secondary,
                "{size:?} secondary size"
            );
            assert_eq!(
                style.secondary_line_height, secondary,
                "{size:?} secondary line height is 100%"
            );
            // Compound icons are a 40px box with a 12px gap at every size.
            assert_eq!(style.icon_size, px(40.), "{size:?} icon box");
            assert_eq!(style.icon_gap, h.m, "{size:?} icon gap");
        }
        assert!(
            resolve(&theme(), &ButtonProps::default())
                .compound
                .is_none()
        );
    }

    #[test]
    fn a_compound_primary_writes_its_second_line_on_brand() {
        let t = Tokens::web_light();
        let c = &t.color;
        let primary = resolve(
            &theme(),
            &ButtonProps {
                appearance: ButtonAppearance::Primary,
                compound: true,
                ..Default::default()
            },
        )
        .compound
        .expect("primary compound style");
        assert_eq!(primary.secondary_rest, c.neutral_foreground_on_brand);
        assert_eq!(primary.secondary_hover, c.neutral_foreground_on_brand);

        let secondary = resolve(
            &theme(),
            &ButtonProps {
                compound: true,
                ..Default::default()
            },
        )
        .compound
        .expect("secondary compound style");
        assert_eq!(secondary.secondary_rest, c.neutral_foreground_2);
        assert_eq!(secondary.secondary_hover, c.neutral_foreground_2_hover);
        assert_eq!(secondary.secondary_pressed, c.neutral_foreground_2_pressed);
        assert_eq!(
            secondary.secondary_disabled, c.neutral_foreground_disabled,
            "the disabled button dims its second line too"
        );

        let transparent = resolve(
            &theme(),
            &ButtonProps {
                appearance: ButtonAppearance::Transparent,
                compound: true,
                ..Default::default()
            },
        )
        .compound
        .expect("transparent compound style");
        assert_eq!(
            transparent.secondary_hover, c.neutral_foreground_2_brand_hover,
            "transparent brands the second line on hover"
        );
    }
}
