use std::rc::Rc;

use nsh_core::{
    element::{ClipboardWrite, ImageSrc, Memo, input, svg},
    prelude::*,
};

use crate::{
    accessibility::Palette,
    icons::{IconDirection, IconStyle, IconVariant, icon_catalog},
};

const SIZES: [u16; 8] = [10, 12, 16, 20, 24, 28, 32, 48];
const STYLES: [IconStyle; 4] = [
    IconStyle::Regular,
    IconStyle::Filled,
    IconStyle::Light,
    IconStyle::Color,
];
const EMPTY_SVG: &str = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1 1'/>";

pub(super) fn icon_browser(
    heading: ElementRef,
    active: impl Fn() -> bool + Copy + 'static,
    p: Palette,
) -> View {
    let query = signal(String::new());
    let style = signal(None::<IconStyle>);
    let size = signal(None::<u16>);
    let width = signal(0.0_f32);
    let copy_status = signal(String::new());
    let list_ref = element_ref();
    let results = computed(move || {
        if !active() {
            return Rc::new(Vec::new());
        }
        let query = query.with(|q| q.to_ascii_lowercase());
        let words: Vec<_> = query
            .split(|c: char| c.is_whitespace() || c == '_' || c == '-')
            .filter(|word| !word.is_empty())
            .collect();
        let style = style.get();
        let size = size.get();
        Rc::new(
            icon_catalog()
                .iter()
                .enumerate()
                .filter_map(|(index, icon)| {
                    matches_icon(icon, &words, style, size).then_some(index)
                })
                .collect::<Vec<_>>(),
        )
    });
    effect(move || {
        if active() {
            query.with(|_| {});
            style.get();
            size.get();
            after_answer(move || list_ref.scroll_to_offset(px(0.0), false));
        }
    });
    let columns = move || ((width.get() + 8.0) / 176.0).floor().clamp(1.0, 6.0) as u32;
    view()
        .flex_1()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .w_full()
        .max_w(px(1040.0))
        .self_center()
        .px_6()
        .pt_6()
        .pb_4()
        .gap_2()
        .style_when(move || !active(), |s| s.hidden())
        .accessibility_elements_hidden(move || !active())
        .child(
            text("Icons")
                .element_ref(&heading)
                .focusable(true)
                .role(AccessibilityRole::Header)
                .accessibility_level(1_u32)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(32.0))
                .text_color(rgb(p.ink)),
        )
        .child(
            text("Fluent System Icons · Select a variant to copy its Rust lookup.")
                .text_size(px(14.0))
                .text_color(rgb(p.muted)),
        )
        .child(
            input()
                .label("Search icons")
                .role(AccessibilityRole::Search)
                .placeholder("Search by name, e.g. arrow left")
                .value(query)
                .on_change(move |value: &str| {
                    copy_status.set(String::new());
                    query.set(value.to_owned());
                })
                .w_full()
                .max_w(px(400.0))
                .h(px(34.0))
                .px_3()
                .border_1()
                .rounded(px(4.0))
                .border_color(rgb(p.border))
                .focus(|s| s.border_color(rgb(p.focus)))
                .bg(rgb(p.surface))
                .text_color(rgb(p.ink))
                .placeholder_color(rgb(p.muted)),
        )
        .child(
            filter_row("Style", p)
                .child(chip(
                    "All styles".into(),
                    move || style.get().is_none(),
                    move || {
                        copy_status.set(String::new());
                        style.set(None);
                    },
                    p,
                ))
                .children(STYLES.into_iter().map(move |value| {
                    chip(
                        value.label().into(),
                        move || style.get() == Some(value),
                        move || {
                            copy_status.set(String::new());
                            style.set(Some(value));
                        },
                        p,
                    )
                })),
        )
        .child(
            filter_row("Size", p)
                .child(chip(
                    "All sizes".into(),
                    move || size.get().is_none(),
                    move || {
                        copy_status.set(String::new());
                        size.set(None);
                    },
                    p,
                ))
                .children(SIZES.into_iter().map(move |value| {
                    chip(
                        format!("{value} DIP"),
                        move || size.get() == Some(value),
                        move || {
                            copy_status.set(String::new());
                            size.set(Some(value));
                        },
                        p,
                    )
                })),
        )
        .child(
            text(move || {
                let count = results.with(|list| list.len());
                match count {
                    0 => "No matching icons".to_owned(),
                    1 => "1 variant".to_owned(),
                    _ => format!("{count} variants"),
                }
            })
            .text_size(px(13.0))
            .text_color(rgb(p.muted)),
        )
        .child(
            text(move || copy_status.get())
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                .text_size(px(13.0))
                .text_color(rgb(p.ink)),
        )
        .child(
            virtual_list(
                move || results.with(|list| list.len()),
                move |at| {
                    let icon_index =
                        computed(move || results.with(|list| list.get(at.index()).copied()));
                    icon_tile(icon_index, copy_status, p)
                },
            )
            .element_ref(&list_ref)
            .flex_1()
            .min_h(px(0.0))
            .on_layout(move |frame: &Bounds<Points>| {
                let measured = frame.size.width.0;
                if width.get() != measured {
                    width.set(measured);
                }
            })
            .columns(columns)
            .row_gap(px(8.0))
            .column_gap(px(8.0))
            .estimated_item_size(px(112.0)),
        )
}

fn matches_icon(
    icon: &IconVariant,
    words: &[&str],
    style: Option<IconStyle>,
    size: Option<u16>,
) -> bool {
    style.is_none_or(|value| icon.style == value)
        && size.is_none_or(|value| icon.size == value)
        && words.iter().all(|word| icon.name.contains(word))
}

fn filter_row(label: &'static str, p: Palette) -> View {
    view().flex_row().flex_wrap().items_center().gap_1().child(
        text(label)
            .text_size(px(13.0))
            .text_color(rgb(p.muted))
            .w(px(38.0)),
    )
}

fn chip(
    label: String,
    selected: impl Fn() -> bool + Copy + 'static,
    action: impl Fn() + 'static,
    p: Palette,
) -> View {
    view()
        .flex_none()
        .h(px(28.0))
        .px_2()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .border_1()
        .border_color(rgb(p.border))
        .bg(move || rgb(if selected() { p.action } else { p.surface }))
        .focus_visible(move |s| s.outline(px(2.0)).outline_color(rgb(p.focus)))
        .role(AccessibilityRole::Button)
        .label(label.clone())
        .accessibility_state(move || AccessibilityState {
            pressed: Some(if selected() {
                nsh_core::Checked::True
            } else {
                nsh_core::Checked::False
            }),
            ..Default::default()
        })
        .on_press(action)
        .child(
            text(label)
                .text_size(px(12.0))
                .text_color(move || rgb(if selected() { p.action_text } else { p.ink })),
        )
}

fn icon_tile(index: Memo<Option<usize>>, copy_status: Signal<String>, p: Palette) -> View {
    let icon = move || index.get().map(|index| icon_catalog()[index]);
    view()
        .h(px(112.0))
        .min_w(px(0.0))
        .p_2()
        .justify_center()
        .items_center()
        .gap_1()
        .rounded(px(6.0))
        .border_1()
        .border_color(rgb(p.border))
        .bg(rgb(p.surface))
        .hover(move |s| s.bg(rgb(p.hover)))
        .focus_visible(move |s| {
            s.outline(px(2.0))
                .outline_offset(px(-2.0))
                .outline_color(rgb(p.focus))
        })
        .role(AccessibilityRole::Button)
        .label(move || {
            icon().map_or_else(String::new, |icon| {
                format!("Copy {}, {}", display_name(icon), detail(icon))
            })
        })
        .on_press(move || {
            let Some(icon) = icon() else {
                return;
            };
            let answer = set_clipboard(rust_lookup(icon));
            spawn(async move {
                let message = match answer.await {
                    ClipboardWrite::Written => {
                        format!("Copied {} · {}", display_name(icon), detail(icon))
                    }
                    ClipboardWrite::Requested => "Clipboard write requested".into(),
                    ClipboardWrite::Failed => "Could not write to the clipboard".into(),
                };
                copy_status.set(message);
            });
        })
        .child(
            view().size(px(48.0)).items_center().justify_center().child(
                svg(move || {
                    icon().and_then(|icon| icon.svg_markup().ok()).map_or_else(
                        || ImageSrc::svg_markup(EMPTY_SVG),
                        |markup| ImageSrc::svg_markup(&markup),
                    )
                })
                .size(move || px(icon().map_or(0.0, |icon| f32::from(icon.size))))
                .text_color(rgb(p.ink))
                .accessibility_elements_hidden(true),
            ),
        )
        .child(
            text(move || icon().map_or_else(String::new, display_name))
                .w_full()
                .text_center()
                .truncate()
                .text_size(px(13.0))
                .text_color(rgb(p.ink)),
        )
        .child(
            text(move || icon().map_or_else(String::new, detail))
                .text_size(px(11.0))
                .text_color(rgb(p.muted)),
        )
}

fn display_name(icon: IconVariant) -> String {
    icon.name.replace('_', " ")
}

fn detail(icon: IconVariant) -> String {
    let direction = match icon.direction {
        Some(IconDirection::Ltr) => " · LTR",
        Some(IconDirection::Rtl) => " · RTL",
        None => "",
    };
    format!("{} DIP · {}{}", icon.size, icon.style.label(), direction)
}

fn rust_lookup(icon: IconVariant) -> String {
    let direction = match icon.direction {
        Some(IconDirection::Ltr) => "Some(fluent_nsh::icons::IconDirection::Ltr)",
        Some(IconDirection::Rtl) => "Some(fluent_nsh::icons::IconDirection::Rtl)",
        None => "None",
    };
    format!(
        r#"fluent_nsh::icons::icon_variant({:?}, {}, fluent_nsh::icons::IconStyle::{}, {})
    .expect("exact Fluent icon variant")
    .svg_markup()?"#,
        icon.name,
        icon.size,
        icon.style.label(),
        direction
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::icon_variant;

    #[test]
    fn copied_lookup_includes_direction_and_uses_the_exact_variant() {
        let icon = icon_variant(
            "clipboard_task_list",
            20,
            IconStyle::Regular,
            Some(IconDirection::Rtl),
        )
        .unwrap();
        assert_eq!(
            rust_lookup(icon),
            r#"fluent_nsh::icons::icon_variant("clipboard_task_list", 20, fluent_nsh::icons::IconStyle::Regular, Some(fluent_nsh::icons::IconDirection::Rtl))
    .expect("exact Fluent icon variant")
    .svg_markup()?"#,
        );
    }

    #[test]
    fn filtering_respects_words_and_exact_size_and_style() {
        let icon = icon_variant("arrow_down", 32, IconStyle::Light, None).unwrap();
        assert!(matches_icon(
            &icon,
            &["arrow", "down"],
            Some(IconStyle::Light),
            Some(32)
        ));
        assert!(!matches_icon(&icon, &["arrow", "up"], None, None));
        assert!(!matches_icon(
            &icon,
            &["arrow"],
            Some(IconStyle::Regular),
            None
        ));
        assert!(!matches_icon(&icon, &[], None, Some(20)));
    }
}
