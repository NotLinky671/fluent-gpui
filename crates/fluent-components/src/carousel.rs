//! Fluent 2 carousel: a slider, a navigation row, and optional autoplay.
//!
//! The geometry lives in [`fluent_core::spec::carousel`]; this module owns the
//! state and the drawing. Three behaviours follow the usage guidance:
//!
//! - A caller may hold the index ([`Carousel::index`]) or let the carousel own
//!   it ([`Carousel::default_index`]). A controlled carousel never moves itself;
//!   it reports every request through [`Carousel::on_index_change`].
//! - Autoplay is opt-in ([`Carousel::autoplay`]) and always ships with a pause
//!   toggle, because "the user must always have the option of pausing". The
//!   timer runs on the window's executor, so a paused carousel paints nothing
//!   while it waits.
//! - The navigation is one tab stop: the row takes focus and the arrow keys
//!   move a cursor through the play toggle, the chevrons and the markers.
//!
//! Every slide stays mounted so the track can move without rebuilding, but only
//! the current slide is reachable: the others are wrapped in [`crate::inert`],
//! which keeps their pixels and drops their hit boxes, tab stops and
//! accessibility nodes.
//!
//! Slides fill the viewport; [`Carousel::peek`] reserves room for the next one
//! so a card layout shows a hint of what is coming. The width comes from a
//! canvas painted over the viewport, so the first frame lays out at zero width
//! and the next frame settles on the measured size — the same one-frame
//! measuring step the accordion uses for its panel.

use std::rc::Rc;
use std::time::Duration;

use fluent_core::gpui_compat::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    StyledExt as _, Window, div, px,
};
use fluent_core::spec::carousel as spec;
use fluent_theme::FluentTheme;
use gpui::{AsyncWindowContext, FocusHandle, KeyDownEvent, ScrollHandle, Task};

use crate::inert::Inert;
use crate::{Button, ButtonAppearance, ButtonShape, FluentIcon, interaction};

pub use fluent_core::spec::carousel::{CarouselLayout, CarouselNavAppearance, CarouselNavType};

/// Called with the index the carousel wants to show, once a step, a chevron or
/// an arrow key asks for it.
pub type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// State that has to survive a repaint: the slide an uncontrolled carousel
/// shows, the keyboard cursor inside the navigation row, and the handles used to
/// notice when focus sits in a slide that is about to be hidden.
#[derive(Default)]
struct Track {
    started: bool,
    index: usize,
    cursor: Option<usize>,
    shown: Option<usize>,
    scroll: ScrollHandle,
    slides: Vec<FocusHandle>,
}

/// Autoplay bookkeeping for one carousel.
///
/// The running timer is a task on the window's executor. Bumping `generation`
/// and dropping the task is what stops it: a timer that wakes up after a pause,
/// a restart or a manual step sees a stale generation and returns without
/// touching the carousel, so a pending tick can never fire twice.
#[derive(Default)]
struct Autoplay {
    playing: bool,
    generation: u64,
    task: Option<Task<()>>,
}

/// One stop on the navigation row, in the order the arrow keys walk them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Play,
    Prev,
    Marker(usize),
    Next,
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
    ///
    /// Read once, when the carousel first renders; a later change is not applied,
    /// because moving the index is what [`Carousel::index`] is for.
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
        let focus_ring = theme.tokens().color.stroke_focus_2;
        let id = self.id.clone();
        let controlled = self.index;
        let circular = self.circular;
        let interval = self.autoplay;

        let track = window.use_keyed_state(
            SharedString::from(format!("carousel-track-{id:?}")),
            cx,
            |_, _| Track::default(),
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
        let nav_handle: FocusHandle = nav_focus.read(cx).clone();

        // `default_index` seeds the uncontrolled index exactly once; afterwards
        // the carousel owns it and the prop is only the starting point.
        track.update(cx, |track, cx| {
            if !track.started {
                track.started = true;
                track.index = self.default_index.min(count - 1);
            }
            if track.index >= count {
                track.index = count - 1;
            }
            if track.slides.len() != count {
                track.slides = (0..count)
                    .map(|_| cx.focus_handle().tab_stop(false))
                    .collect();
            }
        });

        let current = controlled
            .unwrap_or_else(|| track.read(cx).index)
            .min(count - 1);

        let has_play = interval.is_some();
        let mut controls = Vec::with_capacity(count + 3);
        if has_play {
            controls.push(Control::Play);
        }
        controls.push(Control::Prev);
        for index in 0..count {
            controls.push(Control::Marker(index));
        }
        controls.push(Control::Next);

        if !has_play {
            autoplay_state.update(cx, |state, _| {
                state.playing = false;
                state.generation = state.generation.wrapping_add(1);
                state.task = None;
            });
        }

        let select: IndexHandler = Rc::new({
            let track = track.clone();
            let autoplay_state = autoplay_state.clone();
            let handler = self.on_index_change.clone();
            let slides: Vec<FocusHandle> = track.read(cx).slides.clone();
            let nav_handle = nav_handle.clone();
            move |next, window, cx| {
                let next = next.min(count - 1);

                // The slide that is about to leave holds the keyboard: hand it
                // to the navigation row, which is visible and is the carousel's
                // single tab stop. Focus outside the carousel is left alone.
                if next != current
                    && slides
                        .get(current)
                        .is_some_and(|handle| handle.contains_focused(window, cx))
                {
                    window.focus(&nav_handle, cx);
                }

                if controlled.is_none() {
                    track.update(cx, |track, cx| {
                        if track.index != next {
                            track.index = next;
                            cx.notify();
                        }
                    });
                }
                track.update(cx, |track, cx| {
                    track.cursor = Some(marker_slot(next, has_play));
                    cx.notify();
                });
                reset(&autoplay_state, cx);
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            }
        });

        // The timer lives on the window's executor, not in the paint pass: a
        // waiting carousel repaints nothing, and every tick re-checks the
        // generation so a stale timer cannot advance a paused carousel.
        let running = autoplay_state.read(cx).task.is_some();
        let playing = autoplay_state.read(cx).playing && has_play;
        if playing && !running {
            let generation = autoplay_state.update(cx, |state, _| {
                state.generation = state.generation.wrapping_add(1);
                state.generation
            });
            let handler = self.on_index_change.clone();
            let autoplay = autoplay_state.clone();
            let index_state = track.clone();
            let nav_for_tick = nav_focus.clone();
            let interval = interval.expect("autoplay is only spawned with an interval");
            let task = window.spawn(cx, async move |cx: &mut AsyncWindowContext| {
                let executor = cx.background_executor().clone();
                loop {
                    executor.timer(interval).await;
                    let keep_going = cx
                        .update(|window, cx| {
                            let alive = {
                                let state = autoplay.read(cx);
                                state.generation == generation && state.playing
                            };
                            if !alive {
                                return false;
                            }
                            let from = controlled
                                .unwrap_or_else(|| index_state.read(cx).index)
                                .min(count - 1);
                            let next = advanced(from, count, circular);
                            if next != from {
                                // The slide that leaves takes its buttons with
                                // it, so the keyboard has to travel before they
                                // go inert.
                                let hiding = index_state
                                    .read(cx)
                                    .slides
                                    .get(from)
                                    .is_some_and(|handle| handle.contains_focused(window, cx));
                                if hiding {
                                    let nav = nav_for_tick.read(cx).clone();
                                    window.focus(&nav, cx);
                                }
                                index_state.update(cx, |state, cx| {
                                    state.cursor = Some(marker_slot(next, has_play));
                                    if controlled.is_none() {
                                        state.index = next;
                                    }
                                    cx.notify();
                                });
                                if let Some(handler) = &handler {
                                    handler(next, window, cx);
                                }
                            }
                            true
                        })
                        .unwrap_or(false);
                    if !keep_going {
                        break;
                    }
                }
            });
            autoplay_state.update(cx, |state, _| state.task = Some(task));
        }

        let viewport = *width_state.read(cx);
        let slide_width = spec.slide_width(viewport, self.peek);
        let offset = spec.slide_offset(current, slide_width, self.peek);

        let mut row = div()
            .flex()
            .flex_row()
            .items_stretch()
            .relative()
            .left(offset)
            .h_full();
        // The offset reserves the slide gap for a peeked layout, so the row has
        // to leave the same gap between slides or every step lands 20px short.
        if self.peek > px(0.) {
            row = row.gap(spec.slide_gap);
        }

        let slides = track.read(cx).slides.clone();
        for (index, slide) in self.slides.into_iter().enumerate() {
            let handle = slides.get(index).cloned();
            let mut cell = div().flex_none().w(slide_width).h_full().child(slide);
            if let Some(handle) = handle.as_ref() {
                cell = cell.track_focus(handle);
            }
            if index == current {
                row = row.child(cell);
            } else {
                // Mounted for the track to slide, but not reachable: no tab stop,
                // no hit box, no accessibility node.
                row = row.child(Inert::new(cell));
            }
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

        let gallery =
            matches!(self.nav, CarouselNavType::Gallery) && self.thumbnails.len() == count;
        let marker_width = if gallery {
            spec.thumbnail_selected + spec.thumbnail_margin * 2.0
        } else {
            spec.step_footprint()
        };
        let chrome = (controls.len() - count) as f32 * (px(32.) + px(4.));
        // Wide enough: keep the row centred and immovable. Narrow: the markers
        // scroll inside the space the chevrons leave, so every marker stays
        // reachable instead of pushing the controls past the edge.
        let scrollable = viewport > px(0.) && marker_width * count as f32 + chrome > viewport;

        let track_scroll = track.read(cx).scroll.clone();
        let mut markers = div()
            .id(SharedString::from(format!("carousel-markers-{id:?}")))
            .flex()
            .flex_row()
            .items_center()
            .min_w(px(0.))
            .role(Role::Group)
            .aria_label("Carousel slides");
        if scrollable {
            markers = markers
                .flex_1()
                .overflow_x_scroll()
                .track_scroll(&track_scroll);
        } else {
            markers = markers.flex_none();
        }

        if let Some(shown) = track.read(cx).shown {
            if shown != current {
                track_scroll.scroll_to_item(current);
                track.update(cx, |state, _| state.shown = Some(current));
            }
        } else {
            track_scroll.scroll_to_item(current);
            track.update(cx, |state, _| state.shown = Some(current));
        }

        if gallery {
            for (index, thumbnail) in self.thumbnails.into_iter().enumerate() {
                let selected = index == current;
                let size = spec.thumbnail_size(selected);
                markers = markers.child(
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
                        .aria_label(SharedString::from(format!(
                            "Slide {} of {}",
                            index + 1,
                            count
                        )))
                        .on_click({
                            let select = select.clone();
                            move |_, window, cx| select(index, window, cx)
                        })
                        .child(thumbnail),
                );
            }
        } else {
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
                markers = markers.child(step);
            }
        }

        let toggle = {
            let autoplay_state = autoplay_state.clone();
            move |window: &mut Window, cx: &mut App| {
                autoplay_state.update(cx, |state, cx| {
                    state.playing = !state.playing;
                    state.generation = state.generation.wrapping_add(1);
                    state.task = None;
                    cx.notify();
                });
                let _ = window;
            }
        };

        let mut navigation = div()
            .id(SharedString::from(format!("carousel-nav-{id:?}")))
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .w_full()
            .role(Role::Group)
            .aria_label("Carousel navigation")
            .track_focus(&nav_handle)
            .on_key_down({
                let select = select.clone();
                let track = track.clone();
                let toggle = toggle.clone();
                move |event: &KeyDownEvent, window, cx| {
                    let cursor = track
                        .read(cx)
                        .cursor
                        .unwrap_or_else(|| marker_slot(current, has_play))
                        .min(controls.len() - 1);
                    match event.keystroke.key.as_str() {
                        "left" | "right" => {
                            cx.stop_propagation();
                            let step = if event.keystroke.key == "left" { -1 } else { 1 };
                            let next = step_cursor(cursor, controls.len(), step, circular);
                            track.update(cx, |track, cx| {
                                track.cursor = Some(next);
                                cx.notify();
                            });
                            if let Some(Control::Marker(index)) = controls.get(next).copied() {
                                select(index, window, cx);
                            }
                        }
                        "enter" | "space" => {
                            cx.stop_propagation();
                            match controls.get(cursor).copied() {
                                Some(Control::Play) => toggle(window, cx),
                                Some(Control::Prev) => {
                                    select(previous(current, count, circular), window, cx)
                                }
                                Some(Control::Next) => {
                                    select(advanced(current, count, circular), window, cx)
                                }
                                Some(Control::Marker(index)) => select(index, window, cx),
                                None => {}
                            }
                        }
                        _ => {}
                    }
                }
            })
            .child(
                // A visible focus ring that costs no layout: a border would
                // change the row's size the moment the keyboard arrived.
                gpui::canvas(|_, _, _| (), {
                    let nav_handle = nav_handle.clone();
                    move |bounds, _, window, _| {
                        if nav_handle.is_focused(window) && window.last_input_was_keyboard() {
                            window.paint_quad(
                                gpui::fill(bounds, gpui::transparent_black())
                                    .corner_radii(px(6.))
                                    .border_widths(gpui::Edges::all(px(2.)))
                                    .border_color(focus_ring),
                            );
                        }
                    }
                })
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );

        if has_play {
            let playing = autoplay_state.read(cx).playing;
            navigation = navigation.child(
                div()
                    .size(spec.autoplay_size)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Button::new(SharedString::from(format!("carousel-play-{id:?}")))
                            .appearance(ButtonAppearance::Subtle)
                            .shape(ButtonShape::Circular)
                            .icon_only()
                            .focusable(false)
                            .icon_named(if playing { "pause" } else { "play" })
                            .size(crate::ControlSize::Medium)
                            .accessibility_label(if playing {
                                "Pause autoplay"
                            } else {
                                "Start autoplay"
                            })
                            .on_click({
                                let toggle = toggle.clone();
                                move |_, window, cx| toggle(window, cx)
                            }),
                    ),
            );
        }

        let prev_disabled = !circular && current == 0;
        navigation = navigation.child(
            Button::new(SharedString::from(format!("carousel-prev-{id:?}")))
                .appearance(ButtonAppearance::Subtle)
                .icon_only()
                .focusable(false)
                .icon(FluentIcon::ChevronLeft)
                .accessibility_label("Previous slide")
                .disabled(prev_disabled)
                .on_click({
                    let select = select.clone();
                    move |_, window, cx| select(previous(current, count, circular), window, cx)
                }),
        );

        navigation = navigation.child(markers);

        let next_disabled = !circular && current + 1 >= count;
        navigation = navigation.child(
            Button::new(SharedString::from(format!("carousel-next-{id:?}")))
                .appearance(ButtonAppearance::Subtle)
                .icon_only()
                .focusable(false)
                .icon(FluentIcon::ChevronRight)
                .accessibility_label("Next slide")
                .disabled(next_disabled)
                .on_click({
                    let select = select.clone();
                    move |_, window, cx| select(advanced(current, count, circular), window, cx)
                }),
        );

        let mut root = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .role(Role::Group)
            .refine_style(&self.style);
        if let Some(label) = self.accessibility_label {
            root = root.aria_label(label);
        }
        if self.layout == CarouselLayout::Overlay {
            root = root.child(stage.child(navigation.absolute().bottom(spec.nav_overlay_inset)));
        } else {
            root = root.child(stage).child(navigation.mt(spec.nav_gap));
        }

        root.into_any_element()
    }
}

/// Stops the running timer and arms the next render to start a fresh one.
fn reset(autoplay: &Entity<Autoplay>, cx: &mut App) {
    autoplay.update(cx, |state, _| {
        state.generation = state.generation.wrapping_add(1);
        state.task = None;
    });
}

/// Where the marker for `index` sits in the list of navigation controls.
fn marker_slot(index: usize, has_play: bool) -> usize {
    index + 1 + usize::from(has_play)
}

/// Moves the navigation cursor one control, wrapping only when circular.
fn step_cursor(cursor: usize, len: usize, step: isize, circular: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let next = cursor as isize + step;
    if next < 0 {
        if circular { len - 1 } else { 0 }
    } else if next as usize >= len {
        if circular { 0 } else { len - 1 }
    } else {
        next as usize
    }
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
mod review_tests;
#[cfg(test)]
mod tests;
