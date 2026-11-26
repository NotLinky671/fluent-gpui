//! Fluent 2 `Carousel` measurements and navigation geometry.
//!
//! Upstream (`@fluentui/react-carousel@9.9.16`) builds the carousel from a
//! slider plus a navigation container. Everything below is measured in logical
//! pixels, straight from the Griffel stylesheets:
//!
//! - `CarouselNavButton/useCarouselNavButtonStyles.styles.js`: a step is an
//!   8×8 dot inside an 8px padding box; the selected step is 16 wide with 4px
//!   horizontal padding, so every step occupies 24×24 and the row cannot jump
//!   as the selection moves. Unselected steps paint at 0.6 opacity (0.75 on
//!   hover, 1.0 while pressed).
//! - `CarouselNavContainer/useCarouselNavContainerStyles.styles.js`: the row is
//!   centred, 12px below the slider (`spacingVerticalM`), or overlaid 12px above
//!   the bottom edge.
//! - `CarouselNavImageButton/useCarouselNavImageButtonStyles.styles.js`:
//!   thumbnails are 40×40, the selected one 48×48, radius `borderRadiusSmall`
//!   (2px), with 4px on each side (`spacingHorizontalXS`) so neighbours sit 8px
//!   apart.
//! - `CarouselSlider/useCarouselSliderStyles.styles.js`: the `elevated`
//!   appearance separates slides by `spacingHorizontalXXL` (20px).
//!
//! The stylesheet has no transition for the navigation. For slide travel, the
//! component samples the Embla profile used by the upstream Default Story.

use std::time::Duration;

use crate::gpui_compat::{Hsla, Pixels, px};
use fluent_theme::FluentTheme;
use fluent_tokens::CubicBezier;

/// Diameter of a step dot.
pub const STEP: f32 = 8.0;
/// Width of the selected step, which reads as a pill.
pub const STEP_SELECTED_WIDTH: f32 = 16.0;
/// Padding around an unselected step; 8 + 8 leaves a 24px square hit area.
pub const STEP_PADDING: f32 = 8.0;
/// Padding beside a selected step; 4 + 16 + 4 keeps the same 24px square.
pub const STEP_SELECTED_PADDING: f32 = 4.0;
/// Radius of a step; a selected pill uses the same radius, so it reads rounded.
pub const STEP_RADIUS: f32 = 4.0;
/// Opacity of an unselected step.
pub const STEP_REST_OPACITY: f32 = 0.6;
/// Opacity of an unselected step under the pointer.
pub const STEP_HOVER_OPACITY: f32 = 0.75;
/// Gap between an inline navigation row and the slider (`spacingVerticalM`).
pub const NAV_GAP: f32 = 12.0;
/// Inset of an overlaid navigation row from the bottom edge.
pub const NAV_OVERLAY_INSET: f32 = 12.0;
/// Diameter of the autoplay toggle.
pub const AUTOPLAY_SIZE: f32 = 32.0;
/// Thumbnail size in the image gallery navigation.
pub const THUMBNAIL: f32 = 40.0;
/// Thumbnail size while selected.
pub const THUMBNAIL_SELECTED: f32 = 48.0;
/// Space on each side of a thumbnail, so neighbours sit 8px apart.
pub const THUMBNAIL_MARGIN: f32 = 4.0;
/// Radius of a thumbnail (`borderRadiusSmall`).
pub const THUMBNAIL_RADIUS: f32 = 2.0;
/// Gap between slides in the `elevated` appearance (`spacingHorizontalXXL`).
pub const SLIDE_GAP: f32 = 20.0;

const EMBLA_HZ: u32 = 60;
const SLIDE_STEPS: usize = 72;

/// Time before the track lands exactly in its resting layout.
///
/// The Default Story delegates motion to Embla. Its exact settling time varies
/// with distance; 72 updates retain the visible tail and leave less than 0.02%
/// of the distance before normalization, even for a multi-page jump.
pub const DURATION_SLIDE: Duration =
    Duration::from_millis(SLIDE_STEPS as u64 * 1000 / EMBLA_HZ as u64);

const EMBLA_SLIDE: [f64; SLIDE_STEPS + 1] = {
    let mut positions = [0.0; SLIDE_STEPS + 1];
    let mut velocity = 0.0;
    let mut step = 1;
    while step <= SLIDE_STEPS {
        // Embla 8.6 ScrollBody with Fluent's default duration and friction.
        let previous = positions[step - 1];
        velocity = (velocity + (1.0 - previous) / 25.0) * 0.68;
        positions[step] = previous + velocity;
        step += 1;
    }
    positions
};

/// Sample the Fluent UI React Default Story's slide motion for an isolated trip.
/// Uses Embla's 60 Hz updates with interpolation so paint frequency is independent
/// of simulation frequency. Normalize the tiny remaining tail to land exactly.
pub fn embla_slide_progress(elapsed: Duration) -> f32 {
    if elapsed >= DURATION_SLIDE {
        return 1.0;
    }
    let step = (elapsed.as_secs_f64() * f64::from(EMBLA_HZ)).min(SLIDE_STEPS as f64);
    let i = (step as usize).min(SLIDE_STEPS - 1);
    let alpha = step - i as f64;
    let position = EMBLA_SLIDE[i] + (EMBLA_SLIDE[i + 1] - EMBLA_SLIDE[i]) * alpha;
    (position / EMBLA_SLIDE[SLIDE_STEPS]) as f32
}

/// Sample a caller-supplied easing curve at a normalized trip time.
pub fn slide_progress(progress: f32, ease: CubicBezier) -> f32 {
    ease.sample(progress.clamp(0.0, 1.0))
}

/// Which navigation the carousel shows below (or over) its slides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselNavType {
    /// Chevrons plus one step per slide.
    #[default]
    Steps,
    /// Chevrons plus a thumbnail per slide.
    Gallery,
}

/// Colour of the step that is currently selected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselNavAppearance {
    /// `colorNeutralForeground1`, so the selected step is the page's text colour.
    #[default]
    Neutral,
    /// `colorCompoundBrandBackground`, for a brand-tinted selection.
    Brand,
}

/// Where the navigation row sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselLayout {
    /// Below the slider, in normal flow.
    #[default]
    Inline,
    /// Over the bottom edge of the slider.
    Overlay,
}

/// Resolved colours and measurements for one carousel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarouselSpec {
    pub step: Pixels,
    pub step_selected_width: Pixels,
    pub step_padding: Pixels,
    pub step_selected_padding: Pixels,
    pub step_radius: Pixels,
    pub step_rest_opacity: f32,
    pub step_hover_opacity: f32,
    pub nav_gap: Pixels,
    pub nav_overlay_inset: Pixels,
    pub autoplay_size: Pixels,
    pub thumbnail: Pixels,
    pub thumbnail_selected: Pixels,
    pub thumbnail_margin: Pixels,
    pub thumbnail_radius: Pixels,
    pub slide_gap: Pixels,
    /// Unselected steps and the chevrons.
    pub rest: Hsla,
    /// The selected step.
    pub selected: Hsla,
    /// The autoplay toggle's surface.
    pub control_surface: Hsla,
    /// The autoplay toggle's icon.
    pub control_icon: Hsla,
}

/// Resolves the measurements for the given navigation appearance.
pub fn resolve(
    theme: &FluentTheme,
    appearance: CarouselNavAppearance,
    layout: CarouselLayout,
) -> CarouselSpec {
    let t = theme.tokens();
    let c = &t.color;

    let (rest, selected) = match appearance {
        CarouselNavAppearance::Neutral => (c.neutral_foreground_1, c.neutral_foreground_1),
        CarouselNavAppearance::Brand => (c.neutral_foreground_1, c.compound_brand_background),
    };

    CarouselSpec {
        step: px(STEP),
        step_selected_width: px(STEP_SELECTED_WIDTH),
        step_padding: px(STEP_PADDING),
        step_selected_padding: px(STEP_SELECTED_PADDING),
        step_radius: px(STEP_RADIUS),
        step_rest_opacity: STEP_REST_OPACITY,
        step_hover_opacity: STEP_HOVER_OPACITY,
        nav_gap: px(NAV_GAP),
        nav_overlay_inset: px(match layout {
            CarouselLayout::Inline => NAV_GAP,
            CarouselLayout::Overlay => NAV_OVERLAY_INSET,
        }),
        autoplay_size: px(AUTOPLAY_SIZE),
        thumbnail: px(THUMBNAIL),
        thumbnail_selected: px(THUMBNAIL_SELECTED),
        thumbnail_margin: px(THUMBNAIL_MARGIN),
        thumbnail_radius: px(THUMBNAIL_RADIUS),
        slide_gap: px(SLIDE_GAP),
        rest,
        selected,
        control_surface: c.neutral_background_alpha,
        control_icon: c.neutral_foreground_2,
    }
}

impl CarouselSpec {
    /// Colour painted for a step in the given state.
    ///
    /// Unselected steps are the text colour at a lower alpha, which is what
    /// upstream gets from `opacity` on a pseudo element. A selected step paints
    /// at full opacity.
    pub fn step_colour(&self, selected: bool, hovered: bool, pressed: bool) -> Hsla {
        if selected {
            return with_alpha(self.selected, 1.0);
        }
        let alpha = if pressed {
            1.0
        } else if hovered {
            self.step_hover_opacity
        } else {
            self.step_rest_opacity
        };
        with_alpha(self.rest, alpha)
    }

    /// Width of a step, selected or not.
    pub fn step_width(&self, selected: bool) -> Pixels {
        if selected {
            self.step_selected_width
        } else {
            self.step
        }
    }

    /// Total width of a step's hit area. Constant, so the row never shifts.
    pub fn step_footprint(&self) -> Pixels {
        self.step + self.step_padding * 2.0
    }

    /// Width of one slide inside a viewport of `viewport` with `peek` pixels of
    /// the next slide showing.
    ///
    /// Returns zero when the viewport is not measured yet, so the caller can
    /// skip laying slides out on the first frame.
    pub fn slide_width(&self, viewport: Pixels, peek: Pixels) -> Pixels {
        let reserved = if peek > px(0.) {
            peek + self.slide_gap
        } else {
            px(0.)
        };
        let width = viewport - reserved;
        if width > px(0.) { width } else { px(0.) }
    }

    /// Horizontal offset of the slide row for `index`.
    pub fn slide_offset(&self, index: usize, slide_width: Pixels, peek: Pixels) -> Pixels {
        let step = if peek > px(0.) {
            slide_width + self.slide_gap
        } else {
            slide_width
        };
        -(step * index as f32)
    }

    /// Offset of the row while it travels from `from` to `to`.
    ///
    /// `progress` is the eased share, so the caller samples the curve once and
    /// both ends of the trip keep using the same layout: a resize in the middle
    /// of a slide re-derives both offsets from the new slide width instead of
    /// scaling a frozen pixel distance.
    pub fn slide_offset_between(
        &self,
        from: usize,
        to: usize,
        slide_width: Pixels,
        peek: Pixels,
        progress: f32,
    ) -> Pixels {
        let start = self.slide_offset(from, slide_width, peek);
        let end = self.slide_offset(to, slide_width, peek);
        start + (end - start) * progress.clamp(0., 1.)
    }

    /// Thumbnail size for the given selection state.
    pub fn thumbnail_size(&self, selected: bool) -> Pixels {
        if selected {
            self.thumbnail_selected
        } else {
            self.thumbnail
        }
    }
}

fn with_alpha(colour: Hsla, alpha: f32) -> Hsla {
    let mut colour = colour;
    colour.a = alpha;
    colour
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_theme::FluentTheme;

    fn spec() -> CarouselSpec {
        resolve(
            &FluentTheme::web_light(),
            CarouselNavAppearance::Neutral,
            CarouselLayout::Inline,
        )
    }

    #[test]
    fn steps_keep_a_constant_footprint() {
        let s = spec();
        assert_eq!(s.step_footprint(), px(24.));
        assert_eq!(s.step_width(false), px(8.));
        assert_eq!(s.step_width(true), px(16.));
        // 8 + 8 + 8 and 4 + 16 + 4 both land on 24, which is why the row is stable.
        assert_eq!(s.step + s.step_padding * 2.0, px(24.));
        assert_eq!(
            s.step_selected_width + s.step_selected_padding * 2.0,
            px(24.)
        );
    }

    #[test]
    fn an_unselected_step_is_the_text_colour_at_sixty_percent() {
        let s = spec();
        let rest = s.step_colour(false, false, false);
        assert!((rest.a - 0.6).abs() < 1e-6);
        assert!((s.step_colour(false, true, false).a - 0.75).abs() < 1e-6);
        assert!((s.step_colour(false, true, true).a - 1.0).abs() < 1e-6);
        // Hue and lightness come from the text colour, not from a separate token.
        assert_eq!(rest.h, s.rest.h);
        assert_eq!(rest.l, s.rest.l);
    }

    #[test]
    fn a_selected_step_paints_at_full_opacity() {
        let s = spec();
        assert_eq!(s.step_colour(true, false, false).a, 1.0);
        assert_eq!(s.step_colour(true, true, true).a, 1.0);
    }

    #[test]
    fn a_brand_selected_step_uses_the_compound_brand_colour() {
        let t = FluentTheme::web_light();
        let brand = resolve(&t, CarouselNavAppearance::Brand, CarouselLayout::Inline);
        assert_eq!(brand.selected, t.tokens().color.compound_brand_background);
        assert_ne!(brand.selected, brand.rest);
    }

    #[test]
    fn a_slide_with_peek_reserves_the_gap() {
        let s = spec();
        let full = s.slide_width(px(600.), px(0.));
        assert_eq!(full, px(600.));
        let peeked = s.slide_width(px(600.), px(120.));
        assert_eq!(peeked, px(460.)); // 600 - 120 - 20
        assert_eq!(s.slide_offset(0, peeked, px(120.)), px(0.));
        assert_eq!(s.slide_offset(1, peeked, px(120.)), px(-480.));
        assert_eq!(s.slide_offset(2, full, px(0.)), px(-1200.));
    }

    #[test]
    fn an_unmeasured_viewport_gives_no_slide() {
        let s = spec();
        assert_eq!(s.slide_width(px(0.), px(0.)), px(0.));
        assert_eq!(s.slide_width(px(10.), px(20.)), px(0.));
    }

    #[test]
    fn the_selected_thumbnail_is_larger_than_the_rest() {
        let s = spec();
        assert_eq!(s.thumbnail_size(false), px(40.));
        assert_eq!(s.thumbnail_size(true), px(48.));
        // 4px on each side means neighbours sit 8px apart.
        assert_eq!(f32::from(s.thumbnail_margin) * 2.0, 8.0);
    }

    #[test]
    fn the_overlay_layout_insets_the_row_the_same_way() {
        let t = FluentTheme::web_light();
        let inline = resolve(&t, CarouselNavAppearance::Neutral, CarouselLayout::Inline);
        let overlay = resolve(&t, CarouselNavAppearance::Neutral, CarouselLayout::Overlay);
        assert_eq!(inline.nav_gap, px(12.));
        assert_eq!(overlay.nav_overlay_inset, px(12.));
    }

    #[test]
    fn the_row_travels_from_one_offset_to_the_next() {
        let s = spec();
        let width = px(400.);
        assert_eq!(s.slide_offset_between(0, 1, width, px(0.), 0.0), px(0.));
        assert_eq!(s.slide_offset_between(0, 1, width, px(0.), 1.0), px(-400.));
        assert_eq!(s.slide_offset_between(0, 1, width, px(0.), 0.5), px(-200.));
        // Clamped, so a late frame cannot overshoot the destination.
        assert_eq!(s.slide_offset_between(0, 1, width, px(0.), 2.0), px(-400.));
        assert_eq!(s.slide_offset_between(0, 1, width, px(0.), -1.0), px(0.));
    }

    #[test]
    fn a_slide_backwards_travels_the_other_way() {
        let s = spec();
        let width = px(400.);
        assert_eq!(s.slide_offset_between(2, 0, width, px(0.), 0.0), px(-800.));
        assert_eq!(s.slide_offset_between(2, 0, width, px(0.), 0.5), px(-400.));
        assert_eq!(s.slide_offset_between(2, 0, width, px(0.), 1.0), px(0.));
    }

    #[test]
    fn a_peek_layout_keeps_the_gap_inside_the_travel() {
        let s = spec();
        let width = s.slide_width(px(600.), px(120.));
        // One step is the slide plus its gap, so the peeked slide lands flush.
        assert_eq!(
            s.slide_offset_between(0, 1, width, px(120.), 1.0),
            px(-480.)
        );
        assert_eq!(
            s.slide_offset_between(0, 1, width, px(120.), 0.5),
            px(-240.)
        );
    }

    #[test]
    fn the_slide_matches_embla_defaults_and_lands_exactly() {
        let sample = |ms| embla_slide_progress(Duration::from_millis(ms));
        // Reference positions from Embla 8.6's unnormalized trajectory, with
        // tolerance for the negligible normalization applied to the final step.
        for (ms, expected) in [
            (25, 0.04968),
            (50, 0.12796),
            (100, 0.31741),
            (150, 0.49378),
            (300, 0.82048),
            (500, 0.95957),
            (800, 0.99587),
        ] {
            assert!(
                (sample(ms) - expected).abs() < 0.00025,
                "at {ms}ms: {}",
                sample(ms)
            );
        }
        assert!(sample(50) - sample(25) > sample(25));
        assert!(sample(500) - sample(450) < sample(150) - sample(100));
        assert!(sample(900) < 1.0);
        assert_eq!(sample(0), 0.0);
        assert_eq!(embla_slide_progress(DURATION_SLIDE), 1.0);
        assert_eq!(sample(1500), 1.0);
        for ms in 1..=1200 {
            assert!(sample(ms) >= sample(ms - 1), "overshot at {ms}ms");
        }
    }
}
