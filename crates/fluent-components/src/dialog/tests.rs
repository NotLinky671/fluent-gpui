//! Behaviour tests for `Dialog` and `AlertDialog`.
//!
//! The tests drive a real window because the behaviour under test is which
//! element receives the event: backdrop presses, focus paths and key contexts
//! are hit-test and dispatch results, not callback shapes. Two facts matter
//! for every focus assertion: a `FocusHandle` only joins the tab order when
//! `tab_stop(true)` is set, and stops painted on one frame are visible to
//! `focus_next` on the next, so each test settles with two draws first.

use super::*;
use crate::{Button, Menu, MenuDropdown, MenuItem};
use gpui::{
    AppContext, Context, FocusHandle, InputEvent as _, KeyBinding, KeyDownEvent, Keystroke,
    Modifiers, MouseButton, MouseDownEvent, PlatformInput, Render, Role, TestAppContext,
    WindowHandle, canvas, point, px, size,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// What the harness recorded, in order.
#[derive(Clone, Default)]
struct Log {
    /// `(open, reason)` pairs the dialog reported.
    changes: Rc<RefCell<Vec<(bool, DialogChangeReason)>>>,
    /// Ok/cancel decisions and close notifications, in order.
    decisions: Rc<RefCell<Vec<&'static str>>>,
    /// Measured bounds of the card body, for aiming presses inside it.
    card: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// Measured bounds of the header, to tell a surface scroll from a content
    /// scroll.
    header: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    /// Presses that reached the page element behind the dialog.
    behind_clicks: Rc<Cell<u32>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dialog,
    Alert,
}

#[derive(Clone)]
struct Handles {
    behind: FocusHandle,
    inside_a: FocusHandle,
    inside_b: FocusHandle,
}

struct DialogView {
    kind: Kind,
    /// `Some` = controlled with this value; `None` = uncontrolled.
    open: Option<bool>,
    default_open: bool,
    /// Renders `Dialog::non_modal` instead of the modal host.
    non_modal: bool,
    /// `Some` forces the header close button on or off; `None` uses the default.
    close_button: Option<bool>,
    /// Handle that receives focus on open instead of the card host.
    initial_focus: Option<FocusHandle>,
    /// Content rows in the scrollable body; `0` renders the measuring canvas.
    body_rows: u32,
    /// Whether the dialog gets a footer at all.
    footer: bool,
    /// Replaces the title text with a measuring canvas for the header.
    header_marker: bool,
    /// When `Some`, `on_ok`/`on_cancel` answer with its contents.
    decision: Option<Rc<Cell<bool>>>,
    log: Log,
    handles: Handles,
}

impl DialogView {
    fn empty(kind: Kind, log: Log, handles: Handles) -> Self {
        Self {
            kind,
            open: None,
            default_open: false,
            non_modal: false,
            close_button: None,
            initial_focus: None,
            body_rows: 0,
            footer: true,
            header_marker: false,
            decision: None,
            log,
            handles,
        }
    }
}

impl Render for DialogView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.clone();
        let changes = log.changes.clone();
        let decisions = log.decisions.clone();
        let card = log.card.clone();
        let header_bounds = log.header.clone();
        let behind_clicks = log.behind_clicks.clone();
        let decision = self.decision.clone();

        let footer = vec![
            div()
                .id("dialog-inside-a")
                .track_focus(&self.handles.inside_a)
                .w(px(80.))
                .h(px(24.))
                .into_any_element(),
            div()
                .id("dialog-inside-b")
                .track_focus(&self.handles.inside_b)
                .w(px(80.))
                .h(px(24.))
                .into_any_element(),
        ];

        let body = if self.body_rows == 0 {
            canvas(move |bounds, _, _| card.set(Some(bounds)), |_, (), _, _| {})
                .w(px(200.))
                .h(px(48.))
                .into_any_element()
        } else {
            // A marker at the top of the rows so scrolling can be observed
            // through the same cell the plain body reports.
            div()
                .flex()
                .flex_col()
                .child(
                    canvas(move |bounds, _, _| card.set(Some(bounds)), |_, (), _, _| {})
                        .w(px(1.))
                        .h(px(1.)),
                )
                .children((0..self.body_rows).map(|row| {
                    div()
                        .h(px(32.))
                        .w(px(240.))
                        .child(format!("row {row}"))
                        .into_any_element()
                }))
                .into_any_element()
        };

        macro_rules! wire {
            ($d:expr) => {{
                let mut d = $d
                    .title("Title")
                    .on_open_change(move |open, reason, _, _| {
                        changes.borrow_mut().push((open, reason));
                    })
                    .on_ok({
                        let decisions = decisions.clone();
                        let decision = decision.clone();
                        move |_, _, _| {
                            decisions.borrow_mut().push("ok");
                            decision.as_ref().map(|v| v.get()).unwrap_or(true)
                        }
                    })
                    .on_cancel({
                        let decisions = decisions.clone();
                        let decision = decision.clone();
                        move |_, _, _| {
                            decisions.borrow_mut().push("cancel");
                            decision.as_ref().map(|v| v.get()).unwrap_or(true)
                        }
                    })
                    .on_close({
                        let decisions = decisions.clone();
                        move |_, _, _| decisions.borrow_mut().push("close")
                    })
                    .when(self.footer, |d| d.footer(footer))
                    .when(self.header_marker, |d| {
                        let header_bounds = header_bounds.clone();
                        d.title_element(
                            canvas(
                                move |bounds, _, _| header_bounds.set(Some(bounds)),
                                |_, (), _, _| {},
                            )
                            .w(px(120.))
                            .h(px(24.)),
                        )
                    });
                d = match self.open {
                    Some(open) => d.open(open),
                    None => d.default_open(self.default_open),
                };
                d.child(body).into_element().into_any_element()
            }};
        }

        let dialog_el = match self.kind {
            Kind::Dialog => {
                let mut d = Dialog::new("test-dialog");
                if self.non_modal {
                    d = d.non_modal();
                }
                if let Some(show) = self.close_button {
                    d = d.close_button(show);
                }
                if let Some(focus) = self.initial_focus.clone() {
                    d = d.initial_focus(focus);
                }
                wire!(d)
            }
            Kind::Alert => wire!(AlertDialog::new("test-alert")),
        };

        crate::root::FluentRoot::new()
            .child(
                div()
                    .id("behind")
                    .track_focus(&self.handles.behind)
                    .role(Role::Group)
                    .aria_label("Page")
                    .w(px(120.))
                    .h(px(28.))
                    .on_mouse_down(MouseButton::Left, move |_, _, _| {
                        behind_clicks.set(behind_clicks.get() + 1);
                    })
                    .child("behind"),
            )
            .child(dialog_el)
    }
}

fn open_view(
    cx: &mut TestAppContext,
    kind: Kind,
    open: Option<bool>,
    default_open: bool,
) -> (WindowHandle<DialogView>, Log, Handles) {
    open_variant_view(cx, move |view| {
        view.kind = kind;
        view.open = open;
        view.default_open = default_open;
    })
}

/// Opens a window whose [`DialogView`] is then adjusted by `configure`, once
/// the focus handles exist.
fn open_variant_view(
    cx: &mut TestAppContext,
    configure: impl FnOnce(&mut DialogView) + 'static,
) -> (WindowHandle<DialogView>, Log, Handles) {
    open_variant_view_in(cx, size(px(800.), px(600.)), configure)
}

/// Same as [`open_variant_view`], in a window of the given size.
fn open_variant_view_in(
    cx: &mut TestAppContext,
    window_size: gpui::Size<gpui::Pixels>,
    configure: impl FnOnce(&mut DialogView) + 'static,
) -> (WindowHandle<DialogView>, Log, Handles) {
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([
            KeyBinding::new("tab", crate::FocusNext, Some(crate::ROOT_KEY_CONTEXT)),
            KeyBinding::new("shift-tab", crate::FocusPrev, Some(crate::ROOT_KEY_CONTEXT)),
        ]);
    });
    let log = Log::default();
    let slot: Rc<RefCell<Option<Handles>>> = Default::default();
    let for_view = slot.clone();
    let view_log = log.clone();
    let window = cx.open_window(window_size, move |_, cx| {
        let handles = Handles {
            behind: cx.focus_handle().tab_stop(true),
            inside_a: cx.focus_handle().tab_stop(true),
            inside_b: cx.focus_handle().tab_stop(true),
        };
        for_view.replace(Some(handles.clone()));
        let mut view = DialogView::empty(Kind::Dialog, view_log, handles);
        configure(&mut view);
        view
    });
    cx.run_until_parked();
    let handles = slot.borrow().clone().expect("view built");
    (window, log, handles)
}

/// Draw twice so painted tab stops become visible to `focus_next`.
fn settle<V: 'static>(cx: &mut TestAppContext, window: WindowHandle<V>) {
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn focused<V: 'static>(cx: &mut TestAppContext, window: WindowHandle<V>) -> Option<FocusHandle> {
    let mut out = None;
    cx.update_window(window.into(), |_, window, cx| out = window.focused(cx))
        .unwrap();
    out
}

fn press_key<V: 'static>(cx: &mut TestAppContext, window: WindowHandle<V>, key: &'static str) {
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: Keystroke::parse(key).unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn click_at(
    cx: &mut TestAppContext,
    window: WindowHandle<DialogView>,
    position: gpui::Point<gpui::Pixels>,
) {
    cx.update_window(window.into(), |_, window, cx| {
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
}

#[gpui::test]
fn opening_moves_focus_into_the_card(cx: &mut TestAppContext) {
    let (window, _log, h) = open_view(cx, Kind::Dialog, Some(false), false);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.behind.focus(window, cx))
        .unwrap();
    settle(cx, window);

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>().unwrap().update(cx, |v, cx| {
            v.open = Some(true);
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);

    let focus = focused(cx, window).expect("something holds focus");
    assert_ne!(focus, h.behind, "focus must leave the page behind");
    assert_ne!(
        focus, h.inside_a,
        "focus lands on the card host, not a footer stop"
    );
}

#[gpui::test]
fn tab_stays_inside_the_dialog(cx: &mut TestAppContext) {
    let (window, _log, h) = open_view(cx, Kind::Dialog, None, true);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.inside_a.focus(window, cx))
        .unwrap();
    settle(cx, window);

    for _ in 0..4 {
        press_key(cx, window, "tab");
        assert_ne!(
            focused(cx, window),
            Some(h.behind.clone()),
            "Tab escaped the dialog to the page behind"
        );
    }
    for _ in 0..4 {
        press_key(cx, window, "shift-tab");
        assert_ne!(
            focused(cx, window),
            Some(h.behind.clone()),
            "Shift+Tab escaped the dialog to the page behind"
        );
    }
}

#[gpui::test]
fn closing_returns_focus_to_where_it_was(cx: &mut TestAppContext) {
    let (window, _log, h) = open_view(cx, Kind::Dialog, Some(false), false);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.behind.focus(window, cx))
        .unwrap();
    settle(cx, window);

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>().unwrap().update(cx, |v, cx| {
            v.open = Some(true);
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);
    assert_ne!(
        focused(cx, window),
        Some(h.behind.clone()),
        "opening must move focus into the dialog"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>().unwrap().update(cx, |v, cx| {
            v.open = Some(false);
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);
    assert_eq!(
        focused(cx, window),
        Some(h.behind.clone()),
        "closing must hand focus back to the element that had it"
    );
}

#[gpui::test]
fn escape_requests_cancel(cx: &mut TestAppContext) {
    let (window, log, h) = open_view(cx, Kind::Dialog, None, true);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.inside_a.focus(window, cx))
        .unwrap();
    settle(cx, window);

    press_key(cx, window, "escape");
    assert_eq!(
        &*log.changes.borrow(),
        &[(false, DialogChangeReason::Cancel)],
        "Escape must request a Cancel close"
    );
    assert_eq!(
        &*log.decisions.borrow(),
        &["cancel", "close"],
        "cancel decides, then close is reported"
    );
}

#[gpui::test]
fn escape_does_nothing_for_alert_dialog(cx: &mut TestAppContext) {
    let (window, log, h) = open_view(cx, Kind::Alert, None, true);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.inside_a.focus(window, cx))
        .unwrap();
    settle(cx, window);

    press_key(cx, window, "escape");
    assert!(
        log.changes.borrow().is_empty(),
        "an alert dialog must not answer Escape"
    );
}

#[gpui::test]
fn backdrop_press_requests_cancel_for_dialog(cx: &mut TestAppContext) {
    let (window, log, _h) = open_view(cx, Kind::Dialog, None, true);
    settle(cx, window);
    // Top-left corner is scrim, away from the centred card.
    click_at(cx, window, point(px(10.), px(10.)));
    assert_eq!(
        &*log.changes.borrow(),
        &[(false, DialogChangeReason::BackdropPress)]
    );
    assert_eq!(&*log.decisions.borrow(), &["cancel", "close"]);
}

#[gpui::test]
fn backdrop_press_does_nothing_for_alert_dialog(cx: &mut TestAppContext) {
    let (window, log, _h) = open_view(cx, Kind::Alert, None, true);
    settle(cx, window);
    click_at(cx, window, point(px(10.), px(10.)));
    assert!(log.changes.borrow().is_empty());
    assert!(log.decisions.borrow().is_empty());
}

#[gpui::test]
fn pressing_inside_the_card_does_not_close(cx: &mut TestAppContext) {
    let (window, log, _h) = open_view(cx, Kind::Dialog, None, true);
    settle(cx, window);
    let card = log.card.get().expect("card measured");
    click_at(
        cx,
        window,
        point(
            card.origin.x + card.size.width / 2.,
            card.origin.y + card.size.height / 2.,
        ),
    );
    assert!(
        log.changes.borrow().is_empty(),
        "a press inside the card must stay inside"
    );
}

#[gpui::test]
fn a_vetoed_confirm_keeps_the_dialog_open(cx: &mut TestAppContext) {
    let (window, log, _h) = open_view(cx, Kind::Dialog, None, true);
    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>()
            .unwrap()
            .update(cx, |v, _| v.decision = Some(Rc::new(Cell::new(false))));
    })
    .unwrap();
    settle(cx, window);

    press_key(cx, window, "enter");
    assert_eq!(
        &*log.decisions.borrow(),
        &["ok"],
        "ok ran and vetoed the close"
    );
    assert!(
        log.changes.borrow().is_empty(),
        "a vetoed confirm must not close the dialog"
    );
}

#[gpui::test]
fn enter_confirms_and_reports_confirm(cx: &mut TestAppContext) {
    let (window, log, h) = open_view(cx, Kind::Dialog, None, true);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.inside_a.focus(window, cx))
        .unwrap();
    settle(cx, window);

    press_key(cx, window, "enter");
    assert_eq!(
        &*log.changes.borrow(),
        &[(false, DialogChangeReason::Confirm)],
        "Enter must request a Confirm close"
    );
    assert_eq!(&*log.decisions.borrow(), &["ok", "close"]);
}

#[gpui::test]
fn controlled_caller_that_ignores_the_request_stays_open(cx: &mut TestAppContext) {
    let (window, log, h) = open_view(cx, Kind::Dialog, Some(true), false);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.inside_a.focus(window, cx))
        .unwrap();
    settle(cx, window);

    press_key(cx, window, "escape");
    assert_eq!(
        &*log.changes.borrow(),
        &[(false, DialogChangeReason::Cancel)],
        "the request is reported"
    );
    // No caller re-render happened: the card must still paint its body.
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    assert!(
        log.card.get().is_some(),
        "a controlled dialog stays open until the caller agrees"
    );
}

#[gpui::test]
fn uncontrolled_close_survives_a_redraw(cx: &mut TestAppContext) {
    let (window, log, h) = open_view(cx, Kind::Dialog, None, true);
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| h.inside_a.focus(window, cx))
        .unwrap();
    settle(cx, window);

    press_key(cx, window, "escape");
    assert_eq!(log.changes.borrow().len(), 1);
    // Force redraws; the uncontrolled store must keep the dialog closed.
    settle(cx, window);
    assert_eq!(
        log.changes.borrow().len(),
        1,
        "a redraw must not reopen the closed uncontrolled dialog"
    );
}

#[gpui::test]
fn dialog_role_is_not_observable_at_the_element_edge(cx: &mut TestAppContext) {
    // The deferred host's `role` is applied to the inner div during layout,
    // not propagated to the outer element, so `a11y_role` on the composed
    // element returns `None` in this snapshot. Recorded here so a future bump
    // that starts forwarding it turns this into a real assertion.
    use gpui::Element as _;
    cx.update(|_cx| {
        let el = Dialog::new("role-dialog").default_open(true).into_element();
        assert_eq!(el.a11y_role(), None);
        let el = AlertDialog::new("role-alert")
            .default_open(true)
            .into_element();
        assert_eq!(el.a11y_role(), None);
    });
}

/// Per-frame evidence for the footer-flicker report using the real `Button`:
/// with the pointer resting on Cancel and a continuously-animating sibling,
/// the focused handle and every painted quad must be identical on
/// consecutive draws — a footer button that flickers between its focused and
/// unfocused look would change one or the other every frame.
#[gpui::test]
fn an_open_dialogs_footer_buttons_hold_state_across_repaints(cx: &mut TestAppContext) {
    use crate::{Button, ButtonAppearance};

    struct FlickerView;
    impl Render for FlickerView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new()
                .child(crate::ProgressBar::new(0.).indeterminate().w(px(200.)))
                .child(
                    Dialog::new("flicker-dialog")
                        .title("Edit details")
                        .open(true)
                        .child("Dialogs dim the page, take focus and return it on close.")
                        .footer_child(
                            Button::new("flicker-cancel")
                                .appearance(ButtonAppearance::Secondary)
                                .child("Cancel"),
                        )
                        .footer_child(
                            Button::new("flicker-save")
                                .appearance(ButtonAppearance::Primary)
                                .child("Save"),
                        ),
                )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| FlickerView);
    cx.run_until_parked();
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    // Rest the pointer on the footer row: the card is centred in the 800x600
    // window and the footer hugs its bottom-right, so the sweep finds the
    // hover edge of the first button it touches.
    for pos in [(560., 340.), (620., 340.), (560., 355.), (620., 355.)] {
        cx.update_window(window.into(), |_, window, cx| {
            window.dispatch_event(
                gpui::MouseMoveEvent {
                    position: point(px(pos.0), px(pos.1)),
                    pressed_button: None,
                    modifiers: Modifiers::default(),
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        cx.run_until_parked();
    }
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    let mut frames = Vec::new();
    for _ in 0..8 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let focus = window.focused(cx).map(|h| format!("{h:?}"));
            // The ProgressBar keeps animating (its segment grows), so only
            // quads inside the centred card are compared — the footer
            // buttons' background, border and focus-ring shadows all live
            // there, below the window's upper half (logical px * 2 DPR).
            let quads: Vec<_> = window
                .painted_quads()
                .into_iter()
                .filter(|q| q.bounds.origin.y.0 > 220.)
                .map(|q| {
                    (
                        q.background.as_solid().unwrap_or_default(),
                        q.border_color,
                        q.bounds.origin.x.0,
                        q.bounds.origin.y.0,
                        q.bounds.size.width.0,
                        q.bounds.size.height.0,
                    )
                })
                .collect();
            frames.push((focus, quads));
        })
        .unwrap();
        cx.run_until_parked();
    }
    for (ix, f) in frames.iter().enumerate() {
        eprintln!("frame {ix}: focus={:?} quads={:?}", f.0, f.1);
    }
    let first = &frames[0];
    for (ix, f) in frames.iter().enumerate() {
        assert_eq!(
            f, first,
            "frame {ix} diverged: the footer buttons' state must hold across repaints"
        );
    }
}

/// The footer-flicker mechanism, pinned down on a real window: `on_hover`'s
/// bootstrap reads `is_hovered` against the *previous* frame's
/// `mouse_hit_test`, so a hitbox regenerated by a `deferred` repaint reports
/// a spurious `false` for a frame even with a stationary pointer — and the
/// animated background fades out and back in. The `Button` keeps `on_hover`
/// as the occlusion-aware edge source but latches `true`: a `false` edge is
/// only honoured when the live pointer is outside the painted bounds. This
/// test parks the pointer dead-centre on a real `Button` and asserts the
/// hover colour persists across repaints. The deterministic harness cannot
/// churn `HitboxId`s the way the real compositor does, so the failing case
/// lives in the recorded real-window trace; this test locks the contract.
#[gpui::test]
fn a_parked_pointer_keeps_a_buttons_hover_colour(cx: &mut TestAppContext) {
    use crate::{Button, ButtonAppearance};

    struct View;
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new().child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_full()
                    .child(
                        Button::new("hover-target")
                            .appearance(ButtonAppearance::Subtle)
                            .child("Hover me"),
                    ),
            )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(400.), px(300.)), |_, _| View);
    cx.run_until_parked();
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    let centre = point(px(200.), px(150.));
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::MouseMoveEvent {
                position: centre,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    for _ in 0..3 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    let mut solid_frames = 0;
    for _ in 0..6 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let scaled = centre.scale(2.);
            let hovered_fill = window
                .painted_quads()
                .into_iter()
                .find(|q| q.bounds.contains(&scaled))
                .and_then(|q| q.background.as_solid())
                .map(|c| c.a > 0.);
            if hovered_fill == Some(true) {
                solid_frames += 1;
            }
        })
        .unwrap();
        cx.run_until_parked();
    }
    assert_eq!(
        solid_frames, 6,
        "a parked pointer must keep the button's hover background painted every frame"
    );
}

/// The recorded hover state is only cleared when the pointer genuinely
/// leaves the button's bounds; a keyboard event (Tab/key) does not move the
/// pointer, so a parked pointer must keep the hover surface. This pins the
/// modality decision: a focused-and-pointed button keeps its hover look.
#[gpui::test]
fn a_keyboard_event_does_not_clear_a_parked_hover(cx: &mut TestAppContext) {
    use crate::{Button, ButtonAppearance};

    struct View;
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new().child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_full()
                    .child(
                        Button::new("kbd-hover")
                            .appearance(ButtonAppearance::Subtle)
                            .child("Hover me"),
                    ),
            )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(400.), px(300.)), |_, _| View);
    cx.run_until_parked();
    let centre = point(px(200.), px(150.));
    let scaled = centre.scale(2.);
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::MouseMoveEvent {
                position: centre,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    for _ in 0..3 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    // Press a key — the window flips to keyboard modality but the pointer
    // has not moved off the button.
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::KeyDownEvent {
                keystroke: Keystroke::parse("tab").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }

    // The hover fill must still be painted: keyboard modality must not blink
    // the hover surface off a button the pointer still rests on.
    let still_hovered = cx
        .update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window
                .painted_quads()
                .into_iter()
                .find(|q| q.bounds.contains(&scaled))
                .and_then(|q| q.background.as_solid())
                .map(|c| c.a > 0.)
        })
        .unwrap();
    assert_eq!(
        still_hovered,
        Some(true),
        "a key event must not clear the hover surface of a parked pointer"
    );
}

/// Occlusion caveat: the hover guard validates a `false` `on_hover` edge
/// against the button's geometric bounds + live pointer position only — it
/// cannot tell that a modal scrim is covering the button. The covered
/// button's `hovered` may therefore stay true while gpui's `is_hovered` is
/// false. That divergence is invisible because the scrim repaints on top:
/// this test pins that the modal layer paints a fullscreen quad over the
/// button's area, so the stale hover surface is always hidden behind it.
#[gpui::test]
fn a_modal_dialog_paints_its_scrim_over_a_button(cx: &mut TestAppContext) {
    use crate::{Button, ButtonAppearance};

    struct View;
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size_full()
                        .child(
                            Button::new("covered-target")
                                .appearance(ButtonAppearance::Subtle)
                                .child("Cover me"),
                        ),
                )
                .child(
                    Dialog::new("covering-dialog")
                        .title("On top")
                        .open(true)
                        .child("A modal over the button"),
                )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(400.), px(300.)), |_, _| View);
    cx.run_until_parked();
    for _ in 0..3 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    let centre = point(px(200.), px(150.));
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::MouseMoveEvent {
                position: centre,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    for _ in 0..3 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    // The scrim paints a fullscreen quad over the button's point.
    let scaled = centre.scale(2.);
    let covered = cx
        .update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window
                .painted_quads()
                .into_iter()
                .any(|q| q.bounds.contains(&scaled) && q.bounds.size.width > 600.0.into())
        })
        .unwrap();
    assert!(
        covered,
        "the modal scrim must paint a fullscreen quad over the button"
    );
}

/// A dialog is an overlay: opening it must not change the flow layout around
/// it. The base host renders `deferred(anchored(...))` while open and an empty
/// `div()` while closed, so the wrapper has to keep the same zero-height
/// in-flow slot in both states or the content below jumps by the flex gap.
#[gpui::test]
fn opening_does_not_shift_the_content_below(cx: &mut TestAppContext) {
    struct ShiftView {
        open: bool,
        marker: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    }
    impl Render for ShiftView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let marker = self.marker.clone();
            crate::root::FluentRoot::new().child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .p(px(16.))
                    .child(div().h(px(32.)).child("Open"))
                    .child(
                        Dialog::new("shift-dialog")
                            .open(self.open)
                            .title("Title")
                            .child("Body"),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| marker.set(Some(bounds)),
                            |_, (), _, _| {},
                        )
                        .w(px(80.))
                        .h(px(24.)),
                    ),
            )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let marker: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>> = Default::default();
    let view_marker = marker.clone();
    let window = cx.open_window(size(px(400.), px(300.)), move |_, _| ShiftView {
        open: false,
        marker: view_marker,
    });
    cx.run_until_parked();

    let draw = |cx: &mut TestAppContext| {
        for _ in 0..2 {
            cx.update_window(window.into(), |view, window, cx| {
                view.downcast::<ShiftView>()
                    .unwrap()
                    .read(cx)
                    .marker
                    .set(None);
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .unwrap();
            cx.run_until_parked();
        }
        marker.get().expect("marker measured")
    };

    let closed = draw(cx);
    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<ShiftView>()
            .unwrap()
            .update(cx, |view, cx| {
                view.open = true;
                cx.notify();
            });
    })
    .unwrap();
    let open = draw(cx);
    assert_eq!(
        open.origin.y, closed.origin.y,
        "opening the dialog must not move the content below it: {closed:?} then {open:?}"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<ShiftView>()
            .unwrap()
            .update(cx, |view, cx| {
                view.open = false;
                cx.notify();
            });
    })
    .unwrap();
    let closed_again = draw(cx);
    assert_eq!(
        closed_again.origin.y, closed.origin.y,
        "closing the dialog must not move the content below it either"
    );
}

/// The same promise while the page is scrolled to its bottom, which is where
/// the gallery's dialog section sits: the absolute host must not change the
/// scrollable content or clamp the offset when it appears.
#[gpui::test]
fn opening_does_not_shift_a_scrolled_page(cx: &mut TestAppContext) {
    struct ScrollView {
        open: bool,
        scroll: gpui::ScrollHandle,
        marker: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    }
    impl Render for ScrollView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let marker = self.marker.clone();
            crate::root::FluentRoot::new().child(
                div()
                    .id("dialog-scroll")
                    .w(px(300.))
                    .h(px(160.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .p(px(16.))
                            .child(div().h(px(120.)).child("spacer"))
                            .child(
                                Dialog::new("scroll-dialog")
                                    .open(self.open)
                                    .title("Title")
                                    .child("Body"),
                            )
                            .child(div().h(px(120.)).child("after"))
                            .child(
                                canvas(
                                    move |bounds, _, _| marker.set(Some(bounds)),
                                    |_, (), _, _| {},
                                )
                                .w(px(80.))
                                .h(px(24.)),
                            ),
                    ),
            )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let scroll = gpui::ScrollHandle::new();
    let marker: Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>> = Default::default();
    let view_scroll = scroll.clone();
    let view_marker = marker.clone();
    let window = cx.open_window(size(px(400.), px(300.)), move |_, _| ScrollView {
        open: false,
        scroll: view_scroll,
        marker: view_marker,
    });
    cx.run_until_parked();

    let draw = |cx: &mut TestAppContext| {
        for _ in 0..2 {
            cx.update_window(window.into(), |view, window, cx| {
                view.downcast::<ScrollView>()
                    .unwrap()
                    .read(cx)
                    .marker
                    .set(None);
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .unwrap();
            cx.run_until_parked();
        }
        marker.get().expect("marker measured")
    };

    draw(cx);
    scroll.set_offset(point(px(0.), px(-9999.)));
    let bottom = draw(cx);
    assert!(
        bottom.origin.y < px(160.),
        "the marker must be visible after scrolling to the bottom: {bottom:?}"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<ScrollView>()
            .unwrap()
            .update(cx, |view, cx| {
                view.open = true;
                cx.notify();
            });
    })
    .unwrap();
    let open = draw(cx);
    assert_eq!(
        open.origin.y, bottom.origin.y,
        "opening the dialog must not shift a page scrolled to the bottom: {bottom:?} then {open:?}"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<ScrollView>()
            .unwrap()
            .update(cx, |view, cx| {
                view.open = false;
                cx.notify();
            });
    })
    .unwrap();
    let closed = draw(cx);
    assert_eq!(
        closed.origin.y, bottom.origin.y,
        "closing must not shift a page scrolled to the bottom either"
    );
}

// ---------------------------------------------------------------------------
// Accessibility tree: modal host name, background isolation, close restore.
// ---------------------------------------------------------------------------

struct AxProbe {
    open: bool,
}

impl Render for AxProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("ax-background")
                    .role(Role::Group)
                    .aria_label("Background"),
            )
            // A Dialog role without `aria_modal` must not hide the page.
            .child(
                div()
                    .id("ax-nonmodal")
                    .role(Role::Dialog)
                    .aria_label("Non-modal panel"),
            )
            .child(
                Dialog::new("ax-dialog")
                    .title("Edit details")
                    .open(self.open)
                    .child("Dialog body"),
            )
    }
}

struct NestedModalProbe;

impl Render for NestedModalProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("nested-background")
                    .role(Role::Group)
                    .aria_label("Background"),
            )
            .child(
                div()
                    .id("covered-modal")
                    .role(Role::Dialog)
                    .aria_label("Covered modal")
                    .aria_modal(true),
            )
            .child(
                div()
                    .id("top-modal")
                    .role(Role::Dialog)
                    .aria_label("Top modal")
                    .aria_modal(true),
            )
    }
}

fn open_ax_view<V: Render + 'static>(
    cx: &mut TestAppContext,
    build: impl FnOnce() -> V + 'static,
) -> WindowHandle<V> {
    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(700.), px(500.)), move |_, _| build());
    cx.run_until_parked();
    cx.enable_accessibility();
    window
}

fn open_ax_probe(cx: &mut TestAppContext, open: bool) -> WindowHandle<AxProbe> {
    open_ax_view(cx, move || AxProbe { open })
}

fn draw_and_read_tree<V: Render>(
    cx: &mut TestAppContext,
    window: WindowHandle<V>,
) -> serde_json::Value {
    // Deferred modal content is published on the frame after activation.
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    let json = cx
        .update_window(window.into(), |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("the activated window must publish an accessibility tree");
    serde_json::from_str(&json).expect("the debug tree is valid JSON")
}

fn has_label(tree: &serde_json::Value, label: &str) -> bool {
    tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .any(|node| node["aria"]["label"].as_str() == Some(label))
}

fn labelled_node<'a>(tree: &'a serde_json::Value, label: &str) -> &'a serde_json::Value {
    tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .find(|node| node["aria"]["label"].as_str() == Some(label))
        .unwrap_or_else(|| panic!("no node labelled {label:?} in tree: {tree}"))
}

#[gpui::test]
fn open_dialog_names_the_modal_and_hides_background_until_it_closes(cx: &mut TestAppContext) {
    let window = open_ax_probe(cx, true);
    let tree = draw_and_read_tree(cx, window);

    let modal = labelled_node(&tree, "Edit details");
    assert_eq!(
        modal["aria"]["role"].as_str(),
        Some("Dialog"),
        "the host keeps the Dialog role: {tree}"
    );
    assert_eq!(
        modal["aria"]["modal"].as_bool(),
        Some(true),
        "the host must be published as modal: {tree}"
    );
    assert!(
        !has_label(&tree, "Background"),
        "an open modal must remove background content from the tree: {tree}"
    );
    assert!(
        !has_label(&tree, "Non-modal panel"),
        "background siblings are hidden too, even when they carry a Dialog role: {tree}"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<AxProbe>().unwrap().update(cx, |view, cx| {
            view.open = false;
            cx.notify();
        });
    })
    .unwrap();
    let restored = draw_and_read_tree(cx, window);
    assert!(
        has_label(&restored, "Background"),
        "closing must restore the background tree: {restored}"
    );
    assert!(
        has_label(&restored, "Non-modal panel"),
        "a Dialog role without aria_modal must not stay isolated: {restored}"
    );
    assert!(
        !has_label(&restored, "Edit details"),
        "the closed dialog must not publish a modal node: {restored}"
    );
}

#[gpui::test]
fn nested_modals_expose_only_the_topmost_subtree(cx: &mut TestAppContext) {
    let window = open_ax_view(cx, || NestedModalProbe);
    let tree = draw_and_read_tree(cx, window);

    assert!(
        has_label(&tree, "Top modal"),
        "the topmost modal must stay in the tree: {tree}"
    );
    assert_eq!(
        labelled_node(&tree, "Top modal")["aria"]["modal"].as_bool(),
        Some(true)
    );
    assert!(
        !has_label(&tree, "Covered modal"),
        "the covered modal must not be exposed: {tree}"
    );
    assert!(
        !has_label(&tree, "Background"),
        "nested modals still hide the page: {tree}"
    );
}

struct NestedDialogProbe {
    first_open: bool,
    second_open: bool,
}

impl Render for NestedDialogProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("nested-dialog-background")
                    .role(Role::Group)
                    .aria_label("Background"),
            )
            .child(
                Dialog::new("nested-first")
                    .title("First dialog")
                    .open(self.first_open)
                    .child("First body"),
            )
            .child(
                Dialog::new("nested-second")
                    .title("Second dialog")
                    .open(self.second_open)
                    .child("Second body"),
            )
    }
}

#[gpui::test]
fn real_nested_dialogs_expose_the_later_opened_one_and_restore_in_order(cx: &mut TestAppContext) {
    let window = open_ax_view(cx, || NestedDialogProbe {
        first_open: true,
        second_open: true,
    });
    let tree = draw_and_read_tree(cx, window);

    assert!(
        has_label(&tree, "Second dialog"),
        "the later-opened dialog must be the exposed modal: {tree}"
    );
    assert_eq!(
        labelled_node(&tree, "Second dialog")["aria"]["modal"].as_bool(),
        Some(true)
    );
    assert!(
        !has_label(&tree, "First dialog"),
        "the covered dialog must be absent: {tree}"
    );
    assert!(
        !has_label(&tree, "Background"),
        "background stays hidden while either modal is open: {tree}"
    );

    // Close the top dialog: the underlying one becomes the exposed modal.
    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<NestedDialogProbe>()
            .unwrap()
            .update(cx, |view, cx| {
                view.second_open = false;
                cx.notify();
            });
    })
    .unwrap();
    let under = draw_and_read_tree(cx, window);
    assert!(
        has_label(&under, "First dialog"),
        "closing the top dialog must restore the one underneath: {under}"
    );
    assert!(
        !has_label(&under, "Second dialog"),
        "the closed top dialog must be absent: {under}"
    );
    assert!(
        !has_label(&under, "Background"),
        "the background remains hidden while the lower modal is open: {under}"
    );

    // Close the last dialog: the page returns.
    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<NestedDialogProbe>()
            .unwrap()
            .update(cx, |view, cx| {
                view.first_open = false;
                cx.notify();
            });
    })
    .unwrap();
    let restored = draw_and_read_tree(cx, window);
    assert!(
        has_label(&restored, "Background"),
        "closing the last dialog must restore the background: {restored}"
    );
    assert!(
        !has_label(&restored, "First dialog") && !has_label(&restored, "Second dialog"),
        "no dialog node may remain after both close: {restored}"
    );
}

// ---------------------------------------------------------------------------
// Modal overlays and hidden subtrees.
// ---------------------------------------------------------------------------

struct DialogWithMenuProbe {
    dialog_open: bool,
}

impl Render for DialogWithMenuProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                MenuDropdown::new(
                    "background-menu-dropdown",
                    Button::new("background-menu-trigger")
                        .accessibility_label("Background actions")
                        .child("Background actions"),
                    Menu::new("background-menu-panel")
                        .accessibility_label("Background menu")
                        .item(MenuItem::new("background-item", "Background item")),
                )
                .default_open(true),
            )
            .child(
                Dialog::new("menu-dialog")
                    .title("Actions")
                    .open(self.dialog_open)
                    .child(
                        MenuDropdown::new(
                            "dialog-menu",
                            Button::new("dialog-menu-trigger")
                                .accessibility_label("Actions")
                                .child("Actions"),
                            Menu::new("dialog-menu-panel")
                                .accessibility_label("Dialog menu")
                                .item(MenuItem::new("dialog-rename", "Rename"))
                                .item(MenuItem::new("dialog-delete", "Delete")),
                        )
                        .default_open(true),
                    ),
            )
    }
}

fn parent_map(tree: &serde_json::Value) -> std::collections::HashMap<String, String> {
    let mut parents = std::collections::HashMap::new();
    for (key, node) in tree["nodes"].as_object().expect("nodes object") {
        if let Some(children) = node["children"].as_array() {
            for child in children {
                if let Some(child) = child.as_str() {
                    parents.insert(child.to_string(), key.clone());
                }
            }
        }
    }
    parents
}

fn ancestors(tree: &serde_json::Value, key: &str) -> Vec<String> {
    let parents = parent_map(tree);
    let mut out = Vec::new();
    let mut current = key.to_string();
    while let Some(parent) = parents.get(&current) {
        out.push(parent.clone());
        current = parent.clone();
    }
    out
}

fn menu_keys(tree: &serde_json::Value) -> Vec<String> {
    tree["nodes"]
        .as_object()
        .expect("nodes object")
        .iter()
        .filter(|(_, node)| node["aria"]["role"].as_str() == Some("Menu"))
        .map(|(key, _)| key.clone())
        .collect()
}

#[gpui::test]
fn a_menu_opened_inside_a_modal_is_reparented_under_it(cx: &mut TestAppContext) {
    let window = open_ax_view(cx, || DialogWithMenuProbe { dialog_open: true });
    let tree = draw_and_read_tree(cx, window);

    assert!(
        has_label(&tree, "Actions"),
        "the dialog must remain named: {tree}"
    );
    assert!(
        !has_label(&tree, "Background"),
        "the page stays hidden while the dialog is open: {tree}"
    );
    let menus = menu_keys(&tree);
    assert_eq!(
        menus.len(),
        1,
        "only the menu opened from inside the modal may remain: {tree}"
    );
    let menu_key = &menus[0];
    assert!(
        tree["nodes"][menu_key]["element_id"]
            .as_str()
            .is_some_and(|id| id.contains("dialog-menu-panel")),
        "the retained menu must be the modal-owned popup: {tree}"
    );
    let dialog_key = tree["nodes"]
        .as_object()
        .expect("nodes object")
        .iter()
        .find(|(_, node)| {
            node["aria"]["role"].as_str() == Some("Dialog")
                && node["aria"]["label"].as_str() == Some("Actions")
        })
        .map(|(key, _)| key.clone())
        .expect("dialog node");
    assert!(
        ancestors(&tree, menu_key).contains(&dialog_key),
        "the retained menu must be a descendant of the dialog, not a root sibling: {tree}"
    );
    assert!(
        !has_label(&tree, "Background menu"),
        "a background menu must disappear with the background: {tree}"
    );
    assert!(
        !has_label(&tree, "Background item"),
        "background menu rows must disappear too: {tree}"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogWithMenuProbe>()
            .unwrap()
            .update(cx, |view, cx| {
                view.dialog_open = false;
                cx.notify();
            });
    })
    .unwrap();
    let restored = draw_and_read_tree(cx, window);
    assert!(
        has_label(&restored, "Background menu"),
        "closing the dialog must restore the background menu: {restored}"
    );
    assert!(
        has_label(&restored, "Background actions"),
        "the background trigger must return: {restored}"
    );
    assert!(
        !has_label(&restored, "Dialog menu"),
        "the dialog menu must disappear with its dialog: {restored}"
    );
}

struct HiddenSubtreeProbe {
    hidden: bool,
}

impl Render for HiddenSubtreeProbe {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("hidden-background")
                    .role(Role::Group)
                    .aria_label("Background"),
            )
            .child(
                div().id("hidden-group").aria_hidden(self.hidden).child(
                    div()
                        .id("hidden-action")
                        .role(Role::Button)
                        .aria_label("Hidden action"),
                ),
            )
    }
}

#[gpui::test]
fn aria_hidden_removes_its_subtree_and_restores_it(cx: &mut TestAppContext) {
    let window = open_ax_view(cx, || HiddenSubtreeProbe { hidden: true });
    let tree = draw_and_read_tree(cx, window);
    assert!(
        has_label(&tree, "Background"),
        "the visible sibling stays: {tree}"
    );
    assert!(
        !has_label(&tree, "Hidden action"),
        "a hidden subtree must not be exposed: {tree}"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<HiddenSubtreeProbe>()
            .unwrap()
            .update(cx, |view, cx| {
                view.hidden = false;
                cx.notify();
            });
    })
    .unwrap();
    let restored = draw_and_read_tree(cx, window);
    assert!(
        has_label(&restored, "Hidden action"),
        "clearing aria_hidden must restore the subtree: {restored}"
    );
}

// ---------------------------------------------------------------------------
// Non-modal dialogs, the header close button, initial focus, scrolling.
// ---------------------------------------------------------------------------

/// A full click: `Button::on_click` waits for the release, so a press alone is
/// not enough to activate the header close button.
fn click_release_at(
    cx: &mut TestAppContext,
    window: WindowHandle<DialogView>,
    position: gpui::Point<gpui::Pixels>,
) {
    cx.update_window(window.into(), |_, window, cx| {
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
            PlatformInput::MouseUp(gpui::MouseUpEvent {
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
}

#[gpui::test]
fn non_modal_dialog_leaves_the_page_interactive(cx: &mut TestAppContext) {
    let (window, log, h) = open_variant_view(cx, |view| {
        view.non_modal = true;
        view.open = Some(true);
    });
    settle(cx, window);

    click_at(cx, window, point(px(10.), px(10.)));

    assert_eq!(
        log.behind_clicks.get(),
        1,
        "a non-modal dialog must not swallow presses on the page behind"
    );
    assert_eq!(
        focused(cx, window),
        Some(h.behind.clone()),
        "the page control under a non-modal card must also gain focus"
    );
    assert!(
        log.changes.borrow().is_empty(),
        "a press outside a non-modal dialog must not close it: {:?}",
        log.changes.borrow()
    );
    assert!(
        log.decisions.borrow().is_empty(),
        "no cancel or close may be reported: {:?}",
        log.decisions.borrow()
    );
}

#[gpui::test]
fn non_modal_dialog_does_not_trap_tab(cx: &mut TestAppContext) {
    let (window, _log, h) = open_variant_view(cx, |view| {
        view.non_modal = true;
        view.open = Some(true);
    });
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| {
        h.inside_b.focus(window, cx);
    })
    .unwrap();
    settle(cx, window);

    press_key(cx, window, "tab");
    assert_eq!(
        focused(cx, window),
        Some(h.behind.clone()),
        "Tab must leave a non-modal dialog, because the page stays usable"
    );
}

#[gpui::test]
fn non_modal_dialog_still_closes_on_escape(cx: &mut TestAppContext) {
    let (window, log, _handles) = open_variant_view(cx, |view| {
        view.non_modal = true;
        view.open = Some(true);
    });
    settle(cx, window);

    press_key(cx, window, "escape");

    assert_eq!(
        log.changes.borrow().as_slice(),
        &[(false, DialogChangeReason::Cancel)],
        "Escape closes a non-modal dialog, as the usage guidance says"
    );
    assert_eq!(
        log.decisions.borrow().as_slice(),
        &["cancel", "close"],
        "the close must run through on_cancel and then on_close"
    );
}

#[gpui::test]
fn the_header_close_button_follows_the_variant(cx: &mut TestAppContext) {
    let cases: [(&str, bool, Option<bool>, Kind, bool); 4] = [
        (
            "a modal dialog without the opt-in",
            false,
            None,
            Kind::Dialog,
            false,
        ),
        (
            "a modal dialog with the opt-in",
            false,
            Some(true),
            Kind::Dialog,
            true,
        ),
        ("a non-modal dialog", true, None, Kind::Dialog, true),
        ("an alert dialog", false, None, Kind::Alert, false),
    ];
    for (name, non_modal, close_button, kind, expected) in cases {
        let (window, _log, _handles) = open_variant_view(cx, move |view| {
            view.kind = kind;
            view.non_modal = non_modal;
            view.close_button = close_button;
            view.open = Some(true);
        });
        cx.enable_accessibility();
        let tree = draw_and_read_tree(cx, window);
        assert_eq!(
            has_label(&tree, "Close"),
            expected,
            "{name}: wrong close-button presence in {tree}"
        );
        if expected {
            assert_eq!(
                labelled_node(&tree, "Close")["aria"]["role"].as_str(),
                Some("Button"),
                "{name}: the close affordance must be a button: {tree}"
            );
        }
    }
}

#[gpui::test]
fn the_header_close_button_requests_cancel_when_pressed(cx: &mut TestAppContext) {
    let (window, log, _handles) = open_variant_view(cx, |view| {
        view.non_modal = true;
        view.open = Some(true);
    });
    settle(cx, window);

    // The header sits above the content row: the close button is one 32px
    // control tall, right-aligned inside the card's padding, so its centre is
    // 16px in from the content row's right edge and 24px above its top edge.
    let body = log.card.get().expect("the content row was measured");
    let target = point(body.origin.x + px(536.), body.origin.y - px(24.));
    click_release_at(cx, window, target);

    assert_eq!(
        log.changes.borrow().as_slice(),
        &[(false, DialogChangeReason::Cancel)],
        "the close button reports a Cancel close like Escape does"
    );
    assert_eq!(log.decisions.borrow().as_slice(), &["cancel", "close"]);
}

#[gpui::test]
fn enter_on_the_header_close_button_requests_cancel(cx: &mut TestAppContext) {
    let (window, log, _handles) = open_variant_view(cx, |view| {
        view.open = Some(true);
        view.close_button = Some(true);
    });
    settle(cx, window);
    // Opening focuses the card; the first Tab stop inside it is the close
    // button, which sits above the content row.
    press_key(cx, window, "tab");
    press_key(cx, window, "enter");

    assert_eq!(
        log.decisions.borrow().as_slice(),
        &["cancel", "close"],
        "Enter on the close button must take the Cancel path, not Confirm"
    );
    assert_eq!(
        log.changes.borrow().as_slice(),
        &[(false, DialogChangeReason::Cancel)]
    );
}

#[gpui::test]
fn a_non_modal_dialog_keeps_the_page_in_the_accessibility_tree(cx: &mut TestAppContext) {
    let (window, _log, _handles) = open_variant_view(cx, |view| {
        view.non_modal = true;
        view.open = Some(true);
    });
    cx.enable_accessibility();
    let tree = draw_and_read_tree(cx, window);

    assert!(
        has_label(&tree, "Page"),
        "a non-modal dialog must not hide the page: {tree}"
    );
    assert!(
        has_label(&tree, "Title"),
        "the dialog is still named: {tree}"
    );
    let dialog = labelled_node(&tree, "Title");
    assert_eq!(
        dialog["aria"]["role"].as_str(),
        Some("Dialog"),
        "the card keeps its dialog role: {tree}"
    );
}

#[gpui::test]
fn initial_focus_lands_on_the_named_handle_and_returns_it(cx: &mut TestAppContext) {
    let (window, _log, h) = open_variant_view(cx, |view| {
        let target = view.handles.inside_b.clone();
        view.initial_focus = Some(target);
        view.open = Some(false);
    });
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| {
        h.behind.focus(window, cx);
    })
    .unwrap();
    settle(cx, window);

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>().unwrap().update(cx, |v, cx| {
            v.open = Some(true);
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);
    assert_eq!(
        focused(cx, window),
        Some(h.inside_b.clone()),
        "the caller-named handle must receive focus instead of the card host"
    );

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>().unwrap().update(cx, |v, cx| {
            v.open = Some(false);
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);
    assert_eq!(
        focused(cx, window),
        Some(h.behind.clone()),
        "closing must still return focus even though focus sat on a foreign handle"
    );
}

/// One wheel notch at `position`, then a painted frame so the scroll has to be
/// applied by the content row rather than merely stored.
fn wheel_at(
    cx: &mut TestAppContext,
    window: WindowHandle<DialogView>,
    position: gpui::Point<gpui::Pixels>,
    lines: f32,
) {
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            gpui::ScrollEvent {
                position,
                delta: gpui::ScrollDelta::Lines(point(0., lines)),
                modifiers: Modifiers::default(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            }
            .to_platform_input(),
            cx,
        );
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui::test]
fn a_tall_body_scrolls_inside_the_card_and_keeps_its_offset(cx: &mut TestAppContext) {
    let (window, log, _handles) = open_variant_view(cx, |view| {
        view.open = Some(true);
        view.body_rows = 40;
    });
    settle(cx, window);

    // The canvas is the first row of the content, so its painted origin moves
    // with the scroll offset.
    let before = log.card.get().expect("the content row was measured");
    wheel_at(
        cx,
        window,
        point(before.origin.x + px(100.), before.origin.y + px(8.)),
        -3.,
    );
    let after = log.card.get().expect("the content row was measured again");
    let scrolled = before.origin.y - after.origin.y;
    assert!(
        scrolled > px(0.),
        "a wheel notch over the content must scroll it: {before:?} then {after:?}"
    );

    // `Dialog` is a `RenderOnce` wrapper: the offset must live in keyed state,
    // not in the element, or every repaint would snap the content back.
    settle(cx, window);
    let settled = log.card.get().expect("the content row was measured again");
    assert_eq!(
        settled.origin.y, after.origin.y,
        "the content offset must survive a repaint"
    );
}

#[gpui::test]
fn switching_to_non_modal_releases_the_focus_trap(cx: &mut TestAppContext) {
    let (window, _log, h) = open_variant_view(cx, |view| {
        view.open = Some(true);
    });
    settle(cx, window);

    // The card is modal, so Tab cycles inside it.
    cx.update_window(window.into(), |_, window, cx| {
        h.inside_b.focus(window, cx);
    })
    .unwrap();
    settle(cx, window);
    press_key(cx, window, "tab");
    assert_ne!(
        focused(cx, window),
        Some(h.behind.clone()),
        "a modal dialog must keep Tab inside the card"
    );

    // The same id switches variant without unmounting, so the trap registered
    // while it was modal has to be released, not merely left unrendered.
    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<DialogView>().unwrap().update(cx, |v, cx| {
            v.non_modal = true;
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);
    cx.update_window(window.into(), |_, window, cx| {
        h.inside_b.focus(window, cx);
    })
    .unwrap();
    settle(cx, window);
    press_key(cx, window, "tab");
    assert_eq!(
        focused(cx, window),
        Some(h.behind.clone()),
        "after switching to non-modal, Tab must leave the card again"
    );
}

#[gpui::test]
fn a_short_window_scrolls_the_whole_card(cx: &mut TestAppContext) {
    let (window, log, _handles) = open_variant_view_in(cx, size(px(800.), px(320.)), |view| {
        view.open = Some(true);
        view.body_rows = 40;
        view.header_marker = true;
    });
    settle(cx, window);

    let header = log.header.get().expect("the header was measured");
    // The wheel sits over the header, which is not a scroll region of its own:
    // movement there can only come from the surface scrolling under it.
    wheel_at(
        cx,
        window,
        point(header.origin.x + px(20.), header.origin.y + px(8.)),
        -3.,
    );
    let after = log.header.get().expect("the header was measured again");
    assert!(
        after.origin.y < header.origin.y,
        "below 360px the whole card must scroll: {header:?} then {after:?}"
    );
}

#[gpui::test]
fn a_tall_window_keeps_the_header_off_the_scroll_path(cx: &mut TestAppContext) {
    let (window, log, _handles) = open_variant_view(cx, |view| {
        view.open = Some(true);
        view.body_rows = 40;
        view.header_marker = true;
    });
    settle(cx, window);

    let header = log.header.get().expect("the header was measured");
    wheel_at(
        cx,
        window,
        point(header.origin.x + px(20.), header.origin.y + px(8.)),
        -3.,
    );
    let after = log.header.get().expect("the header was measured again");
    assert_eq!(
        after.origin.y, header.origin.y,
        "a tall window scrolls only the content row, so the header stays put"
    );
}
#[gpui::test]
fn a_non_modal_dialog_paints_below_an_open_modal(cx: &mut TestAppContext) {
    struct View;
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new()
                .child(
                    Dialog::new("stack-modal")
                        .title("Modal")
                        .open(true)
                        .child("A modal card"),
                )
                .child(
                    Dialog::new("stack-non-modal")
                        .non_modal()
                        .title("Non-modal")
                        .open(true)
                        .child(div().w_full().h(px(8.)).bg(gpui::rgb(0x00ff00u32))),
                )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| View);
    cx.run_until_parked();
    // Both cards grow in over `durationGentle`; the stacked order is what this
    // test measures, so let the enters finish before reading the quads.
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(300));
    cx.update_window(window.into(), |_, window, cx| {
        for _ in 0..3 {
            window.refresh();
            window.draw(cx).clear(cx);
        }
        let quads = window.painted_quads();
        let marker = quads
            .iter()
            .position(|quad| quad.background.as_solid() == Some(gpui::rgb(0x00ff00u32).into()))
            .expect("the non-modal content painted");
        let scrim = quads
            .iter()
            .position(|quad| {
                quad.background
                    .as_solid()
                    .is_some_and(|color| color.l < 0.05 && (0.3..=0.6).contains(&color.a))
            })
            .expect("the modal scrim painted");
        assert!(
            marker < scrim,
            "a non-modal card must stay under an open modal: marker {marker}, scrim {scrim}"
        );
    })
    .unwrap();
}
#[gpui::test]
fn escape_in_a_nested_alert_does_not_close_the_dialog_behind_it(cx: &mut TestAppContext) {
    struct View {
        changes: Rc<RefCell<Vec<&'static str>>>,
    }
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            fn record(
                changes: &Rc<RefCell<Vec<&'static str>>>,
                open: bool,
                reason: DialogChangeReason,
            ) {
                if !open {
                    changes.borrow_mut().push(match reason {
                        DialogChangeReason::Confirm => "confirm",
                        DialogChangeReason::BackdropPress => "backdrop",
                        DialogChangeReason::Cancel => "cancel",
                        DialogChangeReason::Imperative => "imperative",
                        DialogChangeReason::TriggerPress => "trigger",
                    });
                }
            }
            let outer = self.changes.clone();
            let inner = self.changes.clone();
            crate::root::FluentRoot::new().child(
                Dialog::new("outer-dialog")
                    .title("Outer")
                    .open(true)
                    .on_open_change(move |open, reason, _, _| record(&outer, open, reason))
                    .child(
                        AlertDialog::new("inner-alert")
                            .title("Discard draft?")
                            .open(true)
                            .on_open_change(move |open, reason, _, _| record(&inner, open, reason))
                            .child("Choose an action."),
                    ),
            )
        }
    }

    let changes = Rc::new(RefCell::new(Vec::new()));
    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| View {
        changes: changes.clone(),
    });
    cx.run_until_parked();
    for _ in 0..2 {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: Keystroke::parse("escape").unwrap(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert!(
        changes.borrow().is_empty(),
        "Escape must not close the alert or the dialog behind it: {:?}",
        changes.borrow()
    );
}

#[gpui::test]
fn opening_a_non_modal_card_under_a_modal_keeps_the_modal_in_charge(cx: &mut TestAppContext) {
    struct View {
        page: FocusHandle,
        inside: FocusHandle,
        non_modal_open: bool,
        modal_changes: Rc<RefCell<Vec<&'static str>>>,
        non_modal_changes: Rc<RefCell<Vec<&'static str>>>,
    }
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let modal = self.modal_changes.clone();
            let non_modal = self.non_modal_changes.clone();
            crate::root::FluentRoot::new()
                .child(
                    div()
                        .track_focus(&self.page)
                        .size_full()
                        .child("Page content"),
                )
                .child(
                    Dialog::new("stack-modal")
                        .title("Modal")
                        .open(true)
                        .on_open_change(move |open, _, _, _| {
                            if !open {
                                modal.borrow_mut().push("modal");
                            }
                        })
                        .child(div().track_focus(&self.inside).child("Modal content")),
                )
                .child(
                    Dialog::new("stack-non-modal")
                        .non_modal()
                        .title("Non-modal")
                        .open(self.non_modal_open)
                        .on_open_change(move |open, _, _, _| {
                            if !open {
                                non_modal.borrow_mut().push("non-modal");
                            }
                        })
                        .child("Non-modal content"),
                )
        }
    }

    let modal_changes = Rc::new(RefCell::new(Vec::new()));
    let non_modal_changes = Rc::new(RefCell::new(Vec::new()));
    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, cx| {
        let page = cx.focus_handle();
        let inside = cx.focus_handle();
        View {
            page,
            inside,
            non_modal_open: false,
            modal_changes: modal_changes.clone(),
            non_modal_changes: non_modal_changes.clone(),
        }
    });
    cx.run_until_parked();
    settle(cx, window);

    let before = focused(cx, window);
    assert!(before.is_some(), "the open modal must own focus");

    cx.update_window(window.into(), |view, _, cx| {
        view.downcast::<View>().unwrap().update(cx, |v, cx| {
            v.non_modal_open = true;
            cx.notify();
        });
    })
    .unwrap();
    settle(cx, window);

    assert_eq!(
        focused(cx, window),
        before,
        "opening a non-modal card under a modal must leave the modal's focus alone"
    );

    press_key(cx, window, "tab");
    let landed_on_page = cx
        .update_window(window.into(), |view, window, cx| {
            let page = view.downcast::<View>().unwrap().read(cx).page.clone();
            page.contains_focused(window, cx)
        })
        .unwrap();
    assert!(
        !landed_on_page,
        "Tab must stay inside the modal while the non-modal card is open"
    );

    press_key(cx, window, "escape");
    assert_eq!(
        *modal_changes.borrow(),
        ["modal"],
        "Escape belongs to the modal that owns focus"
    );
    assert!(
        non_modal_changes.borrow().is_empty(),
        "the card underneath must not see the Escape: {:?}",
        non_modal_changes.borrow()
    );
}
/// Sends both edges: a Button activates on key up, while an action binding
/// fires on key down.
fn press_key_edges<V: 'static>(
    cx: &mut TestAppContext,
    window: WindowHandle<V>,
    key: &'static str,
) {
    cx.update_window(window.into(), |_, window, cx| {
        let keystroke = Keystroke::parse_with_os(key, cx.platform_info().os).unwrap();
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.dispatch_event(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

#[gpui::test]
fn enter_in_a_nested_alert_activates_its_own_action(cx: &mut TestAppContext) {
    struct View {
        keep: FocusHandle,
        ok_hits: Rc<Cell<u32>>,
        clicked: Rc<Cell<u32>>,
        outer_closed: Rc<RefCell<Vec<&'static str>>>,
        alert_closed: Rc<RefCell<Vec<&'static str>>>,
    }
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let ok_hits = self.ok_hits.clone();
            let clicked = self.clicked.clone();
            let outer = self.outer_closed.clone();
            let alert = self.alert_closed.clone();
            let keep = self.keep.clone();
            crate::root::FluentRoot::new().child(
                Dialog::new("outer-dialog")
                    .title("Outer")
                    .open(true)
                    .on_ok(move |_, _, _| {
                        ok_hits.set(ok_hits.get() + 1);
                        true
                    })
                    .on_open_change(move |open, _, _, _| {
                        if !open {
                            outer.borrow_mut().push("outer");
                        }
                    })
                    .child(
                        AlertDialog::new("inner-alert")
                            .title("Discard draft?")
                            .open(true)
                            .initial_focus(keep.clone())
                            .on_open_change(move |open, _, _, _| {
                                if !open {
                                    alert.borrow_mut().push("alert");
                                }
                            })
                            .footer_child(
                                crate::Button::new("alert-keep")
                                    .track_focus(&keep)
                                    .on_click(move |_, _, _| clicked.set(clicked.get() + 1))
                                    .child("Keep editing"),
                            ),
                    ),
            )
        }
    }

    let ok_hits = Rc::new(Cell::new(0));
    let clicked = Rc::new(Cell::new(0));
    let outer_closed = Rc::new(RefCell::new(Vec::new()));
    let alert_closed = Rc::new(RefCell::new(Vec::new()));
    let slot: Rc<RefCell<Option<FocusHandle>>> = Default::default();
    let for_view = slot.clone();
    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, cx| {
        let keep = cx.focus_handle();
        for_view.replace(Some(keep.clone()));
        View {
            keep,
            ok_hits: ok_hits.clone(),
            clicked: clicked.clone(),
            outer_closed: outer_closed.clone(),
            alert_closed: alert_closed.clone(),
        }
    });
    cx.run_until_parked();
    settle(cx, window);

    let keep = slot.borrow().clone().expect("alert action handle");
    assert_eq!(
        focused(cx, window),
        Some(keep),
        "an alert honours initial_focus on one of its actions"
    );

    press_key_edges(cx, window, "enter");

    assert_eq!(
        clicked.get(),
        1,
        "Enter must activate the alert's own focused action"
    );
    assert_eq!(
        ok_hits.get(),
        0,
        "Enter must not run the enclosing dialog's confirm handler"
    );
    assert!(
        outer_closed.borrow().is_empty() && alert_closed.borrow().is_empty(),
        "neither layer may close: outer {:?}, alert {:?}",
        outer_closed.borrow(),
        alert_closed.borrow()
    );
}

#[gpui::test]
fn an_alert_starts_focus_on_the_named_action(cx: &mut TestAppContext) {
    struct View {
        target: FocusHandle,
    }
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let target = self.target.clone();
            crate::root::FluentRoot::new().child(
                AlertDialog::new("alert-focus")
                    .title("Discard draft?")
                    .open(true)
                    .initial_focus(target.clone())
                    .footer_child(
                        crate::Button::new("alert-discard")
                            .track_focus(&target)
                            .child("Discard"),
                    ),
            )
        }
    }

    let slot: Rc<RefCell<Option<FocusHandle>>> = Default::default();
    let for_view = slot.clone();
    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, cx| {
        let target = cx.focus_handle();
        for_view.replace(Some(target.clone()));
        View { target }
    });
    cx.run_until_parked();
    settle(cx, window);
    assert_eq!(
        focused(cx, window),
        slot.borrow().clone(),
        "AlertDialog must expose initial_focus like Dialog"
    );
}

#[gpui::test]
fn a_card_never_widens_past_a_narrow_window(cx: &mut TestAppContext) {
    // Exercise both sides of the 280px minimum; measure the painted surface
    // itself, not the bounds of a child that could be inside an oversized card.
    for (width, non_modal) in [(px(360.), false), (px(240.), false), (px(240.), true)] {
        let (window, _, _) = open_variant_view_in(cx, size(width, px(600.)), move |view| {
            view.open = Some(true);
            view.non_modal = non_modal;
        });
        settle(cx, window);
        // The surface grows in over `durationGentle`; measure the card it
        // settles at, not the scaled frame it opens with.
        advance(cx, 300);
        settle(cx, window);
        cx.update_window(window.into(), |_, window, cx| {
            let surface = spec::dialog::dialog(&FluentTheme::global(cx));
            let card = window
                .painted_quads()
                .iter()
                .find(|quad| {
                    quad.background.as_solid() == Some(surface.background)
                        && quad.corner_radii.top_left == surface.radius.scale(window.scale_factor())
                })
                .expect("the dialog surface painted")
                .bounds;
            assert_eq!(card.origin.x.0, 0., "card is off-center: {card:?}");
            assert_eq!(card.size.width, width.scale(window.scale_factor()));
        })
        .unwrap();
    }
}

#[gpui::test]
fn opening_modal_and_non_modal_together_gives_focus_to_the_modal(cx: &mut TestAppContext) {
    struct View {
        open: bool,
        modal_focus: FocusHandle,
        non_modal_focus: FocusHandle,
    }
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new()
                .child(
                    Dialog::new("simultaneous-modal")
                        .open(self.open)
                        .initial_focus(self.modal_focus.clone())
                        .child(div().track_focus(&self.modal_focus).child("Modal")),
                )
                .child(
                    Dialog::new("simultaneous-non-modal")
                        .non_modal()
                        .open(self.open)
                        .initial_focus(self.non_modal_focus.clone())
                        .child(div().track_focus(&self.non_modal_focus).child("Non-modal")),
                )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, cx| View {
        open: false,
        modal_focus: cx.focus_handle().tab_stop(true),
        non_modal_focus: cx.focus_handle().tab_stop(true),
    });
    settle(cx, window);
    let modal_focus = cx
        .update_window(window.into(), |view, _, cx| {
            view.downcast::<View>().unwrap().update(cx, |view, cx| {
                view.open = true;
                cx.notify();
                view.modal_focus.clone()
            })
        })
        .unwrap();
    settle(cx, window);
    assert_eq!(focused(cx, window), Some(modal_focus));
}

#[gpui::test]
fn the_base_modal_dialog_keeps_its_full_window_popup_layout(cx: &mut TestAppContext) {
    type PopupBounds = Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>;
    struct View(PopupBounds);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let popup_bounds = self.0.clone();
            div().size_full().child(
                gpui_base::Dialog::new(cx).open(true).popup(
                    canvas(
                        move |bounds, _, _| popup_bounds.set(Some(bounds)),
                        |_, (), _, _| {},
                    )
                    .absolute()
                    .right_0()
                    .top_0()
                    .w(px(80.))
                    .h_full(),
                ),
            )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let bounds = Rc::new(Cell::new(None));
    let window = cx.open_window(size(px(640.), px(480.)), |_, _| View(bounds.clone()));
    settle(cx, window);
    let viewport = cx
        .update_window(window.into(), |_, window, _| window.viewport_size())
        .unwrap();
    let popup = bounds.get().expect("the base modal popup was laid out");
    assert_eq!(popup.origin, point(viewport.width - px(80.), px(0.)));
    assert_eq!(popup.size, size(px(80.), viewport.height));
}

/// Draws one frame without advancing the clock and reports the card's logical
/// width and alpha, plus the scrim's alpha.
///
/// The card is the only quad wider than 400 logical pixels that is not the
/// window-sized page background or scrim; the scrim is the window-sized quad
/// whose colour is the dark overlay rather than the page.
fn paint_frame(cx: &mut TestAppContext, window: WindowHandle<DialogView>) -> (f32, f32, f32) {
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let scale = window.scale_factor();
        let mut card = (0.0_f32, 0.0_f32);
        let mut scrim = 0.0_f32;
        for quad in window.painted_quads() {
            let colour = quad.background.as_solid().unwrap_or_default();
            let width = quad.bounds.size.width.0 / scale;
            let height = quad.bounds.size.height.0 / scale;
            if (width - 800.).abs() < 1.0 && (height - 600.).abs() < 1.0 {
                if colour.l < 0.5 {
                    scrim = scrim.max(colour.a);
                }
            } else if width > 400.0 && height > 60.0 {
                card = (width, colour.a);
            }
        }
        (card.0, card.1, scrim)
    })
    .unwrap()
}

fn advance(cx: &mut TestAppContext, millis: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(millis));
}

fn set_open(cx: &mut TestAppContext, window: WindowHandle<DialogView>, open: Option<bool>) {
    window
        .update(cx, |view, _window, cx| {
            view.open = open;
            cx.notify();
        })
        .unwrap();
}

#[gpui::test]
fn the_surface_grows_in_from_the_fluent_out_scale(cx: &mut TestAppContext) {
    let (window, _log, _handles) = open_view(cx, Kind::Dialog, Some(true), true);
    let spec = fluent_core::spec::dialog::dialog(&FluentTheme::web_light());

    // The first painted frame is the preset's `outScale` with no opacity, not
    // the final card: Fluent's `DialogSurfaceMotion` is a `Scale` presence, so
    // the surface arrives at its final layout by growing into it.
    let (first_width, first_alpha, first_scrim) = paint_frame(cx, window);
    assert!(
        (first_width - 600.0 * 0.85).abs() < 1.5,
        "the first frame starts at the out scale: {first_width}"
    );
    assert!(
        first_alpha < 0.01,
        "the first frame is still transparent: {first_alpha}"
    );
    assert!(
        first_scrim < 0.01,
        "the scrim fades in from nothing: {first_scrim}"
    );

    // The decelerating curve has covered most of its distance at 125 ms.
    advance(cx, 125);
    let (half_width, half_alpha, half_scrim) = paint_frame(cx, window);
    assert!(
        half_width > first_width && half_width < 600.0,
        "the card is between the two sizes: {half_width}"
    );
    assert!(
        half_alpha > first_alpha && half_alpha < 1.0,
        "the card is part way through its fade: {half_alpha}"
    );
    assert!(
        half_scrim > first_scrim && half_scrim < spec.scrim.to_rgb().a,
        "the scrim is part way in: {half_scrim}"
    );

    // After `durationGentle` the card is exactly the layout's own card.
    advance(cx, 200);
    let (settled_width, settled_alpha, settled_scrim) = paint_frame(cx, window);
    assert!(
        (settled_width - 600.0).abs() < 1.0,
        "the card settles at its layout width: {settled_width}"
    );
    assert!(
        (settled_alpha - 1.0).abs() < 0.01,
        "the card settles opaque: {settled_alpha}"
    );
    let scrim_alpha = spec.scrim.to_rgb().a;
    assert!(
        (settled_scrim - scrim_alpha).abs() < 0.02,
        "the scrim settles at the overlay token: {settled_scrim}"
    );
}

#[gpui::test]
fn a_transformed_footer_sprite_scales_with_its_button(cx: &mut TestAppContext) {
    struct FooterView;

    impl Render for FooterView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new().child(
                Dialog::new("footer-motion")
                    .title("Edit details")
                    .default_open(true)
                    .footer_child(
                        Button::new("save")
                            .bg(gpui::rgb(0x2468ac))
                            .child(crate::Icon::new(crate::FluentIcon::ArrowRight).rotation(0.4)),
                    ),
            )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |_, _| FooterView);
    let frame = |cx: &mut TestAppContext| {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let button_color: gpui::Hsla = gpui::rgb(0x2468ac).into();
            let button = window
                .painted_quads()
                .into_iter()
                .find(|quad| {
                    quad.background.as_solid().is_some_and(|color| {
                        (color.h - button_color.h).abs() < 0.001 && color.s > 0.5
                    })
                })
                .expect("footer button is painted");
            let icon = window
                .painted_monochrome_sprites()
                .into_iter()
                .find(|sprite| button.bounds.contains(&sprite.bounds.center()))
                .expect("footer icon is painted");
            (button.bounds, icon)
        })
        .unwrap()
    };

    settle(cx, window);
    advance(cx, 32);
    let (moving_button, moving_icon) = frame(cx);
    advance(cx, 250);
    let (settled_button, settled_icon) = frame(cx);
    let scale = moving_button.size.width.0 / settled_button.size.width.0;
    assert!((0.85..0.99).contains(&scale), "sampled at scale {scale}");

    // The test platform rasterizes SVGs, but not text. The same shader applies
    // the sprite matrix to the already-scaled bounds of either kind of glyph.
    let offset_in_button = |button: gpui::Bounds<gpui::ScaledPixels>,
                            icon: gpui::MonochromeSprite| {
        // A corner also exercises the icon's own rotation around its centre.
        let corner = icon.bounds.origin;
        let painted = icon
            .transformation
            .apply(point(px(corner.x.0), px(corner.y.0)));
        point(
            painted.x.as_f32() - button.origin.x.0,
            painted.y.as_f32() - button.origin.y.0,
        )
    };
    let moving = offset_in_button(moving_button, moving_icon);
    let settled = offset_in_button(settled_button, settled_icon);
    assert!(
        (moving.x - settled.x * scale).abs() < 0.1 && (moving.y - settled.y * scale).abs() < 0.1,
        "glyph offset {moving:?} should equal {settled:?} scaled by {scale}"
    );
}

#[gpui::test]
fn the_scrim_rides_its_own_curve_not_the_surface_one(cx: &mut TestAppContext) {
    let (window, _log, _handles) = open_view(cx, Kind::Dialog, Some(true), true);
    let spec = fluent_core::spec::dialog::dialog(&FluentTheme::web_light());
    advance(cx, 125);
    let (_width, card_alpha, scrim_alpha) = paint_frame(cx, window);
    let full = spec.scrim.to_rgb().a;
    // `DialogBackdropMotion` is `FadeRelaxed` on `curveEasyEase`, which is half
    // way at half time; the surface rides `curveDecelerateMid`, which is already
    // near the end. One shared curve would put both at the same share.
    assert!(
        (scrim_alpha - full * 0.5).abs() < 0.03,
        "the scrim is half way in at half time: {scrim_alpha} of {full}"
    );
    assert!(
        card_alpha > 0.8,
        "the card rides the decelerating curve: {card_alpha}"
    );
}

#[gpui::test]
fn a_repaint_does_not_restart_the_growth(cx: &mut TestAppContext) {
    let (window, _log, _handles) = open_view(cx, Kind::Dialog, Some(true), true);
    let first = paint_frame(cx, window);
    let again = paint_frame(cx, window);
    assert_eq!(
        first, again,
        "a second frame at the same instant paints the same surface"
    );
    advance(cx, 125);
    let half = paint_frame(cx, window);
    let half_again = paint_frame(cx, window);
    assert_eq!(
        half, half_again,
        "repainting mid flight keeps the clock it started with"
    );
    assert!(half.0 > first.0, "the card moved on between the frames");
}

#[gpui::test]
fn closing_and_reopening_grows_the_surface_again(cx: &mut TestAppContext) {
    let (window, _log, _handles) = open_view(cx, Kind::Dialog, Some(true), true);
    advance(cx, 300);
    let (settled, _, _) = paint_frame(cx, window);
    assert!((settled - 600.0).abs() < 1.0, "settled first: {settled}");

    set_open(cx, window, Some(false));
    paint_frame(cx, window);
    advance(cx, 250);
    assert_eq!(paint_frame(cx, window), (0., 0., 0.));
    set_open(cx, window, Some(true));
    let (reopened, alpha, _) = paint_frame(cx, window);
    assert!(
        (reopened - 510.0).abs() < 1.5,
        "a fresh opening starts at the out scale again: {reopened}"
    );
    assert!(alpha < 0.01, "a fresh opening starts transparent: {alpha}");
}

#[gpui::test]
fn closing_shrinks_and_fades_on_the_fluent_exit_curves(cx: &mut TestAppContext) {
    let (window, _, _) = open_view(cx, Kind::Dialog, Some(true), true);
    advance(cx, 300);
    let open = paint_frame(cx, window);

    set_open(cx, window, Some(false));
    assert_eq!(paint_frame(cx, window), open);
    advance(cx, 125);
    let (width, alpha, scrim) = paint_frame(cx, window);
    // cubic-bezier(0.8,0,0.78,1) has traversed about 19% at half time.
    assert!((alpha - 0.811).abs() < 0.003, "surface alpha: {alpha}");
    assert!((width - 583.).abs() < 1.0, "surface width: {width}");
    assert!((scrim - 0.2).abs() < 0.01, "scrim alpha: {scrim}");
    advance(cx, 124);
    let almost_closed = paint_frame(cx, window);
    assert!(almost_closed.0 > 509. && almost_closed.0 < 515.);
    assert!(almost_closed.1 < 0.02);
    advance(cx, 1);
    assert_eq!(paint_frame(cx, window), (0., 0., 0.));
}

#[gpui::test]
fn reversing_dialog_motion_keeps_the_current_surface_and_scrim(cx: &mut TestAppContext) {
    let (window, _, _) = open_view(cx, Kind::Dialog, Some(true), true);
    advance(cx, 70);
    let opening = paint_frame(cx, window);
    set_open(cx, window, Some(false));
    assert_eq!(paint_frame(cx, window), opening);

    advance(cx, 100);
    let closing = paint_frame(cx, window);
    assert!(closing.0 < opening.0 && closing.1 < opening.1 && closing.2 < opening.2);
    set_open(cx, window, Some(true));
    assert_eq!(paint_frame(cx, window), closing);

    advance(cx, 250);
    let (width, alpha, scrim) = paint_frame(cx, window);
    assert!((width - 600.0).abs() < 1.0 && alpha == 1.0 && (scrim - 0.4).abs() < 0.01);
}

#[gpui::test]
fn a_fading_dialog_releases_focus_pointer_and_accessibility(cx: &mut TestAppContext) {
    for (kind, non_modal) in [
        (Kind::Dialog, false),
        (Kind::Dialog, true),
        (Kind::Alert, false),
    ] {
        let (window, log, handles) = open_variant_view(cx, move |view| {
            view.kind = kind;
            view.non_modal = non_modal;
            view.open = Some(false);
        });
        cx.enable_accessibility();
        settle(cx, window);
        cx.update_window(window.into(), |_, window, cx| {
            handles.behind.focus(window, cx)
        })
        .unwrap();
        set_open(cx, window, Some(true));
        settle(cx, window);
        advance(cx, 250);
        assert_ne!(focused(cx, window), Some(handles.behind.clone()));
        assert!(has_label(&draw_and_read_tree(cx, window), "Title"));

        set_open(cx, window, Some(false));
        let closed = paint_frame(cx, window);
        assert!(
            closed.0 > 500. && closed.1 == 1.0,
            "exit still paints: {closed:?}"
        );
        if non_modal {
            assert_eq!(closed.2, 0.);
        }
        let tree = draw_and_read_tree(cx, window);
        assert!(has_label(&tree, "Page") && !has_label(&tree, "Title"));
        assert_eq!(focused(cx, window), Some(handles.behind.clone()));
        press_key(cx, window, "tab");
        assert_eq!(focused(cx, window), Some(handles.behind));
        press_key(cx, window, "escape");
        click_at(cx, window, point(px(20.), px(12.)));
        assert_eq!(log.behind_clicks.get(), 1);
        assert!(log.changes.borrow().is_empty());
    }
}

#[gpui::test]
fn a_non_modal_child_cannot_claim_focus_during_its_parents_exit(cx: &mut TestAppContext) {
    struct View {
        page: FocusHandle,
        outer_open: bool,
        inner_open: bool,
    }

    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            crate::root::FluentRoot::new()
                .child(div().track_focus(&self.page).child("Page"))
                .child(
                    Dialog::new("outer")
                        .open(self.outer_open)
                        .child(Dialog::new("inner").non_modal().open(self.inner_open)),
                )
        }
    }

    cx.update(fluent_core::gpui_compat::init_base);
    let window = cx.open_window(size(px(800.), px(600.)), |window, cx| {
        let page = cx.focus_handle();
        page.focus(window, cx);
        View {
            page,
            outer_open: true,
            inner_open: false,
        }
    });
    settle(cx, window);
    advance(cx, 250);
    let page = window
        .update(cx, |view, _, cx| {
            view.outer_open = false;
            view.inner_open = true;
            cx.notify();
            view.page.clone()
        })
        .unwrap();
    settle(cx, window);
    cx.run_until_parked();
    assert_eq!(focused(cx, window), Some(page));
}

#[gpui::test]
fn reduced_motion_settles_an_in_flight_dialog_and_stays_settled(cx: &mut TestAppContext) {
    let (window, _, _) = open_view(cx, Kind::Dialog, Some(true), true);
    advance(cx, 60);
    assert!(paint_frame(cx, window).0 < 600.);
    cx.update(|cx| cx.set_reduce_motion(true));
    let open = paint_frame(cx, window);
    assert!((open.0 - 600.).abs() < 1. && open.1 == 1.);
    cx.update(|cx| cx.set_reduce_motion(false));
    assert_eq!(paint_frame(cx, window), open);

    set_open(cx, window, Some(false));
    assert_eq!(paint_frame(cx, window), open);
    cx.update(|cx| cx.set_reduce_motion(true));
    assert_eq!(paint_frame(cx, window), (0., 0., 0.));
    cx.update(|cx| cx.set_reduce_motion(false));
    assert_eq!(paint_frame(cx, window), (0., 0., 0.));
}

#[gpui::test]
fn reduced_motion_opens_at_full_size(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let (window, _log, _handles) = open_view(cx, Kind::Dialog, Some(true), true);
    let (width, alpha, scrim) = paint_frame(cx, window);
    assert!(
        (width - 600.0).abs() < 1.0,
        "reduced motion skips the growth: {width}"
    );
    assert!(
        (alpha - 1.0).abs() < 0.01,
        "reduced motion skips the fade: {alpha}"
    );
    assert!(
        (scrim - 0.4).abs() < 0.02,
        "the scrim is fully in too: {scrim}"
    );
}
