//! A dedicated preview of the migrated Native Shell controls.

use nsh_core::{element::desktop::window as app_window, platform::Appearance, prelude::*};

use crate::{
    accessibility::{Accessibility, Palette},
    controls::{
        ButtonAppearance, CheckboxState, fluent_button, fluent_checkbox, fluent_radio,
        fluent_radio_group, fluent_switch,
    },
    form_demo::feedback_form,
    gallery_navigation::{Page, gallery_shell, window_attributes},
    gallery_samples::{carousel_demo, text_input_demo, with_dialog_demo},
};

/// Entry point of the dedicated NSH component gallery.
#[component]
pub fn ComponentGallery() -> impl IntoElement {
    let accessibility = Accessibility::gallery();
    let p = accessibility.palette;
    app_window()
        .id("main")
        .title("Fluent NSH Gallery")
        .attributes(window_attributes(p))
        .content(move || {
            provide_context(accessibility);
            if p.high_contrast {
                let appearance = if rgb(p.canvas).to_hsla().luminance() < 0.5 {
                    Appearance::Dark
                } else {
                    Appearance::Light
                };
                effect(move || set_color_scheme(appearance));
            }
            with_dialog_demo(move |trigger| {
                gallery_shell(p, move |page| sample_cards(page, p, trigger))
            })
        })
}

fn sample_cards(page: Signal<Page>, p: Palette, dialog_trigger: View) -> View {
    use Page::*;

    // Keep the native editors mounted across navigation. Only their layout
    // and visibility change when a page is selected.
    let row = |pages: &'static [Page]| {
        let hidden = move || page.get() != Overview && !pages.contains(&page.get());
        view()
            .flex_row()
            .flex_wrap()
            .gap_4()
            .items_stretch()
            .style_when(hidden, |style| style.hidden())
            .accessibility_elements_hidden(hidden)
    };
    view()
        .gap_4()
        .child(
            row(&[Button, Checkbox])
                .child(demo(
                    page,
                    Button,
                    "Actions and visual emphasis",
                    p,
                    buttons(p),
                ))
                .child(demo(
                    page,
                    Checkbox,
                    "Independent and mixed selection",
                    p,
                    checks(p),
                )),
        )
        .child(
            row(&[RadioGroup, Switch])
                .child(demo(page, RadioGroup, "One choice in a set", p, radios(p)))
                .child(demo(
                    page,
                    Switch,
                    "Settings that take effect immediately",
                    p,
                    switches(p),
                )),
        )
        .child(
            row(&[Dialog, TextInput])
                .child(demo(
                    page,
                    Dialog,
                    "Modal focus and keyboard dismissal",
                    p,
                    dialog_trigger,
                ))
                .child(demo(
                    page,
                    TextInput,
                    "Native editing and password masking (F2)",
                    p,
                    text_input_demo(),
                )),
        )
        .child(row(&[Carousel]).child(demo(
            page,
            Carousel,
            "Wrap between slides with the arrow keys",
            p,
            carousel_demo(),
        )))
        .child(row(&[Feedback]).child(demo(
            page,
            Feedback,
            "Field, Label, native Textarea and searchable Combobox",
            p,
            feedback_form(p),
        )))
}

fn description(label: &'static str, p: Palette) -> impl IntoElement {
    text(label).text_size(px(14.0)).text_color(rgb(p.muted))
}

fn status(value: impl Fn() -> String + 'static, p: Palette) -> impl IntoElement {
    view()
        .w_full()
        .min_h(px(34.0))
        .px_3()
        .py_2()
        .rounded(px(4.0))
        .border_1()
        .border_color(rgb(p.section_border))
        .bg(rgb(p.canvas))
        .child(text(value).text_size(px(13.0)).text_color(rgb(p.ink)))
}

fn demo(
    active_page: Signal<Page>,
    page: Page,
    subtitle: &'static str,
    p: Palette,
    body: impl IntoElement,
) -> impl IntoElement {
    let hidden = move || !matches!(active_page.get(), Page::Overview) && active_page.get() != page;
    let heading_hidden = move || active_page.get() != Page::Overview;
    view()
        .flex_1()
        .min_w(px(320.0))
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(p.section_border))
        .bg(rgb(p.surface))
        .style_when(hidden, |style| style.hidden())
        .accessibility_elements_hidden(hidden)
        .child(
            text(page.name())
                .style_when(heading_hidden, |style| style.hidden())
                .accessibility_elements_hidden(heading_hidden)
                .role(AccessibilityRole::Header)
                .accessibility_level(2_u32)
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(p.ink)),
        )
        .child(description(subtitle, p))
        .child(body)
}

fn buttons(p: Palette) -> impl IntoElement {
    use ButtonAppearance::*;
    let count = signal(0_u32);
    let last = signal("");
    let sample = |label, appearance, disabled| {
        fluent_button(label, appearance, disabled, move || {
            last.set(label);
            count.update(|n| *n = n.saturating_add(1));
        })
    };
    view()
        .gap_3()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(sample("Primary", Primary, false))
                .child(sample("Secondary", Secondary, false))
                .child(sample("Outline", Outline, false)),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(sample("Subtle", Subtle, false))
                .child(sample("Transparent", Transparent, false))
                .child(sample("Disabled button", Secondary, true)),
        )
        .child(status(
            move || {
                format!(
                    "Activations: {} · {}",
                    count.get(),
                    if last.get().is_empty() {
                        "None yet"
                    } else {
                        last.get()
                    }
                )
            },
            p,
        ))
}

fn checked(state: CheckboxState) -> bool {
    state == CheckboxState::Checked
}

fn selection_state(a: CheckboxState, b: CheckboxState) -> CheckboxState {
    match (checked(a), checked(b)) {
        (true, true) => CheckboxState::Checked,
        (false, false) => CheckboxState::Unchecked,
        _ => CheckboxState::Mixed,
    }
}

fn checks(p: Palette) -> impl IntoElement {
    let email = signal(CheckboxState::Checked);
    let desktop = signal(CheckboxState::Unchecked);
    view()
        .items_start()
        .child(fluent_checkbox(
            "Select all channels",
            computed(move || selection_state(email.get(), desktop.get())),
            false,
            move |next| {
                email.set(next);
                desktop.set(next);
            },
        ))
        .child(
            view()
                .pl_6()
                .items_start()
                .child(fluent_checkbox(
                    "Email updates",
                    email,
                    false,
                    move |next| email.set(next),
                ))
                .child(fluent_checkbox(
                    "Desktop updates",
                    desktop,
                    false,
                    move |next| desktop.set(next),
                )),
        )
        .child(fluent_checkbox(
            "SMS updates (unavailable)",
            CheckboxState::Unchecked,
            true,
            |_| {},
        ))
        .child(status(
            move || {
                format!(
                    "Channels selected: {} of 2",
                    u8::from(checked(email.get())) + u8::from(checked(desktop.get()))
                )
            },
            p,
        ))
}

fn radios(p: Palette) -> impl IntoElement {
    let selected = signal("Standard");
    let option = |label, disabled| {
        fluent_radio(
            label,
            computed(move || selected.get() == label),
            disabled,
            move || selected.set(label),
        )
    };
    view()
        .gap_2()
        .child(fluent_radio_group(
            "Delivery method",
            view()
                .items_start()
                .child(option("Standard", false))
                .child(option("Same day (unavailable)", true))
                .child(option("Express", false)),
        ))
        .child(status(move || format!("Delivery: {}", selected.get()), p))
}

fn switches(p: Palette) -> impl IntoElement {
    let automatic = signal(false);
    let reminders = signal(true);
    view()
        .gap_2()
        .items_start()
        .child(fluent_switch(
            "Automatic updates",
            automatic,
            false,
            move |on| automatic.set(on),
        ))
        .child(fluent_switch("Reminders", reminders, false, move |on| {
            reminders.set(on)
        }))
        .child(fluent_switch("Managed setting", true, true, |_| {}))
        .child(status(
            move || {
                format!(
                    "Updates: {} · Reminders: {}",
                    if automatic.get() { "On" } else { "Off" },
                    if reminders.get() { "On" } else { "Off" }
                )
            },
            p,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use CheckboxState::*;

    #[test]
    fn the_parent_summary_follows_both_channels() {
        assert_eq!(selection_state(Unchecked, Unchecked), Unchecked);
        assert_eq!(selection_state(Checked, Unchecked), Mixed);
        assert_eq!(selection_state(Unchecked, Checked), Mixed);
        assert_eq!(selection_state(Checked, Checked), Checked);
    }
}
