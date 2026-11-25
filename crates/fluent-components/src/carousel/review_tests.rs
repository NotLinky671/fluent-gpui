//! What the carousel does with the things a screenshot cannot show: the parts of
//! the track that are off screen, the tab order, the focus handover when a slide
//! leaves, the width a narrow window leaves for the navigation, and the timer
//! that autoplay runs on.

use super::*;
use crate::FluentRoot;
use gpui::{
    AppContext, Bounds, Context, Hsla, InputEvent, KeyBinding, KeyDownEvent, KeyUpEvent, Modifiers,
    MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput, Point, Render, Size, TestAppContext,
    Window, WindowHandle, point, px, size,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const SLIDES: [Hsla; 8] = [
    gpui::hsla(206.0 / 360.0, 0.85, 0.40, 1.0),
    gpui::hsla(141.0 / 360.0, 0.77, 0.27, 1.0),
    gpui::hsla(359.0 / 360.0, 0.60, 0.46, 1.0),
    gpui::hsla(37.0 / 360.0, 0.92, 0.44, 1.0),
    gpui::hsla(271.0 / 360.0, 0.57, 0.47, 1.0),
    gpui::hsla(188.0 / 360.0, 0.79, 0.33, 1.0),
    gpui::hsla(94.0 / 360.0, 0.56, 0.39, 1.0),
    gpui::hsla(322.0 / 360.0, 0.63, 0.52, 1.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    index: Option<usize>,
    default_index: usize,
    autoplay: Option<Duration>,
    nav: CarouselNavType,
    layout: CarouselLayout,
    count: usize,
    thumbnails: bool,
    width: f32,
    peek: f32,
    deferred_button: bool,
    mounted: bool,
    circular: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            index: None,
            default_index: 0,
            autoplay: None,
            nav: CarouselNavType::Steps,
            layout: CarouselLayout::Inline,
            count: 3,
            thumbnails: false,
            width: 360.0,
            peek: 0.0,
            deferred_button: false,
            mounted: true,
            circular: true,
        }
    }
}

struct Probe {
    look: Look,
    focus: gpui::FocusHandle,
    outside: gpui::FocusHandle,
    requests: Rc<RefCell<Vec<usize>>>,
    inner: Rc<RefCell<Vec<usize>>>,
}

impl Render for Probe {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let requests = self.requests.clone();
        let inner = self.inner.clone();
        let mut carousel = Carousel::new("probe")
            .nav(self.look.nav)
            .layout(self.look.layout)
            .default_index(self.look.default_index)
            .circular(self.look.circular)
            .peek(px(self.look.peek))
            .on_index_change(move |index, _, _| requests.borrow_mut().push(index));
        if let Some(index) = self.look.index {
            carousel = carousel.index(index);
        }
        if let Some(interval) = self.look.autoplay {
            carousel = carousel.autoplay(interval);
        }
        for (index, colour) in SLIDES.iter().enumerate().take(self.look.count) {
            let clicks = inner.clone();
            let button = crate::Button::new(("inner", index))
                .appearance(crate::ButtonAppearance::Primary)
                .accessibility_label(format!("Inner {index}"))
                .on_click(move |_, _, _| clicks.borrow_mut()[index] += 1)
                .child(format!("Inner {index}"));
            let mut slide = div().size_full().bg(*colour);
            if index == 1 && self.look.deferred_button {
                slide = slide.child(gpui::deferred(
                    gpui::anchored()
                        .position(point(px(170.), px(10.)))
                        .child(button),
                ));
            } else {
                slide = slide.child(button);
            }
            carousel = carousel.slide(slide);
            if self.look.thumbnails {
                carousel = carousel.thumbnail(div().size_full().bg(*colour));
            }
        }

        FluentRoot::new().child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(4.))
                .track_focus(&self.focus)
                .children(
                    self.look
                        .mounted
                        .then(|| div().w(px(self.look.width)).h(px(140.)).child(carousel)),
                )
                .child(
                    crate::Button::new("outside")
                        .accessibility_label("Outside")
                        .track_focus(&self.outside)
                        .child("Outside"),
                ),
        )
    }
}

type Opened = (
    WindowHandle<Probe>,
    Rc<RefCell<Vec<usize>>>,
    Rc<RefCell<Vec<usize>>>,
    gpui::FocusHandle,
    gpui::FocusHandle,
);

fn open(cx: &mut TestAppContext, look: Look) -> Opened {
    let requests: Rc<RefCell<Vec<usize>>> = Default::default();
    let inner: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(vec![0; SLIDES.len()]));
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let outside = cx.update(|cx| cx.focus_handle().tab_stop(true));
    // The slide trip has its own tests; these read the resting layout, and a
    // clock jump long enough to finish a trip would also fire the autoplay
    // timers they measure.
    cx.update(|cx| cx.set_reduce_motion(true));
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([
            KeyBinding::new("tab", crate::FocusNext, Some(crate::ROOT_KEY_CONTEXT)),
            KeyBinding::new("shift-tab", crate::FocusPrev, Some(crate::ROOT_KEY_CONTEXT)),
        ]);
    });
    let opened_focus = focus.clone();
    let opened_outside = outside.clone();
    let kept_requests = requests.clone();
    let kept_inner = inner.clone();
    let handle = cx.open_window(size(px(400.), px(280.)), move |_, _| Probe {
        look,
        focus,
        outside,
        requests: requests.clone(),
        inner,
    });
    cx.run_until_parked();
    let page = opened_focus.clone();
    cx.update_window(handle.into(), |_, window, cx| window.focus(&page, cx))
        .unwrap();
    draw(cx, handle);
    draw(cx, handle);
    (
        handle,
        kept_requests,
        kept_inner,
        opened_focus,
        opened_outside,
    )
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

fn settle(cx: &mut TestAppContext, handle: WindowHandle<Probe>) {
    for _ in 0..3 {
        draw(cx, handle);
        cx.run_until_parked();
    }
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

/// The renderer round-trips a colour through eight bit channels.
fn same_colour(a: Hsla, b: Hsla) -> bool {
    (a.h - b.h).abs() < 0.01
        && (a.s - b.s).abs() < 0.02
        && (a.l - b.l).abs() < 0.02
        && (a.a - b.a).abs() < 0.02
}

fn slide_colour(colour: Hsla) -> Option<usize> {
    SLIDES.iter().position(|slide| same_colour(*slide, colour))
}

fn sprite_centres(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
) -> Vec<Point<gpui::Pixels>> {
    let mut out = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        for sprite in window.painted_monochrome_sprites() {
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

/// Advances the test clock the way a real timer would see it.
fn tick(cx: &mut TestAppContext, handle: WindowHandle<Probe>, by: Duration) {
    cx.executor().advance_clock(by);
    cx.run_until_parked();
    draw(cx, handle);
}

/// The slide that sits on the stage, left edge first.
fn visible_slide(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Option<Hsla> {
    quads(cx, handle)
        .into_iter()
        .filter(|(bounds, colour)| {
            slide_colour(*colour).is_some()
                && colour.a >= 0.9
                && f32::from(bounds.size.height) > 60.0
                && f32::from(bounds.size.width) > 80.0
                && f32::from(bounds.origin.x) >= 0.0
                && f32::from(bounds.origin.x + bounds.size.width) <= 400.0
        })
        .min_by(|a, b| {
            f32::from(a.0.origin.x)
                .partial_cmp(&f32::from(b.0.origin.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(_, colour)| colour)
}

fn bounds_of(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
    colour: Hsla,
) -> Bounds<gpui::Pixels> {
    quads(cx, handle)
        .into_iter()
        .filter(|(bounds, painted)| {
            same_colour(*painted, colour)
                && painted.a >= 0.9
                && f32::from(bounds.size.height) > 60.0
                && f32::from(bounds.size.width) > 80.0
        })
        .map(|(bounds, _)| bounds)
        .min_by(|a, b| {
            f32::from(a.origin.x)
                .partial_cmp(&f32::from(b.origin.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .expect("the slide is painted")
}

fn steps(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Vec<Bounds<gpui::Pixels>> {
    let mut out: Vec<Bounds<gpui::Pixels>> = quads(cx, handle)
        .into_iter()
        .filter(|(bounds, _)| {
            (f32::from(bounds.size.height) - 8.0).abs() < 0.6
                && f32::from(bounds.size.width) >= 7.0
                && f32::from(bounds.size.width) <= 17.0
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
    settle(cx, handle);
}

fn press(cx: &mut TestAppContext, handle: WindowHandle<Probe>, key: &'static str) {
    let stroke = gpui::Keystroke::parse(key).expect("a keystroke");
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: stroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: stroke }), cx);
    })
    .unwrap();
    settle(cx, handle);
}

fn focused(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Option<String> {
    cx.update_window(handle.into(), |_, window, cx| {
        window.focused(cx).map(|handle| format!("{handle:?}"))
    })
    .unwrap()
}

fn a11y_labels(cx: &mut TestAppContext, handle: WindowHandle<Probe>) -> Vec<String> {
    cx.update_window(handle.into(), |_, window, _| {
        let Some(tree) = window.debug_a11y_tree_json() else {
            return Vec::new();
        };
        let parsed: serde_json::Value = serde_json::from_str(&tree).expect("valid json");
        parsed["nodes"]
            .as_object()
            .map(|nodes| {
                nodes
                    .values()
                    .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    })
    .unwrap()
}

fn centre(bounds: Bounds<gpui::Pixels>) -> Point<gpui::Pixels> {
    point(
        bounds.origin.x + bounds.size.width / 2.0,
        bounds.origin.y + bounds.size.height / 2.0,
    )
}

/// The slides off screen must not answer the pointer, take Tab or publish nodes.
#[gpui::test]
fn a_slide_off_screen_leaves_the_interaction_order(cx: &mut TestAppContext) {
    let (handle, requests, ..) = open(cx, Look::default());
    cx.enable_accessibility();
    draw(cx, handle);

    let labels = a11y_labels(cx, handle);
    assert!(
        labels.iter().any(|label| label == "Inner 0"),
        "the slide on screen publishes its button: {labels:?}"
    );
    assert!(
        !labels
            .iter()
            .any(|label| label == "Inner 1" || label == "Inner 2"),
        "the slides off screen publish nothing: {labels:?}"
    );

    // A click where the second slide would be answers nobody.
    let stage = bounds_of(cx, handle, SLIDES[0]);
    click(
        cx,
        handle,
        point(
            stage.origin.x + stage.size.width + px(20.),
            stage.origin.y + px(40.),
        ),
    );
    assert_eq!(*requests.borrow(), Vec::<usize>::new());
}

#[gpui::test]
fn a_wrapped_preview_of_the_incoming_slide_is_inert(cx: &mut TestAppContext) {
    let (handle, requests, inner, _, outside) = open(
        cx,
        Look {
            index: Some(0),
            count: 2,
            peek: 24.0,
            ..Look::default()
        },
    );
    cx.enable_accessibility();
    cx.update(|cx| cx.set_reduce_motion(false));
    draw(cx, handle);
    let preview = point(px(345.), px(20.));
    click(cx, handle, preview);
    assert_eq!(inner.borrow()[1], 0);

    let previous = sprite_centres(cx, handle)[0];
    click(cx, handle, previous);
    assert_eq!(*requests.borrow(), vec![1]);
    handle
        .update(cx, |probe, _, cx| {
            probe.look.index = Some(1);
            cx.notify();
        })
        .unwrap();
    draw(cx, handle);
    let labels = a11y_labels(cx, handle);
    assert!(!labels.iter().any(|label| label == "Inner 1"), "{labels:?}");
    press(cx, handle, "tab");
    cx.update_window(handle.into(), |_, window, _| {
        assert!(outside.is_focused(window))
    })
    .unwrap();
    click(cx, handle, preview);
    assert_eq!(inner.borrow()[1], 0);

    tick(cx, handle, spec::DURATION_SLIDE);
    click(cx, handle, point(px(20.), px(20.)));
    assert_eq!(inner.borrow()[1], 1, "the landed slide accepts clicks");
}

/// Tabbing from the page reaches the visible slide, the navigation, then leaves;
/// the hidden slides' buttons are never stops.
#[gpui::test]
fn the_tab_order_skips_the_slides_off_screen(cx: &mut TestAppContext) {
    let (handle, requests, ..) = open(cx, Look::default());
    let start = focused(cx, handle).expect("the page starts with focus");

    let mut stops: Vec<String> = Vec::new();
    for _ in 0..6 {
        press(cx, handle, "tab");
        let stop = focused(cx, handle).expect("tab lands on a stop");
        if stop == start {
            break;
        }
        if !stops.contains(&stop) {
            stops.push(stop);
        }
    }
    assert_eq!(
        stops.len(),
        3,
        "the visible button, the navigation row and the outside button: {stops:?}"
    );

    // The navigation row is one of those stops and answers the keyboard.
    press(cx, handle, "tab"); // page -> the visible slide's button
    press(cx, handle, "tab"); // the button -> the navigation row
    let row = focused(cx, handle);
    press(cx, handle, "right");
    assert_eq!(*requests.borrow(), vec![1], "the row steps the carousel");

    // Enter activates the marker under the cursor and stays on the row.
    press(cx, handle, "enter");
    assert_eq!(focused(cx, handle), row, "the row keeps the keyboard");
    assert_eq!(
        *requests.borrow(),
        vec![1, 1],
        "enter asks for the marker the cursor sits on"
    );

    // Shift+Tab leaves the row again without visiting the hidden slides.
    press(cx, handle, "shift-tab");
    let before_row = focused(cx, handle);
    assert_ne!(before_row, row, "shift-tab leaves the row");
}

/// Focus inside a slide that is about to hide moves to the navigation row;
/// focus outside the carousel stays where it is.
#[gpui::test]
fn the_keyboard_follows_the_visible_slide(cx: &mut TestAppContext) {
    let look = Look {
        autoplay: Some(Duration::from_millis(100)),
        ..Look::default()
    };
    let (handle, requests, ..) = open(cx, look);

    // Start the timer from the row, then walk back into the slide that hides.
    let play = *sprite_centres(cx, handle)
        .first()
        .expect("the row paints its icons");
    click(cx, handle, play);
    press(cx, handle, "shift-tab");
    let inside = focused(cx, handle);

    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(
        *requests.borrow(),
        vec![1],
        "the timer stepped the carousel"
    );
    assert_ne!(
        focused(cx, handle),
        inside,
        "focus left the slide that hid for the navigation"
    );

    // The keyboard works from where focus landed.
    press(cx, handle, "right");
    assert!(requests.borrow().len() >= 2, "the keyboard still steps");
}

/// A narrow window keeps the chevrons, the play toggle and every thumbnail
/// reachable: the markers scroll, the controls do not march off the edge.
#[gpui::test]
fn the_navigation_fits_a_narrow_window(cx: &mut TestAppContext) {
    let look = Look {
        nav: CarouselNavType::Gallery,
        thumbnails: true,
        count: 8,
        width: 320.0,
        autoplay: Some(Duration::from_secs(60)),
        ..Look::default()
    };
    let (handle, requests, ..) = open(cx, look);

    let carousel = bounds_of(cx, handle, SLIDES[0]);
    let left = carousel.origin.x;
    let right = carousel.origin.x + carousel.size.width;

    // Four controls paint: the chevrons and the play toggle are sprite only, so
    // measure them, and the thumbnails paint their own quad.
    for centre in sprite_centres(cx, handle) {
        assert!(
            centre.x >= left - px(0.5) && centre.x <= right + px(0.5),
            "a chevron or the play toggle stays inside the carousel: {centre:?}"
        );
    }
    for (bounds, colour) in quads(cx, handle) {
        let width = f32::from(bounds.size.width);
        if !slide_colour(colour).is_some() && (width - 40.0).abs() < 0.6
            || (width - 48.0).abs() < 0.6
        {
            assert!(
                f32::from(bounds.origin.x) >= f32::from(left) - 0.5
                    && f32::from(bounds.origin.x + bounds.size.width) <= f32::from(right) + 0.5,
                "a thumbnail stays inside the carousel: {bounds:?}"
            );
        }
    }

    // Thumbnails publish the same names and state the steps use.
    cx.enable_accessibility();
    draw(cx, handle);
    let labels = a11y_labels(cx, handle);
    for step in 1..=8 {
        let label = format!("Slide {step} of 8");
        assert!(
            labels.contains(&label),
            "the gallery publishes {label}: {labels:?}"
        );
    }

    // The markers scroll: walking to the last slide keeps it on screen.
    press(cx, handle, "tab");
    press(cx, handle, "tab");
    for _ in 0..7 {
        press(cx, handle, "right");
    }
    assert_eq!(*requests.borrow(), (1..=7).collect::<Vec<usize>>());
    let last = bounds_of(cx, handle, SLIDES[7]);
    assert!(
        f32::from(last.origin.x) >= f32::from(left) - 0.5
            && f32::from(last.origin.x + last.size.width) <= f32::from(right) + 0.5,
        "the last slide is on screen after the navigation walked to it"
    );
}

/// `.peek(24.)` reserves 24 px plus the slide gap, and the row leaves the same
/// gap, so the active slide lands exactly on the left edge.
#[gpui::test]
fn peek_aligns_the_active_slide_with_the_stage(cx: &mut TestAppContext) {
    let look = Look {
        peek: 24.0,
        ..Look::default()
    };
    let (handle, requests, ..) = open(cx, look);
    let stage = bounds_of(cx, handle, SLIDES[0]);
    let step = steps(cx, handle);
    click(cx, handle, centre(step[1]));
    assert_eq!(*requests.borrow(), vec![1]);

    let second = bounds_of(cx, handle, SLIDES[1]);
    assert!(
        (f32::from(second.origin.x) - f32::from(stage.origin.x)).abs() < 0.6,
        "the second slide starts at the stage edge: {:?} vs {:?}",
        second.origin.x,
        stage.origin.x
    );
    assert!(
        (f32::from(second.size.width) - (360.0 - 24.0 - 20.0)).abs() < 0.6,
        "the slide keeps room for the peek and the gap: {:?}",
        second.size.width
    );
    // The next slide shows its 24 px sliver to the right of the active one.
    let third = bounds_of(cx, handle, SLIDES[2]);
    assert!(f32::from(third.origin.x) > f32::from(second.origin.x + second.size.width) - 0.6);
}

/// `default_index` seeds the uncontrolled index once; afterwards the carousel
/// owns it, including when it is zero.
#[gpui::test]
fn default_index_seeds_the_carousel_once(cx: &mut TestAppContext) {
    let look = Look {
        default_index: 1,
        ..Look::default()
    };
    let (handle, requests, ..) = open(cx, look);
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[1]));

    // Tab to the navigation row, then walk back to the first slide.
    press(cx, handle, "tab");
    press(cx, handle, "tab");
    press(cx, handle, "left");
    assert_eq!(*requests.borrow(), vec![0]);
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[0]));

    // Zero is a real starting index, not "unset".
    let (handle, requests, ..) = open(
        cx,
        Look {
            default_index: 0,
            count: 3,
            ..Look::default()
        },
    );
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[0]));
    press(cx, handle, "tab");
    press(cx, handle, "tab");
    press(cx, handle, "right");
    assert_eq!(*requests.borrow(), vec![1]);
}

/// A controlled carousel keeps showing the index it was given, even while the
/// timer asks for the next one; pausing stops the requests.
#[gpui::test]
fn autoplay_asks_without_moving_a_controlled_carousel(cx: &mut TestAppContext) {
    let look = Look {
        index: Some(0),
        autoplay: Some(Duration::from_millis(100)),
        count: 3,
        ..Look::default()
    };
    let (handle, requests, _, _, outside) = open(cx, look);

    // The play toggle is the first sprite in the row.
    let play = *sprite_centres(cx, handle)
        .first()
        .expect("the row paints its icons");
    click(cx, handle, play);

    // The tick asks for the next slide, and a controlled carousel keeps showing
    // the index it was given.
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(
        *requests.borrow(),
        vec![1],
        "the tick asks for the next slide"
    );
    assert_eq!(
        visible_slide(cx, handle),
        Some(SLIDES[0]),
        "a controlled carousel still shows the index it was given"
    );

    // Focus outside the carousel survives a tick.
    cx.update_window(handle.into(), |_, window, cx| window.focus(&outside, cx))
        .unwrap();
    let expected = format!("{outside:?}");
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(*requests.borrow(), vec![1, 1], "the timer keeps asking");
    assert_eq!(
        focused(cx, handle).as_deref(),
        Some(expected.as_str()),
        "a tick leaves outside focus alone"
    );

    // Pause, then wait: nothing else arrives.
    let play = *sprite_centres(cx, handle)
        .first()
        .expect("the toggle is still there");
    click(cx, handle, play);
    tick(cx, handle, Duration::from_millis(800));
    let settled = requests.borrow().len();
    tick(cx, handle, Duration::from_millis(800));
    assert_eq!(
        requests.borrow().len(),
        settled,
        "a paused carousel is silent"
    );

    // Resume: the timer it replaced must not fire alongside the new one.
    let play = *sprite_centres(cx, handle)
        .first()
        .expect("the toggle is still there");
    click(cx, handle, play);
    let resumed = requests.borrow().len();
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(
        requests.borrow().len(),
        resumed + 1,
        "a resumed carousel ticks once per interval"
    );
}

fn change_look(
    cx: &mut TestAppContext,
    handle: WindowHandle<Probe>,
    change: impl FnOnce(&mut Look),
) {
    cx.update_window(handle.into(), |view, _, cx| {
        view.downcast::<Probe>().unwrap().update(cx, |probe, cx| {
            change(&mut probe.look);
            cx.notify();
        });
    })
    .unwrap();
    draw(cx, handle);
}

fn start_playback(cx: &mut TestAppContext, handle: WindowHandle<Probe>) {
    let play = sprite_centres(cx, handle)[0];
    click(cx, handle, play);
}

#[gpui::test]
fn a_deferred_button_in_a_hidden_slide_is_inert(cx: &mut TestAppContext) {
    let (handle, _, inner, ..) = open(
        cx,
        Look {
            index: Some(1),
            deferred_button: true,
            ..Look::default()
        },
    );
    cx.enable_accessibility();
    settle(cx, handle);

    let position = point(px(185.), px(22.));
    assert!(a11y_labels(cx, handle).contains(&"Inner 1".into()));
    click(cx, handle, position);
    assert_eq!(inner.borrow()[1], 1);

    change_look(cx, handle, |look| look.index = Some(0));
    let hidden_is_published = a11y_labels(cx, handle).contains(&"Inner 1".into());
    click(cx, handle, position);
    assert_eq!((hidden_is_published, inner.borrow()[1]), (false, 1));
}

#[gpui::test]
fn autoplay_reads_the_current_controlled_index(cx: &mut TestAppContext) {
    let (handle, requests, ..) = open(
        cx,
        Look {
            index: Some(0),
            autoplay: Some(Duration::from_millis(100)),
            ..Look::default()
        },
    );
    start_playback(cx, handle);
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(*requests.borrow(), vec![1]);

    change_look(cx, handle, |look| look.index = Some(1));
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(*requests.borrow(), vec![1, 2]);
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[1]));
}

#[gpui::test]
fn autoplay_stops_when_slides_are_removed(cx: &mut TestAppContext) {
    let (handle, requests, ..) = open(
        cx,
        Look {
            autoplay: Some(Duration::from_millis(100)),
            ..Look::default()
        },
    );
    start_playback(cx, handle);
    change_look(cx, handle, |look| look.count = 0);
    tick(cx, handle, Duration::from_millis(120));
    assert!(requests.borrow().is_empty());

    change_look(cx, handle, |look| look.count = 3);
    tick(cx, handle, Duration::from_millis(120));
    assert!(requests.borrow().is_empty());
}

#[gpui::test]
fn autoplay_stops_when_the_carousel_is_unmounted(cx: &mut TestAppContext) {
    let (handle, requests, ..) = open(
        cx,
        Look {
            autoplay: Some(Duration::from_millis(100)),
            ..Look::default()
        },
    );
    start_playback(cx, handle);
    change_look(cx, handle, |look| look.mounted = false);
    tick(cx, handle, Duration::from_millis(120));
    assert!(requests.borrow().is_empty());
}

#[gpui::test]
fn an_ignored_autoplay_request_keeps_slide_focus(cx: &mut TestAppContext) {
    let (handle, requests, inner, ..) = open(
        cx,
        Look {
            index: Some(0),
            autoplay: Some(Duration::from_millis(100)),
            ..Look::default()
        },
    );
    start_playback(cx, handle);
    press(cx, handle, "shift-tab");
    let inside = focused(cx, handle);
    press(cx, handle, "enter");
    assert_eq!(inner.borrow()[0], 1);

    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(*requests.borrow(), vec![1]);
    assert_eq!(focused(cx, handle), inside);
}

#[gpui::test]
fn a_controlled_slide_change_moves_focus_to_navigation(cx: &mut TestAppContext) {
    let (handle, requests, inner, ..) = open(
        cx,
        Look {
            index: Some(0),
            ..Look::default()
        },
    );
    press(cx, handle, "tab");
    press(cx, handle, "enter");
    assert_eq!(inner.borrow()[0], 1);
    press(cx, handle, "tab");
    let nav = focused(cx, handle);
    press(cx, handle, "shift-tab");

    change_look(cx, handle, |look| look.index = Some(1));
    assert_eq!(focused(cx, handle), nav);
    press(cx, handle, "enter");
    assert_eq!(*requests.borrow(), vec![1]);
    assert_eq!(inner.borrow()[0], 1);
}

#[gpui::test]
fn autoplay_leaves_the_keyboard_cursor_on_the_pause_button(cx: &mut TestAppContext) {
    let (handle, requests, ..) = open(
        cx,
        Look {
            autoplay: Some(Duration::from_millis(100)),
            ..Look::default()
        },
    );
    press(cx, handle, "tab");
    press(cx, handle, "tab");
    press(cx, handle, "left");
    press(cx, handle, "left");
    press(cx, handle, "space");
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(*requests.borrow(), vec![1]);

    press(cx, handle, "space");
    tick(cx, handle, Duration::from_millis(120));
    assert_eq!(*requests.borrow(), vec![1]);
}

#[gpui::test]
fn the_initial_active_thumbnail_is_clickable_in_a_narrow_carousel(cx: &mut TestAppContext) {
    for layout in [CarouselLayout::Inline, CarouselLayout::Overlay] {
        let (handle, requests, ..) = open(
            cx,
            Look {
                index: Some(7),
                layout,
                nav: CarouselNavType::Gallery,
                thumbnails: true,
                count: 8,
                width: 320.0,
                autoplay: Some(Duration::from_secs(60)),
                ..Look::default()
            },
        );
        let stage = bounds_of(cx, handle, SLIDES[7]);
        let thumbnail = quads(cx, handle)
            .into_iter()
            .find_map(|(bounds, color)| {
                (same_colour(color, SLIDES[7]) && bounds.size == size(px(48.), px(48.)))
                    .then_some(bounds)
            })
            .expect("the active thumbnail is painted");
        assert!(thumbnail.left() >= stage.left());
        assert!(thumbnail.right() <= stage.right());
        click(cx, handle, centre(thumbnail));
        assert_eq!(*requests.borrow(), vec![7]);
    }
}

#[gpui::test]
fn disabled_chevrons_cannot_emit_requests_from_the_keyboard(cx: &mut TestAppContext) {
    // A clamped carousel disables one chevron at each end.
    let look = Look {
        circular: false,
        ..Look::default()
    };
    let (handle, requests, ..) = open(cx, look);
    press(cx, handle, "tab");
    press(cx, handle, "tab");
    press(cx, handle, "left");
    press(cx, handle, "enter");
    assert!(requests.borrow().is_empty());

    change_look(cx, handle, |look| look.index = Some(2));
    for _ in 0..4 {
        press(cx, handle, "right");
    }
    requests.borrow_mut().clear();
    press(cx, handle, "space");
    assert!(requests.borrow().is_empty());

    // A single circular slide disables both chevrons.
    let (handle, requests, ..) = open(
        cx,
        Look {
            count: 1,
            ..Look::default()
        },
    );
    press(cx, handle, "tab");
    press(cx, handle, "tab");
    press(cx, handle, "left");
    press(cx, handle, "enter");
    press(cx, handle, "left");
    press(cx, handle, "space");
    assert!(requests.borrow().is_empty());
}

#[gpui::test]
fn the_wrapped_preview_adds_no_stop_and_no_node(cx: &mut TestAppContext) {
    // A two-slide peeked carousel sitting on its second page paints the page
    // that has left the stage in the preview slot. That preview is the same
    // element moved, not a copy, so the keyboard ring and the accessibility
    // tree have to look exactly like the same carousel without a peek.
    let look = |cx: &mut TestAppContext, peek: f32| {
        let (handle, ..) = open(
            cx,
            Look {
                count: 2,
                index: Some(1),
                peek,
                deferred_button: true,
                ..Look::default()
            },
        );
        cx.enable_accessibility();
        draw(cx, handle);
        let mut labels = a11y_labels(cx, handle);
        labels.sort();
        let start = focused(cx, handle).expect("the page starts with focus");
        let mut stops = 0;
        for _ in 0..8 {
            press(cx, handle, "tab");
            let stop = focused(cx, handle).expect("tab lands on a stop");
            if stop == start {
                break;
            }
            stops += 1;
        }
        (stops, labels)
    };

    let (plain_stops, plain_labels) = look(cx, 0.0);
    let (peeked_stops, peeked_labels) = look(cx, 24.0);
    assert_eq!(peeked_stops, plain_stops, "the preview adds no tab stop");
    assert_eq!(peeked_labels, plain_labels, "the preview adds no a11y node");
}
