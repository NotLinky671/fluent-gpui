//! Fluent components, theming, and native window APIs for Native Shell.

mod carousel;
pub mod combobox;
pub mod controls;
mod dialog;
pub mod form;
pub mod icons;
mod material;
pub mod navigation_view;
mod text_input;
pub mod theme;
pub mod window;

use nsh_core::prelude::*;
use theme::FluentTheme;

pub use carousel::{CarouselSlide, carousel};
pub use dialog::{fluent_dialog, fluent_dialog_with_focus_return};
pub use text_input::{TextInputOptions, text_input, text_input_in_field, text_input_with_focus};

fn button(
    label: &'static str,
    primary: bool,
    enabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_core::element::View {
    let palette = FluentTheme::current().palette;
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
            if focused.get() || primary {
                palette.focus
            } else {
                palette.border
            }
        })
        .when(palette.high_contrast, |view| {
            view.outline(px(2.0))
                .outline_offset(px(2.0))
                .outline_color(move || {
                    if focused.get() {
                        palette.focus
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                })
        })
        .bg(if primary {
            palette.action
        } else {
            palette.surface
        })
        .hover(move |style| {
            if primary {
                style.bg(palette.action_hover)
            } else {
                style.bg(palette.hover)
            }
        })
        .role(AccessibilityRole::Button)
        .label(label)
        .focusable(move || enabled.get())
        .style_when(
            move || !enabled.get(),
            |style| style.pointer_events(PointerEvents::None),
        )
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
                .text_color(if primary {
                    palette.action_text
                } else {
                    palette.ink
                }),
        )
}
