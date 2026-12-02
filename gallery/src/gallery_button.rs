//! Basic input → Button: the examples WinUI Gallery's Button page shows,
//! written against Fluent NSH's public button entries.

use nsh_core::{
    LineHeight,
    element::{ClipboardWrite, ImageSrc, svg},
    prelude::*,
};

use fluent_nsh::{
    controls::{
        ButtonAppearance, CheckboxState, fluent_button, fluent_button_with, fluent_checkbox,
    },
    theme::Palette,
};

const TEXT_LABEL: &str = "Standard button";
const GRAPHIC_LABEL: &str = "Graphic button";
// The card heading says the same words: the button needs its own name.
const GRAPHIC_NAME: &str = "Graphic button example";
const PRIMARY_LABEL: &str = "Primary style button";
const SUBTLE_LABEL: &str = "Subtle style button";
const STRETCHED_LABEL: &str = "This is some text that is too long to sit on one line beside the \
     page's margin";
const WRAPPED_LABEL: &str =
    "This is another sentence that needs more than one line inside a capped button";
const SECOND_WRAPPED_LABEL: &str =
    "A second capped button keeps the pair readable when the window is narrow";

/// The graphic example's picture: a bundled Fluent System Icon.
const GRAPHIC_ICON: &str = include_str!("../../assets/slide-multiple-20-regular.svg");
const CHEVRON_ICON: &str = include_str!("../../assets/chevron-down-16-regular.svg");
const COPY_ICON: &str = include_str!("../../assets/clipboard-task-20-regular.svg");

const MAX_BUTTON_WIDTH: f32 = 240.0;

/// The page's contents. The Gallery shell owns the heading, the scroll area
/// and its width, so this view only shows itself while Button is the page.
pub(super) fn button_page(active: impl Fn() -> bool + Copy + 'static, p: Palette) -> View {
    let hidden = move || !active();
    view()
        .w_full()
        .gap_4()
        .style_when(hidden, |style| style.hidden().invisible())
        .accessibility_elements_hidden(hidden)
        .child(intro(p))
        .child(text_example(p))
        .child(graphic_example(p))
        .child(style_example(p))
        .child(wrapping_example(p))
}

fn intro(p: Palette) -> impl IntoElement {
    view().gap_2().child(
        text(
            "A button starts an action: it answers the pointer, the keyboard and assistive \
             technology, and it dims when the action is unavailable. The examples below use \
             fluent_button for text and fluent_button_with for any other content.",
        )
        .text_size(px(14.0))
        .text_color(p.muted),
    )
}

fn example(
    title: &'static str,
    description: &'static str,
    p: Palette,
    body: impl IntoElement,
) -> impl IntoElement {
    view()
        .w_full()
        .gap_3()
        .p_4()
        .rounded(px(8.0))
        .border_1()
        .border_color(p.section_border)
        .bg(p.surface)
        .child(
            text(title)
                .role(AccessibilityRole::Header)
                .accessibility_level(2_u32)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.0))
                .text_color(p.ink),
        )
        .child(text(description).text_size(px(14.0)).text_color(p.muted))
        .child(body)
}

fn output(value: impl Fn() -> String + 'static, p: Palette) -> impl IntoElement {
    view()
        .w_full()
        .min_h(px(34.0))
        .px_3()
        .py_2()
        .rounded(px(4.0))
        .border_1()
        .border_color(p.section_border)
        .bg(p.canvas)
        .child(text(value).text_size(px(12.0)).text_color(p.ink))
}

fn clicks_text(label: &'static str, clicks: u32) -> String {
    match clicks {
        0 => "No clicks yet".to_owned(),
        1 => format!("You clicked: {label}"),
        count => format!("You clicked: {label} · {count} clicks"),
    }
}

fn text_example(p: Palette) -> impl IntoElement {
    let disabled = signal(false);
    let clicks = signal(0_u32);
    let snippet = move || text_button_snippet(disabled.get());
    example(
        "Text button",
        "A normal text button, with an option that disables it while it stays on screen.",
        p,
        view()
            .gap_4()
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_4()
                    .child(fluent_button(
                        TEXT_LABEL,
                        ButtonAppearance::Secondary,
                        computed(move || disabled.get()),
                        move || clicks.update(|count| *count = count.saturating_add(1)),
                    ))
                    .child(fluent_checkbox(
                        "Disable button",
                        computed(move || {
                            if disabled.get() {
                                CheckboxState::Checked
                            } else {
                                CheckboxState::Unchecked
                            }
                        }),
                        false,
                        move |state| disabled.set(state == CheckboxState::Checked),
                    )),
            )
            .child(output(move || clicks_text(TEXT_LABEL, clicks.get()), p))
            .child(source_panel(
                "Toggle text button source code",
                "Copy text button source code",
                snippet,
                p,
            )),
    )
}

fn graphic_example(p: Palette) -> impl IntoElement {
    let clicks = signal(0_u32);
    example(
        "Graphic button",
        "The same button with a picture instead of text: the content is any element, and the \
         accessible name is set separately.",
        p,
        view()
            .gap_4()
            .child(
                view().flex_row().items_center().gap_4().child(
                    fluent_button_with(
                        GRAPHIC_NAME.into(),
                        ButtonAppearance::Secondary,
                        false,
                        move || clicks.update(|count| *count = count.saturating_add(1)),
                        svg(ImageSrc::svg_markup(GRAPHIC_ICON))
                            .size(px(24.0))
                            .accessibility_elements_hidden(true),
                    )
                    .size(px(50.0)),
                ),
            )
            .child(output(move || clicks_text(GRAPHIC_LABEL, clicks.get()), p))
            .child(source_panel(
                "Toggle graphic button source code",
                "Copy graphic button source code",
                graphic_button_snippet,
                p,
            )),
    )
}

fn style_example(p: Palette) -> impl IntoElement {
    let last = signal("None yet");
    example(
        "Built-in styles",
        "Primary carries the page's main action; Subtle stays out of the way until the pointer \
         reaches it.",
        p,
        view()
            .gap_4()
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_4()
                    .child(fluent_button(
                        PRIMARY_LABEL,
                        ButtonAppearance::Primary,
                        false,
                        move || last.set(PRIMARY_LABEL),
                    ))
                    .child(fluent_button(
                        SUBTLE_LABEL,
                        ButtonAppearance::Subtle,
                        false,
                        move || last.set(SUBTLE_LABEL),
                    )),
            )
            .child(output(move || format!("Last activated: {}", last.get()), p))
            .child(source_panel(
                "Toggle built-in styles source code",
                "Copy built-in styles source code",
                style_snippet,
                p,
            )),
    )
}

fn wrapping_example(p: Palette) -> impl IntoElement {
    example(
        "Long text",
        "A button that fills the row gives its text the whole width; a capped button keeps a \
         readable measure and lets the sentence wrap.",
        p,
        view()
            .gap_4()
            .child(
                view()
                    .w_full()
                    .gap_2()
                    .child(
                        fluent_button(STRETCHED_LABEL, ButtonAppearance::Secondary, false, || {})
                            .w_full(),
                    )
                    .child(
                        fluent_button(
                            SECOND_WRAPPED_LABEL,
                            ButtonAppearance::Secondary,
                            false,
                            || {},
                        )
                        .w_full(),
                    ),
            )
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        fluent_button(WRAPPED_LABEL, ButtonAppearance::Secondary, false, || {})
                            .max_w(px(MAX_BUTTON_WIDTH)),
                    )
                    .child(
                        fluent_button(STRETCHED_LABEL, ButtonAppearance::Secondary, false, || {})
                            .max_w(px(MAX_BUTTON_WIDTH)),
                    ),
            )
            .child(source_panel(
                "Toggle long text source code",
                "Copy long text source code",
                wrapping_snippet,
                p,
            )),
    )
}

/// Reveal the example and its Copy action together.
fn source_panel(
    toggle_label: &'static str,
    copy_label: &'static str,
    snippet: impl Fn() -> String + Copy + 'static,
    p: Palette,
) -> impl IntoElement {
    let open = signal(false);
    let trigger = element_ref();
    let status = signal("");
    let copy = move || {
        let answer = set_clipboard(snippet());
        spawn(async move {
            status.set(match answer.await {
                ClipboardWrite::Written => "Copied to the clipboard",
                ClipboardWrite::Requested => "Clipboard write requested",
                ClipboardWrite::Failed => "Could not write to the clipboard",
            });
        });
    };
    view()
        .w_full()
        .gap_2()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .element_ref(&trigger)
                        .role(AccessibilityRole::Button)
                        .label(toggle_label)
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(open.get()),
                            ..Default::default()
                        })
                        .on_press(move || {
                            if open.get() {
                                trigger.focus();
                            }
                            open.update(|open| *open = !*open);
                        })
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .min_h(px(32.0))
                        .px_2()
                        .rounded(px(4.0))
                        .border_1()
                        .border_color(AdaptiveColor::TRANSPARENT)
                        .text_color(p.ink)
                        .hover(move |style| {
                            let style = style.bg(p.hover);
                            if p.high_contrast {
                                style.border_color(p.focus)
                            } else {
                                style
                            }
                        })
                        .focus_visible(move |style| {
                            style
                                .outline(px(2.0))
                                .outline_offset(px(2.0))
                                .outline_color(if p.high_contrast { p.focus } else { p.ink })
                        })
                        .child(
                            view()
                                .flex_none()
                                .pointer_events(PointerEvents::None)
                                .rotate(Radians(-std::f32::consts::FRAC_PI_2))
                                .style_when(open, |style| style.rotate(Radians(0.0)))
                                .accessibility_elements_hidden(true)
                                .child(
                                    svg(ImageSrc::svg_markup(CHEVRON_ICON))
                                        .size(px(12.0))
                                        .flex_none(),
                                ),
                        )
                        .child(
                            text("Source code")
                                .text_size(px(14.0))
                                .accessibility_elements_hidden(true),
                        ),
                )
                .child(when(open, move || {
                    fluent_button_with(
                        copy_label.into(),
                        ButtonAppearance::Subtle,
                        false,
                        copy,
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                svg(ImageSrc::svg_markup(COPY_ICON))
                                    .size(px(16.0))
                                    .flex_none()
                                    .accessibility_elements_hidden(true),
                            )
                            .child(text("Copy").text_size(px(14.0))),
                    )
                    .px_2()
                    .min_w(px(88.0))
                }))
                .child(when(open, move || {
                    text(move || status.get())
                        .text_size(px(12.0))
                        .text_color(p.muted)
                })),
        )
        .child(when(open, move || {
            view()
                .w_full()
                .p_3()
                .rounded(px(4.0))
                .border_1()
                .border_color(p.section_border)
                .bg(p.canvas)
                .child(
                    text(snippet)
                        .font_family("Cascadia Mono")
                        .line_height(LineHeight::Multiple(1.45))
                        .text_size(px(12.0))
                        .text_color(p.ink),
                )
        }))
}

fn text_button_snippet(disabled: bool) -> String {
    format!(
        r#"use fluent_nsh::controls::{{ButtonAppearance, CheckboxState, fluent_button, fluent_checkbox}};
use nsh_core::prelude::*;

fn example() -> impl IntoElement {{
    let disabled = signal({disabled});
    let clicks = signal(0_u32);

    view()
        .gap_4()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_4()
                .child(fluent_button(
                    {TEXT_LABEL:?},
                    ButtonAppearance::Secondary,
                    computed(move || disabled.get()),
                    move || clicks.update(|count| *count = count.saturating_add(1)),
                ))
                .child(fluent_checkbox(
                    "Disable button",
                    computed(move || if disabled.get() {{
                        CheckboxState::Checked
                    }} else {{
                        CheckboxState::Unchecked
                    }}),
                    false,
                    move |state| disabled.set(state == CheckboxState::Checked),
                )),
        )
        .child(text(move || match clicks.get() {{
            0 => "No clicks yet".to_owned(),
            1 => "You clicked: {TEXT_LABEL}".to_owned(),
            count => format!("You clicked: {TEXT_LABEL} · {{count}} clicks"),
        }}))
}}
"#
    )
}

fn graphic_button_snippet() -> String {
    format!(
        r#"use fluent_nsh::{{
    controls::{{ButtonAppearance, fluent_button_with}},
    icons::{{IconStyle, icon_variant}},
}};
use nsh_core::{{element::{{ImageSrc, svg}}, prelude::*}};

fn example() -> impl IntoElement {{
    let clicks = signal(0_u32);
    let icon = icon_variant("slide_multiple", 20, IconStyle::Regular, None)
        .expect("the slide icon is bundled")
        .svg_markup()
        .expect("the bundled SVG is valid");

    view()
        .gap_4()
        .child(
            fluent_button_with(
                {GRAPHIC_NAME:?}.into(),
                ButtonAppearance::Secondary,
                false,
                move || clicks.update(|count| *count = count.saturating_add(1)),
                svg(ImageSrc::svg_markup(&icon))
                    .size(px(24.0))
                    .accessibility_elements_hidden(true),
            )
            .size(px(50.0)),
        )
        .child(text(move || match clicks.get() {{
            0 => "No clicks yet".to_owned(),
            1 => "You clicked: {GRAPHIC_LABEL}".to_owned(),
            count => format!("You clicked: {GRAPHIC_LABEL} · {{count}} clicks"),
        }}))
}}
"#
    )
}

fn style_snippet() -> String {
    format!(
        r#"use fluent_nsh::controls::{{ButtonAppearance, fluent_button}};
use nsh_core::prelude::*;

fn example() -> impl IntoElement {{
    let last = signal("None yet");
    view()
        .gap_4()
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_4()
                .child(fluent_button(
                    {PRIMARY_LABEL:?},
                    ButtonAppearance::Primary,
                    false,
                    move || last.set({PRIMARY_LABEL:?}),
                ))
                .child(fluent_button(
                    {SUBTLE_LABEL:?},
                    ButtonAppearance::Subtle,
                    false,
                    move || last.set({SUBTLE_LABEL:?}),
                )),
        )
        .child(text(move || format!("Last activated: {{}}", last.get())))
}}
"#
    )
}

fn wrapping_snippet() -> String {
    format!(
        r#"use fluent_nsh::controls::{{ButtonAppearance, fluent_button}};
use nsh_core::prelude::*;

fn example() -> impl IntoElement {{
    view()
        .gap_4()
        .child(
            view()
                .w_full()
                .gap_2()
                .child(fluent_button(
                    {STRETCHED_LABEL:?},
                    ButtonAppearance::Secondary, false, || {{}},
                ).w_full())
                .child(fluent_button(
                    {SECOND_WRAPPED_LABEL:?},
                    ButtonAppearance::Secondary, false, || {{}},
                ).w_full()),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(fluent_button(
                    {WRAPPED_LABEL:?},
                    ButtonAppearance::Secondary, false, || {{}},
                ).max_w(px({MAX_BUTTON_WIDTH:?})))
                .child(fluent_button(
                    {STRETCHED_LABEL:?},
                    ButtonAppearance::Secondary, false, || {{}},
                ).max_w(px({MAX_BUTTON_WIDTH:?}))),
        )
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_snippet_follows_the_disable_option() {
        let enabled = text_button_snippet(false);
        let disabled = text_button_snippet(true);
        assert!(enabled.contains(TEXT_LABEL));
        assert!(enabled.contains("ButtonAppearance::Secondary"));
        assert!(
            enabled.contains("let disabled = signal(false);"),
            "{enabled}"
        );
        assert!(
            disabled.contains("let disabled = signal(true);"),
            "{disabled}"
        );
    }

    #[test]
    fn every_snippet_uses_a_public_button_entry() {
        for snippet in [
            text_button_snippet(true),
            graphic_button_snippet(),
            style_snippet(),
            wrapping_snippet(),
        ] {
            assert!(
                snippet.contains("fluent_button(") || snippet.contains("fluent_button_with("),
                "{snippet}"
            );
        }
        assert!(graphic_button_snippet().contains(&format!("{GRAPHIC_NAME:?}.into()")));
        assert!(style_snippet().contains("ButtonAppearance::Primary"));
        assert!(wrapping_snippet().contains(&format!("px({MAX_BUTTON_WIDTH:?})")));
    }

    #[test]
    fn the_output_line_names_the_count_only_after_the_first_click() {
        assert_eq!(clicks_text(TEXT_LABEL, 0), "No clicks yet");
        assert_eq!(clicks_text(TEXT_LABEL, 1), "You clicked: Standard button");
        assert_eq!(
            clicks_text(TEXT_LABEL, 3),
            "You clicked: Standard button · 3 clicks"
        );
    }
}
