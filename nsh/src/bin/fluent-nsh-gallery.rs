//! Launches the dedicated component gallery without changing the original prototype.

#[cfg(windows)]
fn main() -> impl std::process::Termination {
    use nsh_platform_windows as platform;

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<
            fluent_nsh::component_gallery::ComponentGallery,
        >()),
        platform::AppOptions {
            title: "Fluent NSH Gallery".to_owned(),
            app_id: "dev.fluent.nsh.gallery".to_owned(),
            size: (1040, 690),
            ..Default::default()
        },
    )
}

#[cfg(target_os = "macos")]
fn main() -> impl std::process::Termination {
    use std::ptr::NonNull;

    use block2::RcBlock;
    use fluent_nsh::component_gallery::{
        ComponentGallery, ComponentGalleryProps, REDUCE_TRANSPARENCY_CHANGED,
    };
    use nsh_platform_macos::{
        self as platform,
        objc2_app_kit::{NSWorkspace, NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification},
        objc2_foundation::{NSNotification, NSOperationQueue},
    };

    let workspace = NSWorkspace::sharedWorkspace();
    let initial = workspace.accessibilityDisplayShouldReduceTransparency();
    let options = platform::AppOptions {
        title: "Fluent NSH Gallery".to_owned(),
        app_id: "dev.fluent.nsh.gallery".to_owned(),
        size: (1040, 690),
        ..Default::default()
    };
    let host = options.host.clone();
    let changes = RcBlock::new(move |_: NonNull<NSNotification>| {
        let reduce = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency();
        let _ = host.send(REDUCE_TRANSPARENCY_CHANGED, reduce.into());
    });
    let center = workspace.notificationCenter();
    // SAFETY: The notification name is an AppKit constant, and AppKit calls
    // the retained block on the main queue until the observer is removed.
    let observer = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification),
            None,
            Some(&NSOperationQueue::mainQueue()),
            &changes,
        )
    };
    let result = platform::run_app(
        platform::AppSource::Rust(platform::Root::new::<ComponentGallery>(move || {
            ComponentGalleryProps {
                reduce_transparency: initial,
            }
        })),
        options,
    );
    // SAFETY: The observer is the retained token registered with this center.
    unsafe { center.removeObserver(observer.as_ref()) };
    result
}

#[cfg(not(any(windows, target_os = "macos")))]
fn main() {
    eprintln!("This Gallery uses the Native Shell Windows and macOS backends.");
}
