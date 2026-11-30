use nsh_base::{SelectItem, SelectValue, select};
use nsh_core::{
    element::{ImageSrc, svg},
    prelude::*,
};

use crate::gallery_navigation::Page;
use fluent_nsh::{
    theme::{Appearance, FluentTheme, Palette},
    window::{SolidBackdropReason, WindowBackdrop, WindowBackdropController},
};

fn theme_name(appearance: Appearance) -> &'static str {
    if appearance == Appearance::Dark {
        "Dark"
    } else {
        "Light"
    }
}

pub(super) fn settings_page(
    page: Signal<Page>,
    appearance: Signal<Appearance>,
    backdrop: WindowBackdropController,
    theme: FluentTheme,
) -> impl IntoElement {
    let p = theme.palette();
    let hidden = move || page.get() != Page::Settings;
    let displayed_theme = move || theme_name(theme.effective_appearance(appearance.get()));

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
        .child(setting_row(
            "App theme",
            move || {
                if p.high_contrast {
                    "High contrast is active."
                } else {
                    "Select which app theme to display"
                }
            },
            include_str!("../../assets/color-20-regular.svg"),
            setting_select(
                "App theme",
                ["Light", "Dark"],
                displayed_theme,
                move || p.high_contrast,
                move |choice| match choice {
                    "Light" => appearance.set(Appearance::Light),
                    "Dark" => appearance.set(Appearance::Dark),
                    _ => {}
                },
                p,
            ),
            p,
        ))
        .child(setting_row(
            "Window backdrop",
            move || match backdrop.solid_reason() {
                Some(SolidBackdropReason::HighContrast) => "High contrast uses a solid backdrop.",
                Some(SolidBackdropReason::Unsupported) => {
                    "System backdrops are unavailable on this version of Windows."
                }
                Some(SolidBackdropReason::ReduceTransparency) => {
                    "Reduce Transparency uses a solid backdrop."
                }
                None => "Choose the material behind the title bar and navigation pane",
            },
            include_str!("../../assets/window-apps-20-regular.svg"),
            setting_select(
                "Window backdrop",
                WindowBackdrop::OPTIONS.iter().map(|choice| choice.name()),
                move || backdrop.effective().name(),
                move || backdrop.solid_reason().is_some(),
                move |name| {
                    if let Some(choice) = WindowBackdrop::OPTIONS
                        .iter()
                        .find(|choice| choice.name() == name)
                    {
                        backdrop.set(*choice);
                    }
                },
                p,
            ),
            p,
        ))
}

fn setting_row(
    label: &'static str,
    description: impl Fn() -> &'static str + 'static,
    markup: &'static str,
    control: impl IntoElement,
    p: Palette,
) -> impl IntoElement {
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
                .child(icon(markup, 20.0, p.ink))
                .child(
                    view()
                        .min_w(px(0.0))
                        .gap_1()
                        .child(text(label).text_size(px(16.0)).text_color(p.ink))
                        .child(text(description).text_size(px(13.0)).text_color(p.muted)),
                ),
        )
        .child(control)
}

fn setting_select(
    label: &'static str,
    choices: impl IntoIterator<Item = &'static str>,
    value: impl Fn() -> &'static str + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    on_change: impl Fn(&str) + 'static,
    p: Palette,
) -> impl IntoElement {
    select()
        .accessibility_label(move || {
            // Windows NSH only exposes ValuePattern on native edit hosts.
            Some(if cfg!(windows) {
                format!("{label}, {}", value()).into()
            } else {
                label.into()
            })
        })
        .items(
            choices
                .into_iter()
                .map(|choice| SelectItem::new(choice, choice))
                .collect::<Vec<_>>(),
        )
        .value(move || SelectValue::from(value()))
        .disabled(disabled)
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
        .on_change(move |choice: &Option<SharedString>| {
            if let Some(choice) = choice.as_deref() {
                on_change(choice);
            }
        })
        .trigger(
            view()
                .w(px(152.0))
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
                    text(value)
                        .text_size(px(14.0))
                        .text_color(move || if disabled() { p.disabled_text } else { p.ink })
                        .accessibility_elements_hidden(true),
                )
                .child(icon(
                    include_str!("../../assets/chevron-down-16-regular.svg"),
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
