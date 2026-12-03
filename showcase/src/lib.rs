//! Standalone specimens: one window, one component, nothing else around it.
//!
//! The gallery is the product tour. A specimen is the review surface: a window
//! that holds a single component and the cases its platform gallery shows for
//! it — no navigation, no page copy, no neighbouring controls.

use fluent_nsh::theme::{Appearance, FluentTheme};
use nsh_core::prelude::*;

/// The theme a specimen runs with: the system appearance by default, with the
/// flags a review needs — `--light`, `--dark`, `--high-contrast-preview`,
/// `--reduced-motion`.
pub fn specimen_theme() -> FluentTheme {
    specimen_theme_with_appearance().0
}

/// Like specimen_theme, with an appearance signal for interactive previews.
pub fn specimen_theme_with_appearance() -> (FluentTheme, Signal<Appearance>) {
    let mut theme = FluentTheme::system();
    let mut appearance = Appearance::System;
    for argument in std::env::args_os().skip(1) {
        match argument.to_str() {
            Some("--high-contrast-preview") => theme = theme.with_high_contrast_preview(),
            Some("--reduced-motion") => theme = theme.with_reduced_motion(),
            Some("--light") => appearance = Appearance::Light,
            Some("--dark") => appearance = Appearance::Dark,
            _ => {}
        }
    }
    let appearance = signal(appearance);
    theme.bind_appearance(appearance);
    (theme, appearance)
}

/// The specimen page: the WinUI item-page inset on the window surface, with the
/// cases scrolling once they outgrow the window.
pub fn specimen(cases: impl IntoElement) -> impl IntoElement {
    let palette = FluentTheme::current().palette();
    view().size_full().bg(palette.canvas).child(
        scroll().size_full().child(
            view()
                .w_full()
                .px(px(36.0))
                .py(px(24.0))
                .gap(px(24.0))
                .child(cases),
        ),
    )
}
