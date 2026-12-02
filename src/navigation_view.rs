//! Responsive Fluent navigation for a native window.

use std::{rc::Rc, sync::LazyLock};

use nsh_base::tooltip;
use nsh_core::{
    AccessibilityCurrent, BoxShadow, PointerEvents, ResizeMode,
    color::rgba,
    element::{ImageSrc, KeyOptions, Memo, StyleRefinement, image, input, svg},
    keymap::When,
    prelude::*,
};

use crate::{
    icons::{CHROME_BACK_SVG, CHROME_NAVIGATION_SVG},
    theme::{FluentTheme, Palette},
    window::{TITLE_BAR_HEIGHT, fluent_title_bar},
};

// WinUI NavigationView defaults, in logical pixels.
const PANE_WIDTH: f32 = 320.0;
const RAIL_WIDTH: f32 = 48.0;
const COMPACT_THRESHOLD: f32 = 641.0;
const EXPANDED_THRESHOLD: f32 = 1008.0;
const CONTENT_CORNER_RADIUS: f32 = 8.0;
const CONTENT_BORDER_WIDTH: f32 = 1.0;
const PANE_CORNER_RADIUS: f32 = 8.0;
const ACRYLIC_BLUR_RADIUS: f32 = 30.0;

// The light tint approximates WinUI's luminosity blend on a light page.
// Platforms without backdrop color filters use a translucent tint in dark mode.
const ACRYLIC_TINT: AdaptiveColor = AdaptiveColor {
    light: rgba(0xfcfcfcd9).to_hsla(),
    dark: rgba(0x2c2c2cb3).to_hsla(),
};
const ACRYLIC_FALLBACK: AdaptiveColor = AdaptiveColor::rgb(0xf9f9f9, 0x2c2c2c);
const PANE_BORDER_WIDTH: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PaneMode {
    Minimal,
    Compact,
    Expanded,
}

// WinUI SubtleFillColorSecondary: hover, and the fill of a selected item.
const NAVIGATION_HOVER_FILL: AdaptiveColor = AdaptiveColor {
    light: rgba(0x00000009).to_hsla(),
    dark: rgba(0xffffff0f).to_hsla(),
};

// WinUI SubtleFillColorTertiary: the press, and hovering a selected item.
const NAVIGATION_PRESS_FILL: AdaptiveColor = AdaptiveColor {
    light: rgba(0x00000006).to_hsla(),
    dark: rgba(0xffffff0a).to_hsla(),
};

/// One leaf destination or expandable branch in a navigation pane.
#[derive(Clone)]
pub struct NavigationItem<K> {
    name: SharedString,
    search_name: String,
    icon: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    kind: ItemKind<K>,
}

#[derive(Clone)]
enum ItemKind<K> {
    Destination { key: K, keywords: String },
    Branch(Rc<[NavigationItem<K>]>),
}

impl<K: Copy + Eq> NavigationItem<K> {
    /// Create a destination keyed by an application route or other unique value.
    pub fn destination(key: K, name: impl Into<SharedString>) -> Self {
        Self::new(
            name,
            ItemKind::Destination {
                key,
                keywords: String::new(),
            },
        )
    }

    /// Create a branch. Activating its row expands or collapses the children.
    pub fn branch(name: impl Into<SharedString>, children: Vec<Self>) -> Self {
        Self::new(name, ItemKind::Branch(children.into()))
    }

    fn new(name: impl Into<SharedString>, kind: ItemKind<K>) -> Self {
        let name = name.into();
        Self {
            search_name: name.to_lowercase(),
            name,
            icon: None,
            accessibility_label: None,
            kind,
        }
    }

    /// Use SVG markup, preferably with `currentColor` for themed ink.
    pub fn icon(mut self, markup: impl Into<SharedString>) -> Self {
        self.icon = Some(markup.into());
        self
    }

    /// Override the spoken row name. The visible name is the default.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Add searchable keywords to a destination.
    pub fn keywords(mut self, words: &str) -> Self {
        if let ItemKind::Destination { keywords, .. } = &mut self.kind {
            *keywords = words.to_lowercase();
        }
        self
    }

    fn first_match(&self, query: &str) -> Option<K> {
        match &self.kind {
            ItemKind::Destination { key, keywords } => query
                .split_whitespace()
                .all(|word| self.search_name.contains(word) || keywords.contains(word))
                .then_some(*key),
            ItemKind::Branch(children) => children.iter().find_map(|item| item.first_match(query)),
        }
    }

    fn contains(&self, selected: Option<K>) -> bool {
        match &self.kind {
            ItemKind::Destination { key, .. } => selected == Some(*key),
            ItemKind::Branch(children) => children.iter().any(|item| item.contains(selected)),
        }
    }
}

/// Section of the scrollable pane. An omitted heading shows only the items.
pub struct NavigationGroup<K> {
    heading: Option<SharedString>,
    items: Rc<[NavigationItem<K>]>,
}

impl<K> NavigationGroup<K> {
    pub fn new(items: Vec<NavigationItem<K>>) -> Self {
        Self {
            heading: None,
            items: items.into(),
        }
    }

    pub fn heading(mut self, heading: impl Into<SharedString>) -> Self {
        self.heading = Some(heading.into());
        self
    }
}

/// Labels for optional keyboard-accessible navigation search.
pub struct NavigationSearch {
    pub prompt: SharedString,
    pub empty_message: SharedString,
}

/// Optional back action. The application supplies and owns its history.
pub struct NavigationBack {
    available: Prop<bool>,
    on_back: Rc<dyn Fn()>,
}

impl NavigationBack {
    pub fn new(available: impl Into<Prop<bool>>, on_back: impl Fn() + 'static) -> Self {
        Self {
            available: available.into(),
            on_back: Rc::new(on_back),
        }
    }
}

/// Inputs for [navigation_view]. The caller controls selection and page content.
pub struct NavigationViewOptions<K: 'static> {
    pub title: SharedString,
    pub title_icon: Option<SharedString>,
    pub pane_label: SharedString,
    pub groups: Vec<NavigationGroup<K>>,
    pub footer: Vec<NavigationItem<K>>,
    pub selected: Prop<Option<K>>,
    pub search: Option<NavigationSearch>,
    pub back: Option<NavigationBack>,
}

impl<K: Copy + Eq + 'static> NavigationViewOptions<K> {
    pub fn new(
        title: impl Into<SharedString>,
        groups: Vec<NavigationGroup<K>>,
        selected: impl Into<Prop<Option<K>>>,
    ) -> Self {
        Self {
            title: title.into(),
            title_icon: None,
            pane_label: "Navigation".into(),
            groups,
            footer: Vec::new(),
            selected: selected.into(),
            search: None,
            back: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Pane {
    query: Signal<String>,
    mode: Memo<PaneMode>,
    wide_open: Signal<bool>,
    narrow_open: Signal<bool>,
    search: ElementRef,
    toggle: ElementRef,
}

impl Pane {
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

    fn finish_navigation(self) {
        self.query.set(String::new());
        self.narrow_open.set(false);
    }
}

/// Wrap persistent page content with a native title bar, responsive pane, and optional search.
/// Use one navigation view per window to give its shortcuts and pane focus a single owner.
///
/// The pane manages expansion and focus on dismissal. Destinations emit their key through
/// `on_select`. Update the controlled selection and focus the new page from that callback.
/// The overlay covers the page and suppresses its pointer and accessibility targets.
pub fn navigation_view<K: Copy + Eq + 'static>(
    options: NavigationViewOptions<K>,
    content: impl IntoElement,
    on_select: impl Fn(K) + 'static,
) -> View {
    render_navigation_view(options, None, content, on_select)
}

/// Use a custom page background, such as [Palette::content_layer] over a window backdrop.
/// High contrast uses [Palette::canvas] to keep the page opaque.
pub fn navigation_view_with_content_background<K: Copy + Eq + 'static>(
    options: NavigationViewOptions<K>,
    background: AdaptiveColor,
    content: impl IntoElement,
    on_select: impl Fn(K) + 'static,
) -> View {
    render_navigation_view(options, Some(background), content, on_select)
}

fn render_navigation_view<K: Copy + Eq + 'static>(
    options: NavigationViewOptions<K>,
    background: Option<AdaptiveColor>,
    content: impl IntoElement,
    on_select: impl Fn(K) + 'static,
) -> View {
    let p = FluentTheme::current().palette();
    let nav = Pane {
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
        search: element_ref(),
        toggle: element_ref(),
    };
    let filter = computed(move || nav.query.with(|query| query.to_lowercase()));
    let search_items: Vec<_> = options
        .groups
        .iter()
        .map(|group| group.items.clone())
        .collect();
    let first_match = computed(move || {
        filter.with(|query| {
            search_items
                .iter()
                .flat_map(|items| items.iter())
                .find_map(|item| item.first_match(query))
        })
    });
    let on_select: Rc<dyn Fn(K)> = Rc::new(move |key| {
        nav.finish_navigation();
        on_select(key);
    });
    effect(move || {
        if nav.mode.get() != PaneMode::Compact {
            nav.narrow_open.set(false);
        }
    });
    if options.search.is_some() {
        on_key_with(
            "mod+k",
            KeyOptions {
                when: When::Always,
                ..Default::default()
            },
            move |_| nav.search.focus(),
        );
    }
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

    let title_bar = navigation_title_bar(nav, &options, first_match, on_select.clone(), p);
    let rows = NavigationRows {
        nav,
        filter,
        selected: options.selected,
        on_select,
        palette: p,
    };
    let content_background = if p.high_contrast {
        p.canvas
    } else {
        background.unwrap_or(p.canvas)
    };
    // WinUI leaves the content grid's border transparent in high contrast.
    let content_edge = if p.high_contrast {
        AdaptiveColor::TRANSPARENT
    } else {
        Palette::CARD_EDGE
    };
    let has_content_edge = move || nav.content_inset() > px(0.0);
    view().flex_1().min_h(px(0.0)).child(title_bar).child(
        view()
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .pl(move || nav.content_inset())
            .child(
                view()
                    .size_full()
                    .style_when(has_content_edge, move |style| {
                        style
                            .rounded_tl(px(CONTENT_CORNER_RADIUS))
                            .border_t(px(CONTENT_BORDER_WIDTH))
                            .border_l(px(CONTENT_BORDER_WIDTH))
                            .border_color(content_edge)
                    })
                    .style_when(
                        move || nav.overlay(),
                        |style| style.pointer_events(PointerEvents::None),
                    )
                    .accessibility_elements_hidden(move || nav.overlay())
                    .child(
                        // WinUI's Grid fills from the inner border edge. The border
                        // itself blends with the window backdrop under this surface.
                        view()
                            .size_full()
                            .bg(content_background)
                            .style_when(has_content_edge, |style| {
                                style.rounded_tl(px(CONTENT_CORNER_RADIUS - CONTENT_BORDER_WIDTH))
                            })
                            .child(content),
                    ),
            )
            .child(
                view()
                    .absolute()
                    .inset_0()
                    .focusable(false)
                    .accessibility_elements_hidden(true)
                    .style_when(move || !nav.overlay(), |style| style.hidden())
                    .on_press(move || nav.dismiss()),
            )
            .child(rows.sidebar(
                &options.groups,
                &options.footer,
                options.pane_label,
                options.search.map(|search| search.empty_message),
                first_match,
            )),
    )
}

fn navigation_title_bar<K: Copy + Eq + 'static>(
    nav: Pane,
    options: &NavigationViewOptions<K>,
    first_match: Memo<Option<K>>,
    on_select: Rc<dyn Fn(K)>,
    p: Palette,
) -> View {
    let title_hidden = || window().width < px(660.0);
    fluent_title_bar(px(TITLE_BAR_HEIGHT))
        .child(
            view()
                .flex_none()
                .flex_row()
                .items_center()
                .children(options.back.as_ref().map(|back| {
                    let available = back.available;
                    let on_back = back.on_back.clone();
                    let hidden = move || !available.get();
                    chrome_button(CHROME_BACK_SVG, "Go back", p)
                        .style_when(hidden, |style| style.hidden().invisible())
                        .accessibility_elements_hidden(hidden)
                        .disabled(move || nav.overlay())
                        .on_press(move || {
                            nav.finish_navigation();
                            on_back();
                        })
                }))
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
                .children(options.title_icon.clone().map(chrome_icon))
                .child(
                    text(options.title.clone())
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .children(options.search.as_ref().map(|search| {
            let prompt = search.prompt.clone();
            view().flex_1().min_w(px(0.0)).items_center().child(
                input()
                    .element_ref(&nav.search)
                    .label(prompt.clone())
                    .role(AccessibilityRole::Search)
                    .placeholder(prompt.to_string())
                    .value(nav.query)
                    .on_change(move |value: &str| nav.query.set(value.to_owned()))
                    .submit_behavior(SubmitBehavior::Submit)
                    .on_submit(move |value: &str| {
                        if !value.trim().is_empty()
                            && let Some(key) = first_match.get()
                        {
                            on_select(key);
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
            )
        }))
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
        .active(move |style| {
            if p.high_contrast {
                style.bg(p.action).text_color(p.action_text)
            } else {
                style.bg(NAVIGATION_PRESS_FILL)
            }
        })
        .focus_visible(move |style| focus_outline(style, p))
        .disabled_style(move |style| style.opacity(0.45))
        .child(chrome_icon(markup))
}

fn chrome_icon(markup: impl Into<SharedString>) -> impl IntoElement {
    svg(ImageSrc::svg_markup(&markup.into()))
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

fn acrylic_grain() -> View {
    // WinUI blends a noise texture at 2% over its tinted blur. Share one
    // stationary RGBA texture across panes and render it below the rows.
    static GRAIN: LazyLock<ImageSrc> = LazyLock::new(|| {
        const WIDTH: u32 = 512;
        const HEIGHT: u32 = 1024;
        const OPACITY: u8 = 5;
        let mut seed = 0x6d2b_79f5_u32;
        let pixels: Vec<_> = (0..WIDTH * HEIGHT)
            .flat_map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let [low, high, ..] = seed.to_le_bytes();
                let luminance = low.midpoint(high).saturating_add(40);
                [luminance, luminance, luminance, OPACITY]
            })
            .collect();
        ImageSrc::rgba(WIDTH, HEIGHT, pixels)
    });

    view()
        .absolute()
        .top(px(PANE_BORDER_WIDTH))
        .right(px(PANE_BORDER_WIDTH))
        .bottom(px(PANE_BORDER_WIDTH))
        .left_0()
        .rounded_r(px(PANE_CORNER_RADIUS - PANE_BORDER_WIDTH))
        .overflow_hidden()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            image(GRAIN.clone())
                .size_full()
                .object_fit(ResizeMode::Stretch)
                .pointer_events(PointerEvents::None),
        )
}

#[cfg(windows)]
fn transparency_enabled() -> bool {
    use windows::UI::ViewManagement::UISettings;

    UISettings::new()
        .and_then(|settings| settings.AdvancedEffectsEnabled())
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn transparency_enabled() -> bool {
    use nsh_platform_macos::objc2_app_kit::NSWorkspace;

    !NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn transparency_enabled() -> bool {
    false
}

struct NavigationRows<K: 'static> {
    nav: Pane,
    filter: Memo<String>,
    selected: Prop<Option<K>>,
    on_select: Rc<dyn Fn(K)>,
    palette: Palette,
}

impl<K: Copy + Eq + 'static> NavigationRows<K> {
    fn sidebar(
        &self,
        groups: &[NavigationGroup<K>],
        footer: &[NavigationItem<K>],
        label: SharedString,
        empty_message: Option<SharedString>,
        first_match: Memo<Option<K>>,
    ) -> View {
        let nav = self.nav;
        let p = self.palette;
        let hidden = move || nav.mode.get() == PaneMode::Minimal && !nav.open();
        let acrylic = computed(move || nav.overlay() && !p.high_contrast && transparency_enabled());
        let has_matches = move || first_match.get().is_some();
        let filter = self.filter;
        let entries = groups.iter().map(|group| {
            let items = group.items.clone();
            let has_items = computed(move || {
                filter.with(|query| items.iter().any(|item| item.first_match(query).is_some()))
            });
            let group_hidden = move || !has_items.get();
            view()
                .gap_1()
                .style_when(group_hidden, |style| style.hidden())
                .accessibility_elements_hidden(group_hidden)
                .children(group.heading.clone().map(|heading| {
                    text(heading)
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
                .children(group.items.iter().map(|item| self.item(item, true)))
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
            .style_when(move || p.high_contrast, move |style| style.bg(p.canvas))
            .style_when(
                move || nav.overlay(),
                move |style| {
                    let style = style
                        .rounded_r(px(PANE_CORNER_RADIUS))
                        .border_t(px(PANE_BORDER_WIDTH))
                        .border_r(px(PANE_BORDER_WIDTH))
                        .border_b(px(PANE_BORDER_WIDTH))
                        .border_color(p.section_border);
                    if p.high_contrast {
                        style
                    } else {
                        style.shadow([BoxShadow {
                            offset_x: px(2.0),
                            offset_y: px(2.0),
                            blur: px(16.0),
                            color: rgba(0x00000040).into(),
                            ..Default::default()
                        }])
                    }
                },
            )
            .style_when(
                move || nav.overlay() && !p.high_contrast && !acrylic.get(),
                |style| style.bg(ACRYLIC_FALLBACK),
            )
            .style_when(
                move || acrylic.get(),
                |style| {
                    let style = style.backdrop_blur(px(ACRYLIC_BLUR_RADIUS));
                    // Direct2D samples the app surface before DWM adds the
                    // window material. Restore coverage on the translucent
                    // content layer so sharp text cannot show through the blur.
                    #[cfg(windows)]
                    {
                        let style = style.backdrop_opacity(4.0);
                        if dark() {
                            // Reduce luminance contrast while retaining the hue of
                            // the blurred page. The combined matrix keeps about
                            // 5% of luminance contrast and 26% of chroma.
                            return style
                                .backdrop_brightness(0.075)
                                .backdrop_contrast(0.7)
                                .backdrop_saturate(5.0);
                        }
                        // Keep the light luminosity tint while letting blurred
                        // colors contribute roughly as much as in dark mode.
                        style.backdrop_saturate(1.65).bg(ACRYLIC_TINT)
                    }
                    #[cfg(not(windows))]
                    style.bg(ACRYLIC_TINT)
                },
            )
            .role(AccessibilityRole::Navigation)
            .label(label)
            .child(when(move || acrylic.get(), acrylic_grain))
            .child(
                scroll().w_full().flex_1().min_h(px(0.0)).child(
                    view()
                        .p_2()
                        .gap_2()
                        .children(entries)
                        .children(empty_message.map(|message| {
                            text(message)
                                .style_when(has_matches, |style| style.hidden())
                                .accessibility_elements_hidden(has_matches)
                                .px_2()
                                .py_2()
                                .text_size(px(14.0))
                                .text_color(p.muted)
                        })),
                ),
            )
            .children((!footer.is_empty()).then(|| {
                view()
                    .flex_none()
                    .border_t_1()
                    .border_color(p.section_border)
                    .p_2()
                    .children(footer.iter().map(|item| self.item(item, false)))
            }))
    }

    fn item(&self, item: &NavigationItem<K>, searchable: bool) -> View {
        let nav = self.nav;
        let p = self.palette;
        let selected = self.selected;
        let filter = self.filter;
        let row = match &item.kind {
            ItemKind::Destination { key, .. } => {
                let key = *key;
                let on_select = self.on_select.clone();
                let current = move || selected.get() == Some(key);
                sidebar_row(nav, item.name.clone(), item.icon.clone(), current, p)
                    .label(
                        item.accessibility_label
                            .as_ref()
                            .unwrap_or(&item.name)
                            .clone(),
                    )
                    .accessibility_state(move || AccessibilityState {
                        current: current().then_some(AccessibilityCurrent::Page),
                        ..Default::default()
                    })
                    .on_press(move || on_select(key))
            }
            ItemKind::Branch(children) => {
                let open = signal(false);
                let expanded =
                    move || !nav.rail() && (open.get() || (searchable && nav.filtering()));
                let collapsed = move || !expanded();
                let branch = item.clone();
                let current = computed(move || branch.contains(selected.get()));
                view()
                    .gap_1()
                    .child(
                        sidebar_row(
                            nav,
                            item.name.clone(),
                            item.icon.clone(),
                            move || collapsed() && current.get(),
                            p,
                        )
                        .label(
                            item.accessibility_label
                                .as_ref()
                                .unwrap_or(&item.name)
                                .clone(),
                        )
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(expanded()),
                            ..Default::default()
                        })
                        .disabled(move || searchable && nav.filtering())
                        .on_press(move || {
                            if nav.rail() {
                                nav.toggle();
                                open.set(true);
                            } else {
                                open.update(|open| *open = !*open);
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
                            .gap_1()
                            .style_when(collapsed, |style| style.hidden().invisible())
                            .accessibility_elements_hidden(collapsed)
                            .children(children.iter().map(|item| self.item(item, searchable))),
                    )
            }
        };
        if !searchable {
            return row;
        }
        let item = item.clone();
        let hidden = computed(move || filter.with(|query| item.first_match(query).is_none()));
        row.style_when(move || hidden.get(), |style| style.hidden().invisible())
            .accessibility_elements_hidden(move || hidden.get())
    }
}

fn sidebar_row(
    nav: Pane,
    name: SharedString,
    icon: Option<SharedString>,
    selected: impl Fn() -> bool + Copy + 'static,
    p: Palette,
) -> View {
    // Hovering a selected NavigationView item uses SubtleFillColorTertiary.
    let tertiary_fill = NAVIGATION_PRESS_FILL;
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
                .child(text(name.clone()).text_size(px(12.0)).text_color(p.ink)),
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
        .active(move |style| {
            if p.high_contrast {
                style.bg(p.action).text_color(p.action_text)
            } else {
                style.bg(NAVIGATION_PRESS_FILL).text_color(p.ink)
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
        .children(icon.map(|icon| {
            svg(ImageSrc::svg_markup(&icon))
                .size(px(20.0))
                .flex_none()
                .accessibility_elements_hidden(true)
        }))
        .child(
            text(name)
                .flex_1()
                .text_size(px(14.0))
                .style_when(move || nav.rail(), |style| style.hidden().invisible())
                .accessibility_elements_hidden(move || nav.rail()),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_items_match_names_and_keywords_in_pane_order() {
        let branch = NavigationItem::branch(
            "Controls",
            vec![
                NavigationItem::branch(
                    "Editing",
                    vec![NavigationItem::destination(1, "Éditeur").keywords("rich text")],
                ),
                NavigationItem::destination(2, "Text field"),
            ],
        );
        assert_eq!(branch.first_match(""), Some(1));
        assert_eq!(branch.first_match("éditeur rich"), Some(1));
        assert_eq!(branch.first_match("field text"), Some(2));
        assert_eq!(branch.first_match("missing"), None);
        assert!(branch.contains(Some(1)));
        assert!(branch.contains(Some(2)));
        assert!(!branch.contains(Some(3)));
        assert!(!branch.contains(None));
    }
}
