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
use std::time::{Duration, Instant};

use fluent_core::gpui_compat::{
    AnyElement, App, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement,
    Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled,
    StyledExt as _, Window, div, px,
};
use fluent_core::spec::carousel as spec;
use fluent_theme::FluentTheme;
use gpui::{
    AsyncWindowContext, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    KeyDownEvent, LayoutId, ScrollHandle, Task, point,
};

use crate::inert::Inert;
use crate::{Button, ButtonAppearance, ButtonShape, FluentIcon, interaction};

pub use fluent_core::spec::carousel::{CarouselLayout, CarouselNavAppearance, CarouselNavType};

/// Draws a cell once and paints its wrapped peek from the same scene geometry.
struct PeekCopy {
    cell: AnyElement,
    offset: Pixels,
}

impl IntoElement for PeekCopy {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for PeekCopy {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        (self.cell.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        window.prepaint_with_copy(|window| self.cell.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let offset = point(self.offset, px(0.));
        window.paint_with_copy(offset, bounds + offset, |window| {
            self.cell.paint(window, cx)
        });
    }
}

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
    cursor: Option<Control>,
    shown: Option<usize>,
    scroll: ScrollHandle,
    scroll_target: Option<(usize, Pixels, Pixels)>,
    slides: Vec<FocusHandle>,
    /// The trip the row is in the middle of: which slide it left and when.
    ///
    /// It lives here, not in a render-local value, so a repaint in the middle of
    /// the slide continues the same trip instead of restarting it — the same
    /// reason the accordion keeps its chevron angle in window state.
    motion: Option<SlideMotion>,
    /// With two circular slides, either chevron can request the same index.
    requested_step: Option<(usize, SlideDirection)>,
}

#[derive(Clone, Copy)]
enum SlideDirection {
    Backward,
    Forward,
}

/// A trip the row is in the middle of.
#[derive(Clone, Copy)]
struct SlideMotion {
    /// Row position the trip starts from, in the order the row is painted in.
    from: usize,
    /// Row position the trip lands on.
    to: usize,
    /// How far the painted order is rotated so a wrap is a single step.
    rotation: usize,
    started: Instant,
}

/// Keeps the shortest path contiguous by rotating the row only when it crosses
/// the seam. A directional request breaks the tie for two slides.
fn slide_motion(
    from: usize,
    to: usize,
    count: usize,
    circular: bool,
    requested_direction: Option<SlideDirection>,
    now: Instant,
) -> SlideMotion {
    let distance = from.abs_diff(to);
    let crosses_seam = circular
        && match requested_direction {
            Some(SlideDirection::Forward) => from > to,
            Some(SlideDirection::Backward) => from < to,
            None => count - distance < distance,
        };
    let rotation = if !crosses_seam {
        0
    } else if from > to {
        to + 1
    } else {
        to
    };
    SlideMotion {
        from: (from + count - rotation) % count,
        to: (to + count - rotation) % count,
        rotation,
        started: now,
    }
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
    interval: Option<Duration>,
    config: Option<PlaybackConfig>,
}

impl Autoplay {
    fn reset_timer(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.task = None;
    }
}

struct PlaybackConfig {
    index: Option<usize>,
    count: usize,
    circular: bool,
    handler: Option<IndexHandler>,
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
            circular: true,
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
    ///
    /// On by default, which is how the example on the Fluent site behaves: the
    /// index wraps and both chevrons stay enabled when there are multiple slides.
    /// Pass `false` for a carousel that stops at the ends.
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
        let id = self.id.clone();
        let controlled = self.index;
        let circular = self.circular;
        let interval = self.autoplay.filter(|_| count > 0);

        let track = window.use_keyed_state(
            SharedString::from(format!("carousel-track-{id:?}")),
            cx,
            |_, _| Track::default(),
        );
        let autoplay_state = window.use_keyed_state(
            SharedString::from(format!("carousel-autoplay-{id:?}")),
            cx,
            |_, _| Autoplay::default(),
        );
        let nav_handle = window
            .use_keyed_state(
                SharedString::from(format!("carousel-nav-focus-{id:?}")),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone();

        autoplay_state.update(cx, |state, _| {
            if state.interval != interval {
                state.interval = interval;
                state.reset_timer();
            }
            if interval.is_none() {
                state.playing = false;
                state.config = None;
            } else {
                state.config = Some(PlaybackConfig {
                    index: controlled,
                    count,
                    circular,
                    handler: self.on_index_change.clone(),
                });
            }
        });

        let leaving_focus = track.read(cx).shown.and_then(|shown| {
            track
                .read(cx)
                .slides
                .get(shown)
                .filter(|handle| handle.contains_focused(window, cx))
                .map(|_| shown)
        });
        if count == 0 {
            if leaving_focus.is_some() || nav_handle.contains_focused(window, cx) {
                window.blur(cx);
            }
            track.update(cx, |track, _| {
                track.shown = None;
                track.cursor = None;
                track.slides.clear();
                track.scroll_target = None;
                track.motion = None;
                track.requested_step = None;
            });
            return div().into_any_element();
        }

        // Reconcile focus against the page that will actually render. A
        // controlled request has no effect until the caller changes its index.
        let current = track.update(cx, |track, cx| {
            if !track.started {
                track.started = true;
                track.index = self.default_index;
            }
            track.index = track.index.min(count - 1);
            let current = controlled.unwrap_or(track.index).min(count - 1);
            // A repaint has to leave a trip in flight alone: the store records
            // the index it last painted, so comparing again on the next pass
            // sees no change and must not stop the row mid-slide.
            let previous = track.shown.replace(current);
            if track.slides.len() != count || cx.reduce_motion() {
                // A different slide set invalidates positions in the old row.
                track.motion = None;
                track.requested_step = None;
            } else if let Some(previous) = previous.filter(|previous| *previous != current) {
                let requested_direction = track
                    .requested_step
                    .take()
                    .filter(|(target, _)| *target == current && circular)
                    .map(|(_, direction)| direction);
                track.motion = Some(slide_motion(
                    previous,
                    current,
                    count,
                    circular,
                    requested_direction,
                    cx.background_executor().now(),
                ));
            }
            track.slides.truncate(count);
            track
                .slides
                .resize_with(count, || cx.focus_handle().tab_stop(false));
            current
        });
        if leaving_focus.is_some_and(|shown| shown != current) {
            track.update(cx, |track, _| track.cursor = None);
            window.focus(&nav_handle, cx);
        }

        let theme = self
            .theme
            .clone()
            .unwrap_or_else(|| FluentTheme::global(cx));
        let spec = spec::resolve(&theme, self.appearance, self.layout);
        let focus_ring = theme.tokens().color.stroke_focus_2;
        let width_state = window.use_keyed_state(
            SharedString::from(format!("carousel-width-{id:?}")),
            cx,
            |_, _| px(0.),
        );
        let has_play = interval.is_some();
        let mut controls = Vec::with_capacity(count + 3);
        if has_play {
            controls.push(Control::Play);
        }
        controls.push(Control::Prev);
        controls.extend((0..count).map(Control::Marker));
        controls.push(Control::Next);
        let prev_disabled = count == 1 || (!circular && current == 0);
        let next_disabled = count == 1 || (!circular && current + 1 == count);

        let select = Rc::new({
            let track = track.clone();
            let autoplay_state = autoplay_state.clone();
            let handler = self.on_index_change.clone();
            move |next, direction: Option<SlideDirection>, window: &mut Window, cx: &mut App| {
                track.update(cx, |track, cx| {
                    track.requested_step = direction
                        .filter(|_| count == 2 && circular && next != current)
                        .map(|direction| (next, direction));
                    if controlled.is_none() && track.index != next {
                        track.index = next;
                        cx.notify();
                    }
                });
                autoplay_state.update(cx, |state, cx| {
                    if state.playing {
                        state.reset_timer();
                        cx.notify();
                    }
                });
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            }
        });

        if let Some(interval) = interval {
            ensure_autoplay_timer(&autoplay_state, &track, interval, window, cx);
        }

        let viewport = *width_state.read(cx);
        let slide_width = spec.slide_width(viewport, self.peek);
        let active_motion = track.read(cx).motion.and_then(|motion| {
            let elapsed = cx
                .background_executor()
                .now()
                .saturating_duration_since(motion.started);
            if elapsed >= spec::DURATION_SLIDE {
                // Paint the resting order on the landing frame, including the
                // next slide's peek if there is one.
                track.update(cx, |track, _| track.motion = None);
                return None;
            }
            window.request_animation_frame();
            let progress = elapsed.as_secs_f32() / spec::DURATION_SLIDE.as_secs_f32();
            let share = spec::slide_progress(progress, theme.tokens().curve.decelerate_mid);
            let offset =
                spec.slide_offset_between(motion.from, motion.to, slide_width, self.peek, share);
            Some((motion.rotation, offset))
        });
        let (rotation, offset) = active_motion
            .unwrap_or_else(|| (0, spec.slide_offset(current, slide_width, self.peek)));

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
        let mut ordered: Vec<AnyElement> = self.slides.into_iter().collect();
        ordered.rotate_left(rotation);
        let gap = if self.peek > px(0.) {
            spec.slide_gap
        } else {
            px(0.)
        };
        let wrap_offset = (slide_width + gap) * count as f32;
        let show_wrap =
            self.circular && count > 1 && self.peek > px(0.) && offset + wrap_offset < viewport;
        let relocated = (show_wrap && offset + slide_width <= px(0.)).then(|| ordered.remove(0));
        if relocated.is_some() {
            // Keep the original cell's space and gap in the track.
            row = row.child(div().flex_none().w(slide_width).h_full());
        }
        let shift = usize::from(relocated.is_some());
        for (position, slide) in ordered.into_iter().enumerate() {
            let index = (rotation + position + shift) % count;
            let mut cell = div().flex_none().w(slide_width).h_full().child(slide);
            if let Some(handle) = slides.get(index) {
                cell = cell.track_focus(handle);
            }
            let cell = if index == current {
                cell.into_any_element()
            } else {
                Inert::new(cell).into_any_element()
            };
            if show_wrap && position == 0 && relocated.is_none() {
                // The cell is visible at both edges during this part of the trip.
                row = row.child(PeekCopy {
                    cell,
                    offset: wrap_offset,
                });
            } else {
                row = row.child(cell);
            }
        }
        if let Some(slide) = relocated {
            row = row.child(Inert::new(
                div().flex_none().w(slide_width).h_full().child(slide),
            ));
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
        let marker_extent = marker_width * count as f32 + chrome;
        let scrollable = viewport > px(0.) && marker_extent > viewport;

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

        // Queue the reveal when the selected marker or the scrolling geometry
        // changes. Subsequent redraws leave user scrolling alone.
        let scroll_target = scrollable.then_some((current, viewport, marker_extent));
        track.update(cx, |track, _| {
            if track.scroll_target != scroll_target {
                if scroll_target.is_some() {
                    track_scroll.scroll_to_item(current);
                }
                track.scroll_target = scroll_target;
            }
        });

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
                            move |_, window, cx| select(index, None, window, cx)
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
                        move |_, window, cx| select(index, None, window, cx)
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
            move |cx: &mut App| {
                autoplay_state.update(cx, |state, cx| {
                    state.playing = !state.playing;
                    state.reset_timer();
                    cx.notify();
                });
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
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    let cursor = track
                        .read(cx)
                        .cursor
                        .and_then(|control| controls.iter().position(|item| *item == control))
                        .unwrap_or_else(|| marker_slot(current, has_play));
                    match event.keystroke.key.as_str() {
                        "left" | "right" => {
                            cx.stop_propagation();
                            let step = if event.keystroke.key == "left" { -1 } else { 1 };
                            let next = step_cursor(cursor, controls.len(), step, circular);
                            let control = controls[next];
                            track.update(cx, |track, cx| {
                                track.cursor = Some(control);
                                cx.notify();
                            });
                            if let Control::Marker(index) = control {
                                select(index, None, window, cx);
                            }
                        }
                        "enter" | "space" => {
                            cx.stop_propagation();
                            if event.is_held {
                                return;
                            }
                            match controls[cursor] {
                                Control::Play => toggle(cx),
                                Control::Prev if !prev_disabled => {
                                    select(
                                        previous(current, count, circular),
                                        Some(SlideDirection::Backward),
                                        window,
                                        cx,
                                    );
                                }
                                Control::Next if !next_disabled => {
                                    select(
                                        advanced(current, count, circular),
                                        Some(SlideDirection::Forward),
                                        window,
                                        cx,
                                    );
                                }
                                Control::Marker(index) => select(index, None, window, cx),
                                Control::Prev | Control::Next => {}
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
                                move |_, _, cx| toggle(cx)
                            }),
                    ),
            );
        }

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
                    move |_, window, cx| {
                        select(
                            previous(current, count, circular),
                            Some(SlideDirection::Backward),
                            window,
                            cx,
                        )
                    }
                }),
        );

        navigation = navigation.child(markers);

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
                    move |_, window, cx| {
                        select(
                            advanced(current, count, circular),
                            Some(SlideDirection::Forward),
                            window,
                            cx,
                        )
                    }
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

fn ensure_autoplay_timer(
    autoplay: &Entity<Autoplay>,
    track: &Entity<Track>,
    interval: Duration,
    window: &Window,
    cx: &mut App,
) {
    let state = autoplay.read(cx);
    if !state.playing || state.task.is_some() {
        return;
    }
    let generation = state.generation;
    // Keyed state owns the task. A weak reference lets unmounting drop it,
    // even when no further Carousel render runs to cancel it.
    let weak_autoplay = autoplay.downgrade();
    let weak_track = track.downgrade();
    let task = window.spawn(cx, async move |cx: &mut AsyncWindowContext| {
        let executor = cx.background_executor().clone();
        loop {
            executor.timer(interval).await;
            let keep_going = cx
                .update(|window, cx| {
                    let (Some(autoplay), Some(track)) =
                        (weak_autoplay.upgrade(), weak_track.upgrade())
                    else {
                        return false;
                    };
                    let state = autoplay.read(cx);
                    if !state.playing || state.generation != generation {
                        return false;
                    }
                    let Some(config) = &state.config else {
                        return false;
                    };
                    let controlled = config.index;
                    let from = controlled
                        .unwrap_or_else(|| track.read(cx).index)
                        .min(config.count - 1);
                    let next = advanced(from, config.count, config.circular);
                    if next != from {
                        let handler = config.handler.clone();
                        let requested_step = (config.count == 2 && config.circular)
                            .then_some((next, SlideDirection::Forward));
                        track.update(cx, |track, cx| {
                            track.requested_step = requested_step;
                            if controlled.is_none() {
                                track.index = next;
                                cx.notify();
                            }
                        });
                        if let Some(handler) = handler {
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
    autoplay.update(cx, |state, _| state.task = Some(task));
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
mod motion_tests;
#[cfg(test)]
mod tests;
