use nsh_core::{desktop::Backdrop, prelude::*};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum WindowBackdrop {
    System,
    #[cfg(windows)]
    MicaAlt,
    #[cfg(windows)]
    Acrylic,
    Solid,
}

impl WindowBackdrop {
    pub const OPTIONS: &'static [Self] = &[
        Self::System,
        #[cfg(windows)]
        Self::MicaAlt,
        #[cfg(windows)]
        Self::Acrylic,
        Self::Solid,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::System if cfg!(windows) => "Mica",
            Self::System => "System material",
            #[cfg(windows)]
            Self::MicaAlt => "Mica Alt",
            #[cfg(windows)]
            Self::Acrylic => "Acrylic",
            Self::Solid => "Solid",
        }
    }

    fn native(self) -> Backdrop {
        match self {
            Self::System => Backdrop::Window,
            #[cfg(windows)]
            Self::MicaAlt => Backdrop::Sidebar,
            #[cfg(windows)]
            Self::Acrylic => Backdrop::Popover,
            Self::Solid => Backdrop::None,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct BackdropSettings {
    pub choice: Signal<WindowBackdrop>,
    pub reduce_transparency: Signal<bool>,
    pub supported: bool,
}

impl BackdropSettings {
    pub fn available(self) -> bool {
        self.supported && !self.reduce_transparency.get()
    }

    pub fn effective(self) -> Backdrop {
        if self.available() {
            self.choice.get().native()
        } else {
            Backdrop::None
        }
    }

    pub fn displayed(self) -> WindowBackdrop {
        if self.available() {
            self.choice.get()
        } else {
            WindowBackdrop::Solid
        }
    }
}

#[cfg(windows)]
pub(super) fn supports_backdrop() -> bool {
    use windows::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::System::SystemInformation::OSVERSIONINFOW,
    };

    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: version is writable and declares the size of its structure.
    let status = unsafe { RtlGetVersion(&mut version) };
    status.is_ok() && version.dwBuildNumber >= 22621
}

#[cfg(not(windows))]
pub(super) fn supports_backdrop() -> bool {
    cfg!(target_os = "macos")
}
