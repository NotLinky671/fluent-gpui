//! What the split button paints and which half does what.
//!
//! The two halves have to read as one control — flush, one divider, one row —
//! while behaving as two: the primary runs the action, the arrow opens the menu,
//! and neither quietly does the other's job.

use super::*;
use crate::FluentRoot;
use crate::menu::{Menu, MenuItem};
use gpui::{
    AppContext, Bounds, Context, InputEvent, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, Render, Size, TestAppContext,
    Window, WindowHandle, point, size,
};
use std::cell::Cell;
use std::rc::Rc;

/// Logical pixels of every painted solid quad.
fn quads(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) -> Vec<Bounds<Pixels>> {
    solid_quads(cx, handle)
        .into_iter()
        .map(|(bounds, _)| bounds)
        .collect()
}

fn solid_quads(
    cx: &mut TestAppContext,
    handle: WindowHandle<SplitView>,
) -> Vec<(Bounds<Pixels>, gpui::Hsla)> {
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

struct SplitView {
    clicks: Rc<Cell<u32>>,
    label: &'static str,
    control: ControlSize,
}

impl Render for SplitView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let menu = Menu::new("split-menu")
            .item(MenuItem::new("in-person", "Accept in person").on_click(|_, _| {}))
            .item(MenuItem::new("virtually", "Accept virtually").on_click(|_, _| {}));
        FluentRoot::new().child(
            div().size_full().pt(px(20.)).pl(px(160.)).child(
                SplitButton::new("split", self.label, menu)
                    .size(self.control)
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
            ),
        )
    }
}

fn split_view(cx: &mut TestAppContext) -> (WindowHandle<SplitView>, Rc<Cell<u32>>) {
    open_split(cx, ControlSize::Medium)
}

fn open_split(
    cx: &mut TestAppContext,
    control: ControlSize,
) -> (WindowHandle<SplitView>, Rc<Cell<u32>>) {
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
        label: "Accept",
        control,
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
        draw_frame(cx, handle);
        cx.run_until_parked();
    }
}

fn draw_frame(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.simulate_next_frame(cx);
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
}

/// The two halves' surfaces, left to right.
fn halves(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) -> Vec<Bounds<Pixels>> {
    let mut halves: Vec<Bounds<Pixels>> = quads(cx, handle)
        .into_iter()
        .filter(|bounds| {
            bounds.top() == px(20.)
                && bounds.size.height > px(20.)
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

fn move_to(cx: &mut TestAppContext, handle: WindowHandle<SplitView>, position: Point<Pixels>) {
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: None,
                modifiers: Modifiers::default(),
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

/// The vertical gap the popover leaves between a trigger and its panel.
fn anchor_gap() -> Pixels {
    fluent_core::spec::popover::resolve(&FluentTheme::web_light()).anchor_gap
}

/// The menu's painted surface, when there is one.
fn panel(cx: &mut TestAppContext, handle: WindowHandle<SplitView>) -> Option<Bounds<Pixels>> {
    quads(cx, handle)
        .into_iter()
        .find(|bounds| bounds.size.width < px(400.) && bounds.top() > px(20.))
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

#[gpui::test]
fn open_primary_split_matches_the_painted_below_end_example(cx: &mut TestAppContext) {
    let (window, _) = split_view(cx);
    let halves = halves(cx, window);
    let (primary, arrow) = (halves[0], halves[1]);
    click_at(cx, window, centre(arrow));
    let menu = panel(cx, window).expect("arrow opens the menu");
    assert_eq!(menu.right(), arrow.right(), "align the trailing edges");
    assert_eq!(
        menu.top(),
        arrow.bottom() + anchor_gap(),
        "the panel hangs one anchor gap below the split button"
    );
    // The fake font can exceed the CSS minimum; an empty leading column
    // would add 28px in this test, making the menu wider than the normal minimum.
    assert!(
        (px(138.)..px(160.)).contains(&menu.size.width),
        "plain menu width: {:?}",
        menu.size.width
    );
    assert_eq!(menu.size.height, px(74.));
    assert_eq!(arrow.size.width, px(24.));

    // The pointer may still be on the arrow after the click; sample the
    // expanded resting palette after it leaves both the button and menu.
    move_to(cx, window, point(px(450.), px(150.)));
    assert!(panel(cx, window).is_some());
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();
    let paints = solid_quads(cx, window);
    let fill_at = |bounds| {
        paints
            .iter()
            .find(|(quad, _)| *quad == bounds)
            .map(|(_, colour)| *colour)
    };
    assert_eq!(fill_at(primary), Some(tokens.color.brand_background));
    assert_eq!(fill_at(arrow), Some(tokens.color.brand_background_selected));
    assert!(
        paints.iter().any(|(bounds, colour)| {
            *colour == tokens.color.neutral_stroke_on_brand
                && bounds.right() == primary.right()
                && bounds.top() == primary.top()
                && bounds.bottom() == primary.bottom()
                && (bounds.size.width - tokens.stroke_width.thin).abs() < px(0.75)
        }),
        "the on-brand separator belongs to the primary edge"
    );

    // A second click on the flush anchor still belongs to the trigger, not
    // the outside-press dismissal path. Once closed it paints the rest fill.
    click_at(cx, window, centre(arrow));
    assert!(panel(cx, window).is_none());
    move_to(cx, window, point(px(450.), px(150.)));
    assert!(solid_quads(cx, window).contains(&(arrow, tokens.color.brand_background)));
}

/// Both halves stand at the control height for their size:
/// `padding * 2 + line height + border * 2`, which is 24 / 32 / 40.
///
/// This is the invariant behind the seam. A text half is laid out from its
/// label's line box, so with a real font it can come out short of the token's
/// line height (measured: 30.67 px against the stylesheet's 32 px for a medium
/// button) and the seam steps by the difference. The test font's line box
/// happens to match the token, so this assertion alone cannot see that; the
/// `split-button` gallery baseline, recorded through the real font, is what
/// holds the seam flush.
#[gpui::test]
fn both_halves_keep_the_control_height(cx: &mut TestAppContext) {
    let theme = FluentTheme::web_light();
    for control in [ControlSize::Small, ControlSize::Medium, ControlSize::Large] {
        let (window, _) = open_split(cx, control);
        let halves = halves(cx, window);
        assert_eq!(halves.len(), 2, "{control:?} paints two halves");
        let metrics = button_spec::resolve(
            &theme,
            &button_spec::ButtonProps {
                size: control,
                appearance: ButtonAppearance::Primary,
                ..Default::default()
            },
        )
        .metrics;
        let expected = metrics.padding_y * 2.0 + metrics.line_height + metrics.border_width * 2.0;
        for (index, half) in halves.iter().enumerate() {
            assert!(
                (half.size.height - expected).abs() < px(1.5),
                "{control:?} half {index} must stand {expected:?} tall, measured {:?}",
                half.size.height
            );
        }
    }
}

#[gpui::test]
fn the_arrow_stretches_and_stays_clickable_when_the_label_grows(cx: &mut TestAppContext) {
    let (window, clicks) = split_view(cx);
    let single_line = halves(cx, window);
    assert_eq!(single_line.len(), 2);
    let original_arrow = single_line[1];

    window
        .update(cx, |view, _, _| view.label = "Accept\nNow")
        .unwrap();
    draw_frame(cx, window);
    let multiline = halves(cx, window);
    assert_eq!(multiline.len(), 2, "{multiline:?}");
    let (primary, arrow) = (multiline[0], multiline[1]);
    assert!(primary.size.height > original_arrow.size.height);
    assert_eq!(primary.top(), arrow.top());
    assert_eq!(primary.right(), arrow.left());
    assert_eq!(primary.bottom(), arrow.bottom());
    assert_eq!(original_arrow.size.width, arrow.size.width);

    let grown_y = (original_arrow.bottom() + arrow.bottom()) / 2.0;
    click_at(cx, window, point(centre(primary).x, grown_y));
    assert_eq!(clicks.get(), 1);
    assert!(panel(cx, window).is_none());

    click_at(cx, window, point(centre(arrow).x, grown_y));
    assert_eq!(
        clicks.get(),
        1,
        "the taller arrow is still a separate target"
    );
    let opened = panel(cx, window).expect("the arrow opens from its expanded area");
    assert_eq!(opened.right(), arrow.right());
    assert_eq!(opened.top(), arrow.bottom() + anchor_gap());
    assert_eq!(
        halves(cx, window),
        multiline,
        "the menu does not size the row"
    );

    window
        .update(cx, |view, _, _| view.label = "Accept")
        .unwrap();
    draw_frame(cx, window);
    assert_eq!(halves(cx, window), single_line);
    let moved = panel(cx, window).expect("changing the label does not dismiss the menu");
    assert_eq!(moved.right(), original_arrow.right());
    assert_eq!(moved.top(), original_arrow.bottom() + anchor_gap());
}
