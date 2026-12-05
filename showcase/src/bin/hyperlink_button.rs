//! The HyperlinkButton specimen.
//!
//! WinUI Gallery's HyperlinkButton page: a link with a destination, one with an
//! icon, a disabled one, and a counter that proves a press reached the app. The
//! counting link has no destination on purpose, so a probe can press it without
//! opening a browser; the one with a destination is measured, never pressed.

use fluent_nsh::{
    controls::{
        CheckboxState, fluent_checkbox, fluent_hyperlink, fluent_hyperlink_with, fluent_switch,
    },
    theme::{Appearance, FluentTheme, Palette},
    window::{FluentAppOptions, FluentAppRoot, FluentWindowOptions, fluent_window, run_fluent_app},
};
use fluent_nsh_showcase::{specimen, specimen_theme_with_appearance};
use nsh_core::{element::ImageSrc, prelude::*};

const SETTINGS: &str = include_str!("../../../assets/settings-20-regular.svg");

fn counting_link(
    palette: Palette,
    disabled: Signal<bool>,
    clicks: Signal<i32>,
) -> impl IntoElement {
    view()
        .items_start()
        .gap_2()
        .child(fluent_hyperlink(
            "Count clicks",
            None::<SharedString>,
            computed(move || disabled.get()),
            move || clicks.update(|count| *count += 1),
        ))
        .child(
            text(move || format!("Clicks: {}", clicks.get()))
                .text_size(px(14.0))
                .text_color(palette.muted),
        )
}

#[component]
fn HyperlinkButtonSpecimen() -> impl IntoElement {
    let (theme, appearance) = specimen_theme_with_appearance();
    fluent_window(
        "main",
        "HyperlinkButton",
        FluentWindowOptions::default(),
        theme,
        move || {
            let palette = FluentTheme::current().palette();
            let disabled = signal(false);
            let clicks = signal(0);
            specimen(
                view()
                    .items_start()
                    .gap(px(16.0))
                    .child(fluent_hyperlink(
                        "Microsoft home page",
                        Some(SharedString::from("https://www.microsoft.com")),
                        false,
                        || {},
                    ))
                    .child(fluent_hyperlink_with(
                        "Open settings",
                        Some(SharedString::from("https://example.com/settings")),
                        false,
                        || {},
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                svg(ImageSrc::svg_markup(SETTINGS))
                                    .size(px(16.0))
                                    .accessibility_elements_hidden(true),
                            )
                            .child(
                                text("Open settings")
                                    .text_size(px(14.0))
                                    .accessibility_elements_hidden(true),
                            ),
                    ))
                    .child(fluent_hyperlink(
                        "Disabled link",
                        Some(SharedString::from("https://example.com/disabled")),
                        true,
                        || {},
                    ))
                    .child(counting_link(palette, disabled, clicks))
                    .child(fluent_checkbox(
                        "Disable the counting link",
                        computed(move || {
                            if disabled.get() {
                                CheckboxState::Checked
                            } else {
                                CheckboxState::Unchecked
                            }
                        }),
                        false,
                        move |checked| disabled.set(checked == CheckboxState::Checked),
                    ))
                    .child(fluent_switch(
                        "Dark theme",
                        computed(dark),
                        theme.palette().high_contrast,
                        move |checked| {
                            appearance.set(if checked {
                                Appearance::Dark
                            } else {
                                Appearance::Light
                            });
                        },
                    )),
            )
            .into_element()
        },
    )
}

#[cfg(any(windows, target_os = "macos"))]
fn main() -> impl std::process::Termination {
    run_fluent_app(
        FluentAppRoot::of::<HyperlinkButtonSpecimen>(),
        FluentAppOptions {
            title: "HyperlinkButton".to_owned(),
            app_id: "dev.fluent.nsh.showcase.hyperlink-button".to_owned(),
            size: (900, 640),
            ..Default::default()
        },
    )
}

#[cfg(not(any(windows, target_os = "macos")))]
fn main() {
    eprintln!("This specimen runs on the Native Shell Windows and macOS backends.");
}
