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
    AppContext as _, ClickEvent, FocusHandle, InputEvent, KeyBinding, KeyDownEvent, KeyUpEvent,
    KeyboardButton, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PlatformInput, Point, TestAppContext, WindowHandle, point, size,
};

use crate::Button;
use crate::card::{Card, CardFooter, CardHeader, CardPreview};
use crate::root::FluentRoot;
use fluent_icons::FluentIcon;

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

/// What the card's `on_click` was handed, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seen {
    Mouse { x: f32, y: f32, shift: bool },
    Keyboard { enter: bool, w: f32, h: f32 },
}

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
    actions: bool,
    action_focus: Option<[FocusHandle; 3]>,
    external: bool,
    external_focus: Option<FocusHandle>,
    header_clicks: Rc<Cell<u32>>,
    footer_clicks: Rc<Cell<u32>>,
    floating_clicks: Rc<Cell<u32>>,
    seen: Rc<RefCell<Vec<Seen>>>,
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
            actions: false,
            action_focus: None,
            external: false,
            external_focus: None,
            header_clicks: Rc::new(Cell::new(0)),
            footer_clicks: Rc::new(Cell::new(0)),
            floating_clicks: Rc::new(Cell::new(0)),
            seen: Rc::new(RefCell::new(Vec::new())),
        }
    }
}

impl Render for CardView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let tokens = theme.tokens();
        let requests = self.requests.clone();
        let clicks = self.clicks.clone();
        let seen = self.seen.clone();
        let action_focus = self.action_focus.clone();
        let header_clicks = self.header_clicks.clone();
        let footer_clicks = self.footer_clicks.clone();
        let floating_clicks = self.floating_clicks.clone();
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
            .on_click(move |event, _window, _| {
                clicks.set(clicks.get() + 1);
                let record = match event {
                    ClickEvent::Mouse(click) => Seen::Mouse {
                        x: f32::from(click.up.position.x),
                        y: f32::from(click.up.position.y),
                        shift: click.up.modifiers.shift,
                    },
                    ClickEvent::Keyboard(click) => Seen::Keyboard {
                        enter: matches!(click.button, KeyboardButton::Enter),
                        w: f32::from(click.bounds.size.width),
                        h: f32::from(click.bounds.size.height),
                    },
                    // A touch tap is not exercised here; record it as a click at
                    // the element's own origin so a surprise shows up as a
                    // coordinate mismatch rather than a missing event.
                    ClickEvent::Touch(_) => Seen::Mouse {
                        x: f32::NAN,
                        y: f32::NAN,
                        shift: false,
                    },
                };
                seen.borrow_mut().push(record);
            });

        let preview = || {
            CardPreview::new().child(div().w_full().h(px(80.)).bg(tokens.color.brand_background))
        };
        let header = || {
            let header = CardHeader::new()
                .title("Presentation deck")
                .description("Mona Kane");
            if self.actions {
                let clicks = header_clicks.clone();
                let mut button = Button::new("header-action")
                    .appearance(crate::ButtonAppearance::Primary)
                    .child("Details")
                    .on_click(move |_, _, _| clicks.set(clicks.get() + 1));
                if let Some(focus) = action_focus.as_ref() {
                    button = button.track_focus(&focus[0]);
                }
                header.action(button)
            } else {
                header
            }
        };
        if self.preview_first {
            card = card.preview(preview()).header(header());
        } else {
            card = card.header(header());
            if self.preview {
                card = card.preview(preview());
            }
        }

        let mut footer = CardFooter::new().child(
            div()
                .h(px(20.))
                .w(px(60.))
                .bg(tokens.color.neutral_background_3),
        );
        if self.actions {
            let clicks = footer_clicks.clone();
            let mut button = Button::new("footer-action")
                .appearance(crate::ButtonAppearance::Primary)
                .child("Share")
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1));
            if let Some(focus) = action_focus.as_ref() {
                button = button.track_focus(&focus[1]);
            }
            footer = footer.action(button);
        }
        card = card.child(div().h(px(40.)).child("Body")).footer(footer);

        if self.actions {
            let clicks = floating_clicks.clone();
            let mut button = Button::new("floating-action")
                .appearance(crate::ButtonAppearance::Primary)
                .icon_only()
                .icon(FluentIcon::MoreHorizontal)
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1));
            if let Some(focus) = action_focus.as_ref() {
                button = button.track_focus(&focus[2]);
            }
            card = card.floating_action(button);
        }

        let mut page = div().size_full().track_focus(&self.focus).p(px(40.));
        page = page.child(card);
        if let Some(external) = self.external_focus.clone() {
            page = page.child(
                div()
                    .id("outside")
                    .mt(px(16.))
                    .track_focus(&external)
                    .child("Outside"),
            );
        }
        FluentRoot::new().child(page)
    }
}

fn view(
    cx: &mut TestAppContext,
    setup: impl FnOnce(&mut CardView) + 'static,
) -> WindowHandle<CardView> {
    init(cx);
    let handle = cx.open_window(size(px(640.), px(640.)), move |_, cx| {
        let mut view = CardView::new(cx.focus_handle().tab_stop(true));
        view.action_focus = Some([
            cx.focus_handle().tab_stop(true),
            cx.focus_handle().tab_stop(true),
            cx.focus_handle().tab_stop(true),
        ]);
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

fn click_with<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<gpui::Pixels>,
    modifiers: Modifiers,
) {
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers,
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
                modifiers,
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

/// Presses and holds, so a test can drag the pointer before releasing.
fn down<V: Render + 'static>(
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
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

fn up<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<gpui::Pixels>,
) {
    cx.update_window(handle.into(), move |_, window, cx| {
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

/// Moves the pointer with the left button still held.
fn drag_to<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<gpui::Pixels>,
) {
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

/// Holds a key down three times, the way an operating system repeats it, and
/// then releases it once.
fn hold<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.update_window(handle.into(), move |_, window, cx| {
        for _ in 0..3 {
            window.dispatch_event(
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke: keystroke.clone(),
                    is_held: true,
                    prefer_character_input: false,
                }),
                cx,
            );
        }
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

fn focused<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
) -> Option<FocusHandle> {
    cx.update_window(handle.into(), |_, window, cx| window.focused(cx))
        .unwrap()
}

/// The three brand-coloured action buttons, top of the window first: the
/// floating action, the header action, then the footer action.
fn action_quads<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
) -> Vec<Quad> {
    let theme = FluentTheme::web_light();
    let brand = theme.tokens().color.brand_background;
    let mut found: Vec<Quad> = quads(cx, handle)
        .into_iter()
        .filter(|quad| quad.bg == Some(brand))
        .collect();
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    assert_eq!(found.len(), 3, "three action buttons paint");
    found
}

#[gpui::test]
fn a_child_action_button_does_not_activate_the_card(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.actions = true;
        state.selectable = true;
        state.interactive = true;
    });
    let (requests, card_clicks, header, footer, floating) = window
        .read_with(cx, |view, _| {
            (
                view.requests.clone(),
                view.clicks.clone(),
                view.header_clicks.clone(),
                view.footer_clicks.clone(),
                view.floating_clicks.clone(),
            )
        })
        .unwrap();

    for spot in action_quads(cx, window) {
        click(cx, window, centre(spot));
    }

    assert_eq!(header.get(), 1, "the header action runs once");
    assert_eq!(footer.get(), 1, "the footer action runs once");
    assert_eq!(floating.get(), 1, "the floating action runs once");
    assert_eq!(
        card_clicks.get(),
        0,
        "an action inside the card must not also activate the card"
    );
    assert!(
        requests.borrow().is_empty(),
        "an action inside the card must not toggle the selection"
    );
}

#[gpui::test]
fn a_header_action_keeps_its_flex_sizing(cx: &mut TestAppContext) {
    struct HeaderView;

    impl Render for HeaderView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = FluentTheme::global(cx);
            FluentRoot::new().child(
                CardHeader::new().w(px(300.)).title("Title").action(
                    div()
                        .flex_1()
                        .h(px(32.))
                        .bg(theme.tokens().color.brand_background)
                        .child("Action"),
                ),
            )
        }
    }

    init(cx);
    let window = cx.open_window(size(px(640.), px(640.)), |_, _| HeaderView);
    draw(cx, window);
    let theme = FluentTheme::web_light();
    let action = quads(cx, window)
        .into_iter()
        .find(|quad| quad.bg == Some(theme.tokens().color.brand_background))
        .expect("the header action paints");
    let gap = fluent_core::spec::card::resolve(&theme, &Default::default()).header_gap;
    let expected_width = (300. - f32::from(gap)) / 2.;
    assert!(
        (action.w - expected_width).abs() < 0.51,
        "the title and action share the available width, got {action:?}"
    );
}

#[gpui::test]
fn a_presentation_card_takes_no_tab_stop(cx: &mut TestAppContext) {
    let external = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let window = view(cx, move |state| {
        state.external = true;
        state.external_focus = Some(external);
    });
    focus_before(cx, window);

    press(cx, window, "tab");
    let landed = focused(cx, window);
    assert_eq!(
        landed,
        window
            .read_with(cx, |view, _| view.external_focus.clone())
            .unwrap(),
        "a card with nothing to do is not in the tab order"
    );

    // The disabled card is equally skipped.
    let external = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let window = view(cx, move |state| {
        state.external = true;
        state.external_focus = Some(external);
        state.interactive = true;
        state.disabled = true;
    });
    focus_before(cx, window);
    press(cx, window, "tab");
    assert_eq!(
        focused(cx, window),
        window
            .read_with(cx, |view, _| view.external_focus.clone())
            .unwrap(),
        "a disabled card is not in the tab order"
    );
}

#[gpui::test]
fn a_disabled_card_keeps_the_focus_it_found(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.interactive = true;
        state.disabled = true;
    });
    focus_before(cx, window);
    let page = window.read_with(cx, |view, _| view.focus.clone()).unwrap();
    assert_eq!(focused(cx, window), Some(page.clone()));

    let card = card_quad(cx, window);
    click(cx, window, centre(card));
    assert_eq!(
        focused(cx, window),
        Some(page),
        "clicking a disabled card leaves the keyboard where it was"
    );
}

#[gpui::test]
fn dragging_off_the_card_cancels_the_press(cx: &mut TestAppContext) {
    let window = view(cx, |state| state.interactive = true);
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();
    let card = card_quad(cx, window);
    let clicks = window.read_with(cx, |view, _| view.clicks.clone()).unwrap();

    down(cx, window, centre(card));
    drag_to(
        cx,
        window,
        point(px(card.x + card.w / 2.), px(card.y - 20.)),
    );
    up(
        cx,
        window,
        point(px(card.x + card.w / 2.), px(card.y - 20.)),
    );

    assert_eq!(clicks.get(), 0, "releasing outside cancels the click");
    assert_eq!(
        card_quad(cx, window).bg,
        Some(tokens.color.neutral_background_1),
        "the pressed surface is cleared even though the pointer left"
    );

    move_to(cx, window, centre(card));
    assert_eq!(
        card_quad(cx, window).bg,
        Some(tokens.color.neutral_background_1_hover),
        "coming back shows the hover surface again"
    );

    click(cx, window, centre(card));
    assert_eq!(clicks.get(), 1, "the next click still works");
}

#[gpui::test]
fn releasing_over_an_action_cancels_the_card_press(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.actions = true;
        state.interactive = true;
        state.selectable = true;
    });
    let theme = FluentTheme::web_light();
    let tokens = theme.tokens();
    let body = centre(card_quad(cx, window));
    let actions = action_quads(cx, window);
    let (requests, clicks, action_clicks) = window
        .read_with(cx, |view, _| {
            (
                view.requests.clone(),
                view.clicks.clone(),
                [
                    view.floating_clicks.clone(),
                    view.header_clicks.clone(),
                    view.footer_clicks.clone(),
                ],
            )
        })
        .unwrap();

    for (action, action_clicks) in actions.into_iter().zip(action_clicks) {
        down(cx, window, body);
        assert_eq!(
            card_quad(cx, window).bg,
            Some(tokens.color.neutral_background_1_pressed)
        );
        drag_to(cx, window, centre(action));
        up(cx, window, centre(action));
        assert_eq!(action_clicks.get(), 0, "the press started on the card");
        assert_eq!(clicks.get(), 0, "the release hit an action");
        assert!(requests.borrow().is_empty());

        move_to(cx, window, body);
        assert_eq!(
            card_quad(cx, window).bg,
            Some(tokens.color.neutral_background_1_hover),
            "releasing over an action clears the card's pressed surface"
        );
    }

    click(cx, window, body);
    assert_eq!(clicks.get(), 1, "the next card click still works");
    assert_eq!(*requests.borrow(), [true]);
}

#[gpui::test]
fn the_click_handler_receives_the_real_event(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.selectable = true;
        state.interactive = true;
    });
    let seen = window.read_with(cx, |view, _| view.seen.clone()).unwrap();
    let card = card_quad(cx, window);
    let spot = centre(card);

    let modifiers = Modifiers {
        shift: true,
        ..Default::default()
    };
    click_with(cx, window, spot, modifiers);

    let recorded = seen.borrow().clone();
    assert_eq!(recorded.len(), 1);
    match recorded[0] {
        Seen::Mouse { x, y, shift } => {
            assert!((x - (card.x + card.w / 2.)).abs() < 0.51, "x was {x}");
            assert!((y - (card.y + card.h / 2.)).abs() < 0.51, "y was {y}");
            assert!(shift, "the shift modifier reaches the handler");
        }
        other => panic!("a mouse click must arrive as a mouse event, got {other:?}"),
    }

    focus_before(cx, window);
    press(cx, window, "tab");
    press(cx, window, "enter");

    let recorded = seen.borrow().clone();
    assert_eq!(recorded.len(), 2, "the keyboard click is a second event");
    match recorded[1] {
        Seen::Keyboard { enter, w, h } => {
            assert!(enter, "the handler learns it was enter, not space");
            assert!(
                (w - card.w).abs() < 0.51,
                "the bounds are the card's, got {w}"
            );
            assert!(
                (h - card.h).abs() < 0.51,
                "the bounds are the card's, got {h}"
            );
        }
        other => panic!("a key press must arrive as a keyboard click, got {other:?}"),
    }
}

#[gpui::test]
fn keyboard_activation_fires_once(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.selectable = true;
        state.interactive = true;
    });
    let clicks = window.read_with(cx, |view, _| view.clicks.clone()).unwrap();
    focus_before(cx, window);
    press(cx, window, "tab");
    assert_eq!(clicks.get(), 0, "focusing alone activates nothing");

    press(cx, window, "enter");
    assert_eq!(clicks.get(), 1, "enter activates once");

    press(cx, window, "space");
    assert_eq!(clicks.get(), 2, "space activates once");

    press(cx, window, "ctrl-space");
    assert_eq!(clicks.get(), 2, "a modified space activates nothing");

    hold(cx, window, "enter");
    assert_eq!(
        clicks.get(),
        3,
        "holding a key repeats it, but only one activation happens"
    );
}

#[gpui::test]
fn a_child_button_takes_the_keyboard_activation(cx: &mut TestAppContext) {
    let window = view(cx, |state| {
        state.actions = true;
        state.interactive = true;
    });
    let (card_clicks, footer) = window
        .read_with(cx, |view, _| {
            (view.clicks.clone(), view.footer_clicks.clone())
        })
        .unwrap();

    // Clicking the button hands it the keyboard, as a real pointer would.
    let footer_spot = action_quads(cx, window).pop().unwrap();
    click(cx, window, centre(footer_spot));
    assert_eq!(footer.get(), 1, "the click reaches the button");
    let footer_focus = window
        .read_with(cx, |view, _| view.action_focus.clone())
        .unwrap()
        .expect("the view gives its buttons handles");
    assert_eq!(
        focused(cx, window),
        Some(footer_focus[1].clone()),
        "the click hands the keyboard to the button"
    );

    press(cx, window, "space");
    assert_eq!(footer.get(), 2, "space activates the focused button");
    assert_eq!(
        card_clicks.get(),
        0,
        "the card is never activated from inside"
    );
}
