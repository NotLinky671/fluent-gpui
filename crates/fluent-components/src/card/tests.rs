//! Window-level behaviour of `Card`: what it paints, how the pointer and the
//! keyboard reach it, and what it publishes to the accessibility tree.
//!
//! The spec module proves the palettes and the metrics; these tests prove the
//! component wires them to pixels — that a preview really bleeds to the card
//! edge, that the ring is painted as its own quad, that a controlled selection
//! is never flipped by the card itself, and that the focus ring only appears
//! for the keyboard.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fluent_core::gpui_compat::{
    Context, InteractiveElement as _, IntoElement, ParentElement, Render, Styled, Window, div, px,
};
use fluent_core::spec::card::{CardAppearance, CardOrientation};
use fluent_theme::FluentTheme;
use gpui::{
    AppContext as _, InputEvent, KeyBinding, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, Point,
    TestAppContext, WindowHandle, point, size,
};

use crate::card::{Card, CardFooter, CardHeader, CardPreview};
use crate::root::FluentRoot;

/// A painted quad, in logical pixels.
#[derive(Clone, Copy, Debug)]
struct Quad {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    border: f32,
    bg: Option<gpui::Hsla>,
    border_color: gpui::Hsla,
}

fn init(cx: &mut TestAppContext) {
    cx.update(|cx| FluentTheme::web_light().install(cx));
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new(
            "tab",
            crate::FocusNext,
            Some(crate::ROOT_KEY_CONTEXT),
        )]);
    });
}

fn draw<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) {
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn quads<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Vec<Quad> {
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .map(|quad| Quad {
                x: quad.bounds.origin.x.0 / scale,
                y: quad.bounds.origin.y.0 / scale,
                w: quad.bounds.size.width.0 / scale,
                h: quad.bounds.size.height.0 / scale,
                radius: quad.corner_radii.top_left.0 / scale,
                border: quad.border_widths.left.0 / scale,
                bg: quad.background.as_solid(),
                border_color: quad.border_color,
            })
            .collect()
    })
    .unwrap()
}

/// The card's own surface: an opaque quad narrower than the window and tall
/// enough to be the card, not a control inside it.
fn card_quad<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Quad {
    quads(cx, handle)
        .into_iter()
        .filter(|quad| {
            quad.bg.is_some_and(|colour| colour.a > 0.9)
                && quad.w > 200.
                && quad.w < 500.
                && quad.h > 100.
        })
        .max_by(|a, b| a.w.partial_cmp(&b.w).unwrap_or(std::cmp::Ordering::Equal))
        .expect("the card paints a surface")
}

/// The 1px ring: the only quad as wide as the card that carries a border.
fn ring_quad<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Quad {
    quads(cx, handle)
        .into_iter()
        .filter(|quad| quad.border > 0.5 && quad.w > 200. && quad.w < 500. && quad.h > 100.)
        .max_by(|a, b| a.w.total_cmp(&b.w))
        .expect("the card paints a ring")
}

fn click<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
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
    cx.run_until_parked();
    draw(cx, handle);
}

fn move_to<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<gpui::Pixels>,
) {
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
    draw(cx, handle);
}

fn press<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

type Requests = Rc<RefCell<Vec<bool>>>;

struct CardView {
    focus: gpui::FocusHandle,
    requests: Requests,
    clicks: Rc<Cell<u32>>,
    appearance: CardAppearance,
    orientation: CardOrientation,
    selected: bool,
    selectable: bool,
    interactive: bool,
    disabled: bool,
    preview: bool,
    preview_first: bool,
}

impl CardView {
    fn new(focus: gpui::FocusHandle) -> Self {
        Self {
            focus,
            requests: Requests::default(),
            clicks: Rc::new(Cell::new(0)),
            appearance: CardAppearance::Filled,
            orientation: CardOrientation::Vertical,
            selected: false,
            selectable: false,
            interactive: false,
            disabled: false,
            preview: false,
            preview_first: false,
        }
    }
}

impl Render for CardView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let tokens = theme.tokens();
        let requests = self.requests.clone();
        let clicks = self.clicks.clone();
        let mut card = Card::new("deck")
            .appearance(self.appearance)
            .orientation(self.orientation)
            .w(px(300.))
            .accessibility_label("Presentation deck")
            .selectable(self.selectable)
            .selected(self.selected)
            .interactive(self.interactive)
            .disabled(self.disabled)
            .on_select(move |next, _, _| requests.borrow_mut().push(next))
            .on_click(move |_, _, _| clicks.set(clicks.get() + 1));

        let preview = || {
            CardPreview::new().child(div().w_full().h(px(80.)).bg(tokens.color.brand_background))
        };
        let header = || {
            CardHeader::new()
                .title("Presentation deck")
                .description("Mona Kane")
        };
        if self.preview_first {
            card = card.preview(preview()).header(header());
        } else {
            card = card.header(header());
            if self.preview {
                card = card.preview(preview());
            }
        }

        card = card.child(div().h(px(40.)).child("Body")).footer(
            CardFooter::new().child(
                div()
                    .h(px(20.))
                    .w(px(60.))
                    .bg(tokens.color.neutral_background_3),
            ),
        );

        FluentRoot::new().child(
            div()
                .size_full()
                .track_focus(&self.focus)
                .p(px(40.))
                .child(card),
        )
    }
}

fn view(
    cx: &mut TestAppContext,
    setup: impl FnOnce(&mut CardView) + 'static,
) -> WindowHandle<CardView> {
    init(cx);
    let handle = cx.open_window(size(px(640.), px(640.)), move |_, cx| {
        let mut view = CardView::new(cx.focus_handle().tab_stop(true));
        setup(&mut view);
        view
    });
    cx.run_until_parked();
    draw(cx, handle);
    handle
}

/// Starts the Tab walk from the page container, the way a real window begins.
fn focus_before(cx: &mut TestAppContext, handle: WindowHandle<CardView>) {
    let focus = cx.update(|cx| handle.read(cx).unwrap().focus.clone());
    cx.update_window(handle.into(), move |_, window, cx| {
        window.focus(&focus, cx);
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

fn centre(quad: Quad) -> Point<gpui::Pixels> {
    point(px(quad.x + quad.w / 2.0), px(quad.y + quad.h / 2.0))
}

#[gpui::test]
fn a_card_paints_its_surface_at_the_stylesheet_radius(cx: &mut TestAppContext) {
    let window = view(cx, |_| {});
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();
    let card = card_quad(cx, window);
    assert_eq!(card.x, 40., "the page padding puts the card at 40");
    assert_eq!(card.w, 300.);
    assert!(
        (card.radius - 4.).abs() < 0.51,
        "a medium card rounds to 4px, measured {}",
        card.radius
    );
    assert_eq!(card.bg, Some(tokens.color.neutral_background_1));
}

#[gpui::test]
fn a_preview_bleeds_to_the_card_edge(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.preview = true;
        state.preview_first = true;
    });
    let card = card_quad(cx, window);
    let preview = quads(cx, window)
        .into_iter()
        .find(|quad| quad.h == 80. && quad.w > 200.)
        .expect("the preview paints");
    assert_eq!(
        preview.x, card.x,
        "the preview starts at the card's edge, not at the padding"
    );
    assert_eq!(preview.w, card.w, "the preview runs the full card width");
    assert_eq!(
        preview.y, card.y,
        "a leading preview bleeds past the top padding too"
    );
}

#[gpui::test]
fn an_outline_card_paints_a_visible_ring_and_a_filled_one_does_not(cx: &mut TestAppContext) {
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();

    let filled = view(cx, |_| {});
    let card = card_quad(cx, filled);
    let visible = |cx: &mut TestAppContext, window: WindowHandle<CardView>| {
        let card = card_quad(cx, window);
        quads(cx, window).into_iter().find(|quad| {
            quad.border > 0.5 && quad.border_color.a > 0.01 && (quad.w - card.w).abs() < 0.5
        })
    };
    assert!(
        visible(cx, filled).is_none(),
        "a filled card paints no visible ring"
    );
    assert!(card.w > 0.);

    let outline = view(cx, |state| state.appearance = CardAppearance::Outline);
    let ring = ring_quad(cx, outline);
    assert_eq!(
        ring.border_color, tokens.color.neutral_stroke_1,
        "an outline card draws its stroke"
    );
    assert!(
        (ring.border - 1.).abs() < 0.51,
        "the ring is one thin stroke, measured {}",
        ring.border
    );
    // An outline card has no surface of its own, so the layout comes from the
    // filled card above: the ring has to sit on exactly those bounds.
    assert_eq!(
        (ring.x, ring.y, ring.w, ring.h),
        (card.x, card.y, card.w, card.h),
        "the ring follows the card's own bounds"
    );
}

#[gpui::test]
fn clicking_a_selectable_card_asks_for_the_other_value(cx: &mut TestAppContext) {
    let window = view(cx, |state| state.selectable = true);
    let card = card_quad(cx, window);
    let requests = window
        .read_with(cx, |view, _| view.requests.clone())
        .unwrap();

    click(cx, window, centre(card));
    assert_eq!(
        requests.borrow().clone(),
        vec![true],
        "a click asks for the value the card is not showing"
    );

    // The caller refused: the card still shows the old value and asks again.
    click(cx, window, centre(card));
    assert_eq!(
        requests.borrow().clone(),
        vec![true, true],
        "the card never flips the state on its own"
    );
}

#[gpui::test]
fn a_disabled_card_ignores_the_pointer(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.selectable = true;
        state.interactive = true;
        state.disabled = true;
    });
    let card = card_quad(cx, window);
    let (requests, clicks) = window
        .read_with(cx, |view, _| (view.requests.clone(), view.clicks.clone()))
        .unwrap();

    click(cx, window, centre(card));
    assert!(requests.borrow().is_empty(), "a disabled card asks nothing");
    assert_eq!(clicks.get(), 0, "a disabled card runs no action");
}

#[gpui::test]
fn hovering_an_interactive_card_moves_to_the_hover_surface(cx: &mut TestAppContext) {
    let window = view(cx, |state| state.interactive = true);
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();
    assert_eq!(
        card_quad(cx, window).bg,
        Some(tokens.color.neutral_background_1)
    );

    let card = card_quad(cx, window);
    move_to(cx, window, centre(card));
    assert_eq!(
        card_quad(cx, window).bg,
        Some(tokens.color.neutral_background_1_hover),
        "hovering lifts the surface"
    );

    move_to(cx, window, point(px(600.), px(600.)));
    assert_eq!(
        card_quad(cx, window).bg,
        Some(tokens.color.neutral_background_1),
        "leaving puts the rest surface back"
    );
}

#[gpui::test]
fn the_focus_ring_paints_for_the_keyboard_only(cx: &mut TestAppContext) {
    let window = view(cx, |state| state.selectable = true);
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();
    let ring = |cx: &mut TestAppContext| {
        let card = card_quad(cx, window);
        quads(cx, window).into_iter().find(|quad| {
            quad.border_color == tokens.color.stroke_focus_2
                && (quad.w - card.w).abs() < 0.5
                && (quad.h - card.h).abs() < 0.5
        })
    };

    focus_before(cx, window);
    assert!(ring(cx).is_none(), "the page container has no ring");

    press(cx, window, "tab");
    let painted = ring(cx).expect("a keyboard focus paints the focus ring");
    assert!(
        (painted.border - f32::from(tokens.stroke_width.thick)).abs() < 0.51,
        "the ring is a thick stroke, measured {}",
        painted.border
    );

    // A pointer press is not a keyboard press, so the ring goes away.
    click(cx, window, point(px(600.), px(600.)));
    assert!(
        ring(cx).is_none(),
        "a pointer press must not leave the focus ring behind"
    );
}

#[gpui::test]
fn a_selectable_card_publishes_its_toggled_state(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.selectable = true;
        state.selected = true;
    });
    cx.enable_accessibility();
    let node = card_node(cx, window);
    assert_eq!(node["aria"]["role"], "CheckBox");
    assert_eq!(node["aria"]["toggled"], "True");

    let window = view(cx, |state| state.selectable = true);
    cx.enable_accessibility();
    let node = card_node(cx, window);
    assert_eq!(node["aria"]["toggled"], "False");
}

fn card_node<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
) -> serde_json::Value {
    draw(cx, handle);
    cx.update_window(handle.into(), |_, window, _| {
        let json = window
            .debug_a11y_tree_json()
            .expect("the accessibility tree is published");
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        tree["nodes"]
            .as_object()
            .expect("nodes is an object")
            .values()
            .find(|node| node["aria"]["label"] == "Presentation deck")
            .cloned()
            .expect("the card publishes a node")
    })
    .unwrap()
}
