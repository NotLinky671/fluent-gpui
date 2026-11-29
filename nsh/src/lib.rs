//! Fluent component prototype for Native Shell.

mod accessibility;
mod carousel;
pub mod component_gallery;
pub mod controls;
mod dialog;
mod text_input;

use nsh_core::{element::desktop::window as app_window, prelude::*};

use accessibility::Accessibility;

pub use carousel::{CarouselSlide, carousel};
pub use dialog::fluent_dialog;
pub use text_input::{TextInputOptions, text_input};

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
            let open = signal(false);
            const DIALOG_TRIGGER_LABEL: &str = "Open dialog";
            let dialog_trigger = element_ref();
            let dialog_returned = signal(false);
            let name = signal(String::new());
            let submitted = signal(String::new());
            let selection = signal((0, 0));
            let masked = signal(false);
            on_key("f2", move |_| {
                if !open.get() {
                    masked.update(|masked| *masked = !*masked);
                }
            });
            let gallery = view()
                .flex_1()
                .accessibility_elements_hidden(move || open.get())
                .p_6()
                .gap_4()
                .bg(rgb(palette.canvas))
                .child(
                    text("Fluent on Native Shell")
                        .text_size(px(28.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette.ink)),
                )
                .child(section(
                    "Dialog",
                    view().items_start().child(
                        button(DIALOG_TRIGGER_LABEL, true, true, move || {
                            dialog_returned.set(false);
                            open.set(true);
                        })
                        .element_ref(&dialog_trigger),
                    ),
                ))
                .child(section(
                    "TextInput",
                    view()
                        .gap_2()
                        .child(text_input(
                            "Display name",
                            "Enter a display name",
                            name,
                            TextInputOptions {
                                masked: masked.into(),
                                ..Default::default()
                            },
                            move |range| selection.set(range),
                            move |value| submitted.set(value.to_owned()),
                        ))
                        .child(
                            view()
                                .flex_row()
                                .gap_3()
                                .items_center()
                                .child(button("Toggle masking", false, true, move || {
                                    masked.update(|masked| *masked = !*masked)
                                }))
                                .child(
                                    text(move || {
                                        let (start, end) = selection.get();
                                        format!("Selection {start}–{end}")
                                    })
                                    .text_size(px(13.0))
                                    .text_color(rgb(palette.muted)),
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
                            .text_color(rgb(palette.muted)),
                        ),
                ))
                .child(section(
                    "Carousel",
                    carousel(vec![
                        CarouselSlide::new("Design", "Build a clear visual hierarchy.", 0xe6f2fb),
                        CarouselSlide::new(
                            "Develop",
                            "Compose native controls and layouts.",
                            0xe8f5ec,
                        ),
                        CarouselSlide::new(
                            "Validate",
                            "Check interaction and accessibility.",
                            0xf4ecfa,
                        ),
                    ]),
                ));
            view()
                .flex_1()
                .child(gallery)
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
                .child(dialog::fluent_dialog_with_focus_return(
                    open,
                    "Publish changes?",
                    "Your changes will be visible to everyone with access.",
                    "Publish",
                    dialog_trigger,
                    move || open.set(false),
                    move || dialog_returned.set(true),
                ))
        })
}
