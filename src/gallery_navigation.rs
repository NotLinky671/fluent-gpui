use nsh_base::tooltip;
use nsh_core::{
    AccessibilityCurrent, PointerEvents,
    color::rgba,
    desktop::{Backdrop, TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::{ImageSrc, KeyOptions, Memo, StyleRefinement, desktop::title_bar, input, svg},
    keymap::When,
    prelude::*,
};

use crate::{
    accessibility::Palette,
    gallery_backdrop::BackdropSettings,
    gallery_icons::icon_browser,
    gallery_settings::settings_page,
    icons::{CHROME_APPS_SVG, CHROME_BACK_SVG, CHROME_NAVIGATION_SVG},
};

const TITLE: &str = "Fluent NSH Gallery";
const TITLE_BAR_HEIGHT: f32 = 48.0;
// WinUI NavigationView defaults, in logical pixels.
const PANE_WIDTH: f32 = 320.0;
const RAIL_WIDTH: f32 = 48.0;
const COMPACT_THRESHOLD: f32 = 641.0;
const EXPANDED_THRESHOLD: f32 = 1008.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PaneMode {
    Minimal,
    Compact,
    Expanded,
}

// WinUI SubtleFillColorSecondary.
const NAVIGATION_HOVER_FILL: AdaptiveColor = AdaptiveColor {
    light: rgba(0x00000009).to_hsla(),
    dark: rgba(0xffffff0f).to_hsla(),
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Page {
    Overview,
    Button,
    Checkbox,
    RadioGroup,
    Switch,
    TextInput,
    Feedback,
    Dialog,
    Carousel,
    Icons,
    Settings,
}

impl Page {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Button => "Button",
            Self::Checkbox => "Checkbox",
            Self::RadioGroup => "RadioGroup",
            Self::Switch => "Switch",
            Self::TextInput => "TextInput",
            Self::Feedback => "Feedback form",
            Self::Dialog => "Dialog",
            Self::Carousel => "Carousel",
            Self::Icons => "Icons",
            Self::Settings => "Settings",
        }
    }

    fn sidebar_icon(self) -> &'static str {
        match self {
            Self::Overview => include_str!("../assets/home-20-regular.svg"),
            Self::Button => include_str!("../assets/button-20-regular.svg"),
            Self::Checkbox => include_str!("../assets/checkbox-checked-20-regular.svg"),
            Self::RadioGroup => include_str!("../assets/radio-button-20-regular.svg"),
            Self::Switch => include_str!("../assets/toggle-right-20-regular.svg"),
            Self::TextInput => include_str!("../assets/textbox-20-regular.svg"),
            Self::Feedback => include_str!("../assets/clipboard-task-20-regular.svg"),
            Self::Dialog => include_str!("../assets/window-apps-20-regular.svg"),
            Self::Carousel => include_str!("../assets/slide-multiple-20-regular.svg"),
            Self::Icons => include_str!("../assets/apps-20-regular.svg"),
            Self::Settings => include_str!("../assets/settings-20-regular.svg"),
        }
    }

    fn matches(self, query: &str) -> bool {
        let keywords = match self {
            Self::Overview => "home all samples",
            Self::Button => "action appearance",
            Self::Checkbox => "check box mixed selection",
            Self::RadioGroup => "radio group radio button selection",
            Self::Switch => "toggle setting",
            Self::TextInput => "text input editor password",
            Self::Feedback => "field label textarea text area combobox combo box form validation",
            Self::Dialog => "modal overlay",
            Self::Carousel => "slides animation",
            Self::Icons => "fluent system symbols svg graphics",
            Self::Settings => return false,
        };
        let name = self.name().to_ascii_lowercase();
        query
            .split_whitespace()
            .all(|word| name.contains(word) || keywords.contains(word))
    }
}

const GROUPS: &[(&str, &[Page])] = &[
    ("", &[Page::Overview]),
    (
        "Controls",
        &[Page::Button, Page::Checkbox, Page::RadioGroup, Page::Switch],
    ),
    ("Forms", &[Page::TextInput, Page::Feedback]),
    ("Overlays", &[Page::Dialog]),
    ("Content", &[Page::Carousel, Page::Icons]),
];

pub(super) fn window_attributes(backdrop: Backdrop) -> WindowAttributes {
    let mut title_bar = TitleBarOptions::default();
    title_bar.style = TitleBarStyle::Hidden;
    title_bar.height = Some(px(TITLE_BAR_HEIGHT));

    let mut attributes = WindowAttributes::default();
    attributes.title_bar = Some(title_bar);
    attributes.min_size = Some(Some(size(px(424.0), px(440.0))));
    attributes.backdrop = Some(backdrop);
    attributes
}

#[derive(Clone, Copy)]
struct Navigation {
    page: Signal<Page>,
    history: Signal<Vec<Page>>,
    query: Signal<String>,
    mode: Memo<PaneMode>,
    wide_open: Signal<bool>,
    narrow_open: Signal<bool>,
    basic_input_open: Signal<bool>,
    search: ElementRef,
    toggle: ElementRef,
    heading: ElementRef,
    icon_heading: ElementRef,
    content: ElementRef,
}

impl Navigation {
    fn filtering(self) -> bool {
        self.query.with(|query| !query.trim().is_empty())
    }

    fn open(self) -> bool {
        self.filtering()
            || if self.mode.get() == PaneMode::Expanded {
                self.wide_open.get()
            } else {
                self.narrow_open.get()
            }
    }

    fn content_inset(self) -> Points {
        match self.mode.get() {
            PaneMode::Minimal => px(0.0),
            PaneMode::Expanded if self.open() => px(PANE_WIDTH),
            PaneMode::Compact | PaneMode::Expanded => px(RAIL_WIDTH),
        }
    }

    fn overlay(self) -> bool {
        self.mode.get() != PaneMode::Expanded && self.open()
    }

    fn rail(self) -> bool {
        self.mode.get() != PaneMode::Minimal && !self.open()
    }

    fn toggle(self) {
        let open = !self.open();
        self.query.set(String::new());
        if self.mode.get() == PaneMode::Expanded {
            self.wide_open.set(open);
        } else {
            self.narrow_open.set(open);
        }
        if !open {
            self.toggle.focus();
        }
    }

    fn dismiss(self) {
        self.query.set(String::new());
        self.narrow_open.set(false);
        self.toggle.focus();
    }

    fn show(self, page: Page) {
        self.query.set(String::new());
        self.narrow_open.set(false);
        self.page.set(page);
        after_answer(move || {
            if page == Page::Icons {
                self.icon_heading.focus();
            } else {
                self.content.scroll_to_offset(px(0.0), false);
                self.heading.focus();
            }
        });
    }

    fn select(self, page: Page) {
        let current = self.page.get();
        if current != page {
            self.history.update(|history| history.push(current));
        }
        self.show(page);
    }

    fn back(self) {
        let mut previous = None;
        self.history.update(|history| previous = history.pop());
        if let Some(page) = previous {
            self.show(page);
        }
    }
}

pub(super) fn gallery_shell(
    p: Palette,
    backdrop: BackdropSettings,
    samples: impl FnOnce(Signal<Page>) -> View,
) -> View {
    let nav = Navigation {
        page: signal(Page::Overview),
        history: signal(Vec::new()),
        query: signal(String::new()),
        mode: computed(|| {
            let width = window().width;
            if width >= px(EXPANDED_THRESHOLD) {
                PaneMode::Expanded
            } else if width >= px(COMPACT_THRESHOLD) {
                PaneMode::Compact
            } else {
                PaneMode::Minimal
            }
        }),
        wide_open: signal(true),
        narrow_open: signal(false),
        basic_input_open: signal(false),
        search: element_ref(),
        toggle: element_ref(),
        heading: element_ref(),
        icon_heading: element_ref(),
        content: element_ref(),
    };
    let filter = computed(move || nav.query.with(|query| query.to_ascii_lowercase()));
    let first_match = computed(move || {
        let query = filter.get();
        GROUPS
            .iter()
            .flat_map(|(_, pages)| pages.iter().copied())
            .find(|page| page.matches(&query))
    });
    effect(move || {
        if nav.mode.get() != PaneMode::Compact {
            nav.narrow_open.set(false);
        }
    });
    on_key_with(
        "mod+k",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_| nav.search.focus(),
    );
    on_key_with(
        "escape",
        KeyOptions {
            when: When::Always,
            pass_through: true,
            ..Default::default()
        },
        move |_| {
            if nav.overlay() || nav.filtering() {
                nav.dismiss();
            }
        },
    );

    let icons_active = move || nav.page.get() == Page::Icons;
    let content = view()
        .size_full()
        .bg(p.canvas)
        .style_when(
            move || nav.content_inset() > px(0.0),
            move |style| {
                style
                    .rounded_tl(px(8.0))
                    .border_t_1()
                    .border_l_1()
                    .border_color(p.section_border)
            },
        )
        .style_when(
            move || nav.overlay(),
            |style| style.pointer_events(PointerEvents::None),
        )
        .accessibility_elements_hidden(move || nav.overlay())
        .child(icon_browser(nav.icon_heading, icons_active, p))
        .child(
            scroll()
                .element_ref(&nav.content)
                .size_full()
                .style_when(icons_active, |style| style.hidden().invisible())
                .accessibility_elements_hidden(icons_active)
                .child(
                    view()
                        .w_full()
                        .max_w(px(1040.0))
                        .self_center()
                        .p_6()
                        .gap_4()
                        .child(
                            view().gap_1().pb_2().child(
                                text(move || match nav.page.get() {
                                    Page::Overview => TITLE,
                                    page => page.name(),
                                })
                                .element_ref(&nav.heading)
                                .focusable(true)
                                .role(AccessibilityRole::Header)
                                .accessibility_level(1_u32)
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(32.0))
                                .text_color(p.ink),
                            ),
                        )
                        .child(samples(nav.page))
                        .child(settings_page(nav.page, backdrop, p)),
                ),
        );
    view()
        .flex_1()
        .min_h(px(0.0))
        .style_when(
            move || backdrop.effective() == Backdrop::None,
            move |style| style.bg(if p.high_contrast { p.canvas } else { p.surface }),
        )
        .child(gallery_title_bar(nav, first_match, p))
        .child(
            view()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .pl(move || nav.content_inset())
                .child(content)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .focusable(false)
                        .accessibility_elements_hidden(true)
                        .style_when(move || !nav.overlay(), |style| style.hidden())
                        .on_press(move || nav.dismiss()),
                )
                .child(sidebar(nav, filter, first_match, p)),
        )
}

fn gallery_title_bar(nav: Navigation, first_match: Memo<Option<Page>>, p: Palette) -> View {
    let back_hidden = move || nav.history.with(Vec::is_empty);
    let title_hidden = || window().width < px(660.0);
    view()
        .flex_none()
        .h(move || title_bar().top.max(px(TITLE_BAR_HEIGHT)))
        .pl(move || title_bar().left + px(2.0))
        .pr(move || title_bar().right + px(12.0))
        .gap_2()
        .items_center()
        .flex_row()
        .window_drag(true)
        .child(
            view()
                .flex_none()
                .flex_row()
                .items_center()
                .child(
                    chrome_button(CHROME_BACK_SVG, "Go back", p)
                        .style_when(back_hidden, |style| style.hidden().invisible())
                        .accessibility_elements_hidden(back_hidden)
                        .disabled(move || nav.overlay())
                        .on_press(move || nav.back()),
                )
                .child(
                    chrome_button(CHROME_NAVIGATION_SVG, "Toggle navigation", p)
                        .element_ref(&nav.toggle)
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(nav.open()),
                            ..Default::default()
                        })
                        .on_press(move || nav.toggle()),
                ),
        )
        .child(
            view()
                .style_when(title_hidden, |style| style.hidden())
                .accessibility_elements_hidden(title_hidden)
                .flex_none()
                .flex_row()
                .items_center()
                .gap_2()
                .text_color(p.ink)
                .child(chrome_icon(CHROME_APPS_SVG))
                .child(
                    text(TITLE)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .child(
            view().flex_1().min_w(px(0.0)).items_center().child(
                input()
                    .element_ref(&nav.search)
                    .label("Search components")
                    .role(AccessibilityRole::Search)
                    .placeholder("Search components")
                    .value(nav.query)
                    .on_change(move |value: &str| nav.query.set(value.to_owned()))
                    .submit_behavior(SubmitBehavior::Submit)
                    .on_submit(move |value: &str| {
                        if !value.trim().is_empty()
                            && let Some(page) = first_match.get()
                        {
                            nav.select(page);
                        }
                    })
                    .w_full()
                    .max_w(px(300.0))
                    .h(px(32.0))
                    .px_3()
                    .border_1()
                    .rounded(px(4.0))
                    .border_color(p.border)
                    .focus(|style| style.border_color(p.focus))
                    .bg(p.surface)
                    .text_color(p.ink)
                    .placeholder_color(move || color(p.muted))
                    .text_size(px(14.0)),
            ),
        )
}

fn chrome_button(markup: &'static str, label: &'static str, p: Palette) -> View {
    let (hover_fill, hover_ink) = if p.high_contrast {
        (p.action, p.action_text)
    } else {
        (NAVIGATION_HOVER_FILL, p.ink)
    };
    view()
        .w(px(40.0))
        .h(px(TITLE_BAR_HEIGHT - 4.0))
        .mx(px(2.0))
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .label(label)
        .role(AccessibilityRole::Button)
        .text_color(p.ink)
        .hover(move |style| style.bg(hover_fill).text_color(hover_ink))
        .focus_visible(move |style| focus_outline(style, p))
        .disabled_style(move |style| style.opacity(0.45))
        .child(chrome_icon(markup))
}

fn chrome_icon(markup: &'static str) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(16.0))
        .flex_none()
        .accessibility_elements_hidden(true)
}

fn focus_outline(style: StyleRefinement, p: Palette) -> StyleRefinement {
    style
        .outline(px(2.0))
        .outline_offset(px(-2.0))
        .outline_color(p.focus)
}

fn sidebar(
    nav: Navigation,
    filter: Memo<String>,
    first_match: Memo<Option<Page>>,
    p: Palette,
) -> View {
    let hidden = move || nav.mode.get() == PaneMode::Minimal && !nav.open();
    let has_matches = move || first_match.get().is_some();
    let entries = GROUPS.iter().map(|&(group, pages)| {
        let group_hidden =
            move || !filter.with(|query| pages.iter().any(|page| page.matches(query)));
        view()
            .gap_1()
            .style_when(group_hidden, |style| style.hidden())
            .accessibility_elements_hidden(group_hidden)
            .children((!group.is_empty()).then(|| {
                text(group)
                    .role(AccessibilityRole::Header)
                    .accessibility_level(2_u32)
                    .style_when(move || nav.rail(), |style| style.hidden().invisible())
                    .accessibility_elements_hidden(move || nav.rail())
                    .px_2()
                    .pt_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(12.0))
                    .text_color(p.muted)
            }))
            .children(pages.iter().map(|&page| {
                let hidden = move || !filter.with(|query| page.matches(query));
                let entry = match page {
                    Page::Button => basic_input(nav, p),
                    _ => sidebar_entry(nav, page, p),
                };
                entry
                    .style_when(hidden, |style| style.hidden().invisible())
                    .accessibility_elements_hidden(hidden)
            }))
    });
    view()
        .absolute()
        .left_0()
        .top_0()
        .bottom_0()
        .w(move || {
            if nav.open() {
                px(PANE_WIDTH).min(window().width)
            } else {
                px(RAIL_WIDTH)
            }
        })
        .style_when(hidden, |style| style.hidden().invisible())
        .accessibility_elements_hidden(hidden)
        .style_when(
            move || nav.overlay() || p.high_contrast,
            move |style| style.bg(p.canvas),
        )
        .style_when(
            move || nav.overlay(),
            move |style| {
                style
                    .rounded_r(px(8.0))
                    .border_t_1()
                    .border_r_1()
                    .border_b_1()
                    .border_color(p.section_border)
            },
        )
        .role(AccessibilityRole::Navigation)
        .label("Component navigation")
        .child(
            scroll().w_full().flex_1().min_h(px(0.0)).child(
                view().p_2().gap_2().children(entries).child(
                    text("No matching components")
                        .style_when(has_matches, |style| style.hidden())
                        .accessibility_elements_hidden(has_matches)
                        .px_2()
                        .py_2()
                        .text_size(px(14.0))
                        .text_color(p.muted),
                ),
            ),
        )
        .child(
            view()
                .flex_none()
                .border_t_1()
                .border_color(p.section_border)
                .p_2()
                .child(sidebar_entry(nav, Page::Settings, p)),
        )
}

fn basic_input(nav: Navigation, p: Palette) -> View {
    let expanded = move || !nav.rail() && (nav.basic_input_open.get() || nav.filtering());
    let collapsed = move || !expanded();
    let selected = move || collapsed() && nav.page.get() == Page::Button;
    view()
        .gap_1()
        .child(
            sidebar_row(
                nav,
                "Basic input",
                Page::Checkbox.sidebar_icon(),
                selected,
                p,
            )
            .label("Basic input")
            .accessibility_state(move || AccessibilityState {
                expanded: Some(expanded()),
                ..Default::default()
            })
            .disabled(move || nav.filtering())
            .on_press(move || {
                if nav.rail() {
                    nav.toggle();
                    nav.basic_input_open.set(true);
                } else {
                    nav.basic_input_open.update(|open| *open = !*open);
                }
            })
            .child(
                view()
                    .flex_none()
                    .pointer_events(PointerEvents::None)
                    .style_when(move || nav.rail(), |style| style.hidden())
                    .style_when(expanded, |style| {
                        style.rotate(Radians(std::f32::consts::PI))
                    })
                    .accessibility_elements_hidden(true)
                    .child(
                        svg(ImageSrc::svg_markup(include_str!(
                            "../assets/chevron-down-16-regular.svg"
                        )))
                        .size(px(12.0))
                        .flex_none(),
                    ),
            ),
        )
        .child(
            view()
                .pl_4()
                .style_when(collapsed, |style| style.hidden().invisible())
                .accessibility_elements_hidden(collapsed)
                .child(sidebar_entry(nav, Page::Button, p)),
        )
}

fn sidebar_entry(nav: Navigation, page: Page, p: Palette) -> View {
    let selected = move || nav.page.get() == page;
    sidebar_row(nav, page.name(), page.sidebar_icon(), selected, p)
        .label(if page == Page::Settings {
            page.name().to_owned()
        } else {
            format!("Show {} samples", page.name())
        })
        .accessibility_state(move || AccessibilityState {
            current: selected().then_some(AccessibilityCurrent::Page),
            ..Default::default()
        })
        .on_press(move || nav.select(page))
}

fn sidebar_row(
    nav: Navigation,
    name: &'static str,
    icon: &'static str,
    selected: impl Fn() -> bool + Copy + 'static,
    p: Palette,
) -> View {
    // Hovering a selected NavigationView item uses SubtleFillColorTertiary.
    let tertiary_fill = AdaptiveColor::new(rgba(0x00000006), rgba(0xffffff0a));
    let (selection_fill, selection_ink) = if p.high_contrast {
        (p.action, p.action_text)
    } else {
        (NAVIGATION_HOVER_FILL, p.ink)
    };
    view()
        .role(AccessibilityRole::Button)
        .relative()
        .flex_row()
        .min_h(px(34.0))
        .gap_2()
        .px_2()
        .items_center()
        .rounded(px(4.0))
        .text_color(p.ink)
        .style_when(
            move || nav.rail(),
            |style| style.justify_center().px(px(0.0)),
        )
        .tooltip(
            tooltip()
                .disabled(move || !nav.rail())
                .placement(Placement::Right)
                .bg(p.surface)
                .border_1()
                .border_color(p.section_border)
                .rounded(px(4.0))
                .px_2()
                .py_1()
                .child(text(name).text_size(px(12.0)).text_color(p.ink)),
        )
        .style_when(selected, move |style| {
            style.bg(selection_fill).text_color(selection_ink)
        })
        .hover(move |style| {
            if p.high_contrast {
                style.bg(p.action).text_color(p.action_text)
            } else {
                style.bg(move || {
                    if selected() {
                        tertiary_fill
                    } else {
                        NAVIGATION_HOVER_FILL
                    }
                })
            }
        })
        .focus_visible(move |style| focus_outline(style, p))
        .child(
            view()
                .style_when(move || nav.rail(), |style| style.absolute().left_0())
                .w(px(3.0))
                .h(px(16.0))
                .flex_none()
                .rounded(px(2.0))
                .style_when(selected, move |style| {
                    style.bg(if p.high_contrast {
                        p.action_text
                    } else {
                        p.focus
                    })
                }),
        )
        .child(
            svg(ImageSrc::svg_markup(icon))
                .size(px(20.0))
                .flex_none()
                .accessibility_elements_hidden(true),
        )
        .child(
            text(name)
                .flex_1()
                .text_size(px(14.0))
                .style_when(move || nav.rail(), |style| style.hidden().invisible())
                .accessibility_elements_hidden(move || nav.rail()),
        )
}
