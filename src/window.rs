//! Native application launch, window creation, title bar, and system backdrop.

use nsh_core::{
    desktop::{Backdrop, TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::{
        View,
        desktop::{Window, title_bar, window as native_window},
    },
    prelude::*,
};

use crate::theme::FluentTheme;

/// Height of the custom Fluent title bar at its default size, in DIP.
pub const TITLE_BAR_HEIGHT: f32 = 48.0;

/// Window materials supported by the platform backend.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowBackdrop {
    System,
    #[cfg(windows)]
    MicaAlt,
    #[cfg(windows)]
    Acrylic,
    Solid,
}

impl WindowBackdrop {
    /// Backdrops offered by the current target platform.
    pub const OPTIONS: &'static [Self] = &[
        Self::System,
        #[cfg(windows)]
        Self::MicaAlt,
        #[cfg(windows)]
        Self::Acrylic,
        Self::Solid,
    ];

    /// Human-readable platform material name.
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

/// Per-window backdrop state and its current system fallback.
#[derive(Clone, Copy)]
pub struct WindowBackdropController {
    choice: Signal<WindowBackdrop>,
    reduce_transparency: Signal<bool>,
    supported: bool,
    high_contrast: bool,
}

/// Reason a window must use a solid background.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SolidBackdropReason {
    HighContrast,
    Unsupported,
    ReduceTransparency,
}

impl WindowBackdropController {
    /// Create a backdrop controller in the same reactive scope as the window.
    pub fn new(theme: FluentTheme, initial: WindowBackdrop) -> Self {
        let controller = Self {
            choice: signal(initial),
            reduce_transparency: signal(initial_reduce_transparency()),
            supported: supports_backdrop(),
            high_contrast: theme.palette().high_contrast,
        };
        #[cfg(target_os = "macos")]
        on_host_event(REDUCE_TRANSPARENCY_CHANGED, move |value| {
            if let Some(reduce) = value.as_bool() {
                controller.reduce_transparency.set(reduce);
            }
        });
        controller
    }

    /// Request a material. The request is retained while a system fallback is active.
    pub fn set(self, backdrop: WindowBackdrop) {
        self.choice.set(backdrop);
    }

    /// Why system materials are currently unavailable, if applicable.
    pub fn solid_reason(self) -> Option<SolidBackdropReason> {
        if self.high_contrast {
            Some(SolidBackdropReason::HighContrast)
        } else if !self.supported {
            Some(SolidBackdropReason::Unsupported)
        } else if self.reduce_transparency.get() {
            Some(SolidBackdropReason::ReduceTransparency)
        } else {
            None
        }
    }

    /// Material currently displayed by the window.
    pub fn effective(self) -> WindowBackdrop {
        if self.solid_reason().is_some() {
            WindowBackdrop::Solid
        } else {
            self.choice.get()
        }
    }
}

/// Optional Fluent chrome and theme for a native window.
#[derive(Default)]
pub struct FluentWindowOptions {
    pub title_bar_height: Option<Points>,
    pub min_size: Option<Size<Points>>,
    pub backdrop: Option<WindowBackdropController>,
}

/// Create a themed native window and install the theme for its content.
/// Supply a title bar height when the content draws [fluent_title_bar].
pub fn fluent_window<E: IntoElement>(
    id: impl Into<String>,
    title: impl Into<String>,
    options: FluentWindowOptions,
    theme: FluentTheme,
    content: impl Fn() -> E + 'static,
) -> Window {
    let FluentWindowOptions {
        title_bar_height,
        min_size,
        backdrop,
    } = options;
    let palette = theme.palette();
    // Win32 chooses a composited host at creation. Reserve it when an eligible
    // window starts solid so that a later material can use the same HWND.
    let reserve_composition = cfg!(windows)
        && backdrop.is_some_and(|controller| {
            controller.solid_reason().is_none() && controller.effective() == WindowBackdrop::Solid
        });
    native_window()
        .id(id)
        .title(title.into())
        .attributes(move || {
            let title_bar = title_bar_height.map(|height| {
                let mut title_bar = TitleBarOptions::default();
                title_bar.style = TitleBarStyle::Hidden;
                title_bar.height = Some(height);
                title_bar
            });
            let mut attributes = WindowAttributes::default();
            attributes.title_bar = title_bar;
            attributes.min_size = min_size.map(Some);
            attributes.backdrop = backdrop.map(|controller| controller.effective().native());
            if reserve_composition {
                attributes.transparent = Some(true);
            }
            attributes
        })
        .content(move || {
            provide_context(theme);
            let root = view().flex_1().min_h(px(0.0));
            // Windows pins WinUI's family; elsewhere NSH keeps the platform UI
            // font, so the family stays unset.
            let root = match crate::theme::UI_FONT {
                Some(font) => root.font_family(font),
                None => root,
            };
            root.style_when(
                move || {
                    backdrop
                        .is_some_and(|controller| controller.effective() == WindowBackdrop::Solid)
                },
                move |style| {
                    style.bg(if palette.high_contrast {
                        palette.canvas
                    } else {
                        palette.surface
                    })
                },
            )
            .child(content())
        })
}

/// A draggable caption row that leaves the platform's window buttons unobstructed.
pub fn fluent_title_bar(height: Points) -> View {
    view()
        .flex_none()
        .h(move || title_bar().top.max(height))
        .pl(move || title_bar().left + px(2.0))
        .pr(move || title_bar().right + px(12.0))
        .gap_2()
        .items_center()
        .flex_row()
        .window_drag(true)
}

#[cfg(windows)]
fn supports_backdrop() -> bool {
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
fn supports_backdrop() -> bool {
    cfg!(target_os = "macos")
}

#[cfg(target_os = "macos")]
pub use nsh_platform_macos::{AppOptions as FluentAppOptions, Root as FluentAppRoot};
#[cfg(windows)]
pub use nsh_platform_windows::{AppOptions as FluentAppOptions, Root as FluentAppRoot};

/// Run a Fluent application using the platform native backend.
#[cfg(windows)]
pub fn run_fluent_app(root: FluentAppRoot, options: FluentAppOptions) -> std::process::ExitCode {
    use nsh_platform_windows as platform;
    platform::run_app(platform::AppSource::Rust(root), options)
}

#[cfg(target_os = "macos")]
const REDUCE_TRANSPARENCY_CHANGED: &str = "fluent-reduce-transparency-changed";

#[cfg(target_os = "macos")]
static REDUCE_TRANSPARENCY: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn initial_reduce_transparency() -> bool {
    #[cfg(target_os = "macos")]
    return REDUCE_TRANSPARENCY.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(target_os = "macos"))]
    false
}

/// Run a Fluent application on AppKit and follow Reduce Transparency for its windows.
#[cfg(target_os = "macos")]
pub fn run_fluent_app(root: FluentAppRoot, options: FluentAppOptions) -> std::process::ExitCode {
    use block2::RcBlock;
    use nsh_platform_macos::{
        self as platform,
        objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification},
        objc2_foundation::{NSNotification, NSOperationQueue},
    };
    use std::{ptr::NonNull, sync::atomic::Ordering};

    let workspace = NSWorkspace::sharedWorkspace();
    REDUCE_TRANSPARENCY.store(
        workspace.accessibilityDisplayShouldReduceTransparency(),
        Ordering::Relaxed,
    );
    let host = options.host.clone();
    let changes = RcBlock::new(move |_: NonNull<NSNotification>| {
        let reduce = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency();
        REDUCE_TRANSPARENCY.store(reduce, Ordering::Relaxed);
        let _ = host.send(REDUCE_TRANSPARENCY_CHANGED, reduce.into());
    });
    let center = workspace.notificationCenter();
    // SAFETY: AppKit calls the retained block on the main queue until removal.
    let observer = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
            None,
            Some(&NSOperationQueue::mainQueue()),
            &changes,
        )
    };
    let result = platform::run_app(platform::AppSource::Rust(root), options);
    // SAFETY: This is the retained observer token registered with this center.
    unsafe { center.removeObserver(observer.as_ref()) };
    result
}
