//! What the carousel paints, and where each request comes from.
//!
//! The navigation has to read as one control with three entry points — steps or
//! thumbnails, chevrons, and the arrow keys — while a controlled carousel only
//! ever reports what it wants next, and autoplay never runs without a pause
//! switch next to it.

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

/// Logical pixels and colour of every painted solid quad.
fn solid_quads(
    cx: &mut TestAppContext,
    handle: WindowHandle<ClipView>,
) -> Vec<(Bounds<gpui::Pixels>, Hsla)> {
    let mut out = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let to_px = |value: gpui::ScaledPixels| px(value.0 / scale);
        for quad in window.painted_quads() {
            let Some(colour) = quad.background.as_solid() else {
                continue;
            };
            if colour.a < 0.9 {
                continue;
            }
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

/// Every painted quad, translucent fills included.
fn all_quads(cx: &mut TestAppContext, handle: WindowHandle<ClipView>) -> Vec<Bounds<gpui::Pixels>> {
    let mut out = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let to_px = |value: gpui::ScaledPixels| px(value.0 / scale);
        for quad in window.painted_quads() {
            if quad.background.is_transparent() {
                continue;
            }
            out.push(Bounds {
                origin: Point {
                    x: to_px(quad.bounds.origin.x),
                    y: to_px(quad.bounds.origin.y),
                },
                size: Size {
                    width: to_px(quad.bounds.size.width),
                    height: to_px(quad.bounds.size.height),
                },
            });
        }
    })
    .unwrap();
    out
}

/// Centres of the painted SVG glyphs, left to right.
fn sprite_centres(
    cx: &mut TestAppContext,
    handle: WindowHandle<ClipView>,
) -> Vec<Point<gpui::Pixels>> {
    let mut out = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        for sprite in window.painted_monochrome_sprites() {
            out.push(point(
                px(sprite.bounds.origin.x.0 / scale + sprite.bounds.size.width.0 / scale / 2.0),
                px(sprite.bounds.origin.y.0 / scale + sprite.bounds.size.height.0 / scale / 2.0),
            ));
        }
    })
    .unwrap();
    out.sort_by(|a, b| {
        f32::from(a.x)
            .partial_cmp(&f32::from(b.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// The steps: 8 px tall rounded pills, in navigation order.
fn steps(cx: &mut TestAppContext, handle: WindowHandle<ClipView>) -> Vec<Bounds<gpui::Pixels>> {
    let mut out: Vec<Bounds<gpui::Pixels>> = all_quads(cx, handle)
        .into_iter()
        .filter(|bounds| {
            (f32::from(bounds.size.height) - 8.0).abs() < 0.6
                && f32::from(bounds.size.width) >= 7.0
                && f32::from(bounds.size.width) <= 17.0
        })
        .collect();
    out.sort_by(|a, b| {
        f32::from(a.origin.x)
            .partial_cmp(&f32::from(b.origin.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

/// The slide that sits at the left edge of the stage, identified by its colour.
fn visible_slide(cx: &mut TestAppContext, handle: WindowHandle<ClipView>) -> Option<Hsla> {
    solid_quads(cx, handle)
        .into_iter()
        .filter(|(bounds, colour)| {
            SLIDES.contains(colour)
                && f32::from(bounds.size.width) > 300.0
                && f32::from(bounds.size.height) > 60.0
        })
        .min_by(|(a, _), (b, _)| {
            f32::from(a.origin.x)
                .partial_cmp(&f32::from(b.origin.x))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(_, colour)| colour)
}

struct ClipView {
    index: Option<usize>,
    requests: Rc<RefCell<Vec<usize>>>,
    autoplay: Option<Duration>,
    nav: CarouselNavType,
    thumbnails: bool,
    focus: gpui::FocusHandle,
}

impl ClipView {
    fn slide(colour: Hsla) -> impl IntoElement {
        div().h(px(120.)).w_full().bg(colour)
    }
}

impl Render for ClipView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let requests = self.requests.clone();
        let mut carousel = Carousel::new("carousel")
            .slide(Self::slide(SLIDES[0]))
            .slide(Self::slide(SLIDES[1]))
            .slide(Self::slide(SLIDES[2]))
            .nav(self.nav)
            .on_index_change(move |index, _, _| requests.borrow_mut().push(index));
        if let Some(index) = self.index {
            carousel = carousel.index(index);
        }
        if let Some(interval) = self.autoplay {
            carousel = carousel.autoplay(interval);
        }
        if self.thumbnails {
            carousel = carousel
                .thumbnail(div().size_full().bg(SLIDES[0]))
                .thumbnail(div().size_full().bg(SLIDES[1]))
                .thumbnail(div().size_full().bg(SLIDES[2]));
        }
        FluentRoot::new().child(
            div()
                .size_full()
                .flex()
                .flex_col()
                .p(px(20.))
                .track_focus(&self.focus)
                .child(div().w(px(360.)).h(px(160.)).child(carousel)),
        )
    }
}

const SLIDES: [Hsla; 3] = [
    gpui::hsla(206.0 / 360.0, 0.85, 0.40, 1.0),
    gpui::hsla(141.0 / 360.0, 0.77, 0.27, 1.0),
    gpui::hsla(359.0 / 360.0, 0.60, 0.46, 1.0),
];

fn open(cx: &mut TestAppContext, view: ClipView) -> WindowHandle<ClipView> {
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new(
            "tab",
            crate::FocusNext,
            Some(crate::ROOT_KEY_CONTEXT),
        )]);
    });
    let window = cx.open_window(size(px(400.), px(240.)), move |_, _| view);
    cx.run_until_parked();
    draw(cx, window);
    draw(cx, window);
    window
}

fn view(cx: &mut TestAppContext) -> (WindowHandle<ClipView>, Rc<RefCell<Vec<usize>>>) {
    let (handle, requests, _focus) = view_with_focus(cx);
    (handle, requests)
}

fn view_with_focus(
    cx: &mut TestAppContext,
) -> (
    WindowHandle<ClipView>,
    Rc<RefCell<Vec<usize>>>,
    gpui::FocusHandle,
) {
    let requests: Rc<RefCell<Vec<usize>>> = Default::default();
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let for_view = requests.clone();
    let inner = focus.clone();
    let handle = open(
        cx,
        ClipView {
            index: None,
            requests: for_view,
            autoplay: None,
            nav: CarouselNavType::Steps,
            thumbnails: false,
            focus: inner,
        },
    );
    (handle, requests, focus)
}

fn draw(cx: &mut TestAppContext, handle: WindowHandle<ClipView>) {
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn settle(cx: &mut TestAppContext, handle: WindowHandle<ClipView>) {
    for _ in 0..4 {
        draw(cx, handle);
        cx.run_until_parked();
    }
    // Whatever the last interaction started has to finish: every test that
    // clicks or presses reads the resting layout, never a frame mid-slide.
    animate(cx, handle);
}

fn click_at(
    cx: &mut TestAppContext,
    handle: WindowHandle<ClipView>,
    position: Point<gpui::Pixels>,
) {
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

/// Runs the offset animation through the full trip over eight frames.
fn animate(cx: &mut TestAppContext, handle: WindowHandle<ClipView>) {
    for _ in 0..8 {
        cx.executor().advance_clock(spec::DURATION_SLIDE / 8);
        cx.update_window(handle.into(), |_, window, cx| {
            window.simulate_next_frame(cx);
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn centre(bounds: Bounds<gpui::Pixels>) -> Point<gpui::Pixels> {
    point(
        bounds.origin.x + bounds.size.width / 2.0,
        bounds.origin.y + bounds.size.height / 2.0,
    )
}

fn press(cx: &mut TestAppContext, handle: WindowHandle<ClipView>, key: &'static str) {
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

#[gpui::test]
fn the_steps_measure_eight_pixels_and_the_selected_one_sixteen(cx: &mut TestAppContext) {
    let (handle, _) = view(cx);
    let painted = steps(cx, handle);
    assert_eq!(painted.len(), 3, "one step per slide");
    let widths: Vec<f32> = painted
        .iter()
        .map(|bounds| f32::from(bounds.size.width))
        .collect();
    assert!(
        (widths[0] - 16.0).abs() < 0.6,
        "the selected step widens to spacingHorizontalL: {widths:?}"
    );
    assert!(
        (widths[1] - 8.0).abs() < 0.6 && (widths[2] - 8.0).abs() < 0.6,
        "the other steps stay eight pixels wide: {widths:?}"
    );
}

#[gpui::test]
fn clicking_a_step_shows_its_slide(cx: &mut TestAppContext) {
    let (handle, requests) = view(cx);
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[0]));
    let painted = steps(cx, handle);
    click_at(cx, handle, centre(painted[2]));
    assert_eq!(*requests.borrow(), vec![2]);
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[2]));
}

#[gpui::test]
fn a_controlled_carousel_only_reports_the_request(cx: &mut TestAppContext) {
    let requests: Rc<RefCell<Vec<usize>>> = Default::default();
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let handle = open(
        cx,
        ClipView {
            index: Some(0),
            requests: requests.clone(),
            autoplay: None,
            nav: CarouselNavType::Steps,
            thumbnails: false,
            focus,
        },
    );
    let painted = steps(cx, handle);
    click_at(cx, handle, centre(painted[1]));
    assert_eq!(*requests.borrow(), vec![1]);
    assert_eq!(
        visible_slide(cx, handle),
        Some(SLIDES[0]),
        "a controlled carousel stays where the caller put it"
    );
}

#[gpui::test]
fn the_chevrons_move_one_slide_at_a_time(cx: &mut TestAppContext) {
    let (handle, requests) = view(cx);
    let sprites = sprite_centres(cx, handle);
    assert_eq!(sprites.len(), 2, "one chevron on each side");
    click_at(cx, handle, sprites[1]);
    assert_eq!(*requests.borrow(), vec![1]);
    assert_eq!(visible_slide(cx, handle), Some(SLIDES[1]));
    click_at(cx, handle, sprites[0]);
    assert_eq!(*requests.borrow(), vec![1, 0]);
}

#[gpui::test]
fn arrow_keys_move_the_selection(cx: &mut TestAppContext) {
    let (handle, requests, focus) = view_with_focus(cx);
    cx.update_window(handle.into(), |_, window, cx| {
        window.focus(&focus, cx);
    })
    .unwrap();
    press(cx, handle, "tab");
    press(cx, handle, "right");
    assert_eq!(*requests.borrow(), vec![1]);
    press(cx, handle, "left");
    assert_eq!(*requests.borrow(), vec![1, 0]);
}

#[gpui::test]
fn autoplay_waits_for_the_play_switch(cx: &mut TestAppContext) {
    let requests: Rc<RefCell<Vec<usize>>> = Default::default();
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let handle = open(
        cx,
        ClipView {
            index: None,
            requests: requests.clone(),
            autoplay: Some(Duration::from_secs(5)),
            nav: CarouselNavType::Steps,
            thumbnails: false,
            focus,
        },
    );
    let sprites = sprite_centres(cx, handle);
    assert_eq!(sprites.len(), 3, "a play switch beside the two chevrons");
    animate(cx, handle);
    assert_eq!(
        visible_slide(cx, handle),
        Some(SLIDES[0]),
        "autoplay starts paused and the switch does not start it"
    );
    assert!(requests.borrow().is_empty());
    click_at(cx, handle, sprites[0]);
    assert_eq!(
        visible_slide(cx, handle),
        Some(SLIDES[0]),
        "turning autoplay on does not jump straight away"
    );
}

#[gpui::test]
fn thumbnails_take_the_place_of_the_steps(cx: &mut TestAppContext) {
    let requests: Rc<RefCell<Vec<usize>>> = Default::default();
    let focus = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let handle = open(
        cx,
        ClipView {
            index: None,
            requests: requests.clone(),
            autoplay: None,
            nav: CarouselNavType::Gallery,
            thumbnails: true,
            focus,
        },
    );
    assert!(
        steps(cx, handle).is_empty(),
        "a gallery carousel paints no step pills"
    );
    let mut thumbs: Vec<Bounds<gpui::Pixels>> = solid_quads(cx, handle)
        .into_iter()
        .filter(|(bounds, colour)| SLIDES.contains(colour) && f32::from(bounds.size.width) < 60.0)
        .map(|(bounds, _)| bounds)
        .collect();
    thumbs.sort_by(|a, b| {
        f32::from(a.origin.x)
            .partial_cmp(&f32::from(b.origin.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    assert_eq!(thumbs.len(), 3, "one thumbnail per slide");
    click_at(cx, handle, centre(thumbs[1]));
    assert_eq!(*requests.borrow(), vec![1]);
}

#[gpui::test]
fn the_steps_publish_themselves_as_tabs(cx: &mut TestAppContext) {
    let (handle, _) = view(cx);
    cx.enable_accessibility();
    draw(cx, handle);
    let mut tabs: Vec<(String, bool)> = Vec::new();
    cx.update_window(handle.into(), |_, window, _| {
        let tree = window
            .debug_a11y_tree_json()
            .expect("the accessibility tree is published");
        let nodes: serde_json::Value = serde_json::from_str(&tree).expect("json");
        for node in nodes["nodes"].as_object().expect("nodes").values() {
            let role = node["aria"]["role"].as_str().unwrap_or_default();
            if role != "Tab" {
                continue;
            }
            let label = node["aria"]["label"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let selected = node["aria"]["selected"].as_bool().unwrap_or(false);
            tabs.push((label, selected));
        }
    })
    .unwrap();
    tabs.sort();
    let labels: Vec<&str> = tabs.iter().map(|(label, _)| label.as_str()).collect();
    assert_eq!(
        labels,
        ["Slide 1 of 3", "Slide 2 of 3", "Slide 3 of 3"],
        "every step announces its place in the set"
    );
    assert_eq!(
        tabs.iter().filter(|(_, selected)| *selected).count(),
        1,
        "exactly one step is selected"
    );
    assert!(tabs[0].1, "the first step is the selected one");
}
