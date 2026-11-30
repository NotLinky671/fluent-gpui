//! Runs the Fluent sample on the published Win32 backend.

#[cfg(windows)]
fn main() -> impl std::process::Termination {
    use fluent_nsh::window::{FluentAppOptions, FluentAppRoot, run_fluent_app};

    run_fluent_app(
        FluentAppRoot::of::<fluent_nsh_gallery::Gallery>(),
        FluentAppOptions {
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
