//! What a toggle button and a compound button actually paint.
//!
//! Two properties are easy to break while still reading correctly in the source:
//! a toggle that flips its own copy of `checked` (the caller then owns a state
//! nobody renders), and a compound button that keeps the single-line height, so
//! its description collides with the border.

use super::*;
use crate::FluentRoot;
use fluent_core::spec::button as spec_button;
use gpui::{
    AppContext, Bounds, Context, FocusHandle, Hsla, InputEvent, Modifiers, MouseButton,
    MouseDownEvent, MouseUpEvent, Pixels, PlatformInput, Point, Render, Size, TestAppContext,
    WindowHandle, point, size,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Logical pixels of every painted solid quad, page included.
fn quads(
    cx: &mut TestAppContext,
    handle: impl Into<gpui::AnyWindowHandle>,
) -> Vec<(Bounds<Pixels>, Hsla)> {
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

fn same_colour(left: Hsla, right: Hsla) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    near(left.h, right.h) && near(left.s, right.s) && near(left.l, right.l) && near(left.a, right.a)
}

struct VariantView {
    compound: bool,
    checked: bool,
    clicks: Rc<Cell<u32>>,
    focus: FocusHandle,
}

impl Render for VariantView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        let mut button = Button::new("variant-button")
            .appearance(ButtonAppearance::Secondary)
            .checked(self.checked)
            .track_focus(&self.focus)
            .child("Bold")
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1));
        if self.compound {
            button = button.description("Microsoft Corporation");
        }
        FluentRoot::new().child(div().size_full().p(px(20.)).child(button))
    }
}

struct Variant {
    window: WindowHandle<VariantView>,
    clicks: Rc<Cell<u32>>,
}

fn variant(cx: &mut TestAppContext, compound: bool, checked: bool) -> Variant {
    cx.update(fluent_core::gpui_compat::init_base);
    let clicks: Rc<Cell<u32>> = Default::default();
    let slot: Rc<RefCell<Option<FocusHandle>>> = Default::default();
    let (for_view, for_slot) = (clicks.clone(), slot.clone());
    let window = cx.open_window(size(px(400.), px(240.)), move |_, cx| {
        let focus = cx.focus_handle().tab_stop(true);
        for_slot.borrow_mut().replace(focus.clone());
        VariantView {
            compound,
            checked,
            clicks: for_view,
            focus,
        }
    });
    cx.run_until_parked();
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    Variant { window, clicks }
}

/// The button's own surface: the widest opaque quad that is neither the page nor
/// a hairline.
fn surface(cx: &mut TestAppContext, window: WindowHandle<VariantView>) -> (Bounds<Pixels>, Hsla) {
    quads(cx, window)
        .into_iter()
        .filter(|(bounds, _)| bounds.size.width > px(40.) && bounds.size.width < px(380.))
        .max_by(|a, b| {
            f32::from(a.0.size.width)
                .partial_cmp(&f32::from(b.0.size.width))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .expect("the button paints a surface")
}

fn redraw(cx: &mut TestAppContext, window: WindowHandle<VariantView>) {
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
}

#[gpui::test]
fn a_checked_toggle_paints_the_selected_surface(cx: &mut TestAppContext) {
    let off = variant(cx, false, false);
    let (_, off_colour) = surface(cx, off.window);
    let on = variant(cx, false, true);
    let (_, on_colour) = surface(cx, on.window);

    let expected = spec_button::resolve(
        &FluentTheme::web_light(),
        &ButtonProps {
            appearance: ButtonAppearance::Secondary,
            checked: true,
            ..Default::default()
        },
    );
    assert!(
        same_colour(on_colour, expected.rest.background),
        "a checked toggle must paint the selected surface, got {on_colour:?}"
    );
    assert!(
        !same_colour(on_colour, off_colour),
        "checked and unchecked must not paint the same surface"
    );
}

#[gpui::test]
fn clicking_a_toggle_leaves_the_state_to_its_caller(cx: &mut TestAppContext) {
    let view = variant(cx, false, false);
    let (bounds, _) = surface(cx, view.window);
    let centre = point(
        bounds.origin.x + bounds.size.width / 2.0,
        bounds.origin.y + bounds.size.height / 2.0,
    );
    cx.update_window(view.window.into(), move |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: centre,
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
                position: centre,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    redraw(cx, view.window);

    assert_eq!(view.clicks.get(), 1, "the click must reach the caller");
    // The caller renders `checked: false` and nothing flips it, so the surface
    // has to stay the unchecked one.
    let (_, colour) = surface(cx, view.window);
    let expected = spec_button::resolve(
        &FluentTheme::web_light(),
        &ButtonProps {
            appearance: ButtonAppearance::Secondary,
            ..Default::default()
        },
    );
    assert!(
        same_colour(colour, expected.rest.background),
        "the control must keep rendering the caller's state, got {colour:?}"
    );
}

#[gpui::test]
fn a_compound_button_stands_two_lines_tall(cx: &mut TestAppContext) {
    let plain = variant(cx, false, false);
    let (plain_bounds, _) = surface(cx, plain.window);
    let compound = variant(cx, true, false);
    let (compound_bounds, _) = surface(cx, compound.window);

    let theme = FluentTheme::web_light();
    let m = spec_button::resolve(&theme, &ButtonProps::default()).metrics;
    let style = spec_button::resolve(
        &theme,
        &ButtonProps {
            compound: true,
            ..Default::default()
        },
    )
    .compound
    .expect("compound style");

    let expected_plain = m.padding_y * 2.0 + m.line_height + m.border_width * 2.0;
    assert!(
        (plain_bounds.size.height - expected_plain).abs() < px(1.5),
        "the single-line button keeps its control height, got {:?}",
        plain_bounds.size.height
    );
    let expected_compound = style.padding_top
        + style.padding_bottom
        + style.title_line_height
        + style.secondary_line_height
        + m.border_width * 2.0;
    assert!(
        (compound_bounds.size.height - expected_compound).abs() < px(1.5),
        "the compound button must stand as tall as its two lines, got {:?} and expected {:?}",
        compound_bounds.size.height,
        expected_compound
    );
    assert!(
        compound_bounds.size.height > plain_bounds.size.height + px(8.),
        "a compound button must be visibly taller than a single-line one"
    );
}
