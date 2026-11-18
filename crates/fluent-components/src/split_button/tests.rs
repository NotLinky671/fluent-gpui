//! What the split button paints and which half does what.
//!
//! The two halves have to read as one control — flush, one divider, one row —
//! while behaving as two: the primary runs the action, the arrow opens the menu,
//! and neither quietly does the other's job.

use super::*;
use crate::FluentRoot;
use crate::menu::{Menu, MenuItem};
use gpui::{
    AppContext, Bounds, Context, InputEvent, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
    Pixels, PlatformInput, Point, Render, Size, TestAppContext, Window, WindowHandle, point, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Logical pixels of every painted solid quad.
fn quads(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) -> Vec<Bounds<Pixels>> {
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

struct SplitView {
    clicks: Rc<Cell<u32>>,
}

impl Render for SplitView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let menu = Menu::new("split-menu")
            .item(MenuItem::new("in-person", "Accept in person").on_click(|_, _| {}))
            .item(MenuItem::new("virtually", "Accept virtually").on_click(|_, _| {}));
        FluentRoot::new().child(
            div().size_full().p(px(20.)).child(
                SplitButton::new("split", "Accept", menu)
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            ),
        )
    }
}

fn split_view(cx: &mut TestAppContext) -> (WindowHandle<SplitView>, Rc<Cell<u32>>) {
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([
            gpui::KeyBinding::new("escape", crate::MenuEscape, Some(crate::MENU_KEY_CONTEXT)),
            gpui::KeyBinding::new("enter", crate::MenuActivate, Some(crate::MENU_KEY_CONTEXT)),
        ]);
    });
    let clicks: Rc<Cell<u32>> = Default::default();
    let for_view = clicks.clone();
    let window = cx.open_window(size(px(600.), px(400.)), move |_, _| SplitView {
        clicks: for_view,
    });
    cx.run_until_parked();
    settle(cx, window);
    (window, clicks)
}

/// Draws twice, past the menu reveal, so an opaque panel is measurable.
fn settle(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| {
            window.simulate_next_frame(cx);
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

/// The two halves' surfaces, left to right.
fn halves(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) -> Vec<Bounds<Pixels>> {
    let mut halves: Vec<Bounds<Pixels>> = quads(cx, handle)
        .into_iter()
        .filter(|bounds| {
            bounds.size.height > px(20.)
                && bounds.size.height < px(60.)
                && bounds.size.width > px(12.)
                && bounds.size.width < px(200.)
        })
        .collect();
    halves.sort_by(|a, b| {
        f32::from(a.origin.x)
            .partial_cmp(&f32::from(b.origin.x))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    halves
}

fn click_at(cx: &mut TestAppContext, handle: WindowHandle<SplitView>, position: Point<Pixels>) {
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
    cx.run_until_parked();
    settle(cx, handle);
}

fn centre(bounds: Bounds<Pixels>) -> Point<Pixels> {
    point(
        bounds.origin.x + bounds.size.width / 2.0,
        bounds.origin.y + bounds.size.height / 2.0,
    )
}

/// The menu's painted surface, when there is one.
fn panel(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) -> Option<Bounds<Pixels>> {
    quads(cx, handle)
        .into_iter()
        .find(|bounds| bounds.size.width < px(400.) && bounds.size.height > px(40.))
}

#[gpui::test]
fn the_two_halves_are_flush(cx: &mut TestAppContext) {
    let (window, _) = split_view(cx);
    let halves = halves(cx, window);
    assert_eq!(halves.len(), 2, "a split button paints two halves");
    let (primary, arrow) = (halves[0], halves[1]);
    let primary_right = primary.origin.x + primary.size.width;
    assert!(
        (arrow.origin.x - primary_right).abs() < px(1.5),
        "the menu half must sit flush against the primary half: primary ends at {primary_right:?}, arrow starts at {:?}",
        arrow.origin.x
    );
    assert!(
        (arrow.origin.y - primary.origin.y).abs() < px(1.5)
            && (arrow.size.height - primary.size.height).abs() < px(1.5),
        "both halves share one row"
    );
}

#[gpui::test]
fn only_the_menu_half_opens_the_menu(cx: &mut TestAppContext) {
    let (window, clicks) = split_view(cx);
    let halves = halves(cx, window);
    let (primary, arrow) = (halves[0], halves[1]);

    click_at(cx, window, centre(primary));
    assert_eq!(clicks.get(), 1, "the primary half runs the primary action");
    assert!(
        panel(cx, window).is_none(),
        "the primary half must not open the menu"
    );

    click_at(cx, window, centre(arrow));
    assert_eq!(
        clicks.get(),
        1,
        "the menu half must not run the primary action"
    );
    assert!(panel(cx, window).is_some(), "the menu half opens the menu");
}
