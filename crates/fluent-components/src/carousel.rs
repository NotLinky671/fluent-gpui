//! Fluent 2 carousel: a slider, a navigation row, and optional autoplay.
//!
//! The geometry lives in [`fluent_core::spec::carousel`]; this module owns the
//! state and the drawing. Three behaviours follow the usage guidance:
//!
//! - A caller may hold the index ([`Carousel::index`]) or let the carousel own
//!   it ([`Carousel::default_index`]). A controlled carousel never moves itself;
//!   it reports every request through [`Carousel::on_index_change`].
//! - Autoplay is opt-in ([`Carousel::autoplay`]) and always ships with a pause
//!   toggle, because "the user must always have the option of pausing".
//! - The navigation is one tab stop: the row takes focus and the arrow keys
//!   move the selection, instead of putting every step in the tab order.
//!
//! Slides fill the viewport; [`Carousel::peek`] reserves room for the next one
//! so a card layout shows a hint of what is coming. The width comes from a
//! canvas painted over the viewport, so the first frame lays out at zero width
//! and the next frame settles on the measured size — the same one-frame
//! measuring step the accordion uses for its panel.

use std::rc::Rc;
use std::time::{Duration, Instant};

use fluent_core::gpui_compat::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    StyledExt as _, Window, div, px,
};
use fluent_core::spec::carousel as spec;
use fluent_theme::FluentTheme;
use gpui::KeyDownEvent;

use crate::{Button, ButtonAppearance, ButtonShape, FluentIcon, interaction};

pub use fluent_core::spec::carousel::{CarouselLayout, CarouselNavAppearance, CarouselNavType};

/// Called with the index the carousel wants to show, once a step, a chevron or
/// an arrow key asks for it.
pub type SelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Called with the index the carousel wants to show.
pub type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Autoplay bookkeeping for one carousel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Autoplay {
    playing: bool,
    next_at: Option<Instant>,
}

/// A Fluent carousel.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    slides: Vec<AnyElement>,
    thumbnails: Vec<AnyElement>,
    index: Option<usize>,
    default_index: usize,
    circular: bool,
    peek: Pixels,
    nav: CarouselNavType,
    appearance: CarouselNavAppearance,
    layout: CarouselLayout,
    autoplay: Option<Duration>,
    on_index_change: Option<IndexHandler>,
    accessibility_label: Option<SharedString>,
    theme: Option<FluentTheme>,
    style: fluent_core::gpui_compat::StyleRefinement,
}

impl Carousel {
    /// Creates an empty carousel. Add slides with [`Carousel::slide`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            slides: Vec::new(),
            thumbnails: Vec::new(),
            index: None,
            default_index: 0,
            circular: false,
            peek: px(0.),
            nav: CarouselNavType::Steps,
            appearance: CarouselNavAppearance::Neutral,
            layout: CarouselLayout::Inline,
            autoplay: None,
            on_index_change: None,
            accessibility_label: None,
            theme: None,
            style: Default::default(),
        }
    }

    /// Appends one slide.
    pub fn slide(mut self, slide: impl IntoElement) -> Self {
        self.slides.push(slide.into_any_element());
        self
    }

    /// Appends every slide in `slides`.
    pub fn slides(mut self, slides: impl IntoIterator<Item = AnyElement>) -> Self {
        self.slides.extend(slides);
        self
    }

    /// Appends the thumbnail for the slide at the current position.
    ///
    /// Only [`CarouselNavType::Gallery`] reads these; a gallery falls back to
    /// steps when there is no thumbnail for a slide.
    pub fn thumbnail(mut self, thumbnail: impl IntoElement) -> Self {
        self.thumbnails.push(thumbnail.into_any_element());
        self
    }

    /// Holds the shown slide. A controlled carousel only reports requests.
    pub fn index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// The slide an uncontrolled carousel starts on.
    pub fn default_index(mut self, index: usize) -> Self {
        self.default_index = index;
        self
    }

    /// Wraps past the ends instead of disabling the chevrons.
    pub fn circular(mut self, circular: bool) -> Self {
        self.circular = circular;
        self
    }

    /// Leaves `peek` pixels of the next slide visible, separated by the slide gap.
    pub fn peek(mut self, peek: Pixels) -> Self {
        self.peek = peek;
        self
    }

    /// Chooses steps or thumbnails for the navigation.
    pub fn nav(mut self, nav: CarouselNavType) -> Self {
        self.nav = nav;
        self
    }

    /// Tints the selected step.
    pub fn nav_appearance(mut self, appearance: CarouselNavAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Puts the navigation row below the slides or over their bottom edge.
    pub fn layout(mut self, layout: CarouselLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Shows the autoplay toggle and advances every `interval`.
    ///
    /// Playback starts paused, matching upstream's `defaultChecked: false`; the
    /// user presses play, and the toggle stays available so autoplay can always
    /// be paused again.
    pub fn autoplay(mut self, interval: Duration) -> Self {
        self.autoplay = Some(interval);
        self
    }

    /// Called with the index the carousel wants to show.
    pub fn on_index_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_index_change = Some(Rc::new(handler));
        self
    }

    /// The name assistive technology reads for the whole carousel.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Overrides the theme.
    pub fn theme(mut self, theme: &FluentTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl Styled for Carousel {
    fn style(&mut self) -> &mut fluent_core::gpui_compat::StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Carousel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.slides.len();
        if count == 0 {
            return div().into_any_element();
        }

        let theme = self
            .theme
            .clone()
            .unwrap_or_else(|| FluentTheme::global(cx));
        let spec = spec::resolve(&theme, self.appearance, self.layout);
        let id = self.id.clone();
        let controlled = self.index;

        let index_state = window.use_keyed_state(
            SharedString::from(format!("carousel-index-{id:?}")),
            cx,
            |_, _| 0usize,
        );
        let width_state = window.use_keyed_state(
            SharedString::from(format!("carousel-width-{id:?}")),
            cx,
            |_, _| px(0.),
        );
        let autoplay_state = window.use_keyed_state(
            SharedString::from(format!("carousel-autoplay-{id:?}")),
            cx,
            |_, _| Autoplay::default(),
        );
        let nav_focus = window.use_keyed_state(
            SharedString::from(format!("carousel-nav-focus-{id:?}")),
            cx,
            |_, cx| cx.focus_handle().tab_stop(true),
        );

        let default_start = self.default_index.min(count - 1);
        if controlled.is_none() && *index_state.read(cx) == 0 && default_start != 0 {
            index_state.update(cx, |slot, cx| {
                *slot = default_start;
                cx.notify();
            });
        }
        let mut current = controlled
            .unwrap_or_else(|| *index_state.read(cx))
            .min(count - 1);

        if let Some(interval) = self.autoplay {
            let now = cx.background_executor().now();
            let mut auto = *autoplay_state.read(cx);
            if auto.playing {
                if auto.next_at.is_none() {
                    auto.next_at = Some(now + interval);
                } else if auto.next_at.is_some_and(|at| now >= at) {
                    let next = advanced(current, count, self.circular);
                    if next != current {
                        current = next;
                        if controlled.is_none() {
                            index_state.update(cx, |slot, cx| {
                                *slot = next;
                                cx.notify();
                            });
                        }
                        if let Some(handler) = &self.on_index_change {
                            handler(next, window, cx);
                        }
                    }
                    auto.next_at = Some(now + interval);
                }
                autoplay_state.update(cx, |slot, cx| {
                    if *slot != auto {
                        *slot = auto;
                        cx.notify();
                    }
                });
                window.request_animation_frame();
            }
        }

        let select: SelectHandler = Rc::new({
            let index_state = index_state.clone();
            let autoplay_state = autoplay_state.clone();
            let handler = self.on_index_change.clone();
            move |next, window, cx| {
                let next = next.min(count - 1);
                if controlled.is_none() {
                    index_state.update(cx, |slot, cx| {
                        if *slot != next {
                            *slot = next;
                            cx.notify();
                        }
                    });
                }
                restart(&autoplay_state, cx);
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            }
        });

        let viewport = *width_state.read(cx);
        let slide_width = spec.slide_width(viewport, self.peek);
        let target = spec.slide_offset(current, slide_width, self.peek);
        let offset = target;

        let mut row = div()
            .flex()
            .flex_row()
            .items_stretch()
            .relative()
            .left(offset)
            .h_full();
        for slide in self.slides {
            row = row.child(div().flex_none().w(slide_width).h_full().child(slide));
        }

        let stage = div()
            .relative()
            .flex_1()
            .min_h(px(0.))
            .w_full()
            .overflow_hidden()
            .child({
                let width_state = width_state.clone();
                gpui::canvas(
                    |_, _, _| (),
                    move |bounds, _, _, cx| {
                        let width: Pixels = bounds.size.width;
                        width_state.update(cx, |slot, cx| {
                            if *slot != width {
                                *slot = width;
                                cx.notify();
                            }
                        });
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full()
            })
            .child(row);

        let nav_handle = nav_focus.read(cx).clone();
        let mut navigation = div()
            .id(SharedString::from(format!("carousel-nav-{id:?}")))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .w_full()
            .track_focus(&nav_handle)
            .on_key_down({
                let select = select.clone();
                move |event: &KeyDownEvent, window, cx| match event.keystroke.key.as_str() {
                    "left" => {
                        cx.stop_propagation();
                        if current > 0 || self.circular {
                            select(previous(current, count, self.circular), window, cx);
                        }
                    }
                    "right" => {
                        cx.stop_propagation();
                        if current + 1 < count || self.circular {
                            select(advanced(current, count, self.circular), window, cx);
                        }
                    }
                    _ => {}
                }
            });

        if self.autoplay.is_some() {
            let playing = autoplay_state.read(cx).playing;
            navigation = navigation.child(
                div().mr(spec.nav_gap).child(
                    div()
                        .size(spec.autoplay_size)
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(spec.autoplay_size / 2.0)
                        .bg(spec.control_surface)
                        .child(
                            Button::new(SharedString::from(format!("carousel-play-{id:?}")))
                                .appearance(ButtonAppearance::Subtle)
                                .shape(ButtonShape::Circular)
                                .icon_only()
                                .icon_named(if playing { "pause" } else { "play" })
                                .size(crate::ControlSize::Medium)
                                .accessibility_label(if playing {
                                    "Pause autoplay"
                                } else {
                                    "Start autoplay"
                                })
                                .on_click({
                                    let autoplay_state = autoplay_state.clone();
                                    move |_, _, cx| {
                                        autoplay_state.update(cx, |slot, cx| {
                                            slot.playing = !slot.playing;
                                            slot.next_at = None;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                ),
            );
        }

        let prev_disabled = !self.circular && current == 0;
        navigation = navigation.child(
            Button::new(SharedString::from(format!("carousel-prev-{id:?}")))
                .appearance(ButtonAppearance::Subtle)
                .icon_only()
                .icon(FluentIcon::ChevronLeft)
                .accessibility_label("Previous slide")
                .disabled(prev_disabled)
                .on_click({
                    let select = select.clone();
                    move |_, window, cx| select(previous(current, count, self.circular), window, cx)
                }),
        );

        if matches!(self.nav, CarouselNavType::Gallery) && self.thumbnails.len() == count {
            let mut gallery = div().flex().flex_row().items_center();
            for (index, thumbnail) in self.thumbnails.into_iter().enumerate() {
                let selected = index == current;
                let size = spec.thumbnail_size(selected);
                gallery = gallery.child(
                    div()
                        .id(SharedString::from(format!("carousel-thumb-{id:?}-{index}")))
                        .mx(spec.thumbnail_margin)
                        .w(size)
                        .h(size)
                        .flex_none()
                        .overflow_hidden()
                        .rounded(spec.thumbnail_radius)
                        .cursor_pointer()
                        .role(Role::Tab)
                        .aria_selected(selected)
                        .aria_position_in_set(index + 1)
                        .aria_size_of_set(count)
                        .on_click({
                            let select = select.clone();
                            move |_, window, cx| select(index, window, cx)
                        })
                        .child(thumbnail),
                );
            }
            navigation = navigation.child(gallery);
        } else {
            let mut steps = div().flex().flex_row().items_center();
            for index in 0..count {
                let selected = index == current;
                let hovered = interaction::flag(
                    SharedString::from(format!("carousel-step-hover-{id:?}-{index}")),
                    window,
                    cx,
                );
                let colour = spec.step_colour(selected, *hovered.read(cx), false);
                let mut step = div()
                    .id(SharedString::from(format!("carousel-step-{id:?}-{index}")))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(spec.step_footprint())
                    .h(spec.step_footprint())
                    .cursor_pointer()
                    .role(Role::Tab)
                    .aria_selected(selected)
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(count)
                    .aria_label(SharedString::from(format!(
                        "Slide {} of {}",
                        index + 1,
                        count
                    )))
                    .on_click({
                        let select = select.clone();
                        move |_, window, cx| select(index, window, cx)
                    })
                    .child(
                        div()
                            .w(spec.step_width(selected))
                            .h(spec.step)
                            .rounded(spec.step_radius)
                            .bg(colour),
                    );
                interaction::hover(step.interactivity(), hovered);
                steps = steps.child(step);
            }
            navigation = navigation.child(steps);
        }

        let next_disabled = !self.circular && current + 1 >= count;
        navigation = navigation.child(
            Button::new(SharedString::from(format!("carousel-next-{id:?}")))
                .appearance(ButtonAppearance::Subtle)
                .icon_only()
                .icon(FluentIcon::ChevronRight)
                .accessibility_label("Next slide")
                .disabled(next_disabled)
                .on_click({
                    let select = select.clone();
                    move |_, window, cx| select(advanced(current, count, self.circular), window, cx)
                }),
        );

        let mut root = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .role(Role::Group)
            .refine_style(&self.style);
        if let Some(label) = self.accessibility_label {
            root = root.aria_label(label);
        }

        match self.layout {
            CarouselLayout::Inline => root.child(stage).child(navigation.mt(spec.nav_gap)),
            CarouselLayout::Overlay => root.child(
                stage.child(
                    navigation
                        .absolute()
                        .bottom(spec.nav_overlay_inset)
                        .left_0(),
                ),
            ),
        }
        .into_any_element()
    }
}

fn restart(autoplay: &Entity<Autoplay>, cx: &mut App) {
    autoplay.update(cx, |slot, cx| {
        slot.next_at = None;
        cx.notify();
    });
}

fn advanced(current: usize, count: usize, circular: bool) -> usize {
    if current + 1 < count {
        current + 1
    } else if circular {
        0
    } else {
        current
    }
}

fn previous(current: usize, count: usize, circular: bool) -> usize {
    if current > 0 {
        current - 1
    } else if circular {
        count - 1
    } else {
        current
    }
}

#[cfg(test)]
mod tests;
