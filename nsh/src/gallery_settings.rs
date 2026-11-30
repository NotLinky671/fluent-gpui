use nsh_base::{SelectItem, SelectValue, select};
use nsh_core::{
    element::{ImageSrc, svg},
    platform::Appearance,
    prelude::*,
};

use crate::{accessibility::Palette, gallery_navigation::Page};

fn theme_name(appearance: Appearance) -> &'static str {
    if appearance == Appearance::Dark {
        "Dark"
    } else {
        "Light"
    }
}

pub(super) fn settings_page(page: Signal<Page>, p: Palette) -> impl IntoElement {
    let hidden = move || page.get() != Page::Settings;
    let appearance = signal(if p.high_contrast && p.canvas.light.luminance() < 0.5 {
        Appearance::Dark
    } else {
        Appearance::Light
    });
    effect(move || set_color_scheme(appearance.get()));

    view()
        .gap_3()
        .style_when(hidden, |style| style.hidden().invisible())
        .accessibility_elements_hidden(hidden)
        .child(
            text("Appearance & behavior")
                .role(AccessibilityRole::Header)
                .accessibility_level(2_u32)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(16.0))
                .text_color(p.ink),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_3()
                .p_4()
                .rounded(px(6.0))
                .border_1()
                .border_color(p.section_border)
                .bg(p.surface)
                .child(
                    view()
                        .flex_1()
                        .min_w(px(190.0))
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(icon(
                            include_str!("../assets/color-20-regular.svg"),
                            20.0,
                            p.ink,
                        ))
                        .child(
                            view()
                                .min_w(px(0.0))
                                .gap_1()
                                .child(text("App theme").text_size(px(16.0)).text_color(p.ink))
                                .child(
                                    text(if p.high_contrast {
                                        "High contrast is active."
                                    } else {
                                        "Select which app theme to display"
                                    })
                                    .text_size(px(13.0))
                                    .text_color(p.muted),
                                ),
                        ),
                )
                .child(theme_select(appearance, p)),
        )
}

fn theme_select(appearance: Signal<Appearance>, p: Palette) -> impl IntoElement {
    select()
        .accessibility_label(move || {
            // Windows NSH only exposes ValuePattern on native edit hosts.
            Some(if cfg!(windows) {
                format!("App theme, {}", theme_name(appearance.get())).into()
            } else {
                "App theme".into()
            })
        })
        .items(vec![
            SelectItem::new("Light", "Light"),
            SelectItem::new("Dark", "Dark"),
        ])
        .value(move || SelectValue::from(theme_name(appearance.get())))
        .disabled(p.high_contrast)
        .offset(px(4.0))
        .item_class(p.option_focus_classes())
        .item_style(move |style| {
            style
                .min_h(px(32.0))
                .px_2()
                .justify_center()
                .rounded(px(2.0))
                .text_size(px(14.0))
                .text_color(p.ink)
        })
        .popup_style(move |style| {
            style
                .bg(p.surface)
                .border_1()
                .border_color(p.border)
                .rounded(px(4.0))
                .p_1()
        })
        .on_change(
            move |choice: &Option<SharedString>| match choice.as_deref() {
                Some("Light") => appearance.set(Appearance::Light),
                Some("Dark") => appearance.set(Appearance::Dark),
                _ => {}
            },
        )
        .trigger(
            view()
                .w(px(120.0))
                .min_h(px(32.0))
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .px_3()
                .rounded(px(4.0))
                .border_1()
                .border_color(p.border)
                .bg(p.surface)
                .hover(move |style| style.bg(p.hover))
                .focus_visible(move |style| style.outline(px(2.0)).outline_color(p.focus))
                .child(
                    text(move || theme_name(appearance.get()))
                        .text_size(px(14.0))
                        .text_color(if p.high_contrast {
                            p.disabled_text
                        } else {
                            p.ink
                        })
                        .accessibility_elements_hidden(true),
                )
                .child(icon(
                    include_str!("../assets/chevron-down-16-regular.svg"),
                    16.0,
                    p.muted,
                )),
        )
}

fn icon(markup: &'static str, size: f32, foreground: AdaptiveColor) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size))
        .flex_none()
        .text_color(foreground)
        .accessibility_elements_hidden(true)
}
