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

#[cfg(not(windows))]
fn main() {
    eprintln!("This Gallery uses the Native Shell Windows backend.");
}
