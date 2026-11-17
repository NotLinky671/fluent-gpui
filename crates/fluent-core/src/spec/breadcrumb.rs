//! Breadcrumb spec.
//!
//! Ported from `@fluentui/react-breadcrumb@9.4.8`:
//!
//! - `BreadcrumbButton/useBreadcrumbButtonStyles.styles.js` for the crumb itself
//!   (24 / 32 / 40 DIP heights, `spacingHorizontalSNudge` padding below `large`,
//!   `spacingHorizontalS` at `large`, `borderRadiusMedium`, transparent rest,
//!   `fontWeightSemibold` on the current crumb, icon at 12 / 16 / 20 with
//!   `spacingHorizontalXS` between it and the label);
//! - `BreadcrumbItem/useBreadcrumbItemStyles.styles.js` for the item slot
//!   (`display:flex`, `align-items:center`, `colorNeutralForeground2`);
//! - `BreadcrumbDivider/useBreadcrumbDividerStyles.styles.js` for the chevron
//!   (12 / 16 / 20, no margin of its own);
//! - `Breadcrumb/useBreadcrumbStyles.styles.js` for the trail
//!   (`display:flex`, `align-items:center`, no list markers, no margins).
//!
//! Two deviations, both forced by this stack and recorded in
//! `docs/subsystems/breadcrumb.md`:
//!
//! 1. Upstream sets `min-width: unset` on the crumb button, while this crate's
//!    [`crate::spec::button`] keeps Fluent's 64 / 96 DIP minimum. A trail built
//!    from `crate::Button` would therefore be wider than the design, so crumbs
//!    are rendered directly instead of reusing the button component.
//! 2. `aria-current="page"` has no counterpart on `gpui::Div` in this snapshot,
//!    so the current crumb is a plain, unfocusable label; it still takes
//!    `fontWeightSemibold` and never paints a hover or pressed background, which
//!    is what the upstream `current` variant does.

use crate::gpui_compat::{FontWeight, Hsla, Pixels, px};
use fluent_theme::FluentTheme;

use crate::spec::ControlSize;

/// Fluent `Breadcrumb` size, shared with the button scale.
pub type BreadcrumbSize = ControlSize;

/// Geometry of one crumb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreadcrumbMetrics {
    /// Height of the crumb's focusable box.
    pub height: Pixels,
    /// Horizontal padding inside the crumb box.
    pub padding_x: Pixels,
    /// Corner radius of the crumb's hover and focus background.
    pub radius: Pixels,
    /// Label size.
    pub font_size: Pixels,
    /// Label line height.
    pub line_height: Pixels,
    /// Chevron between two crumbs.
    pub divider_size: Pixels,
    /// Optional leading icon inside a crumb.
    pub icon_size: Pixels,
    /// Space between a crumb's icon and its label.
    pub icon_gap: Pixels,
}

/// Weights: every crumb is regular, the trailing one is semibold.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreadcrumbWeights {
    pub item: FontWeight,
    pub current: FontWeight,
}

/// Colours of the trail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreadcrumbColors {
    /// Resting label colour, also used for the divider.
    pub foreground: Hsla,
    /// Label colour while a crumb is hovered.
    pub hover_foreground: Hsla,
    /// Label colour while a crumb is pressed.
    pub pressed_foreground: Hsla,
    /// Icon colour while an interactive crumb is hovered.
    pub hover_icon_foreground: Hsla,
    /// Icon colour while an interactive crumb is pressed.
    pub pressed_icon_foreground: Hsla,
    /// Label and icon colour of a disabled crumb.
    pub disabled_foreground: Hsla,
    /// Subtle hover fill of a crumb.
    pub hover_background: Hsla,
    /// Subtle pressed fill of a crumb.
    pub pressed_background: Hsla,
    /// Focus ring drawn inside the crumb.
    pub focus_ring: Hsla,
}

/// Everything the trail needs to draw itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BreadcrumbSpec {
    pub metrics: BreadcrumbMetrics,
    pub weights: BreadcrumbWeights,
    pub colors: BreadcrumbColors,
}

/// Resolves the trail for a theme and a size.
pub fn spec(theme: &FluentTheme, size: BreadcrumbSize) -> BreadcrumbSpec {
    let t = theme.tokens();
    let s = &t.spacing.horizontal;

    let (height, padding_x, font_size, line_height, divider_size) = match size {
        BreadcrumbSize::Small => (
            px(24.),
            s.s_nudge,
            t.font_size.base_200,
            t.line_height.base_200,
            px(12.),
        ),
        BreadcrumbSize::Medium => (
            px(32.),
            s.s_nudge,
            t.font_size.base_300,
            t.line_height.base_300,
            px(16.),
        ),
        BreadcrumbSize::Large => (
            px(40.),
            s.s,
            t.font_size.base_400,
            t.line_height.base_400,
            px(20.),
        ),
    };

    let metrics = BreadcrumbMetrics {
        height,
        padding_x,
        radius: t.radius.medium,
        font_size,
        line_height,
        divider_size,
        icon_size: divider_size,
        icon_gap: s.xs,
    };

    let weights = BreadcrumbWeights {
        item: t.font_weight.regular,
        current: t.font_weight.semibold,
    };

    let colors = BreadcrumbColors {
        foreground: t.color.neutral_foreground_2,
        hover_foreground: t.color.neutral_foreground_2_hover,
        pressed_foreground: t.color.neutral_foreground_2_pressed,
        hover_icon_foreground: t.color.neutral_foreground_2_brand_hover,
        pressed_icon_foreground: t.color.neutral_foreground_2_brand_pressed,
        disabled_foreground: t.color.neutral_foreground_disabled,
        hover_background: t.color.subtle_background_hover,
        pressed_background: t.color.subtle_background_pressed,
        focus_ring: t.color.stroke_focus_2,
    };

    BreadcrumbSpec {
        metrics,
        weights,
        colors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpui_compat::px;
    use fluent_theme::FluentTheme;

    fn theme() -> FluentTheme {
        FluentTheme::web_light()
    }

    #[test]
    fn the_three_sizes_match_the_upstream_button_scale() {
        let t = theme();
        let tokens = t.tokens();
        let small = spec(&t, BreadcrumbSize::Small).metrics;
        let medium = spec(&t, BreadcrumbSize::Medium).metrics;
        let large = spec(&t, BreadcrumbSize::Large).metrics;

        assert_eq!(small.height, px(24.));
        assert_eq!(medium.height, px(32.));
        assert_eq!(large.height, px(40.));

        assert_eq!(small.font_size, tokens.font_size.base_200);
        assert_eq!(medium.font_size, tokens.font_size.base_300);
        assert_eq!(large.font_size, tokens.font_size.base_400);

        assert_eq!(small.line_height, tokens.line_height.base_200);
        assert_eq!(medium.line_height, tokens.line_height.base_300);
        assert_eq!(large.line_height, tokens.line_height.base_400);
    }

    #[test]
    fn the_padding_grows_only_at_the_large_size() {
        let t = theme();
        let tokens = t.tokens();
        let small = spec(&t, BreadcrumbSize::Small).metrics;
        let medium = spec(&t, BreadcrumbSize::Medium).metrics;
        let large = spec(&t, BreadcrumbSize::Large).metrics;

        // `spacingHorizontalSNudge` below large, `spacingHorizontalS` at large.
        assert_eq!(small.padding_x, tokens.spacing.horizontal.s_nudge);
        assert_eq!(medium.padding_x, tokens.spacing.horizontal.s_nudge);
        assert_eq!(large.padding_x, tokens.spacing.horizontal.s);
        assert!(large.padding_x > medium.padding_x);
    }

    #[test]
    fn the_divider_and_the_icon_follow_the_size() {
        let t = theme();
        let small = spec(&t, BreadcrumbSize::Small).metrics;
        let medium = spec(&t, BreadcrumbSize::Medium).metrics;
        let large = spec(&t, BreadcrumbSize::Large).metrics;

        assert_eq!(small.divider_size, px(12.));
        assert_eq!(medium.divider_size, px(16.));
        assert_eq!(large.divider_size, px(20.));
        // The crumb icon is the same box as the chevron.
        assert_eq!(small.icon_size, small.divider_size);
        assert_eq!(medium.icon_size, medium.divider_size);
        assert_eq!(large.icon_size, large.divider_size);
    }

    #[test]
    fn the_current_crumb_is_the_only_semibold_one() {
        let t = theme();
        let weights = spec(&t, BreadcrumbSize::Medium).weights;
        assert_eq!(weights.item, t.tokens().font_weight.regular);
        assert_eq!(weights.current, t.tokens().font_weight.semibold);
        assert_ne!(weights.item, weights.current);
    }

    #[test]
    fn a_crumb_rests_on_the_secondary_foreground_and_hovers_on_the_subtle_fill() {
        let t = theme();
        let tokens = t.tokens();
        let colors = spec(&t, BreadcrumbSize::Medium).colors;

        assert_eq!(colors.foreground, tokens.color.neutral_foreground_2);
        assert_eq!(
            colors.hover_foreground,
            tokens.color.neutral_foreground_2_hover
        );
        assert_eq!(
            colors.pressed_foreground,
            tokens.color.neutral_foreground_2_pressed
        );
        assert_eq!(
            colors.hover_icon_foreground,
            tokens.color.neutral_foreground_2_brand_hover
        );
        assert_eq!(
            colors.pressed_icon_foreground,
            tokens.color.neutral_foreground_2_brand_pressed
        );
        assert_eq!(
            colors.hover_background,
            tokens.color.subtle_background_hover
        );
        assert_eq!(
            colors.pressed_background,
            tokens.color.subtle_background_pressed
        );
        assert_eq!(
            colors.disabled_foreground,
            tokens.color.neutral_foreground_disabled
        );
        // The resting crumb is transparent: it has no fill token of its own.
        assert_eq!(colors.focus_ring, tokens.color.stroke_focus_2);
    }

    #[test]
    fn the_crumb_keeps_fluents_medium_corner_radius() {
        let t = theme();
        let tokens = t.tokens();
        for size in [
            BreadcrumbSize::Small,
            BreadcrumbSize::Medium,
            BreadcrumbSize::Large,
        ] {
            assert_eq!(spec(&t, size).metrics.radius, tokens.radius.medium);
        }
    }

    #[test]
    fn the_icon_gap_is_the_upstream_four_pixels() {
        let t = theme();
        let metrics = spec(&t, BreadcrumbSize::Medium).metrics;
        assert_eq!(metrics.icon_gap, t.tokens().spacing.horizontal.xs);
        assert_eq!(metrics.icon_gap, px(4.));
    }

    #[test]
    fn every_metric_is_positive() {
        let t = theme();
        for size in [
            BreadcrumbSize::Small,
            BreadcrumbSize::Medium,
            BreadcrumbSize::Large,
        ] {
            let metrics = spec(&t, size).metrics;
            assert!(metrics.height > px(0.));
            assert!(metrics.padding_x > px(0.));
            assert!(metrics.radius > px(0.));
            assert!(metrics.font_size > px(0.));
            assert!(metrics.line_height >= metrics.font_size);
            assert!(metrics.divider_size > px(0.));
            assert!(metrics.icon_size > px(0.));
        }
    }

    #[test]
    fn the_focus_ring_is_visible_against_the_resting_foreground() {
        let t = theme();
        let colors = spec(&t, BreadcrumbSize::Medium).colors;
        // Both are opaque; the assertion is that the ring is not the same token
        // as the label, so a focused crumb cannot disappear into its own text.
        assert_eq!(colors.focus_ring.a, 1.0);
        assert_ne!(colors.focus_ring, colors.foreground);
    }
}
