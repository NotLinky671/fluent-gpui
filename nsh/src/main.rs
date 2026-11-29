//! Runs the Fluent sample on the published Win32 backend.

#[cfg(windows)]
fn main() -> impl std::process::Termination {
    use nsh_platform_windows as platform;

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<fluent_nsh::Gallery>()),
        platform::AppOptions {
            title: "Fluent on Native Shell".to_owned(),
            app_id: "dev.fluent.nsh.prototype".to_owned(),
            size: (960, 820),
            ..Default::default()
        },
    )
}

#[cfg(not(windows))]
fn main() {
    eprintln!("This prototype uses the Native Shell Windows backend.");
}
