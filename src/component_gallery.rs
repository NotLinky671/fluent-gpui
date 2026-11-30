//! A dedicated preview of the migrated Native Shell controls.

use nsh_core::{element::desktop::window as app_window, prelude::*};

use crate::{
    accessibility::{Accessibility, Palette},
    controls::{
        ButtonAppearance, CheckboxState, fluent_button, fluent_checkbox, fluent_radio,
        fluent_radio_group, fluent_switch,
    },
    form_demo::feedback_form,
    gallery_backdrop::{BackdropSettings, WindowBackdrop, supports_backdrop},
    gallery_navigation::{Page, gallery_shell, window_attributes},
    gallery_samples::{carousel_demo, text_input_demo, with_dialog_demo},
};

/// Host event that carries the current macOS Reduce Transparency setting.
#[cfg(target_os = "macos")]
pub const REDUCE_TRANSPARENCY_CHANGED: &str = "reduce-transparency-changed";

/// Initial system preferences supplied by the Gallery host.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct ComponentGalleryProps {
    #[prop(default)]
    pub reduce_transparency: bool,
}

/// Entry point of the dedicated NSH component gallery.
#[component]
pub fn ComponentGallery(props: ComponentGalleryProps) -> impl IntoElement {
    let accessibility = Accessibility::gallery();
    let p = accessibility.palette;
    let backdrop = BackdropSettings {
        choice: signal(WindowBackdrop::System),
        reduce_transparency: signal(props.reduce_transparency),
        supported: !p.high_contrast && supports_backdrop(),
    };
    #[cfg(target_os = "macos")]
    on_host_event(REDUCE_TRANSPARENCY_CHANGED, move |value| {
        if let Some(reduce) = value.as_bool() {
            backdrop.reduce_transparency.set(reduce);
        }
    });
    app_window()
        .id("main")
        .title("Fluent NSH Gallery")
        .attributes(move || window_attributes(backdrop.effective()))
        .content(move || {
            provide_context(accessibility);
            with_dialog_demo(move |trigger| {
                gallery_shell(p, backdrop, move |page| sample_cards(page, p, trigger))
            })
        })
}

fn sample_cards(page: Signal<Page>, p: Palette, dialog_trigger: View) -> View {
    use Page::*;

    // Keep the native editors mounted across navigation. On Windows,
    // invisible also removes display:none controls from Tab traversal.
    let row = |pages: &'static [Page]| {
        let hidden = move || page.get() != Overview && !pages.contains(&page.get());
        view()
            .flex_row()
            .flex_wrap()
            .gap_4()
            .items_stretch()
            .style_when(hidden, |style| style.hidden().invisible())
            .accessibility_elements_hidden(hidden)
    };
    let settings_active = move || page.get() == Settings;
    view()
        .gap_4()
        .style_when(settings_active, |style| style.hidden().invisible())
        .accessibility_elements_hidden(settings_active)
        .child(
            row(&[Checkbox])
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
    text(label).text_size(px(14.0)).text_color(p.muted)
}

fn status(value: impl Fn() -> String + 'static, p: Palette) -> impl IntoElement {
    view()
        .w_full()
        .min_h(px(34.0))
        .px_3()
        .py_2()
        .rounded(px(4.0))
        .border_1()
        .border_color(p.section_border)
        .bg(p.canvas)
        .child(text(value).text_size(px(13.0)).text_color(p.ink))
}

fn demo(
    active_page: Signal<Page>,
    page: Page,
    subtitle: &'static str,
    p: Palette,
    body: impl IntoElement,
) -> impl IntoElement {
    let hidden = move || {
        let active = active_page.get();
        active != Page::Overview && (active != page || page == Page::Button)
    };
    let heading_hidden = move || active_page.get() != Page::Overview;
    view()
        .flex_1()
        .min_w(px(320.0))
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(p.section_border)
        .bg(p.surface)
        .style_when(hidden, |style| style.hidden().invisible())
        .accessibility_elements_hidden(hidden)
        .child(
            text(page.name())
                .style_when(heading_hidden, |style| style.hidden())
                .accessibility_elements_hidden(heading_hidden)
                .role(AccessibilityRole::Header)
                .accessibility_level(2_u32)
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.ink),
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
