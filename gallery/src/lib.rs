//! Application routes and samples for Fluent NSH's public API.

mod component_gallery;
mod form_demo;
mod gallery_button;
mod gallery_icons;
mod gallery_navigation;
mod gallery_samples;
mod gallery_settings;

use fluent_nsh::{
    theme::{Appearance, FluentTheme},
    window::{FluentWindowOptions, fluent_window},
};
use nsh_core::prelude::*;

pub use component_gallery::ComponentGallery;

fn gallery_theme() -> FluentTheme {
    let mut theme = FluentTheme::system();
    for arg in std::env::args_os().skip(1) {
        if arg == "--high-contrast-preview" {
            theme = theme.with_high_contrast_preview();
        } else if arg == "--reduced-motion" {
            theme = theme.with_reduced_motion();
        }
    }
    theme
}

fn section(title: &'static str, child: impl IntoElement) -> impl IntoElement {
    let palette = FluentTheme::current().palette();
    view()
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(palette.section_border)
        .bg(palette.surface)
        .child(
            text(title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(18.0))
                .text_color(palette.ink),
        )
        .child(child)
}

/// Standalone native regression sample for Dialog, TextInput, and Carousel.
#[component]
pub fn Gallery() -> impl IntoElement {
    let theme = gallery_theme();
    theme.bind_appearance(Appearance::System);
    fluent_window(
        "main",
        "Fluent on Native Shell",
        FluentWindowOptions::default(),
        theme,
        || {
            let palette = FluentTheme::current().palette();
            gallery_samples::with_dialog_demo(move |trigger| {
                view()
                    .flex_1()
                    .p_6()
                    .gap_4()
                    .bg(palette.canvas)
                    .child(
                        text("Fluent on Native Shell")
                            .text_size(px(28.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.ink),
                    )
                    .child(section("Dialog", trigger))
                    .child(section("TextInput", gallery_samples::text_input_demo()))
                    .child(section("Carousel", gallery_samples::carousel_demo()))
            })
        },
    )
}
