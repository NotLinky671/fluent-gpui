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
    /// The layer WinUI paints behind a navigation view's content
    /// (`LayerFillColorDefault`): translucent white in light, translucent
    /// grey in dark, so the window backdrop shows through.
    pub content_layer: AdaptiveColor,
    /// The hairline around that content (`CardStrokeColorDefault`).
    pub card_edge: AdaptiveColor,
    pub focus: AdaptiveColor,
    pub action: AdaptiveColor,
    pub action_text: AdaptiveColor,
    pub action_hover: AdaptiveColor,
    /// The soft end of the control elevation border: WinUI's
    /// `ControlStrokeColorDefault`, drawn on the sides and the far edge.
    pub control_edge: AdaptiveColor,
    /// The strong end of the control elevation border:
    /// `ControlStrokeColorSecondary`, drawn on the edge the border starts from.
    pub control_edge_strong: AdaptiveColor,
    /// The soft end of an accent control's border (`ControlStrokeColorOnAccentDefault`).
    pub accent_edge: AdaptiveColor,
    /// The strong end of an accent control's border
    /// (`ControlStrokeColorOnAccentSecondary`), drawn along the bottom.
    pub accent_edge_strong: AdaptiveColor,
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
    /// The default Fluent light and dark palette.
    pub const STANDARD: Self = Self {
        canvas: AdaptiveColor::rgb(0xf5f5f5, 0x1f1f1f),
        surface: AdaptiveColor::rgb(0xffffff, 0x292929),
        ink: AdaptiveColor::rgb(0x242424, 0xffffff),
        muted: AdaptiveColor::rgb(0x616161, 0xc7c7c7),
        border: AdaptiveColor::rgb(0xd1d1d1, 0x666666),
        section_border: AdaptiveColor::rgb(0xe0e0e0, 0x424242),
        content_layer: edge(veil(128.0 / 255.0), grey(58.0 / 255.0, 76.0 / 255.0)),
        card_edge: edge(shade(15.0 / 255.0), shade(25.0 / 255.0)),
        focus: AdaptiveColor::rgb(0x0f6cbd, 0x77b7f7),
        action: AdaptiveColor::rgb(0x0f6cbd, 0x115ea3),
        action_text: AdaptiveColor::rgb(0xffffff, 0xffffff),
        action_hover: AdaptiveColor::rgb(0x115ea3, 0x0f6cbd),
        control_edge: edge(shade(15.0 / 255.0), veil(18.0 / 255.0)),
        control_edge_strong: edge(shade(41.0 / 255.0), veil(24.0 / 255.0)),
        accent_edge: edge(veil(20.0 / 255.0), veil(20.0 / 255.0)),
        accent_edge_strong: edge(shade(102.0 / 255.0), shade(35.0 / 255.0)),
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
            content_layer: surface,
            card_edge: ink,
            focus: highlight,
            action: highlight,
            action_text: highlight_text,
            action_hover: highlight,
            control_edge: ink,
            control_edge_strong: ink,
            accent_edge: ink,
            accent_edge_strong: ink,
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
