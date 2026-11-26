//! What a slide change looks like between the two resting layouts: the row
//! should travel from one page to the next over [`spec::DURATION_SLIDE`], and
//! land exactly on the layout a screenshot sees at rest.
//!
//! Every assertion is made on painted geometry, not on the state behind it: a
//! carousel that reports "animating" while the row is already in place would
//! pass a state check and still look wrong.

use super::*;
use crate::FluentRoot;
use gpui::{
    AppContext, Bounds, Context, Hsla, InputEvent, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, PlatformInput, Point, Render, Size, TestAppContext, Window, WindowHandle, point,
    px, size,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const SLIDES: [Hsla; 6] = [
    gpui::hsla(206.0 / 360.0, 0.85, 0.40, 1.0),
    gpui::hsla(141.0 / 360.0, 0.77, 0.27, 1.0),
    gpui::hsla(359.0 / 360.0, 0.60, 0.46, 1.0),
    gpui::hsla(37.0 / 360.0, 0.92, 0.44, 1.0),
    gpui::hsla(271.0 / 360.0, 0.54, 0.50, 1.0),
    gpui::hsla(320.0 / 360.0, 0.76, 0.47, 1.0),
];

/// Width of the carousel inside the test window (the page pads it by 4 on each
/// side), which is also how far one slide has to travel.
const STAGE: f32 = 360.0;
const PREVIEW_ICON_COLOUR: Hsla = gpui::hsla(0.13, 0.99, 0.53, 1.0);

struct Probe {
    index: Option<usize>,
    /// `None` leaves the builder alone, so the test reads the default.
    circular: Option<bool>,
    count: usize,
    peek: Pixels,
    requests: Rc<RefCell<Vec<usize>>>,
    focus: gpui::FocusHandle,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let requests = self.requests.clone();
        let mut carousel = Carousel::new("motion")
            .peek(self.peek)
            .on_index_change(move |index, _, _| requests.borrow_mut().push(index));
        if let Some(circular) = self.circular {
            carousel = carousel.circular(circular);
        }
        if let Some(index) = self.index {
            carousel = carousel.index(index);
        }
        for (index, colour) in SLIDES.into_iter().take(self.count).enumerate() {
            let mut slide = div().size_full().bg(colour);
            if index == 1 && self.peek == px(100.) {
                slide = slide.child(crate::Icon::new(FluentIcon::Add).color(PREVIEW_ICON_COLOUR));
            }
            carousel = carousel.slide(slide);
        }
        FluentRoot::new().child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(px(4.))
                .track_focus(&self.focus)
                .child(div().w(px(STAGE)).h(px(140.)).child(carousel)),
        )
    }
}

type Opened = (WindowHandle<Probe>, Rc<RefCell<Vec<usize>>>);

fn open(cx: &mut TestAppContext, index: Option<usize>) -> Opened {
    open_with(cx, index, Some(true), 4, px(0.))
}

fn open_with(
    cx: &mut TestAppContext,
    index: Option<usize>,
    circular: Option<bool>,
    count: usize,
    peek: Pixels,
) -> Opened {
    let requests: Rc<RefCell<Vec<usize>>> = Default::default();
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    cx.update(fluent_core::gpui_compat::init_base);
    let kept = requests.clone();
    let handle = cx.open_window(size(px(400.), px(280.)), move |_, _| Probe {
        index,
        circular,
        count,
        peek,
        requests,
        focus,
    });
    cx.run_until_parked();
    draw(cx, handle);
    (handle, kept)
}

fn draw(cx: &mut TestAppContext, handle: WindowHandle<Probe>) {
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

/// Advances the clock and paints one frame: what the window does while the row
/// is in the air.
fn frame(cx: &mut TestAppContext, handle: WindowHandle<Probe>, by: Duration) {
    cx.executor().advance_clock(by);
    cx.run_until_parked();
    draw(cx, handle);
}

fn same_colour(a: Hsla, b: Hsla) -> bool {
    (a.h - b.h).abs() < 0.01
        && (a.s - b.s).abs() < 0.02
        && (a.l - b.l).abs() < 0.02
        && (a.a - b.a).abs() < 0.02
}

fn slide_colour(colour: Hsla) -> Option<usize> {
    SLIDES.iter().position(|slide| same_colour(*slide, colour))
}

fn quads(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
) -> Vec<(Bounds<gpui::Pixels>, Hsla)> {
    let mut out = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let to_px = |value: gpui::ScaledPixels| px(value.0 / scale);
        for quad in window.painted_quads() {
            let Some(colour) = quad.background.as_solid() else {
                continue;
            };
            out.push((
                Bounds {
                    origin: Point {
                        x: to_px(quad.bounds.origin.x),
                        y: to_px(quad.bounds.origin.y),
                    },
                    size: Size {
                        width: to_px(quad.bounds.size.width),
                        height: to_px(quad.bounds.size.height),
                    },
                },
                colour,
            ));
        }
    })
    .unwrap();
    out
}

/// Left edge of the painted slide, wherever the row has taken it.
///
/// A slide entirely outside the stage is not painted at all, so this only
/// answers for slides at least partly in view — which is exactly the slide a
/// test should be looking at.
fn left_of(cx: &mut TestAppContext, handle: WindowHandle<Probe>, slide: usize) -> f32 {
    quads(cx, handle)
        .into_iter()
        .filter(|(bounds, painted)| {
            slide_colour(*painted) == Some(slide)
                && painted.a >= 0.9
                && f32::from(bounds.size.height) > 60.0
                && f32::from(bounds.size.width) > 80.0
        })
        .map(|(bounds, _)| f32::from(bounds.origin.x))
        .fold(f32::INFINITY, f32::min)
}

fn sprite_centres(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
) -> Vec<Point<gpui::Pixels>> {
    let mut out = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        for sprite in window.painted_monochrome_sprites() {
            if same_colour(sprite.color, PREVIEW_ICON_COLOUR) {
                continue;
            }
            out.push(point(
                px((sprite.bounds.origin.x.0 + sprite.bounds.size.width.0 / 2.0) / scale),
                px((sprite.bounds.origin.y.0 + sprite.bounds.size.height.0 / 2.0) / scale),
            ));
        }
    })
    .unwrap();
    out.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// Presses and releases the left button without letting the clock move.
fn click(cx: &mut TestAppContext, handle: WindowHandle<Probe>, position: Point<gpui::Pixels>) {
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
}

fn next_chevron(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Point<gpui::Pixels> {
    let sprites = sprite_centres(cx, handle);
    assert_eq!(sprites.len(), 2, "one chevron on each side");
    sprites[1]
}

fn prev_chevron(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Point<gpui::Pixels> {
    let sprites = sprite_centres(cx, handle);
    assert_eq!(sprites.len(), 2, "one chevron on each side");
    sprites[0]
}

/// Asserts two slides are painted side by side, with no gap between them: what a
/// row travelling across the seam has to look like at every point of the trip.
fn assert_adjacent(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
    left: usize,
    right: usize,
) {
    let left_edge = left_of(cx, handle, left);
    let right_edge = left_of(cx, handle, right);
    assert!(
        left_edge.is_finite() && right_edge.is_finite(),
        "both slides are on screen: {left} at {left_edge}, {right} at {right_edge}"
    );
    assert!(
        (right_edge - (left_edge + STAGE)).abs() < 1.5,
        "the slides stay edge to edge: {right} at {right_edge}, {left} ends at {}",
        left_edge + STAGE
    );
}

/// How far the row has moved from `rest` towards slide `target`, measured on the
/// slide that is currently being shown.
fn travelled(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
    rest: f32,
    target: usize,
) -> f32 {
    rest + target as f32 * STAGE - left_of(cx, handle, target)
}

#[gpui::test]
fn the_first_frame_leaves_the_old_slide_in_place(cx: &mut TestAppContext) {
    let (handle, requests) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    assert_eq!(*requests.borrow(), vec![1]);
    draw(cx, handle);
    let first = left_of(cx, handle, 0);
    assert!(
        (first - rest).abs() < 1.0,
        "the request frame still shows the old layout: {first} against {rest}"
    );
}

#[gpui::test]
fn the_row_travels_partway_then_lands_flush(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    draw(cx, handle);

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let halfway = travelled(cx, handle, rest, 1);
    assert!(
        halfway > 1.0 && halfway < STAGE - 1.0,
        "the row is in the air at half the duration: travelled {halfway} of {STAGE}"
    );
    assert!(
        halfway > STAGE / 2.0,
        "the slide decelerates, so it is past the halfway point at half time: {halfway}"
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let landed = left_of(cx, handle, 1);
    assert!(
        (landed - rest).abs() < 1.0,
        "the incoming slide lands where the old one was: {landed} against {rest}"
    );
}

#[gpui::test]
fn a_jump_across_several_slides_is_one_trip(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    let step = steps(cx, handle)[2];
    click(
        cx,
        handle,
        point(
            step.origin.x + step.size.width / 2.0,
            step.origin.y + step.size.height / 2.0,
        ),
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let halfway = travelled(cx, handle, rest, 2);
    assert!(
        halfway > 1.0 && halfway < STAGE * 2.0,
        "two slides of travel with a single easing: {halfway}"
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let landed = left_of(cx, handle, 2);
    assert!(
        (landed - rest).abs() < 1.5,
        "the third slide sits in the stage: {landed} against {rest}"
    );
}

#[gpui::test]
fn the_row_follows_the_default_story_motion_profile(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    draw(cx, handle);

    // Read the painted incoming slide at independent reference checkpoints, not
    // values returned by the spec helper. GPUI can round the results to pixels.
    let mut previous = Duration::ZERO;
    for (ms, share) in [
        (17, 0.0281),
        (83, 0.2523),
        (150, 0.4938),
        (300, 0.8205),
        (500, 0.9596),
    ] {
        let at = Duration::from_millis(ms);
        frame(cx, handle, at - previous);
        let actual = travelled(cx, handle, rest, 1);
        assert!(
            (actual - STAGE * share).abs() < 1.5,
            "at {ms}ms: travelled {actual} / {STAGE}, expected share {share}"
        );
        previous = at;
    }

    frame(cx, handle, spec::DURATION_SLIDE - previous);
    let landed = left_of(cx, handle, 1);
    assert!(
        (landed - rest).abs() < 1.0,
        "landed at {landed}, expected {rest}"
    );
    frame(cx, handle, Duration::from_millis(200));
    assert!(
        (left_of(cx, handle, 1) - landed).abs() < 0.5,
        "the row stays put once landed"
    );
}

#[gpui::test]
fn a_repaint_mid_trip_keeps_the_clock(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    draw(cx, handle);

    frame(cx, handle, spec::DURATION_SLIDE / 3);
    let travelling = travelled(cx, handle, rest, 1);
    // Two more paints at the same instant are what a hover or an accessibility
    // query causes; they must not restart the trip from zero.
    draw(cx, handle);
    draw(cx, handle);
    let repeated = travelled(cx, handle, rest, 1);
    assert!(
        (repeated - travelling).abs() < 0.5,
        "a repaint mid-trip keeps the place: {repeated} against {travelling}"
    );
    // Still in the air, not landed: a repaint that restarts the trip would
    // otherwise leave the row at its destination and look perfectly stable.
    assert!(
        travelling > 1.0 && travelling < STAGE - 1.0,
        "the row is mid-flight when the repaints happen: {travelling} of {STAGE}"
    );
}

#[gpui::test]
fn reduce_motion_moves_the_row_at_once(cx: &mut TestAppContext) {
    let (handle, requests) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    cx.update(|cx| cx.set_reduce_motion(true));
    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    assert_eq!(*requests.borrow(), vec![1]);
    draw(cx, handle);
    let incoming = left_of(cx, handle, 1);
    assert!(
        (incoming - rest).abs() < 1.0,
        "reduce motion lands on the first frame: {incoming} against {rest}"
    );
}

#[gpui::test]
fn a_controlled_carousel_that_refuses_does_not_move(cx: &mut TestAppContext) {
    let (handle, requests) = open(cx, Some(0));
    let rest = left_of(cx, handle, 0);
    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    assert_eq!(*requests.borrow(), vec![1]);
    draw(cx, handle);
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let held = left_of(cx, handle, 0);
    assert!(
        (held - rest).abs() < 0.5,
        "an index the caller kept back does not move the row: {held} against {rest}"
    );
}

/// The steps the carousel painted, left edge first.
fn steps(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Vec<Bounds<gpui::Pixels>> {
    let mut out: Vec<Bounds<gpui::Pixels>> = quads(cx, handle)
        .into_iter()
        .filter(|(bounds, _)| {
            let height = f32::from(bounds.size.height);
            let width = f32::from(bounds.size.width);
            (6.0..20.0).contains(&height) && (7.0..=18.0).contains(&width)
        })
        .map(|(bounds, _)| bounds)
        .collect();
    out.sort_by(|a, b| {
        f32::from(a.origin.x)
            .partial_cmp(&f32::from(b.origin.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

#[gpui::test]
fn the_last_slide_wraps_forward_as_a_single_step(cx: &mut TestAppContext) {
    let (handle, requests) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    for _ in 0..3 {
        let next = next_chevron(cx, handle);
        click(cx, handle, next);
        frame(cx, handle, spec::DURATION_SLIDE + Duration::from_millis(20));
    }
    assert!(
        (left_of(cx, handle, 3) - rest).abs() < 1.0,
        "the fourth slide is on show before the wrap"
    );

    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    assert_eq!(
        *requests.borrow(),
        vec![1, 2, 3, 0],
        "the index wraps to zero"
    );
    draw(cx, handle);
    assert!(
        (left_of(cx, handle, 3) - rest).abs() < 1.0,
        "the request frame still shows the last slide where it was"
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert_adjacent(cx, handle, 3, 0);
    let incoming = left_of(cx, handle, 0);
    assert!(
        incoming > rest + 1.0 && incoming < rest + STAGE - 1.0,
        "the wrap is one step, not a sweep back through the row: {incoming} against {rest}"
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let landed = left_of(cx, handle, 0);
    assert!(
        (landed - rest).abs() < 1.0,
        "the first slide lands where the last one was: {landed} against {rest}"
    );
}

#[gpui::test]
fn the_first_slide_wraps_backwards_as_a_single_step(cx: &mut TestAppContext) {
    let (handle, requests) = open(cx, None);
    let rest = left_of(cx, handle, 0);
    let prev = prev_chevron(cx, handle);
    click(cx, handle, prev);
    assert_eq!(
        *requests.borrow(),
        vec![3],
        "the index wraps to the last slide"
    );
    draw(cx, handle);
    assert!(
        (left_of(cx, handle, 0) - rest).abs() < 1.0,
        "the request frame still shows the first slide where it was"
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert_adjacent(cx, handle, 3, 0);
    let incoming = left_of(cx, handle, 3);
    assert!(
        incoming > rest - STAGE + 1.0 && incoming < rest - 1.0,
        "the last slide comes in from the left in one step: {incoming} against {rest}"
    );

    frame(cx, handle, spec::DURATION_SLIDE / 2);
    let landed = left_of(cx, handle, 3);
    assert!(
        (landed - rest).abs() < 1.0,
        "the last slide lands where the first one was: {landed} against {rest}"
    );
}

#[gpui::test]
fn a_clamped_carousel_stops_at_the_ends(cx: &mut TestAppContext) {
    let (handle, requests) = open_with(cx, None, Some(false), 4, px(0.));
    let rest = left_of(cx, handle, 0);
    let prev = prev_chevron(cx, handle);
    click(cx, handle, prev);
    assert!(
        requests.borrow().is_empty(),
        "a disabled chevron asks for nothing: {:?}",
        requests.borrow()
    );
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert!(
        (left_of(cx, handle, 0) - rest).abs() < 0.5,
        "the row stays on the first slide"
    );
}

#[gpui::test]
fn a_new_carousel_wraps(cx: &mut TestAppContext) {
    let (handle, requests) = open_with(cx, None, None, 4, px(0.));
    let rest = left_of(cx, handle, 0);
    let prev = prev_chevron(cx, handle);
    click(cx, handle, prev);
    assert_eq!(
        *requests.borrow(),
        vec![3],
        "the default carousel wraps backwards to the last slide"
    );
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert_adjacent(cx, handle, 3, 0);
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert!(
        (left_of(cx, handle, 3) - rest).abs() < 1.0,
        "the last slide lands where the first one was"
    );
}

/// Read the first painted frame before the test app can run another one.
fn draw_once(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Vec<(usize, f32)> {
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.refresh();
        window.draw(cx).clear(cx);
        let scale = window.scale_factor();
        window
            .painted_quads()
            .iter()
            .filter_map(|quad| {
                let slide = slide_colour(quad.background.as_solid()?)?;
                Some((slide, quad.bounds.origin.x.0 / scale))
            })
            .collect()
    })
    .unwrap()
}

fn show(cx: &mut TestAppContext, handle: WindowHandle<Probe>, index: usize) {
    handle
        .update(cx, |probe, _, cx| {
            probe.index = Some(index);
            cx.notify();
        })
        .unwrap();
}

#[gpui::test]
fn changing_slide_count_mid_wrap_lands_on_a_valid_slide(cx: &mut TestAppContext) {
    let (handle, _) = open(cx, Some(3));
    show(cx, handle, 0);
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    handle
        .update(cx, |probe, _, cx| {
            probe.count = 2;
            cx.notify();
        })
        .unwrap();
    let painted = draw_once(cx, handle);
    assert!(painted.contains(&(0, 4.0)), "first frame: {painted:?}");
}

#[gpui::test]
fn wrapping_to_the_first_slide_restores_the_peek_on_the_landing_frame(cx: &mut TestAppContext) {
    let (handle, _) = open_with(cx, Some(3), None, 4, px(24.));
    show(cx, handle, 0);
    draw(cx, handle);
    cx.executor().advance_clock(spec::DURATION_SLIDE);
    let painted = draw_once(cx, handle);
    assert!(
        painted.contains(&(0, 4.0)) && painted.contains(&(1, 340.0)),
        "landing frame: {painted:?}"
    );
}

#[gpui::test]
fn two_slide_chevrons_follow_the_requested_direction(cx: &mut TestAppContext) {
    let (handle, requests) = open_with(cx, Some(0), None, 2, px(0.));
    for (from, to) in [(0, 1), (1, 0)] {
        let rest = left_of(cx, handle, from);
        let prev = prev_chevron(cx, handle);
        click(cx, handle, prev);
        show(cx, handle, to);
        frame(cx, handle, spec::DURATION_SLIDE / 2);
        assert_adjacent(cx, handle, to, from);
        assert!(left_of(cx, handle, to) < rest - 1.0);
        frame(cx, handle, spec::DURATION_SLIDE / 2);

        let next = next_chevron(cx, handle);
        click(cx, handle, next);
        show(cx, handle, from);
        frame(cx, handle, spec::DURATION_SLIDE / 2);
        assert_adjacent(cx, handle, to, from);
        assert!(left_of(cx, handle, from) > rest + 1.0);
        frame(cx, handle, spec::DURATION_SLIDE / 2);

        show(cx, handle, to);
        frame(cx, handle, spec::DURATION_SLIDE);
    }
    assert_eq!(*requests.borrow(), vec![1, 0, 0, 1]);
}

#[gpui::test]
fn a_single_slide_has_no_chevron_requests(cx: &mut TestAppContext) {
    let (handle, requests) = open_with(cx, None, None, 1, px(0.));
    let prev = prev_chevron(cx, handle);
    let next = next_chevron(cx, handle);
    click(cx, handle, prev);
    click(cx, handle, next);
    assert!(requests.borrow().is_empty());
}

#[gpui::test]
fn a_marker_uses_the_shorter_path_even_away_from_the_seam(cx: &mut TestAppContext) {
    let (handle, requests) = open_with(cx, None, None, 6, px(0.));
    let step = steps(cx, handle)[4];
    click(cx, handle, step.center());
    assert_eq!(*requests.borrow(), vec![4]);
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert_adjacent(cx, handle, 4, 5);
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert!((left_of(cx, handle, 4) - 4.0).abs() < 1.0);
}

/// Leftmost painted edge of a slide in a frame captured by [`draw_once`].
fn left_in(painted: &[(usize, f32)], slide: usize) -> f32 {
    painted
        .iter()
        .filter(|(painted, _)| *painted == slide)
        .map(|(_, x)| *x)
        .fold(f32::INFINITY, f32::min)
}

/// Asserts two slides are painted side by side, `spacing` apart: a peek layout
/// keeps the gap between pages, so the seam is narrower than the stage.
fn assert_edge_to_edge(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
    left: usize,
    right: usize,
    spacing: f32,
) {
    let left_edge = left_of(cx, handle, left);
    let right_edge = left_of(cx, handle, right);
    assert!(
        left_edge.is_finite() && right_edge.is_finite(),
        "both slides are on screen: {left} at {left_edge}, {right} at {right_edge}"
    );
    assert!(
        (right_edge - (left_edge + spacing)).abs() < 1.5,
        "the slides stay edge to edge: {right} at {right_edge}, {left} ends at {}",
        left_edge + spacing
    );
}

#[gpui::test]
fn a_two_slide_wrap_backwards_keeps_the_peek_on_the_first_frame(cx: &mut TestAppContext) {
    // Two pages and a 24px peek: at rest the second page shows through on the
    // right. Stepping back crosses the seam, and the frame where the row has
    // not moved yet still has to show that preview.
    let (handle, requests) = open_with(cx, Some(0), None, 2, px(24.));
    let first = left_of(cx, handle, 0);
    let preview = left_of(cx, handle, 1);
    assert!(
        (first - 4.0).abs() < 1.0 && (preview - 340.0).abs() < 1.0,
        "rest layout: 0 at {first}, 1 at {preview}"
    );

    let back = prev_chevron(cx, handle);
    click(cx, handle, back);
    assert_eq!(*requests.borrow(), vec![1], "one request, backwards");

    show(cx, handle, 1);
    draw(cx, handle);
    let moved_first = left_of(cx, handle, 0);
    let moved_preview = left_of(cx, handle, 1);
    assert!(
        (moved_first - first).abs() < 1.0,
        "the page stays put on the first frame: {moved_first} against {first}"
    );
    assert!(
        (moved_preview - preview).abs() < 1.0,
        "the peek is still there on the first frame: {moved_preview} against {preview}"
    );

    // Half way the target enters from the left, edge to edge with the page it
    // is pushing out.
    frame(cx, handle, spec::DURATION_SLIDE / 2);
    assert!(
        left_of(cx, handle, 1) < first - 1.0,
        "the target comes in from the left: {}",
        left_of(cx, handle, 1)
    );
    assert_edge_to_edge(cx, handle, 1, 0, 336.0);

    frame(
        cx,
        handle,
        spec::DURATION_SLIDE / 2 + Duration::from_millis(20),
    );
    assert!(
        (left_of(cx, handle, 1) - 4.0).abs() < 1.0,
        "the target lands flush: {}",
        left_of(cx, handle, 1)
    );
}

#[gpui::test]
fn a_wide_peek_survives_while_the_wrapped_slide_enters_on_the_left(cx: &mut TestAppContext) {
    let (handle, _) = open_with(cx, Some(0), None, 2, px(100.));
    let back = prev_chevron(cx, handle);
    click(cx, handle, back);
    show(cx, handle, 1);
    draw_once(cx, handle);
    // Sample the point where the departing page has moved about 24px: the
    // incoming page then has visible pixels on both sides of the stage.
    cx.executor().advance_clock(Duration::from_millis(39));
    let painted = draw_once(cx, handle);

    assert!((left_in(&painted, 0) - 28.0).abs() < 2.0, "{painted:?}");
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let mut pieces = window
            .painted_quads()
            .iter()
            .filter(|quad| quad.background.as_solid().and_then(slide_colour) == Some(1))
            .map(|quad| quad.bounds.intersect(&quad.content_mask.bounds))
            .collect::<Vec<_>>();
        pieces.sort_by(|a, b| a.origin.x.0.total_cmp(&b.origin.x.0));
        assert_eq!(
            pieces.len(),
            2,
            "the incoming page shows at both edges: {pieces:?}"
        );
        let left = &pieces[0];
        let right = &pieces[1];
        assert!((left.origin.x.0 / scale - 4.0).abs() < 1.0 && left.size.width.0 > 0.0);
        assert!((right.origin.x.0 / scale - 288.0).abs() < 2.0, "{right:?}");
        assert!(((right.origin.x.0 + right.size.width.0) / scale - 364.0).abs() < 1.0);

        let sprites = window.painted_monochrome_sprites();
        let preview_icon = sprites
            .iter()
            .find(|sprite| {
                let visible = sprite.bounds.intersect(&sprite.content_mask.bounds);
                same_colour(sprite.color, PREVIEW_ICON_COLOUR)
                    && visible.intersect(right).size.width.0 > 0.0
            })
            .expect("the preview draws the icon clipped out of the source position");
        let relative_x = (preview_icon.bounds.origin.x.0 - right.origin.x.0) / scale;
        assert!(
            (-1.0..22.0).contains(&relative_x),
            "icon offset: {relative_x}"
        );
    })
    .unwrap();
}

#[gpui::test]
fn a_forward_wrap_keeps_the_successor_preview_before_the_landing_frame(cx: &mut TestAppContext) {
    // Six pages, stepping from the last to the second one the short way: the
    // page after the target belongs to the row for the whole trip, not just
    // once the row has landed.
    let (handle, _) = open_with(cx, Some(5), None, 6, px(24.));
    show(cx, handle, 1);
    draw(cx, handle);
    assert!(
        (left_of(cx, handle, 5) - 4.0).abs() < 1.0,
        "the page being left is still in place on the first frame: {}",
        left_of(cx, handle, 5)
    );
    assert!(
        (left_of(cx, handle, 0) - 340.0).abs() < 1.0,
        "the next page waits in the peek: {}",
        left_of(cx, handle, 0)
    );

    // While the tail still spans several visible pixels, the successor travels
    // with the row instead of parking early in its preview slot.
    let entering_at = Duration::from_millis(650);
    cx.executor().advance_clock(entering_at);
    let entering = draw_once(cx, handle);
    let moving = left_in(&entering, 2);
    assert!(
        moving > 340.5 && moving < 360.0,
        "the successor travels in with the row: {moving} in {entering:?}"
    );

    cx.executor()
        .advance_clock(spec::DURATION_SLIDE - entering_at - Duration::from_millis(1));
    let painted = draw_once(cx, handle);
    let target = left_in(&painted, 1);
    let successor = left_in(&painted, 2);
    assert!(
        (target - 4.0).abs() < 2.0,
        "the target is nearly home on the last animated frame: {target} in {painted:?}"
    );
    assert!(
        (successor - 340.0).abs() < 2.0,
        "the successor keeps its preview on the last animated frame: {successor} in {painted:?}"
    );

    cx.executor().advance_clock(Duration::from_millis(1));
    let landed = draw_once(cx, handle);
    assert!(
        (left_in(&landed, 1) - 4.0).abs() < 1.0 && (left_in(&landed, 2) - 340.0).abs() < 1.0,
        "the landing frame matches: {landed:?}"
    );
}

#[gpui::test]
fn a_two_slide_wrap_forward_brings_the_preview_back_before_the_landing_frame(
    cx: &mut TestAppContext,
) {
    // The mirror of the backwards case: stepping on from the second page leaves
    // the first one behind, and the preview at the right edge has to be back on
    // screen before the row lands rather than appearing with the landing frame.
    let (handle, requests) = open_with(cx, Some(1), None, 2, px(24.));
    assert!(
        (left_of(cx, handle, 1) - 4.0).abs() < 1.0,
        "second page at rest: {}",
        left_of(cx, handle, 1)
    );
    assert!(
        (left_of(cx, handle, 0) - 340.0).abs() < 1.0,
        "the wrapped page shows through at rest: {}",
        left_of(cx, handle, 0)
    );

    let next = next_chevron(cx, handle);
    click(cx, handle, next);
    assert_eq!(*requests.borrow(), vec![0], "one request, forwards");

    show(cx, handle, 0);
    draw(cx, handle);
    assert!(
        (left_of(cx, handle, 1) - 4.0).abs() < 1.0 && (left_of(cx, handle, 0) - 340.0).abs() < 1.0,
        "the first frame matches the one before it: 1 at {}, 0 at {}",
        left_of(cx, handle, 1),
        left_of(cx, handle, 0)
    );

    // Before the preview of page 1 reenters from the right, its actual slot
    // is still visible on the left, adjacent to the incoming page.
    let mid_trip = Duration::from_millis(300);
    frame(cx, handle, mid_trip);
    assert_edge_to_edge(cx, handle, 1, 0, 336.0);

    // 20ms before the landing frame the page that just left is already coming
    // back into view on the right.
    cx.executor()
        .advance_clock(spec::DURATION_SLIDE - mid_trip - Duration::from_millis(20));
    let painted = draw_once(cx, handle);
    let preview = left_in(&painted, 1);
    assert!(
        preview.is_finite() && preview < 360.0,
        "the preview is on screen before the landing frame: {preview} in {painted:?}"
    );

    cx.executor().advance_clock(Duration::from_millis(20));
    let landed = draw_once(cx, handle);
    assert!(
        (left_in(&landed, 1) - 340.0).abs() < 1.0,
        "the landing frame puts the preview back at 340: {landed:?}"
    );
}
