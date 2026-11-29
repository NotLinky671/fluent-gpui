//! Fluent component prototype for Native Shell.

mod accessibility;
mod carousel;
pub mod combobox;
pub mod component_gallery;
pub mod controls;
mod dialog;
pub mod form;
mod form_demo;
mod gallery_navigation;
mod gallery_samples;
mod text_input;

use nsh_core::{element::desktop::window as app_window, prelude::*};

use accessibility::Accessibility;

pub use carousel::{CarouselSlide, carousel};
pub use dialog::fluent_dialog;
pub use text_input::{TextInputOptions, text_input, text_input_in_field};

fn button(
    label: &'static str,
    primary: bool,
    enabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_core::element::View {
    let palette = Accessibility::current().palette;
    let enabled = enabled.into();
    let focused = signal(false);
    view()
        .min_h(px(32.0))
        .px_3()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(move || {
            rgb(if focused.get() || primary {
                palette.focus
            } else {
                palette.border
            })
        })
        .when(palette.high_contrast, |view| {
            view.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(move || {
                    if focused.get() {
                        rgb(palette.focus).to_hsla()
                    } else {
                        hsla(0.0, 0.0, 0.0, 0.0)
                    }
                })
        })
        .bg(rgb(if primary {
            palette.action
        } else {
            palette.surface
        }))
        .hover(move |style| {
            if primary {
                style.bg(rgb(palette.action_hover))
            } else {
                style.bg(rgb(palette.hover))
            }
        })
        .role(AccessibilityRole::Button)
        .label(label)
        .focusable(move || enabled.get())
        .pointer_events(move || {
            if enabled.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || {
            if enabled.get() {
                press();
            }
        })
        .child(
            text(label)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.0))
                .text_color(rgb(if primary {
                    palette.action_text
                } else {
                    palette.ink
                })),
        )
}

fn section(title: &'static str, child: impl IntoElement) -> impl IntoElement {
    let palette = Accessibility::current().palette;
    view()
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(palette.section_border))
        .bg(rgb(palette.surface))
        .child(
            text(title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(18.0))
                .text_color(rgb(palette.ink)),
        )
        .child(child)
}

/// A runnable example covering all three controls on the native backend.
#[component]
pub fn Gallery() -> impl IntoElement {
    app_window()
        .id("main")
        .title("Fluent on Native Shell")
        .content(|| {
            let accessibility = Accessibility::gallery();
            provide_context(accessibility);
            let palette = accessibility.palette;
            gallery_samples::with_dialog_demo(move |trigger| {
                view()
                    .flex_1()
                    .p_6()
                    .gap_4()
                    .bg(rgb(palette.canvas))
                    .child(
                        text("Fluent on Native Shell")
                            .text_size(px(28.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette.ink)),
                    )
                    .child(section("Dialog", trigger))
                    .child(section("TextInput", gallery_samples::text_input_demo()))
                    .child(section("Carousel", gallery_samples::carousel_demo()))
            })
        })
}
