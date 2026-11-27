//! Fluent 2 `Dialog` / `AlertDialog` surface metrics and colours.
//!
//! Upstream (`useDialogStyles` / `useDialogSurfaceStyles` in
//! `@fluentui/react-dialog`) gives the modal a full-viewport scrim at
//! `colorBackgroundOverlay`, a centred surface on `colorNeutralBackground1`
//! with `borderRadiusXLarge` and `shadow64`, `spacingXXL` padding and a
//! `DIALOG_GAP` (8px) gap between the header, body and footer rows. Title is
//! `fontSizeBase500`/`semibold`, body `fontSizeBase300`; both at their
//! matching line-height tokens.
//!
//! Values Fluent does not publish as a token are marked `Approximation`
//! with the reason, not presented as official figures.

use crate::gpui_compat::{Hsla, Pixels, px};
use crate::spec::motion::DURATION_GENTLE;
use fluent_theme::FluentTheme;
use fluent_tokens::CubicBezier;
use std::time::Duration;

/// How long the surface takes to grow and fade in.
///
/// Upstream's `DialogSurfaceMotion` is a `Scale` presence with
/// `duration = motionTokens.durationGentle` (250 ms), and the scrim's
/// `DialogBackdropMotion` (`FadeRelaxed`) uses the same duration.
pub const DIALOG_ENTER: Duration = DURATION_GENTLE;

/// The surface and scrim use `durationGentle` on exit as well.
pub const DIALOG_EXIT: Duration = DURATION_GENTLE;

/// The scale of the surface when fully hidden.
///
/// `DialogSurfaceMotion` overrides the preset's default 0.9 with `outScale:
/// 0.85`.
pub const DIALOG_ENTER_SCALE: f32 = 0.85;

/// How far the enter animation has got, from the time since it started.
pub fn enter_progress(elapsed: Duration) -> f32 {
    (elapsed.as_secs_f32() / DIALOG_ENTER.as_secs_f32()).clamp(0.0, 1.0)
}

/// The surface's scale at `progress`, eased by `curveDecelerateMid`.
///
/// Upstream's `Scale` atom animates `scale` from `outScale` to `inScale` (1),
/// so the card grows into its final layout instead of appearing at it.
pub fn enter_scale(progress: f32, ease: CubicBezier) -> f32 {
    surface_scale(enter_opacity(progress, ease))
}

/// Maps the eased surface visibility to its scale in either direction.
pub fn surface_scale(visibility: f32) -> f32 {
    DIALOG_ENTER_SCALE + (1.0 - DIALOG_ENTER_SCALE) * visibility.clamp(0.0, 1.0)
}

/// The surface's opacity at `progress`, eased by `curveDecelerateMid`.
///
/// `Scale` animates `opacity` 0 → 1 alongside the scale unless
/// `animateOpacity` is turned off; Fluent leaves it on.
pub fn enter_opacity(progress: f32, ease: CubicBezier) -> f32 {
    ease.sample(progress.clamp(0.0, 1.0))
}

/// The scrim at `opacity`, keeping its token colour.
///
/// The backdrop's `FadeRelaxed` rides `curveEasyEase`, a different curve from
/// the surface, so the scrim and the card do not fade in lockstep.
pub fn scrim_at(scrim: Hsla, opacity: f32) -> Hsla {
    let mut rgba = scrim.to_rgb();
    rgba.a *= opacity.clamp(0.0, 1.0);
    rgba.into()
}

/// Resolved dialog surface.
#[derive(Clone, Debug, PartialEq)]
pub struct DialogSpec {
    /// Full-viewport dimming layer behind the card.
    ///
    /// `colorBackgroundOverlay` — black at 40% on `web_light` /
    /// `teamsHighContrast`, 50% on `web_dark`.
    pub scrim: Hsla,
    /// Card background: `colorNeutralBackground1`.
    pub background: Hsla,
    /// Card foreground: `colorNeutralForeground1`.
    pub foreground: Hsla,
    /// Card corner radius: `borderRadiusXLarge` (8px).
    pub radius: Pixels,
    /// Card padding: `spacingXXL` (24px) on every edge.
    pub padding: Pixels,
    /// Bottom padding when the card has no footer actions.
    ///
    /// The Dialog usage guidance asks for an *additional* 24px of bottom
    /// padding when the footer is omitted, so a card without actions does not
    /// end abruptly under its last line. With a footer the plain
    /// [`Self::padding`] applies.
    pub padding_without_footer: Pixels,
    /// Gap between the header, the body and the footer.
    ///
    /// Fluent's `DialogBody` is a grid with `DIALOG_GAP` (8px) between rows,
    /// so the title, the scrolling content and the action row all sit 8px
    /// apart.
    pub content_gap: Pixels,
    /// Gap between footer buttons: `spacingS` (8px).
    pub footer_gap: Pixels,
    /// Title size: `fontSizeBase500` (20px).
    pub title_size: Pixels,
    /// Title line height: `lineHeightBase500` (28px).
    pub title_line_height: Pixels,
    /// Body size: `fontSizeBase300` (14px).
    pub body_size: Pixels,
    /// Body line height: `lineHeightBase300` (20px).
    pub body_line_height: Pixels,
    /// Preferred minimum width, capped at the available viewport width.
    ///
    /// Approximation: upstream publishes no `minWidth` token for the dialog
    /// surface; the smallest Fluent dialog example still reads correctly at
    /// 280px.
    pub min_width: Pixels,
    /// Largest width the card may grow to.
    ///
    /// Approximation: upstream publishes no `maxWidth` token; the Fluent
    /// dialog caps its surface at 600px in the default examples, so the card
    /// keeps that ceiling. Callers can still shrink it via `max_w` styling.
    pub max_width: Pixels,
    /// Elevation: `shadow64` (ambient 0 0 8 + key 0 32 64).
    pub shadow: [gpui::BoxShadow; 2],
}

/// Resolves the Fluent dialog surface; `AlertDialog` shares every value.
pub fn dialog(theme: &FluentTheme) -> DialogSpec {
    let t = theme.tokens();
    let c = &t.color;
    DialogSpec {
        scrim: c.background_overlay,
        background: c.neutral_background_1,
        foreground: c.neutral_foreground_1,
        radius: t.radius.x_large,
        padding: t.spacing.horizontal.xxl,
        padding_without_footer: t.spacing.horizontal.xxl + px(24.),
        content_gap: t.spacing.horizontal.s,
        footer_gap: t.spacing.horizontal.s,
        title_size: t.font_size.base_500,
        title_line_height: t.line_height.base_500,
        body_size: t.font_size.base_300,
        body_line_height: t.line_height.base_300,
        min_width: px(280.),
        max_width: px(600.),
        shadow: t.shadow.s64.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrim_uses_the_overlay_token() {
        let theme = FluentTheme::web_light();
        let spec = dialog(&theme);
        assert_eq!(spec.scrim, theme.tokens().color.background_overlay);
        // web_light's overlay is black at 40%; assert the resolved colour so a
        // token snapshot change cannot silently weaken the scrim.
        let rgba = spec.scrim.to_rgb();
        assert!((rgba.a - 0.4).abs() < 0.01);
    }

    #[test]
    fn surface_uses_the_published_tokens() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let spec = dialog(&theme);
        assert_eq!(spec.background, t.color.neutral_background_1);
        assert_eq!(spec.foreground, t.color.neutral_foreground_1);
        assert_eq!(spec.radius, t.radius.x_large);
        assert_eq!(spec.padding, px(24.));
        assert_eq!(spec.padding_without_footer, px(48.));
        assert_eq!(spec.content_gap, px(8.));
        assert_eq!(spec.footer_gap, px(8.));
        assert_eq!(spec.title_size, t.font_size.base_500);
        assert_eq!(spec.title_line_height, t.line_height.base_500);
        assert_eq!(spec.body_size, t.font_size.base_300);
        assert_eq!(spec.body_line_height, t.line_height.base_300);
        assert_eq!(spec.shadow, t.shadow.s64);
    }

    #[test]
    fn dark_theme_scrim_is_stronger() {
        let spec = dialog(&FluentTheme::web_dark());
        let rgba = spec.scrim.to_rgb();
        assert!((rgba.a - 0.5).abs() < 0.01);
    }
}
