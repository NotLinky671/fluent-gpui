//! Fluent palette and per-window theme context.

use nsh_core::prelude::*;

pub use nsh_core::platform::Appearance;

/// Adaptive Fluent colors, including system contrast colors when enabled.
#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: AdaptiveColor,
    pub surface: AdaptiveColor,
    pub ink: AdaptiveColor,
    pub muted: AdaptiveColor,
    pub border: AdaptiveColor,
    pub section_border: AdaptiveColor,
    pub focus: AdaptiveColor,
    pub action: AdaptiveColor,
    pub action_text: AdaptiveColor,
    pub action_hover: AdaptiveColor,
    pub hover: AdaptiveColor,
    pub disabled_surface: AdaptiveColor,
    pub disabled_text: AdaptiveColor,
    pub high_contrast: bool,
}

/// A translucent black: WinUI's light-theme control strokes are black at 6%
/// (`ControlStrokeColorDefault`), 16% (`…Secondary`) and 40% under an accent.
const fn shade(alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: alpha,
    }
}

/// A translucent white: WinUI's dark-theme control strokes
/// (`#12FFFFFF` and `#18FFFFFF`).
const fn veil(alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 1.0,
        a: alpha,
    }
}

/// A translucent grey: WinUI's dark-theme layer is 30% of `#3A3A3A`
/// (`LayerFillColorDefault`).
const fn grey(level: f32, alpha: f32) -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: level,
        a: alpha,
    }
}

/// One stroke for each appearance.
const fn edge(light: Hsla, dark: Hsla) -> AdaptiveColor {
    AdaptiveColor { light, dark }
}

impl Palette {
    pub(crate) const CARD_EDGE: AdaptiveColor = edge(shade(15.0 / 255.0), shade(25.0 / 255.0));
    /// The soft end of the elevation stroke, `ControlStrokeColorDefault` (5.9 %
    /// black, 7.1 % white) composited on the page base.
    ///
    /// WinUI sets `BackgroundSizing="InnerBorderEdge"`, so the button's fill
    /// stops at the inner edge and the stroke blends with the *page*: 5.9 % over
    /// `#F3F3F3` renders 229. NSH paints the border over the filled background,
    /// where the same alpha would render 226 over white — the measured official
    /// pixel is 229 on both themes' page base, so the composite is stored here
    /// instead of the raw alpha.
    pub(crate) const CONTROL_EDGE: AdaptiveColor = AdaptiveColor::rgb(0xdedede, 0x303030);
    /// The strong end, `ControlStrokeColorSecondary` (16.1 % black, 9.4 %
    /// white), composited on the page base: 204 in light, 53 in dark.
    pub(crate) const CONTROL_EDGE_STRONG: AdaptiveColor = AdaptiveColor::rgb(0xb6b6b6, 0x353535);
    pub(crate) const ACCENT_EDGE: AdaptiveColor = edge(veil(20.0 / 255.0), veil(20.0 / 255.0));
    pub(crate) const ACCENT_EDGE_STRONG: AdaptiveColor =
        edge(shade(102.0 / 255.0), shade(35.0 / 255.0));

    /// WinUI's translucent content layer with an opaque high-contrast fallback.
    pub const fn content_layer(self) -> AdaptiveColor {
        if self.high_contrast {
            self.canvas
        } else {
            edge(veil(128.0 / 255.0), grey(58.0 / 255.0, 76.0 / 255.0))
        }
    }

    /// `ContentDialogBorderBrush`: in light the dialog leans on the elevation
    /// stroke (16% black), in dark on the card stroke (10% white), and in high
    /// contrast on the text colour, which is what WinUI's three dictionaries do.
    pub const fn overlay_edge(self) -> AdaptiveColor {
        if self.high_contrast {
            self.ink
        } else {
            edge(shade(41.0 / 255.0), shade(25.0 / 255.0))
        }
    }

    /// The default Fluent light and dark palette.
    pub const STANDARD: Self = Self {
        // `SolidBackgroundFillColorBase`, the window's own surface.
        canvas: AdaptiveColor::rgb(0xf3f3f3, 0x202020),
        surface: AdaptiveColor::rgb(0xffffff, 0x292929),
        // `TextFillColorPrimary`: black at 89% in light, white in dark.
        ink: edge(shade(228.0 / 255.0), veil(1.0)),
        // `TextFillColorSecondary`: black at 62% in light, white at 77% in dark.
        muted: edge(shade(158.0 / 255.0), veil(197.0 / 255.0)),
        border: AdaptiveColor::rgb(0xd1d1d1, 0x666666),
        // `CardStrokeColorDefault`, the hairline every Fluent surface carries.
        section_border: Self::CARD_EDGE,
        focus: AdaptiveColor::rgb(0x0f6cbd, 0x77b7f7),
        action: AdaptiveColor::rgb(0x0f6cbd, 0x115ea3),
        action_text: AdaptiveColor::rgb(0xffffff, 0xffffff),
        action_hover: AdaptiveColor::rgb(0x115ea3, 0x0f6cbd),
        hover: AdaptiveColor::rgb(0xf5f5f5, 0x383838),
        disabled_surface: AdaptiveColor::rgb(0xf0f0f0, 0x333333),
        disabled_text: AdaptiveColor::rgb(0x616161, 0x999999),
        high_contrast: false,
    };

    fn contrast(surface: u32, ink: u32, highlight: u32, highlight_text: u32, gray: u32) -> Self {
        let fixed = |value| AdaptiveColor::rgb(value, value);
        let (surface, ink, highlight, highlight_text, gray) = (
            fixed(surface),
            fixed(ink),
            fixed(highlight),
            fixed(highlight_text),
            fixed(gray),
        );
        Self {
            canvas: surface,
            surface,
            ink,
            muted: ink,
            border: ink,
            section_border: ink,
            focus: highlight,
            action: highlight,
            action_text: highlight_text,
            action_hover: highlight,
            hover: surface,
            disabled_surface: surface,
            disabled_text: gray,
            high_contrast: true,
        }
    }

    /// Focus classes for lists whose items are styled by NSH.
    pub fn option_focus_classes(self) -> String {
        let (background, foreground) = if self.high_contrast {
            (self.action, self.action_text)
        } else {
            (AdaptiveColor::rgb(0xebf3fc, 0x283e54), self.ink)
        };
        format!(
            "focus:bg-[{}] focus:text-[{}] dark:focus:bg-[{}] dark:focus:text-[{}]",
            background.light.to_hex(),
            foreground.light.to_hex(),
            background.dark.to_hex(),
            foreground.dark.to_hex(),
        )
    }

    pub(crate) fn scrim(self) -> Hsla {
        if self.high_contrast {
            self.canvas.light
        } else {
            hsla(0.0, 0.0, 0.0, 0.4)
        }
    }
}

/// The UI family WinUI draws with: `XamlAutoFontFamily`, which resolves to
/// `Segoe UI Variable Text` on Windows 11 and `Segoe UI` on Windows 10. Both
/// share metrics (a 14 DIP `Standard button` measures 149 device pixels at
/// 150 % for either), and NSH takes one family name, so this uses the one every
/// supported Windows ships. Without it the platform picks the system locale's
/// UI font — `Microsoft YaHei UI` on a Chinese install, 9 % wider per label.
///
/// Other platforms get `None`: WinUI defines no font for them, and NSH's own
/// choice is the platform UI font (SF Pro on macOS). Naming Segoe UI there would
/// only log "font family is not available" on every window and land on the same
/// font.
#[cfg(windows)]
pub const UI_FONT: Option<&str> = Some("Segoe UI");

/// The UI family WinUI draws with; see the Windows definition.
#[cfg(not(windows))]
pub const UI_FONT: Option<&str> = None;

/// Theme and accessibility preferences shared by Fluent controls in a window.
#[derive(Clone, Copy)]
pub struct FluentTheme {
    pub(crate) palette: Palette,
    force_reduce_motion: bool,
}

impl FluentTheme {
    /// Read the current system contrast palette. Controls also respect system motion preferences.
    pub fn system() -> Self {
        Self {
            palette: system_contrast().unwrap_or(Palette::STANDARD),
            force_reduce_motion: false,
        }
    }

    /// Use a fixed high-contrast palette for previews without changing system settings.
    pub fn with_high_contrast_preview(mut self) -> Self {
        self.palette = Palette::contrast(0x000000, 0xffffff, 0xffff00, 0x000000, 0xc0c0c0);
        self
    }

    /// Reduce animations independently of the system preference.
    pub fn with_reduced_motion(mut self) -> Self {
        self.force_reduce_motion = true;
        self
    }

    /// The theme supplied by the nearest Fluent window or the system default.
    pub fn current() -> Self {
        use_context().unwrap_or_else(Self::system)
    }

    /// Colors used by controls and available for styling application content.
    pub fn palette(self) -> Palette {
        self.palette
    }

    /// The requested appearance after applying the system contrast preference.
    pub fn effective_appearance(self, requested: Appearance) -> Appearance {
        if !self.palette.high_contrast {
            requested
        } else if self.palette.canvas.light.luminance() < 0.5 {
            Appearance::Dark
        } else {
            Appearance::Light
        }
    }

    /// Bind the application's native color scheme to the requested appearance.
    /// Call once per app in its root scope. A system contrast palette takes priority.
    pub fn bind_appearance(self, appearance: impl Into<Prop<Appearance>>) {
        let appearance = appearance.into();
        effect(move || set_color_scheme(self.effective_appearance(appearance.get())));
    }

    pub(crate) fn reduced_motion(self) -> bool {
        self.force_reduce_motion || reduce_motion()
    }
}

#[cfg(windows)]
fn system_contrast() -> Option<Palette> {
    use windows::Win32::{
        Graphics::Gdi::{
            COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW, COLOR_WINDOWTEXT,
            GetSysColor,
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            WindowsAndMessaging::{SPI_GETHIGHCONTRAST, SystemParametersInfoW},
        },
    };

    let mut settings = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: settings is writable and cbSize matches the supplied structure.
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            settings.cbSize,
            Some((&raw mut settings).cast()),
            Default::default(),
        )
    }
    .ok()?;
    if settings.dwFlags.0 & HCF_HIGHCONTRASTON.0 == 0 {
        return None;
    }

    // SAFETY: GetSysColor takes a system color index and returns a COLORREF.
    let color = |index| colorref_to_rgb(unsafe { GetSysColor(index) });
    Some(Palette::contrast(
        color(COLOR_WINDOW),
        color(COLOR_WINDOWTEXT),
        color(COLOR_HIGHLIGHT),
        color(COLOR_HIGHLIGHTTEXT),
        color(COLOR_GRAYTEXT),
    ))
}

#[cfg(windows)]
fn colorref_to_rgb(value: u32) -> u32 {
    value.swap_bytes() >> 8
}

#[cfg(not(windows))]
fn system_contrast() -> Option<Palette> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_surface_matches_the_winui_base() {
        assert_eq!(Palette::STANDARD.canvas.light.to_hex(), "#F3F3F3");
        assert_eq!(Palette::STANDARD.canvas.dark.to_hex(), "#202020");
    }

    #[test]
    fn every_surface_carries_the_card_stroke() {
        let palette = Palette::STANDARD;
        assert!((palette.section_border.light.a - 15.0 / 255.0).abs() < 1e-6);
        assert!((palette.section_border.dark.a - 25.0 / 255.0).abs() < 1e-6);
        assert_eq!(
            palette.section_border.light.to_hex(),
            Palette::CARD_EDGE.light.to_hex()
        );
        assert_eq!(
            palette.section_border.dark.to_hex(),
            Palette::CARD_EDGE.dark.to_hex()
        );
    }

    #[test]
    fn primary_text_is_black_at_eighty_nine_percent() {
        let ink = Palette::STANDARD.ink;
        assert!((ink.light.a - 228.0 / 255.0).abs() < 1e-6);
        assert_eq!(ink.dark.to_hex(), "#FFFFFF");
    }

    #[test]
    fn secondary_text_matches_the_winui_fill() {
        let muted = Palette::STANDARD.muted;
        assert!((muted.light.a - 158.0 / 255.0).abs() < 1e-6);
        assert!((muted.dark.a - 197.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn the_elevation_edges_render_the_winui_pixels() {
        // WinUI's 5.9 % top and 16.1 % bottom strokes composite against the page
        // base because its fill stops at the inner border edge. NSH paints the
        // border over the fill, so the palette stores the composite; the light
        // values are matched by ink weight rather than pixel value, since a
        // 1.5 device pixel stroke covers one full row and one half-covered one.
        assert_eq!(Palette::CONTROL_EDGE.light.to_hex(), "#DEDEDE");
        assert_eq!(Palette::CONTROL_EDGE_STRONG.light.to_hex(), "#B6B6B6");
        assert_eq!(Palette::CONTROL_EDGE.dark.to_hex(), "#303030");
        assert_eq!(Palette::CONTROL_EDGE_STRONG.dark.to_hex(), "#353535");
    }

    #[test]
    fn the_ui_font_follows_the_platform() {
        // WinUI's family on Windows; every other platform keeps its own UI font.
        #[cfg(windows)]
        assert_eq!(super::UI_FONT, Some("Segoe UI"));
        #[cfg(not(windows))]
        assert_eq!(super::UI_FONT, None);
    }
}
