//! Fluent component prototype for Native Shell.

mod carousel;
mod dialog;
mod text_input;

use nsh_core::{element::desktop::window as app_window, prelude::*};

pub use carousel::{CarouselSlide, carousel};
pub use dialog::fluent_dialog;
pub use text_input::{TextInputOptions, text_input};

const INK: u32 = 0x242424;
const MUTED: u32 = 0x616161;
const BORDER: u32 = 0xd1d1d1;
const BRAND: u32 = 0x0f6cbd;
const WHITE: u32 = 0xffffff;

fn button(
    label: &'static str,
    primary: bool,
    enabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_core::element::View {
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
                BRAND
            } else {
                BORDER
            })
        })
        .bg(rgb(if primary { BRAND } else { WHITE }))
        .hover(move |style| style.bg(rgb(if primary { 0x115ea3 } else { 0xf5f5f5 })))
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
                .text_color(rgb(if primary { WHITE } else { INK })),
        )
}

fn section(title: &'static str, child: impl IntoElement) -> impl IntoElement {
    view()
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(rgb(0xe0e0e0))
        .bg(rgb(WHITE))
        .child(
            text(title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(18.0))
                .text_color(rgb(INK)),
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
            let open = signal(false);
            let dialog_trigger = element_ref();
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
                .bg(rgb(0xf5f5f5))
                .child(
                    text("Fluent on Native Shell")
                        .text_size(px(28.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(INK)),
                )
                .child(section(
                    "Dialog",
                    view().items_start().child(
                        button("Open dialog", true, true, move || open.set(true))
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
                                    .text_color(rgb(MUTED)),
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
                            .text_color(rgb(MUTED)),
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
            view().flex_1().child(gallery).child(fluent_dialog(
                open,
                "Publish changes?",
                "Your changes will be visible to everyone with access.",
                "Publish",
                dialog_trigger,
                move || open.set(false),
            ))
        })
}
