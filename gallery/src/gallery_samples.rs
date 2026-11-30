//! Shared sample wiring for both native Gallery entry points.

use nsh_core::prelude::*;

use fluent_nsh::{
    CarouselSlide, TextInputOptions, carousel,
    controls::{ButtonAppearance, fluent_button},
    fluent_dialog_with_focus_return, text_input_with_focus,
    theme::FluentTheme,
};

const DIALOG_TRIGGER_LABEL: &str = "Open dialog";

pub(crate) fn with_dialog_demo<T: IntoElement>(
    content: impl FnOnce(nsh_core::element::View) -> T,
) -> impl IntoElement {
    let open = signal(false);
    let dialog_trigger = element_ref();
    let dialog_returned = signal(false);
    let trigger = view().items_start().child(
        fluent_button(
            DIALOG_TRIGGER_LABEL,
            ButtonAppearance::Primary,
            false,
            move || {
                dialog_returned.set(false);
                open.set(true);
            },
        )
        .element_ref(&dialog_trigger),
    );
    view()
        .flex_1()
        .min_h(px(0.0))
        .child(
            view()
                .flex_1()
                .min_h(px(0.0))
                .accessibility_elements_hidden(move || open.get())
                .child(content(trigger)),
        )
        .when(cfg!(windows), |root| {
            // Keep the live region on the Gallery's native window so
            // Narrator receives it after the modal is gone.
            root.child(
                view()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(px(1.0))
                    .opacity(0.0)
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(move || open.get())
                    .role(AccessibilityRole::Summary)
                    .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                    .label(move || {
                        if dialog_returned.get() {
                            DIALOG_TRIGGER_LABEL
                        } else {
                            ""
                        }
                    }),
            )
        })
        .child(fluent_dialog_with_focus_return(
            open,
            "Publish changes?",
            "Your changes will be visible to everyone with access.",
            "Publish",
            dialog_trigger,
            move || open.set(false),
            move || dialog_returned.set(true),
        ))
}

pub(crate) fn text_input_demo() -> impl IntoElement {
    let palette = FluentTheme::current().palette();
    let name = signal(String::new());
    let submitted = signal(String::new());
    let selection = signal((0, 0));
    let masked = signal(false);
    let focused = signal(None);
    // Native editors receive editing keys directly. The window shortcut is
    // only allowed to change the sample when one of its editors has focus.
    on_key("f2", move |_| {
        if focused.get().is_some() {
            masked.update(|masked| *masked = !*masked);
        }
    });
    view()
        .gap_2()
        .child(text_input_with_focus(
            "Display name",
            "Enter a display name",
            name,
            TextInputOptions {
                masked: masked.into(),
                ..Default::default()
            },
            focused,
            move |range| selection.set(range),
            move |value| submitted.set(value.to_owned()),
        ))
        .child(
            view()
                .flex_row()
                .gap_3()
                .items_center()
                .child(fluent_button(
                    "Toggle masking",
                    ButtonAppearance::Secondary,
                    false,
                    move || masked.update(|masked| *masked = !*masked),
                ))
                .child(
                    text(move || {
                        let (start, end) = selection.get();
                        format!("Selection {start}–{end}")
                    })
                    .text_size(px(13.0))
                    .text_color(palette.muted),
                ),
        )
        .child(
            text(move || {
                if masked.get() {
                    "Submitted value hidden".to_owned()
                } else {
                    format!("Submitted: {}", submitted.get())
                }
            })
            .text_size(px(13.0))
            .text_color(palette.muted),
        )
}

pub(crate) fn carousel_demo() -> impl IntoElement {
    carousel(vec![
        CarouselSlide::new("Design", "Build a clear visual hierarchy.", 0xe6f2fb),
        CarouselSlide::new("Develop", "Compose native controls and layouts.", 0xe8f5ec),
        CarouselSlide::new("Validate", "Check interaction and accessibility.", 0xf4ecfa),
    ])
}
