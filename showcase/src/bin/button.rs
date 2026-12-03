//! The Button specimen.
//!
//! WinUI's Button page cases: a text button with its output and a disable
//! switch, a 50 DIP graphic button, the built-in styles, and two wrapping layouts.

use fluent_nsh::{
    controls::{
        ButtonAppearance, CheckboxState, fluent_button, fluent_checkbox, fluent_icon_button,
    },
    theme::{FluentTheme, Palette},
    window::{FluentAppOptions, FluentAppRoot, FluentWindowOptions, fluent_window, run_fluent_app},
};
use fluent_nsh_showcase::{specimen, specimen_theme};
use nsh_core::{element::ImageSrc, prelude::*};

const GRAPHIC: &str = include_str!("../../../assets/slide-multiple-20-regular.svg");

/// WinUI's wrapping sample, verbatim.
const STRETCHED_TEXT: &str = "This is some text that is too long and will get cut off";
const STRETCHED_OTHER: &str = "This is another text that would result in being cut off";
const WRAPPED_TEXT: &str =
    "This is some text that is too long and will get cut off without wrapping";
const WRAPPED_OTHER: &str =
    "This is another text that would result in being cut off without wrapping";

/// A text button, its output line, and the switch that disables it.
fn text_case(palette: Palette) -> impl IntoElement {
    let clicks = signal(0_u32);
    let disabled = signal(false);
    view()
        .items_start()
        .gap_2()
        .child(fluent_button(
            "Standard button",
            ButtonAppearance::Default,
            computed(move || disabled.get()),
            move || clicks.set(clicks.get() + 1),
        ))
        .child(
            text(move || match clicks.get() {
                0 => "No clicks yet".to_owned(),
                1 => "You clicked: Standard button".to_owned(),
                count => format!("You clicked: Standard button · {count} clicks"),
            })
            .text_size(px(14.0))
            .text_color(palette.muted),
        )
        .child(fluent_checkbox(
            "Disable button",
            computed(move || {
                if disabled.get() {
                    CheckboxState::Checked
                } else {
                    CheckboxState::Unchecked
                }
            }),
            false,
            move |state| disabled.set(state == CheckboxState::Checked),
        ))
}

/// A 50 DIP square button whose content is a picture, named for the reader.
fn graphic_case(palette: Palette) -> impl IntoElement {
    let clicks = signal(0_u32);
    view()
        .items_start()
        .gap_2()
        .child(
            fluent_icon_button(
                String::from("Graphic button"),
                ButtonAppearance::Default,
                false,
                move || clicks.set(clicks.get() + 1),
                svg(ImageSrc::svg_markup(GRAPHIC)).size(px(24.0)),
            )
            .size(px(50.0)),
        )
        .child(
            text(move || match clicks.get() {
                0 => "No clicks yet".to_owned(),
                1 => "You clicked: Graphic button".to_owned(),
                count => format!("You clicked: Graphic button · {count} clicks"),
            })
            .text_size(px(14.0))
            .text_color(palette.muted),
        )
}

/// The three WinUI button styles, side by side.
fn styles_case() -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(16.0))
        .child(fluent_button(
            "Default style button",
            ButtonAppearance::Default,
            false,
            || {},
        ))
        .child(fluent_button(
            "Accent style button",
            ButtonAppearance::Accent,
            false,
            || {},
        ))
        .child(fluent_button(
            "Subtle style button",
            ButtonAppearance::Subtle,
            false,
            || {},
        ))
}

/// Long text: stretched buttons that grow downwards, then capped ones that wrap.
fn wrapping_case() -> impl IntoElement {
    view()
        .gap_2()
        .child(fluent_button(STRETCHED_TEXT, ButtonAppearance::Default, false, || {}).w_full())
        .child(fluent_button(STRETCHED_OTHER, ButtonAppearance::Default, false, || {}).w_full())
        .child(
            view()
                .flex_row()
                .gap(px(8.0))
                .child(
                    fluent_button(WRAPPED_TEXT, ButtonAppearance::Default, false, || {})
                        .max_w(px(240.0)),
                )
                .child(
                    fluent_button(WRAPPED_OTHER, ButtonAppearance::Default, false, || {})
                        .max_w(px(240.0)),
                ),
        )
}

fn reactive_label_case() -> impl IntoElement {
    let saved = signal(false);
    let label = computed(move || SharedString::from(if saved.get() { "Saved" } else { "Save" }));
    fluent_button(label, ButtonAppearance::Default, false, move || {
        saved.set(true)
    })
}

#[component]
fn ButtonSpecimen() -> impl IntoElement {
    let theme = specimen_theme();
    fluent_window(
        "main",
        "Button",
        FluentWindowOptions::default(),
        theme,
        || {
            let palette = FluentTheme::current().palette();
            specimen(
                if std::env::args_os().any(|arg| arg == "--verify-reactive-label") {
                    view().items_start().child(reactive_label_case())
                } else {
                    view()
                        .gap(px(24.0))
                        .child(text_case(palette))
                        .child(graphic_case(palette))
                        .child(styles_case())
                        .child(wrapping_case())
                },
            )
        },
    )
}

#[cfg(any(windows, target_os = "macos"))]
fn main() -> impl std::process::Termination {
    run_fluent_app(
        FluentAppRoot::of::<ButtonSpecimen>(),
        FluentAppOptions {
            title: "Button".to_owned(),
            app_id: "dev.fluent.nsh.showcase.button".to_owned(),
            size: (900, 640),
            ..Default::default()
        },
    )
}

#[cfg(not(any(windows, target_os = "macos")))]
fn main() {
    eprintln!("This specimen runs on the Native Shell Windows and macOS backends.");
}
