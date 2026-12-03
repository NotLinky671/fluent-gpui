//! Shared in-app acrylic for transient Fluent surfaces.

use nsh_core::{
    color::rgba,
    element::{ImageSrc, StyleRefinement},
    prelude::*,
};
use std::sync::LazyLock;

const ACRYLIC_BLUR_RADIUS: f32 = 30.0;

// The light tint approximates WinUI's luminosity blend on a light page.
// Platforms without backdrop color filters use a translucent tint in dark mode.
const ACRYLIC_TINT: AdaptiveColor = AdaptiveColor {
    light: rgba(0xfcfcfcd9).to_hsla(),
    dark: rgba(0x2c2c2cb3).to_hsla(),
};
pub(crate) const ACRYLIC_FALLBACK: AdaptiveColor = AdaptiveColor::rgb(0xf9f9f9, 0x2c2c2c);

pub(crate) fn acrylic_style(style: StyleRefinement) -> StyleRefinement {
    let style = style.backdrop_blur(px(ACRYLIC_BLUR_RADIUS));
    // Direct2D samples the app surface before DWM adds the
    // window material. Restore coverage on the translucent
    // content layer so sharp text cannot show through the blur.
    #[cfg(windows)]
    {
        let style = style.backdrop_opacity(4.0);
        if dark() {
            // Reduce luminance contrast while retaining the hue of
            // the blurred page. The combined matrix keeps about
            // 5% of luminance contrast and 26% of chroma.
            return style
                .backdrop_brightness(0.075)
                .backdrop_contrast(0.7)
                .backdrop_saturate(5.0);
        }
        // Keep the light luminosity tint while letting blurred
        // colors contribute roughly as much as in dark mode.
        style.backdrop_saturate(1.65).bg(ACRYLIC_TINT)
    }
    #[cfg(not(windows))]
    style.bg(ACRYLIC_TINT)
}

pub(crate) fn acrylic_texture() -> ImageSrc {
    // WinUI blends a noise texture at 2% over its tinted blur. Share one
    // stationary RGBA texture across panes and render it below the rows.
    static GRAIN: LazyLock<ImageSrc> = LazyLock::new(|| {
        const WIDTH: u32 = 512;
        const HEIGHT: u32 = 1024;
        const OPACITY: u8 = 5;
        let mut seed = 0x6d2b_79f5_u32;
        let pixels: Vec<_> = (0..WIDTH * HEIGHT)
            .flat_map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let [low, high, ..] = seed.to_le_bytes();
                let luminance = low.midpoint(high).saturating_add(40);
                [luminance, luminance, luminance, OPACITY]
            })
            .collect();
        ImageSrc::rgba(WIDTH, HEIGHT, pixels)
    });

    GRAIN.clone()
}

#[cfg(windows)]
pub(crate) fn transparency_enabled() -> bool {
    use windows::UI::ViewManagement::UISettings;

    UISettings::new()
        .and_then(|settings| settings.AdvancedEffectsEnabled())
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
pub(crate) fn transparency_enabled() -> bool {
    use nsh_platform_macos::objc2_app_kit::NSWorkspace;

    !NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn transparency_enabled() -> bool {
    false
}
