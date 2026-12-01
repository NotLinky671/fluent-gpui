use fluent_nsh::{
    navigation_view::{
        NavigationBack, NavigationGroup, NavigationItem, NavigationSearch, NavigationViewOptions,
        navigation_view,
    },
    theme::{Appearance, FluentTheme},
    window::WindowBackdropController,
};
use nsh_core::prelude::*;

use crate::{gallery_icons::icon_browser, gallery_settings::settings_page};

pub(super) const TITLE: &str = "Fluent NSH Gallery";

const ITEM_PAGE_WIDE_WIDTH: f32 = 641.0;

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
            Self::Overview => include_str!("../../assets/home-20-regular.svg"),
            Self::Button => include_str!("../../assets/button-20-regular.svg"),
            Self::Checkbox => include_str!("../../assets/checkbox-checked-20-regular.svg"),
            Self::RadioGroup => include_str!("../../assets/radio-button-20-regular.svg"),
            Self::Switch => include_str!("../../assets/toggle-right-20-regular.svg"),
            Self::TextInput => include_str!("../../assets/textbox-20-regular.svg"),
            Self::Feedback => include_str!("../../assets/clipboard-task-20-regular.svg"),
            Self::Dialog => include_str!("../../assets/window-apps-20-regular.svg"),
            Self::Carousel => include_str!("../../assets/slide-multiple-20-regular.svg"),
            Self::Icons => include_str!("../../assets/apps-20-regular.svg"),
            Self::Settings => include_str!("../../assets/settings-20-regular.svg"),
        }
    }

    fn keywords(self) -> &'static str {
        match self {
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
            Self::Settings => "",
        }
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

impl Page {
    fn item(self) -> NavigationItem<Self> {
        let label = if self == Self::Settings {
            self.name().to_owned()
        } else {
            format!("Show {} samples", self.name())
        };
        NavigationItem::destination(self, self.name())
            .icon(self.sidebar_icon())
            .accessibility_label(label)
            .keywords(self.keywords())
    }
}

pub(super) fn gallery_shell(
    theme: FluentTheme,
    appearance: Signal<Appearance>,
    backdrop: WindowBackdropController,
    samples: impl FnOnce(Signal<Page>) -> View,
) -> View {
    let p = theme.palette();
    let page = signal(Page::Overview);
    let history = signal(Vec::new());
    let heading = element_ref();
    let button_heading = element_ref();
    let icon_heading = element_ref();
    let scroll_area = element_ref();
    let show = move |destination| {
        page.set(destination);
        after_answer(move || {
            if destination == Page::Icons {
                icon_heading.focus();
            } else if destination == Page::Button {
                // The page is long: open it at its heading.
                scroll_area.scroll_to_offset(px(0.0), false);
                button_heading.focus();
            } else {
                scroll_area.scroll_to_offset(px(0.0), false);
                heading.focus();
            }
        });
    };
    let select = move |destination| {
        let current = page.get();
        if current != destination {
            history.update(|entries: &mut Vec<Page>| entries.push(current));
        }
        show(destination);
    };
    let back = NavigationBack::new(
        computed(move || history.with(|entries| !entries.is_empty())),
        move || {
            let mut previous = None;
            history.update(|entries| previous = entries.pop());
            if let Some(destination) = previous {
                show(destination);
            }
        },
    );
    let groups = GROUPS
        .iter()
        .map(|&(label, pages)| {
            let items = pages
                .iter()
                .map(|&page| {
                    if page == Page::Button {
                        NavigationItem::branch("Basic input", vec![page.item()])
                            .icon(Page::Checkbox.sidebar_icon())
                    } else {
                        page.item()
                    }
                })
                .collect();
            let group = NavigationGroup::new(items);
            if label.is_empty() {
                group
            } else {
                group.heading(label)
            }
        })
        .collect();
    let mut options = NavigationViewOptions::new(TITLE, groups, computed(move || Some(page.get())));
    options.title_icon = Some(include_str!("../../assets/apps-16-regular.svg").into());
    options.pane_label = "Component navigation".into();
    options.footer = vec![Page::Settings.item()];
    // WinUI paints `LayerFillColorDefault` behind the content so the Mica
    // backdrop shows through; the view draws the 8 DIP corner and the hairline.
    options.content_background = Some(p.content_layer);
    options.search = Some(NavigationSearch {
        prompt: "Search components".into(),
        empty_message: "No matching components".into(),
    });
    options.back = Some(back);

    let icons_active = move || page.get() == Page::Icons;
    let on_button_page = move || page.get() == Page::Button;
    let button_hidden = move || !on_button_page();
    let narrow_item_page = || window().width < px(ITEM_PAGE_WIDE_WIDTH);
    // Icons takes the whole pane; every other page scrolls inside it.
    let samples_hidden = move || icons_active();
    let content = view()
        .size_full()
        .child(icon_browser(icon_heading, icons_active, p))
        .child(
            // The heading keeps the page inset; the samples below line up with
            // it rather than the other way round.
            view()
                .flex_none()
                .px(move || {
                    if narrow_item_page() {
                        px(16.0)
                    } else {
                        px(36.0)
                    }
                })
                .pt(move || {
                    if narrow_item_page() {
                        px(12.0)
                    } else {
                        px(24.0)
                    }
                })
                .style_when(button_hidden, |style| style.hidden().invisible())
                .accessibility_elements_hidden(button_hidden)
                .child(
                    text(Page::Button.name())
                        .element_ref(&button_heading)
                        .focusable(true)
                        .role(AccessibilityRole::Header)
                        .accessibility_level(1_u32)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(28.0))
                        .text_color(p.ink),
                ),
        )
        .child(
            // The Button page's heading sits above the samples, so the samples
            // get a positioned box of their own under it: a native scroll view
            // fills its containing block, and it must not reach up behind the
            // heading.
            view()
                .flex_1()
                .min_h(px(0.0))
                .relative()
                .style_when(samples_hidden, |style| style.hidden().invisible())
                .accessibility_elements_hidden(samples_hidden)
                .child(
                    scroll().element_ref(&scroll_area).size_full().child(
                        view()
                            .w_full()
                            // The same inset as the heading above, so the page
                            // body starts on the heading's edge and fills the
                            // pane rather than leaving a column to itself.
                            .px(move || {
                                if narrow_item_page() {
                                    px(16.0)
                                } else {
                                    px(36.0)
                                }
                            })
                            .pt(move || {
                                if narrow_item_page() {
                                    px(12.0)
                                } else {
                                    px(24.0)
                                }
                            })
                            .pb(px(24.0))
                            .gap_4()
                            .child(
                                view()
                                    .gap_1()
                                    .pb_2()
                                    // The Button page carries its own heading above
                                    // the scroll area, so this one stays out of the
                                    // way (and out of the accessibility tree).
                                    .style_when(on_button_page, |style| style.hidden().invisible())
                                    .accessibility_elements_hidden(on_button_page)
                                    .child(
                                        text(move || match page.get() {
                                            Page::Overview => TITLE,
                                            page => page.name(),
                                        })
                                        .element_ref(&heading)
                                        .focusable(true)
                                        .role(AccessibilityRole::Header)
                                        .accessibility_level(1_u32)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(px(32.0))
                                        .text_color(p.ink),
                                    ),
                            )
                            .child(samples(page))
                            .child(settings_page(page, appearance, backdrop, theme)),
                    ),
                ),
        );
    navigation_view(options, content, select)
}
