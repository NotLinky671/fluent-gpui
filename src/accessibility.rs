use nsh_core::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct Palette {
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

impl Palette {
    const STANDARD: Self = Self {
        canvas: AdaptiveColor::rgb(0xf5f5f5, 0x1f1f1f),
        surface: AdaptiveColor::rgb(0xffffff, 0x292929),
        ink: AdaptiveColor::rgb(0x242424, 0xffffff),
        muted: AdaptiveColor::rgb(0x616161, 0xc7c7c7),
        border: AdaptiveColor::rgb(0xd1d1d1, 0x666666),
        section_border: AdaptiveColor::rgb(0xe0e0e0, 0x424242),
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

    pub fn scrim(self) -> Hsla {
        if self.high_contrast {
            self.canvas.light
        } else {
            hsla(0.0, 0.0, 0.0, 0.4)
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Accessibility {
    pub palette: Palette,
    pub force_reduce_motion: bool,
}

impl Accessibility {
    pub fn gallery() -> Self {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        let preview = args.iter().any(|arg| arg == "--high-contrast-preview");
        Self {
            palette: if preview {
                Palette::contrast(0x000000, 0xffffff, 0xffff00, 0x000000, 0xc0c0c0)
            } else {
                system_contrast().unwrap_or(Palette::STANDARD)
            },
            force_reduce_motion: args.into_iter().any(|arg| arg == "--reduced-motion"),
        }
    }

    pub fn current() -> Self {
        use_context().unwrap_or_else(|| Self {
            palette: system_contrast().unwrap_or(Palette::STANDARD),
            force_reduce_motion: false,
        })
    }

    pub fn reduced_motion(self) -> bool {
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
