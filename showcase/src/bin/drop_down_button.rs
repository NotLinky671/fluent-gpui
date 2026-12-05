//! The DropDownButton specimen.
//!
//! WinUI Gallery's DropDownButton page: a text trigger and an icon trigger,
//! both opening the same command menu, with a switch that disables them.

use fluent_nsh::{
    controls::{
        ButtonAppearance, CheckboxState, fluent_button, fluent_checkbox, fluent_drop_down_button,
        fluent_drop_down_icon_button, fluent_menu_item, fluent_menu_item_with_icon, fluent_switch,
    },
    icons::{IconStyle, icon_variant},
    theme::{Appearance, FluentTheme, Palette},
    window::{FluentAppOptions, FluentAppRoot, FluentWindowOptions, fluent_window, run_fluent_app},
};
use fluent_nsh_showcase::{specimen, specimen_theme_with_appearance};
use nsh_core::{element::ImageSrc, prelude::*};

const GEAR: &str = include_str!("../../../assets/settings-20-regular.svg");

/// The three commands every flyout on this page carries.
fn commands(with_icons: bool, pick: impl Fn(&'static str) + Clone + 'static) -> impl IntoElement {
    let mut menu = view().flex_col();
    for (label, icon) in [
        ("Send", "send"),
        ("Reply", "arrow_reply"),
        ("Reply all", "arrow_reply_all"),
    ] {
        let pick = pick.clone();
        let select = move || pick(label);
        menu = menu.child(if with_icons {
            let markup = icon_variant(icon, 16, IconStyle::Regular, None)
                .expect("pinned 16 DIP menu icon")
                .svg_markup()
                .expect("valid pinned menu SVG");
            fluent_menu_item_with_icon(
                label,
                false,
                select,
                svg(ImageSrc::svg_markup(&markup)).size(px(16.0)),
            )
        } else {
            fluent_menu_item(label, false, select)
        });
    }
    menu
}

fn text_case(
    palette: Palette,
    disabled: Signal<bool>,
    state: Signal<SharedString>,
) -> impl IntoElement {
    let output = signal(SharedString::from("No action yet"));
    view()
        .items_start()
        .gap_2()
        .child(fluent_drop_down_button(
            "Email actions",
            computed(move || disabled.get()),
            None,
            false,
            move |open: bool| {
                state.set(SharedString::from(if open {
                    "Expanded"
                } else {
                    "Collapsed"
                }))
            },
            commands(false, move |label| output.set(SharedString::from(label))),
        ))
        .child(
            text(move || output.get())
                .text_size(px(14.0))
                .text_color(palette.muted),
        )
}

fn icon_case(disabled: Signal<bool>) -> impl IntoElement {
    let output = signal(SharedString::from("No action yet"));
    view()
        .items_start()
        .gap_2()
        .child(fluent_drop_down_icon_button(
            "More actions",
            move || {
                svg(ImageSrc::svg_markup(GEAR))
                    .size(px(20.0))
                    .into_element()
            },
            computed(move || disabled.get()),
            None,
            false,
            move |_open: bool| {},
            commands(true, move |label| output.set(SharedString::from(label))),
        ))
}

// A colored backing makes the material visible without changing the normal
// WinUI-style specimen or the application's real transparency preference.
fn material_preview() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(4.0))
        .child(fluent_drop_down_button(
            "Email actions",
            false,
            None,
            false,
            |_| {},
            commands(false, |_| {}),
        ))
        .child(
            view()
                .flex_row()
                .h(px(132.0))
                .child(
                    view()
                        .w(px(50.0))
                        .h_full()
                        .bg(AdaptiveColor::rgb(0x0078d4, 0x0078d4)),
                )
                .child(
                    view()
                        .w(px(110.0))
                        .h_full()
                        .bg(AdaptiveColor::rgb(0x9254de, 0x9254de)),
                )
                .child(
                    view()
                        .w(px(90.0))
                        .h_full()
                        .bg(AdaptiveColor::rgb(0x00a890, 0x00a890)),
                )
                .accessibility_elements_hidden(true),
        )
}

fn controlled_preview() -> impl IntoElement {
    let open = signal(true);
    let accept_close = signal(false);
    let close_requests = signal(0);
    let selected = signal(false);
    view()
        .items_start()
        .gap_4()
        .child(fluent_drop_down_button(
            "Controlled disabled",
            true,
            computed(move || Some(open.get())),
            false,
            move |next| {
                if !next {
                    close_requests.update(|count| *count += 1);
                    if accept_close.get_untracked() {
                        open.set(false);
                    }
                }
            },
            view()
                .flex_col()
                .child(fluent_menu_item("Unavailable", true, || {}))
                .child(fluent_menu_item("Command", false, move || {
                    selected.set(true)
                })),
        ))
        .child(text(move || {
            format!("Close requests: {}", close_requests.get())
        }))
        .child(text(move || {
            if selected.get() {
                "Command performed"
            } else {
                "No command"
            }
        }))
        .child(fluent_button(
            "Accept closing",
            ButtonAppearance::Default,
            false,
            move || accept_close.set(true),
        ))
}

fn theme_switch(appearance: Signal<Appearance>, theme: FluentTheme) -> impl IntoElement {
    fluent_switch(
        "Dark theme",
        computed(dark),
        theme.palette().high_contrast,
        move |checked| {
            appearance.set(if checked {
                Appearance::Dark
            } else {
                Appearance::Light
            });
        },
    )
}

#[component]
fn DropDownButtonSpecimen() -> impl IntoElement {
    let (theme, appearance) = specimen_theme_with_appearance();
    fluent_window(
        "main",
        "DropDownButton",
        FluentWindowOptions::default(),
        theme,
        move || {
            if std::env::args_os().any(|arg| arg == "--controlled-preview") {
                return specimen(controlled_preview()).into_element();
            }
            if std::env::args_os().any(|arg| arg == "--material-preview") {
                return specimen(
                    view()
                        .items_start()
                        .gap_4()
                        .child(material_preview())
                        .child(theme_switch(appearance, theme)),
                )
                .into_element();
            }
            let palette = FluentTheme::current().palette();
            let disabled = signal(false);
            let state = signal(SharedString::from("Collapsed"));
            specimen(
                view().gap(px(24.0)).child(
                    view()
                        .items_start()
                        .gap(px(16.0))
                        .child(text_case(palette, disabled, state))
                        .child(icon_case(disabled))
                        .child(
                            text(move || state.get())
                                .text_size(px(14.0))
                                .text_color(palette.muted),
                        )
                        .child(fluent_checkbox(
                            "Disable buttons",
                            computed(move || {
                                if disabled.get() {
                                    CheckboxState::Checked
                                } else {
                                    CheckboxState::Unchecked
                                }
                            }),
                            false,
                            move |checked| {
                                disabled.set(checked == CheckboxState::Checked);
                            },
                        ))
                        .child(theme_switch(appearance, theme)),
                ),
            )
            .into_element()
        },
    )
}

#[cfg(any(windows, target_os = "macos"))]
fn main() -> impl std::process::Termination {
    run_fluent_app(
        FluentAppRoot::of::<DropDownButtonSpecimen>(),
        FluentAppOptions {
            title: "DropDownButton".to_owned(),
            app_id: "dev.fluent.nsh.showcase.drop-down-button".to_owned(),
            size: (900, 640),
            ..Default::default()
        },
    )
}

#[cfg(not(any(windows, target_os = "macos")))]
fn main() {
    eprintln!("This specimen runs on the Native Shell Windows and macOS backends.");
}
