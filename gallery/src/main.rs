//! Launch the Fluent component gallery.

#[cfg(any(windows, target_os = "macos"))]
fn main() -> impl std::process::Termination {
    use fluent_nsh::window::{FluentAppOptions, FluentAppRoot, run_fluent_app};

    run_fluent_app(
        FluentAppRoot::of::<fluent_nsh_gallery::ComponentGallery>(),
        FluentAppOptions {
            title: "Fluent NSH Gallery".to_owned(),
            app_id: "dev.fluent.nsh.gallery".to_owned(),
            size: (1040, 690),
            ..Default::default()
        },
    )
}

#[cfg(not(any(windows, target_os = "macos")))]
fn main() {
    eprintln!("This Gallery uses the Native Shell Windows and macOS backends.");
}
