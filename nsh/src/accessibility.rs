use nsh_core::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub canvas: u32,
    pub surface: u32,
    pub ink: u32,
    pub muted: u32,
    pub border: u32,
    pub section_border: u32,
    pub focus: u32,
    pub action: u32,
    pub action_text: u32,
    pub action_hover: u32,
    pub hover: u32,
    pub disabled_surface: u32,
    pub disabled_text: u32,
    pub high_contrast: bool,
}

impl Palette {
    const LIGHT: Self = Self {
        canvas: 0xf5f5f5,
        surface: 0xffffff,
        ink: 0x242424,
        muted: 0x616161,
        border: 0xd1d1d1,
        section_border: 0xe0e0e0,
        focus: 0x0f6cbd,
        action: 0x0f6cbd,
        action_text: 0xffffff,
        action_hover: 0x115ea3,
        hover: 0xf5f5f5,
        disabled_surface: 0xf0f0f0,
        disabled_text: 0x616161,
        high_contrast: false,
    };

    fn contrast(surface: u32, ink: u32, highlight: u32, highlight_text: u32, gray: u32) -> Self {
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

    pub fn scrim(self) -> Hsla {
        if self.high_contrast {
            rgb(self.canvas).to_hsla()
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
                system_contrast().unwrap_or(Palette::LIGHT)
            },
            force_reduce_motion: args.into_iter().any(|arg| arg == "--reduced-motion"),
        }
    }

    pub fn current() -> Self {
        use_context().unwrap_or_else(|| Self {
            palette: system_contrast().unwrap_or(Palette::LIGHT),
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
