//! Badge and ProgressBar spec.

use std::time::Duration;

use fluent_theme::FluentTheme;
use fluent_tokens::CubicBezier;
use gpui::{Hsla, Pixels, px};

/// Fluent `Badge` color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeColor {
    #[default]
    Brand,
    Danger,
    Important,
    Informative,
    Severe,
    Subtle,
    Success,
    Warning,
}

/// Fluent `Badge` appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeAppearance {
    #[default]
    Filled,
    Ghost,
    Outline,
    Tint,
}

/// Fluent `Badge` sizes, including the dot-sized `Tiny` and `ExtraSmall`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeSize {
    Tiny,
    ExtraSmall,
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

/// Fluent `Badge` shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeShape {
    #[default]
    Circular,
    Rounded,
    Square,
}

/// Resolved badge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BadgeSpec {
    pub height: Pixels,
    pub min_width: Pixels,
    /// Set for the fixed-width dot sizes, where text is not expected to fit.
    pub width: Option<Pixels>,
    pub padding_x: Pixels,
    pub font_size: Pixels,
    pub icon_size: Pixels,
    pub icon_gap: Pixels,
    pub radius: Pixels,
    pub background: Hsla,
    pub foreground: Hsla,
    pub border: Hsla,
    pub border_width: Pixels,
}

/// Resolves a badge.
///
/// `filled` follows upstream's background table. `ghost`, `outline` and
/// `tint` take their ink from upstream's per-color foreground table, except
/// where that table cannot be read on the bundled token sets; those spots pick
/// whichever palette foreground contrasts more with the page instead.
///
/// `filled` foreground selection is contrast-driven, not a literal copy of
/// upstream's mapping. Fluent's CSS pairs `paletteYellowBackground3` with
/// `neutralForeground1`, but that breaks under the bundled token sets: in
/// `web_dark` the pair is white-on-yellow (ratio ~1.3) and in
/// `teamsHighContrastTheme` both tokens resolve to `#ffffff`, making the
/// label invisible. So each filled badge resolves its foreground as whichever
/// of the theme's two static label tokens — `neutralForeground1Static` (dark
/// ink) or `neutralForegroundStaticInverted` (light ink) — contrasts more
/// with the chosen background. On `web_light` and `web_dark` this
/// reproduces upstream's choices (dark ink on yellow, white ink elsewhere); on
/// the high-contrast set, where every badge background is `#ffffff`, it lands
/// on `neutralForeground1Static` (`#000000`). Per ADR-0002, rendered
/// legibility outranks the CSS constant.
pub fn badge(
    theme: &FluentTheme,
    appearance: BadgeAppearance,
    color: BadgeColor,
    size: BadgeSize,
    shape: BadgeShape,
) -> BadgeSpec {
    let t = theme.tokens();
    let c = &t.color;
    let page = c.neutral_background_1;

    let filled = match color {
        BadgeColor::Brand => c.brand_background,
        BadgeColor::Danger => c.palette_red_background_3,
        BadgeColor::Important => c.neutral_foreground_1,
        BadgeColor::Informative => c.neutral_background_5,
        BadgeColor::Severe => c.palette_dark_orange_background_3,
        BadgeColor::Subtle => c.neutral_background_1,
        BadgeColor::Success => c.palette_green_background_3,
        BadgeColor::Warning => c.palette_yellow_background_3,
    };

    // Upstream's ghost/outline ink per color. `paletteYellowForeground3` is
    // pure yellow on `web_light` (1.3:1 on white) and `subtle`'s
    // `neutralForegroundStaticInverted` is white on white, so those two pick
    // the readable palette foreground instead (ADR-0002).
    let ink = match color {
        BadgeColor::Brand => c.brand_foreground_1,
        BadgeColor::Important => c.neutral_foreground_1,
        BadgeColor::Informative => c.neutral_foreground_3,
        BadgeColor::Subtle => c.neutral_foreground_3,
        BadgeColor::Danger => legible_on(
            page,
            [c.palette_red_foreground_1, c.palette_red_foreground_3],
        ),
        BadgeColor::Severe => legible_on(
            page,
            [
                c.palette_dark_orange_foreground_1,
                c.palette_dark_orange_foreground_3,
            ],
        ),
        BadgeColor::Success => legible_on(
            page,
            [c.palette_green_foreground_1, c.palette_green_foreground_3],
        ),
        BadgeColor::Warning => legible_on(
            page,
            [c.palette_yellow_foreground_1, c.palette_yellow_foreground_3],
        ),
    };

    let (background, foreground, border) = match appearance {
        BadgeAppearance::Filled => (filled, readable_ink(t, filled), c.transparent_stroke),
        BadgeAppearance::Ghost => (c.transparent_background, ink, c.transparent_stroke),
        BadgeAppearance::Outline => {
            // `currentColor` borders (brand, severe, warning) follow the ink.
            let border = match color {
                BadgeColor::Brand | BadgeColor::Severe | BadgeColor::Warning => ink,
                BadgeColor::Danger => c.palette_red_border_2,
                BadgeColor::Important => c.neutral_stroke_accessible,
                BadgeColor::Informative | BadgeColor::Subtle => c.neutral_stroke_2,
                BadgeColor::Success => c.palette_green_border_2,
            };
            (c.transparent_background, ink, border)
        }
        BadgeAppearance::Tint => match color {
            BadgeColor::Brand => (c.brand_background_2, c.brand_foreground_2, c.brand_stroke_2),
            BadgeColor::Danger => (
                c.palette_red_background_1,
                c.palette_red_foreground_1,
                c.palette_red_border_1,
            ),
            BadgeColor::Important => (
                c.neutral_foreground_3,
                c.neutral_background_1,
                c.transparent_stroke,
            ),
            BadgeColor::Informative => (
                c.neutral_background_4,
                c.neutral_foreground_3,
                c.neutral_stroke_2,
            ),
            BadgeColor::Severe => (
                c.palette_dark_orange_background_1,
                c.palette_dark_orange_foreground_1,
                c.palette_dark_orange_border_1,
            ),
            BadgeColor::Subtle => (
                c.neutral_background_1,
                c.neutral_foreground_3,
                c.neutral_stroke_2,
            ),
            BadgeColor::Success => (
                c.palette_green_background_1,
                c.palette_green_foreground_1,
                c.palette_green_border_1,
            ),
            BadgeColor::Warning => (
                c.palette_yellow_background_1,
                c.palette_yellow_foreground_1,
                c.palette_yellow_border_1,
            ),
        },
    };

    let (height, min_width, width, padding_x, font_size, icon_size) = match size {
        BadgeSize::Tiny => (px(6.), px(6.), Some(px(6.)), px(0.), px(4.), px(6.)),
        BadgeSize::ExtraSmall => (px(10.), px(10.), Some(px(10.)), px(0.), px(6.), px(10.)),
        BadgeSize::Small => (
            px(16.),
            px(16.),
            None,
            px(4.),
            t.font_size.base_100,
            px(12.),
        ),
        BadgeSize::Medium => (
            px(20.),
            px(20.),
            None,
            px(6.),
            t.font_size.base_200,
            px(12.),
        ),
        BadgeSize::Large => (
            px(24.),
            px(24.),
            None,
            px(6.),
            t.font_size.base_200,
            px(16.),
        ),
        BadgeSize::ExtraLarge => (
            px(32.),
            px(32.),
            None,
            px(8.),
            t.font_size.base_200,
            px(20.),
        ),
    };
    let icon_gap = if size == BadgeSize::ExtraLarge {
        px(6.)
    } else {
        px(4.)
    };
    let radius = match shape {
        BadgeShape::Circular => px(10000.),
        BadgeShape::Square => t.radius.none,
        BadgeShape::Rounded => match size {
            BadgeSize::Tiny | BadgeSize::ExtraSmall | BadgeSize::Small => t.radius.small,
            _ => t.radius.medium,
        },
    };

    BadgeSpec {
        height,
        min_width,
        width,
        padding_x,
        font_size,
        icon_size,
        icon_gap,
        radius,
        background,
        foreground,
        border,
        border_width: t.stroke_width.thin,
    }
}

/// Text a counter badge shows, or `None` when it renders nothing.
///
/// Mirrors upstream `CounterBadge`: a zero count hides the badge unless
/// `show_zero` is set, and counts above `overflow_count` clamp to
/// "`overflow_count`+".
pub fn counter_text(count: u32, overflow_count: u32, show_zero: bool) -> Option<String> {
    if count == 0 && !show_zero {
        return None;
    }
    if count > overflow_count {
        Some(format!("{overflow_count}+"))
    } else {
        Some(count.to_string())
    }
}

/// Picks whichever of the two static label inks reads better on `background`.
fn readable_ink(t: &fluent_tokens::Tokens, background: Hsla) -> Hsla {
    legible_on(
        background,
        [
            t.color.neutral_foreground_1_static,
            t.color.neutral_foreground_static_inverted,
        ],
    )
}

/// Picks the candidate with the highest contrast against `background`;
/// ties keep the earlier candidate.
fn legible_on(background: Hsla, candidates: [Hsla; 2]) -> Hsla {
    candidates.into_iter().fold(candidates[0], |best, next| {
        if contrast_ratio(next, background) > contrast_ratio(best, background) {
            next
        } else {
            best
        }
    })
}

/// Fluent `ProgressBar` appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgressAppearance {
    #[default]
    Default,
    Success,
    Warning,
    Error,
}

/// Resolved progress bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressSpec {
    pub track: Hsla,
    pub bar: Hsla,
    pub height: Pixels,
    pub radius: Pixels,
}

/// Resolves a progress bar.
pub fn progress(theme: &FluentTheme, appearance: ProgressAppearance) -> ProgressSpec {
    let t = theme.tokens();
    let c = &t.color;
    let bar = match appearance {
        ProgressAppearance::Default => c.compound_brand_background,
        ProgressAppearance::Success => c.palette_green_background_3,
        ProgressAppearance::Warning => c.palette_dark_orange_background_3,
        ProgressAppearance::Error => c.palette_red_background_3,
    };
    ProgressSpec {
        track: c.neutral_background_6,
        bar,
        height: px(4.),
        radius: t.radius.medium,
    }
}

/// Avatar sizes live in [`crate::spec::avatar`]; the re-export keeps the old
/// `feedback::AvatarSize` path working.
pub use crate::spec::avatar::AvatarSize;

/// Fluent spinner sizes.
///
/// Upstream ships eight steps, `extra-tiny` 16 through `huge` 44
/// (`useSpinnerStyles.styles.ts` in `@fluentui/react-spinner`). We take the
/// first four steps — upstream `extra-tiny` 16, `tiny` 20, `extra-small` 24
/// and `small` 28 — under simplified variant names, skipping the larger
/// display sizes meant for full-page loading states that this library does
/// not target yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpinnerSize {
    /// 16px — upstream `extra-tiny`.
    Tiny,
    /// 20px — upstream `tiny`.
    ExtraSmall,
    /// 24px — upstream `extra-small`.
    Small,
    /// 28px — upstream `small`.
    #[default]
    Medium,
}

/// Resolved spinner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinnerSpec {
    /// The full-ring track colour (`colorBrandStroke2Contrast`).
    pub track: Hsla,
    /// The sweeping arc colour (`colorBrandStroke1`).
    pub indicator: Hsla,
    /// Outer diameter.
    pub diameter: Pixels,
    /// Ring stroke width (`strokeWidthThick` for all four of our sizes per
    /// `useSpinnerStyles.styles.ts`; `strokeWidthThicker` only starts at the
    /// 32px upstream `medium`, which we do not implement).
    pub stroke_width: Pixels,
}

/// Resolves a spinner.
///
/// Upstream paints the ring with `background-color: var(--colorBrandStroke2Contrast)`
/// and the moving tail with `color: var(--colorBrandStroke1)`, then masks the
/// background down to a ring (`useSpinnerStyles.styles.ts`). So the track is a
/// brand tint rather than a neutral stroke, and the arc is the stronger brand
/// stroke — the opposite assignment of what this library shipped before the
/// upstream stylesheet was read.
pub fn spinner(theme: &FluentTheme, size: SpinnerSize) -> SpinnerSpec {
    let t = theme.tokens();
    let c = &t.color;
    let (diameter, stroke_width) = match size {
        SpinnerSize::Tiny => (px(16.), t.stroke_width.thick),
        SpinnerSize::ExtraSmall => (px(20.), t.stroke_width.thick),
        SpinnerSize::Small => (px(24.), t.stroke_width.thick),
        SpinnerSize::Medium => (px(28.), t.stroke_width.thick),
    };
    SpinnerSpec {
        track: c.brand_stroke_2_contrast,
        indicator: c.brand_stroke_1,
        diameter,
        stroke_width,
    }
}

/// One revolution of the Fluent spinner.
///
/// Upstream: `animation-duration: 1.5s; animation-timing-function: linear` on
/// the ring, and the same 1.5s on its tail (`useSpinnerStyles.styles.ts`).
pub const SPINNER_PERIOD: Duration = Duration::from_millis(1500);

/// The indicator arc at `delta`, as `(start, sweep)` in degrees.
///
/// Upstream composes two animations, both 1.5s and both on `curveEasyEase`
/// (`cubic-bezier(0.33, 0, 0.67, 1)`):
///
/// - the ring rotates `0 -> 360deg` linearly across the period;
/// - the tail container rotates `-135deg -> 0deg -> 225deg`, with each half
///   eased on its own;
/// - inside the tail, two `135deg` wedges rotate `0 -> 105deg -> 0` and
///   `0 -> 225deg -> 0`, behind a `conic-gradient` mask that hides the first
///   `105deg`. The visible arc therefore grows from `30deg` to `255deg` and
///   shrinks back, which is what makes the spinner read as "working" rather
///   than merely rotating.
///
/// Angles are degrees clockwise from 12 o'clock. `ease` is the theme's
/// `curveEasyEase` so the shapes stay on the design system's curve.
pub fn spinner_arc(delta: f32, ease: CubicBezier) -> (f32, f32) {
    let phase = delta.rem_euclid(1.0);
    let second_half = phase >= 0.5;
    // Each half is its own keyframe interval, so the curve is sampled inside it.
    let half = if second_half {
        (phase - 0.5) * 2.0
    } else {
        phase * 2.0
    };
    let eased = ease.sample(half);
    // The container turns -135 -> 0 over the first half and 0 -> 225 over the
    // second; the wedges open 0 -> their maximum over the first half and close
    // again over the second, which is why the sweep uses the mirrored value.
    let (container, opening) = if second_half {
        (225.0 * eased, 1.0 - eased)
    } else {
        (-135.0 + 135.0 * eased, eased)
    };
    let start = 360.0 * phase + container + TAIL_MASK_DEGREES;
    let sweep = MIN_ARC_DEGREES + (MAX_ARC_DEGREES - MIN_ARC_DEGREES) * opening;
    (start, sweep)
}

/// The arc a spinner shows when motion is reduced.
///
/// Upstream's reduced-motion rule replaces the two wedges with one
/// `conic-gradient(transparent 120deg, currentcolor 360deg)` and stops the tail
/// animation, leaving a static `240deg` arc. This library also stops the ring,
/// where upstream only slows it from 1.5s to 1.8s: an endlessly rotating object
/// is what the preference exists to suppress.
pub fn spinner_reduced_arc() -> (f32, f32) {
    (REDUCED_ARC_START_DEGREES, 360.0 - REDUCED_ARC_START_DEGREES)
}

/// Degrees the tail mask hides, measured from the mask's own start.
const TAIL_MASK_DEGREES: f32 = 105.0;

/// Shortest visible arc: the `135deg` wedge minus the `105deg` mask.
const MIN_ARC_DEGREES: f32 = 30.0;

/// Longest visible arc: both wedges, still behind the mask.
const MAX_ARC_DEGREES: f32 = 255.0;

/// Where the reduced-motion arc starts.
const REDUCED_ARC_START_DEGREES: f32 = 120.0;

/// How far the indeterminate `ProgressBar` segment has travelled at `delta`.
///
/// `delta` is the animation phase in 0..1. The segment is `SEGMENT_WIDTH`
/// (0.4) of the track wide and its start slides linearly from `-0.4` (fully
/// off the left edge) to `1.0` (fully off the right edge). The returned
/// `(left, right)` pair is clamped into the track so the rounded ends are
/// never squared off by a clip.
pub fn indeterminate_segment_insets(delta: f32) -> (f32, f32) {
    let travel = -SEGMENT_WIDTH + delta * (1.0 + SEGMENT_WIDTH);
    (travel.max(0.0), (travel + SEGMENT_WIDTH).min(1.0))
}

/// Fraction of the track the indeterminate segment occupies.
const SEGMENT_WIDTH: f32 = 0.4;

/// Whether the indeterminate `ProgressBar` may animate.
///
/// Under reduced motion the bar renders a static segment parked at the
/// reduced-motion inset instead of sweeping.
pub fn indeterminate_animation_allowed(reduce_motion: bool) -> bool {
    !reduce_motion
}

/// Fixed `(left, right)` insets the indeterminate segment parks at under
/// reduced motion: centred on the track.
pub fn indeterminate_segment_reduced_insets() -> (f32, f32) {
    let start = (1.0 - SEGMENT_WIDTH) / 2.0;
    (start, start + SEGMENT_WIDTH)
}

/// Whether the `Spinner` may spin.
///
/// Under reduced motion the same ring + arc is drawn at phase 0 with no
/// repeating animation.
pub fn spinner_animation_allowed(reduce_motion: bool) -> bool {
    !reduce_motion
}

/// Resolved tooltip surface.
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipSpec {
    pub background: Hsla,
    pub foreground: Hsla,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub padding_x: Pixels,
    pub padding_top: Pixels,
    pub padding_bottom: Pixels,
    pub radius: Pixels,
    pub max_width: Pixels,
    pub shadow: [gpui::BoxShadow; 2],
}

/// Resolves the Fluent tooltip surface (dark neutral, static colors).
pub fn tooltip(theme: &FluentTheme) -> TooltipSpec {
    let t = theme.tokens();
    let c = &t.color;
    TooltipSpec {
        background: c.neutral_background_1,
        foreground: c.neutral_foreground_1,
        font_size: t.font_size.base_200,
        line_height: t.line_height.base_200,
        padding_x: px(11.),
        padding_top: px(4.),
        padding_bottom: px(6.),
        radius: t.radius.medium,
        max_width: px(240.),
        shadow: t.shadow.s4.clone(),
    }
}

/// WCAG relative luminance of an `Hsla` color.
fn relative_luminance(color: Hsla) -> f32 {
    let c = color.to_rgb();
    fn channel(v: f32) -> f32 {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
}

/// WCAG contrast ratio between two colors (1..=21).
fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = (la.max(lb), la.min(lb));
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_tokens::Tokens;

    const BADGE_COLORS: [BadgeColor; 8] = [
        BadgeColor::Brand,
        BadgeColor::Danger,
        BadgeColor::Important,
        BadgeColor::Informative,
        BadgeColor::Severe,
        BadgeColor::Subtle,
        BadgeColor::Success,
        BadgeColor::Warning,
    ];
    const BADGE_APPEARANCES: [BadgeAppearance; 4] = [
        BadgeAppearance::Filled,
        BadgeAppearance::Ghost,
        BadgeAppearance::Outline,
        BadgeAppearance::Tint,
    ];

    fn themes() -> [(&'static str, FluentTheme); 3] {
        [
            ("web_light", FluentTheme::web_light()),
            ("web_dark", FluentTheme::web_dark()),
            ("high_contrast", FluentTheme::high_contrast()),
        ]
    }

    #[test]
    fn badge_foreground_contrasts_with_background_on_every_theme() {
        let mut failures = Vec::new();
        for (theme_name, theme) in themes() {
            let page = theme.tokens().color.neutral_background_1;
            for appearance in BADGE_APPEARANCES {
                for color in BADGE_COLORS {
                    let spec = badge(
                        &theme,
                        appearance,
                        color,
                        BadgeSize::Medium,
                        BadgeShape::Circular,
                    );
                    // Ghost and outline paint no fill, so the ink sits on the
                    // page instead of on `background`.
                    let backdrop = if spec.background.a == 0. {
                        page
                    } else {
                        spec.background
                    };
                    let ratio = contrast_ratio(spec.foreground, backdrop);
                    if ratio < 4.5 {
                        failures.push(format!(
                            "{appearance:?}/{color:?} on {theme_name}: contrast {ratio:.2} < 4.5"
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn badge_sizes_match_the_upstream_table() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let cases = [
            (
                BadgeSize::Tiny,
                px(6.),
                Some(px(6.)),
                px(0.),
                px(4.),
                px(6.),
                px(4.),
            ),
            (
                BadgeSize::ExtraSmall,
                px(10.),
                Some(px(10.)),
                px(0.),
                px(6.),
                px(10.),
                px(4.),
            ),
            (
                BadgeSize::Small,
                px(16.),
                None,
                px(4.),
                t.font_size.base_100,
                px(12.),
                px(4.),
            ),
            (
                BadgeSize::Medium,
                px(20.),
                None,
                px(6.),
                t.font_size.base_200,
                px(12.),
                px(4.),
            ),
            (
                BadgeSize::Large,
                px(24.),
                None,
                px(6.),
                t.font_size.base_200,
                px(16.),
                px(4.),
            ),
            (
                BadgeSize::ExtraLarge,
                px(32.),
                None,
                px(8.),
                t.font_size.base_200,
                px(20.),
                px(6.),
            ),
        ];
        for (size, height, width, padding, font, icon, gap) in cases {
            let spec = badge(
                &theme,
                BadgeAppearance::Filled,
                BadgeColor::Brand,
                size,
                BadgeShape::Circular,
            );
            assert_eq!(spec.height, height, "{size:?} height");
            assert_eq!(spec.min_width, height, "{size:?} min width");
            assert_eq!(spec.width, width, "{size:?} fixed width");
            assert_eq!(spec.padding_x, padding, "{size:?} padding");
            assert_eq!(spec.font_size, font, "{size:?} font size");
            assert_eq!(spec.icon_size, icon, "{size:?} icon size");
            assert_eq!(spec.icon_gap, gap, "{size:?} icon gap");
        }
    }

    #[test]
    fn badge_shapes_differ_and_shrink_on_small_sizes() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let circular = badge(
            &theme,
            BadgeAppearance::Filled,
            BadgeColor::Brand,
            BadgeSize::Medium,
            BadgeShape::Circular,
        );
        let rounded = badge(
            &theme,
            BadgeAppearance::Filled,
            BadgeColor::Brand,
            BadgeSize::Medium,
            BadgeShape::Rounded,
        );
        let square = badge(
            &theme,
            BadgeAppearance::Filled,
            BadgeColor::Brand,
            BadgeSize::Medium,
            BadgeShape::Square,
        );
        assert!(circular.radius >= circular.height, "circular is a pill");
        assert_eq!(rounded.radius, t.radius.medium);
        assert_eq!(square.radius, t.radius.none);
        // Upstream caps the rounded radius at 2px below the medium size.
        for size in [BadgeSize::Tiny, BadgeSize::ExtraSmall, BadgeSize::Small] {
            assert_eq!(
                badge(
                    &theme,
                    BadgeAppearance::Filled,
                    BadgeColor::Brand,
                    size,
                    BadgeShape::Rounded
                )
                .radius,
                t.radius.small,
                "{size:?}"
            );
        }
    }

    #[test]
    fn filled_badges_use_the_status_palette() {
        let t = Tokens::web_light();
        let theme = FluentTheme::web_light();
        let filled = |color| {
            badge(
                &theme,
                BadgeAppearance::Filled,
                color,
                BadgeSize::Medium,
                BadgeShape::Circular,
            )
            .background
        };
        assert_eq!(filled(BadgeColor::Brand), t.color.brand_background);
        assert_eq!(filled(BadgeColor::Danger), t.color.palette_red_background_3);
        assert_eq!(filled(BadgeColor::Important), t.color.neutral_foreground_1);
        assert_eq!(
            filled(BadgeColor::Informative),
            t.color.neutral_background_5
        );
        assert_eq!(
            filled(BadgeColor::Severe),
            t.color.palette_dark_orange_background_3
        );
        assert_eq!(filled(BadgeColor::Subtle), t.color.neutral_background_1);
        assert_eq!(
            filled(BadgeColor::Success),
            t.color.palette_green_background_3
        );
        assert_eq!(
            filled(BadgeColor::Warning),
            t.color.palette_yellow_background_3
        );
    }

    #[test]
    fn ghost_and_outline_paint_no_fill() {
        let theme = FluentTheme::web_light();
        for color in BADGE_COLORS {
            for appearance in [BadgeAppearance::Ghost, BadgeAppearance::Outline] {
                let spec = badge(
                    &theme,
                    appearance,
                    color,
                    BadgeSize::Medium,
                    BadgeShape::Circular,
                );
                assert_eq!(
                    spec.background.a, 0.,
                    "{appearance:?}/{color:?} must not paint a background"
                );
            }
        }
        // Ghost hides the border, outline shows one.
        let ghost = badge(
            &theme,
            BadgeAppearance::Ghost,
            BadgeColor::Brand,
            BadgeSize::Medium,
            BadgeShape::Circular,
        );
        assert_eq!(ghost.border.a, 0.);
        let outline = badge(
            &theme,
            BadgeAppearance::Outline,
            BadgeColor::Brand,
            BadgeSize::Medium,
            BadgeShape::Circular,
        );
        assert!(outline.border.a > 0.);
    }

    #[test]
    fn tint_badges_pair_a_washed_background_with_its_border() {
        let t = Tokens::web_light();
        let theme = FluentTheme::web_light();
        let tint = |color| {
            badge(
                &theme,
                BadgeAppearance::Tint,
                color,
                BadgeSize::Medium,
                BadgeShape::Circular,
            )
        };
        let brand = tint(BadgeColor::Brand);
        assert_eq!(brand.background, t.color.brand_background_2);
        assert_eq!(brand.foreground, t.color.brand_foreground_2);
        assert_eq!(brand.border, t.color.brand_stroke_2);
        let danger = tint(BadgeColor::Danger);
        assert_eq!(danger.background, t.color.palette_red_background_1);
        assert_eq!(danger.border, t.color.palette_red_border_1);
        let warning = tint(BadgeColor::Warning);
        assert_eq!(warning.background, t.color.palette_yellow_background_1);
        assert_eq!(warning.border, t.color.palette_yellow_border_1);
    }

    #[test]
    fn counter_text_hides_zero_and_clamps_above_the_overflow() {
        assert_eq!(counter_text(0, 99, false), None);
        assert_eq!(counter_text(0, 99, true), Some("0".to_owned()));
        assert_eq!(counter_text(5, 99, false), Some("5".to_owned()));
        assert_eq!(counter_text(99, 99, false), Some("99".to_owned()));
        assert_eq!(counter_text(100, 99, false), Some("99+".to_owned()));
        assert_eq!(counter_text(1000, 9, false), Some("9+".to_owned()));
    }

    #[test]
    fn progress_bar_colors_follow_appearance() {
        let t = Tokens::web_light();
        let theme = FluentTheme::web_light();
        assert_eq!(
            progress(&theme, ProgressAppearance::Default).track,
            t.color.neutral_background_6
        );
        assert_eq!(
            progress(&theme, ProgressAppearance::Default).bar,
            t.color.compound_brand_background
        );
        assert_eq!(
            progress(&theme, ProgressAppearance::Error).bar,
            t.color.palette_red_background_3
        );
        assert_eq!(progress(&theme, ProgressAppearance::Default).height, px(4.));
    }

    #[test]
    fn spinner_sizes_are_distinct() {
        let theme = FluentTheme::web_light();
        let diameters: Vec<_> = [
            SpinnerSize::Tiny,
            SpinnerSize::ExtraSmall,
            SpinnerSize::Small,
            SpinnerSize::Medium,
        ]
        .iter()
        .map(|s| spinner(&theme, *s).diameter)
        .collect();
        for pair in diameters.windows(2) {
            assert!(pair[1] > pair[0], "sizes must strictly grow: {diameters:?}");
        }
    }

    #[test]
    fn spinner_sizes_match_the_upstream_ramp() {
        // extra-tiny 16 / tiny 20 / extra-small 24 / small 28, all
        // strokeWidthThick (2px), per useSpinnerStyles.styles.ts.
        let theme = FluentTheme::web_light();
        let t = Tokens::web_light();
        let cases = [
            (SpinnerSize::Tiny, px(16.)),
            (SpinnerSize::ExtraSmall, px(20.)),
            (SpinnerSize::Small, px(24.)),
            (SpinnerSize::Medium, px(28.)),
        ];
        for (size, diameter) in cases {
            let spec = spinner(&theme, size);
            assert_eq!(spec.diameter, diameter);
            assert_eq!(spec.stroke_width, t.stroke_width.thick);
        }
    }

    #[test]
    fn spinner_colours_come_from_tokens() {
        let t = Tokens::web_light();
        let theme = FluentTheme::web_light();
        let spec = spinner(&theme, SpinnerSize::Medium);
        // Upstream: ring `colorBrandStroke2Contrast`, tail `colorBrandStroke1`.
        assert_eq!(spec.track, t.color.brand_stroke_2_contrast);
        assert_eq!(spec.indicator, t.color.brand_stroke_1);
        assert!(spec.stroke_width > px(0.));
    }

    #[test]
    fn the_spinner_arc_grows_from_thirty_to_255_degrees() {
        let ease = Tokens::web_light().curve.easy_ease;
        // Upstream keyframes: a 135deg wedge behind a 105deg mask (30deg at the
        // ends) opening to both wedges at the half turn (255deg).
        assert!((spinner_arc(0.0, ease).1 - 30.0).abs() < 0.01);
        assert!((spinner_arc(0.5, ease).1 - 255.0).abs() < 0.01);
        assert!((spinner_arc(1.0, ease).1 - 30.0).abs() < 0.01);
    }

    #[test]
    fn the_spinner_arc_is_symmetric_and_monotone_within_a_half() {
        let ease = Tokens::web_light().curve.easy_ease;
        for step in 1..100 {
            let phase = step as f32 / 100.0;
            let pair = spinner_arc(phase, ease).1;
            let mirror = spinner_arc(1.0 - phase, ease).1;
            assert!(
                (pair - mirror).abs() < 0.01,
                "the arc must close the way it opened: {pair} vs {mirror} at {phase}"
            );
        }
        let mut previous = spinner_arc(0.0, ease).1;
        for step in 1..=50 {
            let sweep = spinner_arc(step as f32 / 100.0, ease).1;
            assert!(
                sweep >= previous - 1e-4,
                "the arc must not shrink before the half turn: {sweep} < {previous}"
            );
            previous = sweep;
        }
    }

    #[test]
    fn the_spinner_turns_once_per_period() {
        let ease = Tokens::web_light().curve.easy_ease;
        // The container rotation is continuous across the half turn, and the
        // ring adds 180deg per half on top of it.
        let mid_before = spinner_arc(0.4999, ease).0;
        let mid_after = spinner_arc(0.5001, ease).0;
        assert!(
            (mid_after - mid_before).abs() < 0.5,
            "the start angle jumped at the half turn: {mid_before} vs {mid_after}"
        );
        let quarter = spinner_arc(0.25, ease).0;
        // 360 * 0.25 + container(-67.5) + mask(105) = 127.5
        assert!((quarter - 127.5).abs() < 0.01, "got {quarter}");
    }

    #[test]
    fn the_reduced_motion_arc_is_a_static_two_thirds() {
        let (start, sweep) = spinner_reduced_arc();
        assert_eq!(start, 120.0);
        assert_eq!(sweep, 240.0);
    }

    #[test]
    fn indeterminate_segment_stays_inside_the_track() {
        for step in 0..=200 {
            let delta = step as f32 / 200.0;
            let (left, right) = indeterminate_segment_insets(delta);
            assert!((0.0..=1.0).contains(&left), "left out of bounds at {delta}");
            assert!(
                right >= left && right <= 1.0,
                "right out of bounds at {delta}"
            );
            // Edges clamp while the segment slides in or out; once fully on
            // track the width is exactly SEGMENT_WIDTH.
            let width = right - left;
            assert!(
                width <= SEGMENT_WIDTH + 1e-6,
                "width {width} exceeds the segment at {delta}"
            );
            if (0.4 / 1.4..=1.0 / 1.4).contains(&delta) {
                assert!(
                    (width - SEGMENT_WIDTH).abs() < 1e-6,
                    "width {width} drifted mid-travel at {delta}"
                );
            }
        }
    }

    #[test]
    fn reduced_motion_parks_a_centred_static_segment() {
        let (left, right) = indeterminate_segment_reduced_insets();
        assert!((left - 0.3).abs() < 1e-6 && (right - 0.7).abs() < 1e-6);
        assert!(!indeterminate_animation_allowed(true));
        assert!(indeterminate_animation_allowed(false));
        assert!(!spinner_animation_allowed(true));
        assert!(spinner_animation_allowed(false));
    }
}
