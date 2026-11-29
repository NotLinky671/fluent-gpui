//! A dedicated preview of the migrated Native Shell controls.

use nsh_core::{element::desktop::window as app_window, prelude::*};

use crate::{
    accessibility::{Accessibility, Palette},
    controls::{
        ButtonAppearance, CheckboxState, fluent_button, fluent_checkbox, fluent_radio,
        fluent_radio_group, fluent_switch,
    },
    form_demo::feedback_form,
    gallery_samples::{carousel_demo, text_input_demo, with_dialog_demo},
};

/// Entry point of the dedicated NSH component gallery.
#[component]
pub fn ComponentGallery() -> impl IntoElement {
    app_window().id("main").title("Fluent NSH Gallery").content(|| {
        let accessibility = Accessibility::gallery();
        provide_context(accessibility);
        let p = accessibility.palette;

        with_dialog_demo(move |trigger| scroll().size_full().bg(rgb(p.canvas)).child(
            view().w_full().max_w(px(1040.0)).self_center().p_6().gap_4()
                .child(view().gap_2().pb_2()
                    .child(caption("FLUENT 2 / COMPONENT LIBRARY", p, p.action))
                    .child(text("Fluent NSH Gallery").role(AccessibilityRole::Header)
                        .font_weight(FontWeight::SEMIBOLD).text_size(px(34.0)).text_color(rgb(p.ink)))
                    .child(description("Interactive samples running on Native Shell.", p)))
                .child(view().flex_row().flex_wrap().gap_4().items_stretch()
                    .child(demo("01", "Button", "Actions and visual emphasis", p, buttons(p)))
                    .child(demo("02", "Checkbox", "Independent and mixed selection", p, checks(p))))
                .child(view().flex_row().flex_wrap().gap_4().items_stretch()
                    .child(demo("03", "RadioGroup", "One choice in a set", p, radios(p)))
                    .child(demo("04", "Switch", "Settings that take effect immediately", p, switches(p))))
                .child(view().flex_row().flex_wrap().gap_4().items_stretch()
                    .child(demo("05", "Dialog", "Modal focus and keyboard dismissal", p, trigger))
                    .child(demo("06", "TextInput", "Native editing and password masking (F2)", p, text_input_demo())))
                .child(view().flex_row()
                    .child(demo("07", "Carousel", "Wrap between slides with the arrow keys", p, carousel_demo())))
                .child(view().flex_row()
                    .child(demo("08", "Feedback form", "Field, Label and native Textarea", p, feedback_form(p))))
                .child(description("Keyboard: Tab to move · Space to activate · Arrow keys within a radio group or carousel", p)),
        ))
    })
}

fn caption(label: &'static str, p: Palette, color: u32) -> impl IntoElement {
    text(label)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(if p.high_contrast { p.ink } else { color }))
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
    index: &'static str,
    title: &'static str,
    subtitle: &'static str,
    p: Palette,
    body: impl IntoElement,
) -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(320.0))
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(p.section_border))
        .bg(rgb(p.surface))
        .child(
            view()
                .flex_row()
                .gap_3()
                .items_center()
                .child(
                    view()
                        .size(px(30.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(6.0))
                        .bg(rgb(if p.high_contrast { p.canvas } else { 0xebf3fc }))
                        .child(caption(index, p, p.action)),
                )
                .child(
                    text(title)
                        .role(AccessibilityRole::Header)
                        .text_size(px(20.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(p.ink)),
                ),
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
