//! Fluent palette and per-window theme context.

use nsh_core::{BoxShadow, element::StyleRefinement, prelude::*};

pub use nsh_core::platform::Appearance;

/// Adaptive Fluent colors, including system contrast colors when enabled.
#[derive(Clone, Copy)]
pub struct Palette {
    pub canvas: AdaptiveColor,
    pub surface: AdaptiveColor,
    pub ink: AdaptiveColor,
    /// `TextFillColorSecondary`: the quieter text a secondary line or a pressed
    /// label uses.
    pub muted: AdaptiveColor,
    /// `TextFillColorTertiary`, quieter still. WinUI uses it for the chevron of
    /// a drop-down button under the pointer.
    pub ink_tertiary: AdaptiveColor,
    pub border: AdaptiveColor,
    pub section_border: AdaptiveColor,
    pub focus: AdaptiveColor,
    pub action: AdaptiveColor,
    pub action_text: AdaptiveColor,
    pub action_hover: AdaptiveColor,
    /// `AccentTextFillColorPrimary` / `…Secondary` / `…Tertiary`: the text of a
    /// hyperlink. The light theme rests on the official `Dark2` step
    /// (`#003E92`), a deep blue rather than the accent button's fill blue; the
    /// dark theme rests on `#93E1F4`. The pointer deepens the light text to
    /// `#001464` and raises the fill (the dark text stays put); a press settles
    /// on `#0063BE` in light and `#4CC3FF` in dark. WinUI walks `Dark2` →
    /// `Dark3` → `Dark1`; see the deviations in `docs/controls/hyperlink-button.md`.
    pub link: AdaptiveColor,
    pub link_hover: AdaptiveColor,
    pub link_pressed: AdaptiveColor,
    /// A disabled hyperlink: WinUI's AccentTextFillColorDisabled, which is a
    /// neutral at 36 % rather than the accent or the label grey.
    pub link_disabled: AdaptiveColor,
    pub hover: AdaptiveColor,
    /// WinUI's button fills: `ControlFillColorDefault`, `…Secondary` under the
    /// pointer, `…Tertiary` while pressed and `…Disabled`. Each one is
    /// translucent, so the page shows through the way it does in WinUI.
    pub control_fill: AdaptiveColor,
    pub control_fill_hover: AdaptiveColor,
    pub control_fill_pressed: AdaptiveColor,
    pub control_fill_disabled: AdaptiveColor,
    /// `SubtleFillColorSecondary` and `…Tertiary`, the fills a subtle button
    /// shows under the pointer and while pressed.
    pub subtle_fill_hover: AdaptiveColor,
    pub subtle_fill_pressed: AdaptiveColor,
    /// `AccentFillColorDefault` with its 90% hover and 80% pressed variants.
    pub accent_fill: AdaptiveColor,
    pub accent_fill_hover: AdaptiveColor,
    pub accent_fill_pressed: AdaptiveColor,
    pub accent_fill_disabled: AdaptiveColor,
    /// `TextOnAccentFillColorPrimary` and its pressed and disabled variants.
    pub on_accent: AdaptiveColor,
    pub on_accent_pressed: AdaptiveColor,
    pub on_accent_disabled: AdaptiveColor,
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

/// A colour from hue, saturation and lightness, so a WinUI token can keep one
/// hue at another alpha: the accent fills are the accent at 90% and 80%.
const fn hue(h: f32, s: f32, l: f32, a: f32) -> Hsla {
    Hsla { h, s, l, a }
}

/// `SystemAccentColorDark1` of the default Windows blue, which is what WinUI
/// paints an accent button with in light (#0067C0).
const ACCENT_FILL: Hsla = hue(0.577_255, 1.0, 0.376_471, 1.0);

/// `SystemAccentColorLight2`, the dark-theme accent fill (#4CC2FF).
const ACCENT_FILL_DARK: Hsla = hue(0.556_796, 1.0, 0.649_020, 1.0);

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

// WinUI's Composition ThemeShadow recipe uses half the Z translation as
// elevation. Keep its two layers in paint order (the first is on top).
fn theme_shadow_layers(translation_z: f32, dark: bool) -> Vec<BoxShadow> {
    let elevation = (translation_z / 2.0).min(64.0);
    if elevation < 2.0 {
        return Vec::new();
    }
    let directional_opacity = if elevation > 16.0 {
        if dark { 0.37 } else { 0.19 }
    } else if dark {
        0.26
    } else {
        (elevation / 100.0 + 0.06).min(0.14)
    };
    // At flyout depth, NSH's CSS blur falls off more slowly than the
    // WinUI composition shadow. Match the measured edge profile.
    let flyout = elevation == 16.0;
    let mut layers = vec![BoxShadow {
        offset_y: px(if flyout { 9.0 } else { elevation * 0.5 }),
        blur: px(if flyout { 12.0 } else { elevation }),
        spread: px(if flyout { -2.0 } else { 0.0 }),
        color: shade(directional_opacity).into(),
        ..Default::default()
    }];
    if elevation > 16.0 {
        layers.push(BoxShadow {
            offset_y: px(2.0),
            blur: px(elevation / 3.0),
            color: shade(if dark { 0.37 } else { 0.15 }).into(),
            ..Default::default()
        });
    }
    layers
}

impl Palette {
    /// Apply the Fluent theme shadow for a Z translation in DIP. The same
    /// geometry is used in both themes, with theme-specific black opacity.
    /// High-contrast palettes suppress the shadow.
    pub fn theme_shadow(self, style: StyleRefinement, translation_z: f32) -> StyleRefinement {
        if self.high_contrast || !translation_z.is_finite() || translation_z < 4.0 {
            return style.shadow_none();
        }
        style
            .shadow(theme_shadow_layers(translation_z, false))
            .dark(|style| style.shadow(theme_shadow_layers(translation_z, true)))
    }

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

    /// WinUI's SurfaceStrokeColorFlyout, distinct from the card stroke.
    pub(crate) const fn flyout_edge(self) -> AdaptiveColor {
        if self.high_contrast {
            self.ink
        } else {
            edge(shade(15.0 / 255.0), shade(51.0 / 255.0))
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
        // `TextFillColorTertiary`: black at 45% in light, white at 53% in dark.
        ink_tertiary: edge(shade(114.0 / 255.0), veil(135.0 / 255.0)),
        border: AdaptiveColor::rgb(0xd1d1d1, 0x666666),
        // `CardStrokeColorDefault`, the hairline every Fluent surface carries.
        section_border: Self::CARD_EDGE,
        focus: AdaptiveColor::rgb(0x0f6cbd, 0x77b7f7),
        action: AdaptiveColor::rgb(0x0f6cbd, 0x115ea3),
        action_text: AdaptiveColor::rgb(0xffffff, 0xffffff),
        action_hover: AdaptiveColor::rgb(0x115ea3, 0x0f6cbd),
        // The accent button's own blue (`SystemAccentColorDark1` of the default
        // The official resting step (`SystemAccentColorDark2`), so a light link
        // reads as deep blue text rather than the accent button's fill blue. The
        // pointer deepens the text to `#001464` and raises the fill; a press
        // settles on a mid step. Dark rests on a pale cyan, keeps it under the
        // pointer, and darkens on press.
        link: AdaptiveColor::rgb(0x003e92, 0x93e1f4),
        link_hover: AdaptiveColor::rgb(0x001464, 0x93e1f4),
        link_pressed: AdaptiveColor::rgb(0x0063be, 0x4cc3ff),
        link_disabled: edge(shade(92.0 / 255.0), veil(93.0 / 255.0)),
        hover: AdaptiveColor::rgb(0xf5f5f5, 0x383838),
        // `ControlFillColorDefault` / `…Secondary` / `…Tertiary` / `…Disabled`:
        // translucent, so the page behind the button shows through as in WinUI.
        control_fill: edge(veil(179.0 / 255.0), veil(15.0 / 255.0)),
        control_fill_hover: edge(grey(249.0 / 255.0, 128.0 / 255.0), veil(21.0 / 255.0)),
        control_fill_pressed: edge(grey(249.0 / 255.0, 77.0 / 255.0), veil(8.0 / 255.0)),
        control_fill_disabled: edge(grey(249.0 / 255.0, 77.0 / 255.0), veil(11.0 / 255.0)),
        // `SubtleFillColorSecondary` / `…Tertiary`.
        subtle_fill_hover: edge(shade(9.0 / 255.0), veil(15.0 / 255.0)),
        subtle_fill_pressed: edge(shade(6.0 / 255.0), veil(10.0 / 255.0)),
        // `AccentFillColorDefault`: hover and pressed only drop the alpha, so
        // the button reads lighter over a light page, exactly as in WinUI.
        accent_fill: edge(ACCENT_FILL, ACCENT_FILL_DARK),
        accent_fill_hover: edge(
            Hsla {
                a: 0.9,
                ..ACCENT_FILL
            },
            Hsla {
                a: 0.9,
                ..ACCENT_FILL_DARK
            },
        ),
        accent_fill_pressed: edge(
            Hsla {
                a: 0.8,
                ..ACCENT_FILL
            },
            Hsla {
                a: 0.8,
                ..ACCENT_FILL_DARK
            },
        ),
        accent_fill_disabled: edge(shade(55.0 / 255.0), veil(40.0 / 255.0)),
        // `TextOnAccentFillColorPrimary` and its pressed and disabled variants.
        on_accent: edge(veil(1.0), shade(1.0)),
        on_accent_pressed: edge(veil(179.0 / 255.0), shade(128.0 / 255.0)),
        on_accent_disabled: edge(veil(1.0), veil(135.0 / 255.0)),
        disabled_surface: AdaptiveColor::rgb(0xf0f0f0, 0x333333),
        disabled_text: AdaptiveColor::rgb(0x616161, 0x999999),
        high_contrast: false,
    };

    fn contrast(
        surface: u32,
        ink: u32,
        highlight: u32,
        highlight_text: u32,
        gray: u32,
        (button_face, button_text): (u32, u32),
    ) -> Self {
        let fixed = |value| AdaptiveColor::rgb(value, value);
        let (surface, ink, highlight, highlight_text, gray, button_face, button_text) = (
            fixed(surface),
            fixed(ink),
            fixed(highlight),
            fixed(highlight_text),
            fixed(gray),
            fixed(button_face),
            fixed(button_text),
        );
        Self {
            canvas: surface,
            surface,
            ink,
            muted: ink,
            ink_tertiary: ink,
            border: ink,
            section_border: ink,
            focus: highlight,
            action: highlight,
            action_text: highlight_text,
            action_hover: highlight,
            // A high-contrast hyperlink is the system accent text, which is the
            // highlight colour; all three states take it, as the resource
            // dictionary's `SystemControlHyperlinkTextBrush` does.
            link: highlight,
            link_hover: highlight,
            link_pressed: highlight,
            link_disabled: gray,
            hover: surface,
            // See WinUI Button_themeresources.xaml, HighContrast dictionary.
            control_fill: button_face,
            control_fill_hover: highlight_text,
            control_fill_pressed: highlight_text,
            control_fill_disabled: button_face,
            subtle_fill_hover: highlight_text,
            subtle_fill_pressed: highlight_text,
            accent_fill: highlight,
            accent_fill_hover: button_text,
            accent_fill_pressed: button_face,
            accent_fill_disabled: button_face,
            on_accent: highlight_text,
            on_accent_pressed: highlight,
            on_accent_disabled: gray,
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
        self.palette = Palette::contrast(
            0x000000,
            0xffffff,
            0xffff00,
            0x000000,
            0xc0c0c0,
            (0x000000, 0xffffff),
        );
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

    /// The application override alone. Native popup presence already checks
    /// the current system preference at each opening and closing.
    pub(crate) fn app_reduced_motion(self) -> bool {
        self.force_reduce_motion
    }

    pub(crate) fn reduced_motion(self) -> bool {
        self.app_reduced_motion() || reduce_motion()
    }
}

#[cfg(windows)]
fn system_contrast() -> Option<Palette> {
    use windows::Win32::{
        Graphics::Gdi::{
            COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
            COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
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
        (color(COLOR_BTNFACE), color(COLOR_BTNTEXT)),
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
    fn theme_shadow_uses_winui_depth_and_theme() {
        assert!(theme_shadow_layers(2.0, false).is_empty());
        let light = theme_shadow_layers(32.0, false);
        let dark = theme_shadow_layers(32.0, true);
        assert_eq!(light.len(), 1);
        assert_eq!(dark.len(), 1);
        assert_eq!(light[0].blur, px(12.0));
        assert_eq!(light[0].offset_y, px(9.0));
        assert_eq!(light[0].spread, px(-2.0));
        assert_eq!(dark[0].blur, light[0].blur);
        assert_eq!(dark[0].offset_y, light[0].offset_y);
        assert_eq!(light[0].color, shade(0.14).into());
        assert_eq!(dark[0].color, shade(0.26).into());

        let dialog = theme_shadow_layers(256.0, false);
        assert_eq!(dialog.len(), 2);
        assert_eq!(dialog[0].blur, px(64.0));
        assert_eq!(dialog[1].offset_y, px(2.0));
        assert_eq!(dialog[1].blur, px(64.0 / 3.0));
    }

    #[test]
    fn flyout_uses_its_own_winui_stroke() {
        let edge = Palette::STANDARD.flyout_edge();
        assert_eq!(edge.light, shade(15.0 / 255.0));
        assert_eq!(edge.dark, shade(51.0 / 255.0));
        let contrast = FluentTheme::system().with_high_contrast_preview().palette();
        assert_eq!(contrast.flyout_edge(), contrast.ink);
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
    fn the_button_fills_are_the_winui_translucent_layers() {
        let palette = Palette::STANDARD;
        // `ControlFillColorDefault` is white at 70 % in light and 6 % in dark;
        // `…Secondary` (hover) is #F9F9F9 at 50 % / white at 8 %, and
        // `…Tertiary` (pressed) #F9F9F9 at 30 % / white at 3 %.
        assert!((palette.control_fill.light.a - 179.0 / 255.0).abs() < 1e-6);
        assert!((palette.control_fill_hover.light.a - 128.0 / 255.0).abs() < 1e-6);
        assert!((palette.control_fill_pressed.light.a - 77.0 / 255.0).abs() < 1e-6);
        assert!((palette.control_fill.dark.a - 15.0 / 255.0).abs() < 1e-6);
        assert!((palette.control_fill_hover.dark.a - 21.0 / 255.0).abs() < 1e-6);
        assert!((palette.control_fill_pressed.dark.a - 8.0 / 255.0).abs() < 1e-6);
        // A subtle button has no fill of its own, only the pointer and pressed
        // layers: `SubtleFillColorSecondary` 3.5 % black / 6 % white.
        assert!((palette.subtle_fill_hover.light.a - 9.0 / 255.0).abs() < 1e-6);
        assert!((palette.subtle_fill_pressed.light.a - 6.0 / 255.0).abs() < 1e-6);
        assert!((palette.subtle_fill_hover.dark.a - 15.0 / 255.0).abs() < 1e-6);
        assert!((palette.subtle_fill_pressed.dark.a - 10.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn the_accent_fill_is_the_default_windows_blue() {
        let palette = Palette::STANDARD;
        // `SystemAccentColorDark1` of #0078D4 in light, `…Light2` in dark.
        assert_eq!(palette.accent_fill.light.to_hex(), "#0067C0");
        assert_eq!(palette.accent_fill.dark.to_hex(), "#4CC2FF");
        // Hover and pressed keep the hue and only drop the alpha, so an accent
        // button reads lighter over a light page instead of darker.
        for (variant, alpha) in [
            (palette.accent_fill_hover, 0.9),
            (palette.accent_fill_pressed, 0.8),
        ] {
            assert!((variant.light.a - alpha).abs() < 1e-6);
            assert!((variant.dark.a - alpha).abs() < 1e-6);
            assert!((variant.light.h - palette.accent_fill.light.h).abs() < 1e-6);
            assert!((variant.light.l - palette.accent_fill.light.l).abs() < 1e-6);
            assert!((variant.dark.h - palette.accent_fill.dark.h).abs() < 1e-6);
        }
        // `TextOnAccentFillColorPrimary`: white in light, black in dark.
        assert_eq!(palette.on_accent.light.to_hex(), "#FFFFFF");
        assert_eq!(palette.on_accent.dark.to_hex(), "#000000");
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
