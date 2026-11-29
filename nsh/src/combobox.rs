//! A medium, controlled single-select over the published NSH Combobox.

use nsh_core::prelude::*;

use crate::{Accessibility, form::fluent_label};

pub use nsh_base::SelectItem as ComboboxOption;

/// A searchable pick-list. The caller owns the selected option's stable value;
/// editing the search does not change it. Only picking an enabled row does.
/// Option values must be unique. This variant does not accept arbitrary text.
pub fn fluent_combobox(
    label: &'static str,
    placeholder: &'static str,
    options: impl Into<Prop<Vec<ComboboxOption>>>,
    value: impl Into<Prop<Option<SharedString>>>,
    disabled: impl Into<Prop<bool>>,
    on_select: impl Fn(SharedString) + 'static,
) -> impl IntoElement {
    let p = Accessibility::current().palette;
    let options = options.into();
    let value = value.into();
    let disabled = disabled.into();
    let selected_announcement = signal(SharedString::from(""));
    let combobox = nsh_base::combobox()
        .items(options)
        .value(computed(move || Some(value.get().into_iter().collect())))
        .disabled(disabled)
        .on_query_change(move |_: &SharedString| selected_announcement.set(SharedString::from("")))
        .accessibility_label(label)
        .placeholder(placeholder)
        .offset(px(4.0))
        .margin(px(8.0))
        .input_style(move |s| {
            s.min_w(px(0.0))
                .flex_grow(1.0)
                .h(px(30.0))
                .px_3()
                .text_size(px(14.0))
                .text_color(rgb(p.ink))
                .placeholder_color(rgb(p.muted))
        })
        .popup_style(move |s| {
            s.bg(rgb(p.surface))
                .border_1()
                .border_color(rgb(p.border))
                .rounded(px(4.0))
                .p(px(4.0))
        })
        .list_style(|s| s.max_h(px(208.0)))
        .item_class(format!(
            "focus:bg-[#{focus:06x}] focus:text-[#{ink:06x}] disabled:opacity-50",
            focus = if p.high_contrast { p.action } else { 0xebf3fc },
            ink = if p.high_contrast {
                p.action_text
            } else {
                p.ink
            }
        ))
        .item_style(move |s| {
            s.min_h(px(32.0))
                .px_2()
                .justify_center()
                .rounded(px(2.0))
                .text_size(px(14.0))
                .text_color(rgb(p.ink))
        })
        .empty(
            text("No matching options")
                .p_2()
                .text_size(px(14.0))
                .text_color(rgb(p.muted)),
        )
        .trigger_button(
            view()
                .size(px(30.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(text("⌄").text_size(px(19.0)).text_color(rgb(p.muted))),
        )
        .on_change(move |values: &Vec<SharedString>| {
            if let Some(chosen) = values.first().cloned() {
                on_select(chosen.clone());
                if cfg!(windows) {
                    after_answer(move || {
                        // Announce only a user choice accepted by the controlled owner.
                        if value.get_untracked().as_ref() == Some(&chosen)
                            && let Some(option) = options
                                .get_untracked()
                                .into_iter()
                                .find(|item| item.value == chosen)
                        {
                            selected_announcement.set(format!("Selected: {}", option.title).into());
                        }
                    });
                }
            }
        });

    view()
        .gap_1()
        .child(fluent_label(label, false, disabled, None))
        .child(
            view()
                .min_w(px(0.0))
                .rounded(px(4.0))
                .border_1()
                .border_color(rgb(p.border))
                .focus_within(move |s| s.border_color(rgb(p.focus)))
                .bg(move || {
                    rgb(if disabled.get() {
                        p.disabled_surface
                    } else {
                        p.surface
                    })
                })
                .child(combobox),
        )
        .when(cfg!(windows), |field| {
            // UIA reports expansion but Narrator does not read the committed
            // option from just the native editor's value change.
            field.child(
                view()
                    .absolute()
                    .size(px(1.0))
                    .opacity(0.0)
                    .pointer_events(PointerEvents::None)
                    .role(AccessibilityRole::Summary)
                    .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                    .label(move || selected_announcement.get()),
            )
        })
}
