//! Fluent 2 `Dialog` and `AlertDialog`.
//!
//! `gpui-base` owns the modal host: it renders itself through `deferred` at a
//! raised priority, paints the caller-supplied scrim under a centred popup,
//! registers a focus trap around it and dispatches `Cancel` / `Confirm` /
//! backdrop presses through one ordering. The base keeps no focus memory,
//! though, so the wrapper below records the previously focused handle in
//! window keyed state and hands focus back when the dialog closes — the same
//! edge-triggered handover `Popover` already performs.
//!
//! The card follows Fluent's `DialogBody` layout: a header row with the title
//! (and a close button when the dialog needs one), a scrollable content row,
//! and an action row. Only the content scrolls; the title and the actions stay
//! visible, so the primary choice never leaves the viewport. A card without
//! actions keeps the extra bottom breathing room the usage guidance asks for.
//!
//! `Dialog::non_modal` drops the scrim, the focus trap and the outside-press
//! dismissal while keeping the same card: the page behind stays usable, which
//! is what Fluent's "helper for a task" dialogs need.
//!
//! `AlertDialog` shares the surface; the only differences are the
//! `Role::AlertDialog` semantics, no Escape binding, no backdrop dismissal and
//! no close button, so the user must pick one of the supplied actions.

use crate::inert::Inert;
use fluent_core::gpui_compat::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use fluent_core::spec;
use fluent_theme::FluentTheme;
use gpui::prelude::FluentBuilder as _;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Pixels};
use gpui_base::{DialogBackdrop, DialogChangeReason, DialogPopup};
use std::time::Instant;

/// Called with the new open state and the reason whenever the dialog requests
/// a change (confirm, cancel, escape, backdrop, or uncontrolled toggle).
pub type DialogOpenChange =
    std::rc::Rc<dyn Fn(bool, DialogChangeReason, &mut Window, &mut App) + 'static>;

/// A confirm/cancel decision: returning `false` vetoes the close.
type Decision = std::rc::Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static>;

/// Runs after a close was accepted.
type Closed = std::rc::Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// The two presence motions use separate curves but share the same clock.
#[derive(Clone, Copy, Default, PartialEq)]
struct DialogVisibility {
    surface: f32,
    scrim: f32,
}

impl DialogVisibility {
    fn settled(open: bool) -> Self {
        let visibility = f32::from(open);
        Self {
            surface: visibility,
            scrim: visibility,
        }
    }
}

#[derive(Default)]
struct DialogMotion {
    open: bool,
    started: Option<Instant>,
    from: DialogVisibility,
}

impl DialogMotion {
    fn sample(&self, now: Instant, theme: &FluentTheme) -> (DialogVisibility, bool) {
        let target = DialogVisibility::settled(self.open);
        let Some(started) = self.started else {
            return (target, false);
        };
        let duration = if self.open {
            spec::dialog::DIALOG_ENTER
        } else {
            spec::dialog::DIALOG_EXIT
        };
        let elapsed = now.saturating_duration_since(started);
        if elapsed >= duration {
            return (target, false);
        }
        let progress = elapsed.as_secs_f32() / duration.as_secs_f32();
        let curves = &theme.tokens().curve;
        let surface_curve = if self.open {
            curves.decelerate_mid
        } else {
            curves.accelerate_min
        };
        (
            DialogVisibility {
                surface: self.from.surface
                    + (target.surface - self.from.surface) * surface_curve.sample(progress),
                scrim: self.from.scrim
                    + (target.scrim - self.from.scrim) * curves.easy_ease.sample(progress),
            },
            true,
        )
    }

    fn update(
        &mut self,
        open: bool,
        reduce_motion: bool,
        now: Instant,
        theme: &FluentTheme,
    ) -> (DialogVisibility, bool) {
        if reduce_motion {
            self.open = open;
            self.started = None;
        } else if self.open != open {
            // Start from the frame currently on screen if presence is reversed.
            self.from = self.sample(now, theme).0;
            self.open = open;
            self.started = (self.from != DialogVisibility::settled(open)).then_some(now);
        }
        let frame = self.sample(now, theme);
        if !frame.1 {
            self.started = None;
        }
        frame
    }
}

/// Paints its child at its final layout, scaled about the centre and faded.
///
/// GPUI has no transform on layout elements — `with_transformation` exists only
/// for SVG — and Fluent's `DialogSurfaceMotion` is a `Scale` preset: the card
/// grows from `outScale` 0.85 to 1 while fading in. The card must keep the
/// layout, the hit boxes and the focus scope of its final size, so the scale is
/// applied at paint time by `Window::paint_with_scale`, which replays the
/// child's scene geometry scaled about `bounds.center()`.
struct Scaled {
    scale: f32,
    child: AnyElement,
}

impl Scaled {
    fn new(scale: f32, opacity: f32, child: impl IntoElement) -> Self {
        Self {
            scale,
            // The fade rides the element's own opacity style: GPUI multiplies it
            // into every primitive it paints, shadows and text included.
            child: div().opacity(opacity).child(child).into_any_element(),
        }
    }
}

impl IntoElement for Scaled {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Scaled {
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
        (self.child.request_layout(window, cx), ())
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
        // The child paints into a temporary scene that this element replays
        // scaled, so its view caches must not retain ranges into that scene.
        window.prepaint_with_copy(|window| {
            self.child.prepaint(window, cx);
        });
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
        window.paint_with_scale(bounds.center(), self.scale, |window| {
            self.child.paint(window, cx);
        });
    }
}

/// Shared builder state for [`Dialog`] and [`AlertDialog`].
struct DialogConfig {
    id: ElementId,
    title: Option<SharedString>,
    title_element: Option<AnyElement>,
    a11y_label: Option<SharedString>,
    open: Option<bool>,
    default_open: bool,
    non_modal: bool,
    close_button: Option<bool>,
    initial_focus: Option<FocusHandle>,
    on_open_change: Option<DialogOpenChange>,
    on_ok: Option<Decision>,
    on_cancel: Option<Decision>,
    on_close: Option<Closed>,
    children: Vec<AnyElement>,
    footer: Vec<AnyElement>,
}

impl DialogConfig {
    fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            title_element: None,
            a11y_label: None,
            open: None,
            default_open: false,
            non_modal: false,
            close_button: None,
            initial_focus: None,
            on_open_change: None,
            on_ok: None,
            on_cancel: None,
            on_close: None,
            children: Vec::new(),
            footer: Vec::new(),
        }
    }
}

macro_rules! dialog_builders {
    () => {
        /// The title text rendered at the top of the card.
        ///
        /// The same text becomes the modal host's accessible name. Pass
        /// [`Self::accessibility_label`] only when the announced name must
        /// differ from the visible title.
        pub fn title(mut self, title: impl Into<SharedString>) -> Self {
            self.config.title = Some(title.into());
            self
        }

        /// A custom title element. It does not provide an accessible name; use
        /// [`Self::accessibility_label`] when the host needs one.
        pub fn title_element(mut self, title: impl IntoElement) -> Self {
            self.config.title_element = Some(title.into_any_element());
            self
        }

        /// Overrides the accessible name for the modal host.
        ///
        /// `title` text is used automatically; pass this only when the
        /// announced name must differ from the visible title. A custom
        /// `title_element` supplies no name.
        pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
            self.config.a11y_label = Some(label.into());
            self
        }

        /// Controlled open state: the caller owns it.
        ///
        /// A close request still fires [`Self::on_open_change`]; the dialog
        /// stays open until the caller passes `open(false)`.
        pub fn open(mut self, open: bool) -> Self {
            self.config.open = Some(open);
            self
        }

        /// Uncontrolled initial state, kept in window keyed state.
        ///
        /// A redraw never resets it back to the default.
        pub fn default_open(mut self, open: bool) -> Self {
            self.config.default_open = open;
            self
        }

        /// Fires on every requested or actual open change with its reason.
        pub fn on_open_change(
            mut self,
            handler: impl Fn(bool, DialogChangeReason, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.config.on_open_change = Some(std::rc::Rc::new(handler));
            self
        }

        /// Confirm decision: return `false` to veto the close.
        pub fn on_ok(
            mut self,
            handler: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
        ) -> Self {
            self.config.on_ok = Some(std::rc::Rc::new(handler));
            self
        }

        /// Cancel decision (Escape, backdrop where allowed): `false` vetoes.
        pub fn on_cancel(
            mut self,
            handler: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
        ) -> Self {
            self.config.on_cancel = Some(std::rc::Rc::new(handler));
            self
        }

        /// Runs after a close was accepted, whatever path triggered it.
        pub fn on_close(
            mut self,
            handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        ) -> Self {
            self.config.on_close = Some(std::rc::Rc::new(handler));
            self
        }

        /// Names the handle that receives focus when the card opens.
        ///
        /// Fluent puts initial focus on the first interactive element rather
        /// than on the card itself, and GPUI cannot enumerate the card's
        /// focusable children, so the caller points at that element. **The
        /// handle must belong to the card's subtree**: the host is not itself
        /// interactive, and a handle outside the card starts focus outside the
        /// trap. Without it focus lands on the card host.
        pub fn initial_focus(mut self, handle: FocusHandle) -> Self {
            self.config.initial_focus = Some(handle);
            self
        }

        /// Footer actions: buttons and labels supplied by the caller.
        ///
        /// Each child lands in a right-aligned row under the body. A button
        /// that should close the dialog updates the app's own state (or relies
        /// on the uncontrolled store) from its `on_click`.
        pub fn footer(mut self, children: impl IntoIterator<Item = AnyElement>) -> Self {
            self.config.footer.extend(children);
            self
        }

        /// Adds one footer child.
        ///
        /// The component does not choose appearances for you. Fluent's dialog
        /// contract is a **bordered secondary** button for the dismissing
        /// action and a primary one for the confirming action; a borderless
        /// button reads as a third, less important choice and is not what the
        /// footer should look like.
        pub fn footer_child(mut self, child: impl IntoElement) -> Self {
            self.config.footer.push(child.into_any_element());
            self
        }
    };
}

/// A Fluent 2 modal dialog: scrim, centred card, title/body/footer.
///
/// The card is laid out as three rows, the same order Fluent's `DialogBody`
/// grid uses: a header with the title and an optional close button, a body
/// that scrolls when the content outgrows the viewport, and a footer with up
/// to three actions. The header and footer stay put while the body scrolls.
///
/// The card renders itself deferred above the window content; it needs no
/// overlay host beyond `FluentRoot`'s tab-walk context for the trap. Opening
/// moves focus into the card, Tab/Shift+Tab cycle inside it, and closing
/// returns focus to whatever held it before. Escape and a backdrop press
/// request a `Cancel` close; both go through `on_cancel` first.
///
/// Fluent asks for a title on every dialog and for at most three footer
/// actions; the component renders whatever it is given, so those limits stay
/// with the caller. A dialog also needs at least one interactive element, or
/// keyboard users have nothing to do once focus lands inside it.
#[derive(IntoElement)]
pub struct Dialog {
    config: DialogConfig,
}

impl Dialog {
    /// A dialog keyed by `id`: uncontrolled state lives in window keyed
    /// state, so the identity has to stay stable across redraws.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            config: DialogConfig::new(id),
        }
    }

    dialog_builders!();

    /// Renders the non-modal variant: the page behind stays interactive.
    ///
    /// Fluent's non-modal dialog is the "helper for a task" shape — find and
    /// replace is its canonical example. It has no scrim, does not trap focus
    /// or hide the page from assistive technology, and a press outside the
    /// card reaches the page instead of dismissing the dialog. Escape and the
    /// header close button still close it, and the close button is shown by
    /// default because it is the only built-in way out.
    ///
    /// Only [`Dialog`] has this variant: an [`AlertDialog`] always demands a
    /// decision and stays modal.
    pub fn non_modal(mut self) -> Self {
        self.config.non_modal = true;
        self
    }

    /// Shows or hides the header's close button.
    ///
    /// Defaults to `false` for a modal dialog and `true` for a non-modal one.
    /// Fluent asks for a close button when the footer has no action that
    /// dismisses the dialog, so a modal dialog with only a confirm action
    /// should pass `true`; a dialog with its own Cancel action can leave it
    /// out. The button is always absent from an [`AlertDialog`], which can
    /// only be left through one of its actions.
    pub fn close_button(mut self, show: bool) -> Self {
        self.config.close_button = Some(show);
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.config.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render_dialog(self.config, false, window, cx)
    }
}

/// A Fluent 2 alert dialog: the same card, but a choice is mandatory.
///
/// There is no Escape path and no backdrop dismissal, and callers should not
/// place a close button in the card; the only way out is one of the supplied
/// footer actions.
#[derive(IntoElement)]
pub struct AlertDialog {
    config: DialogConfig,
}

impl AlertDialog {
    /// An alert dialog keyed by `id`; see [`Dialog::new`].
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            config: DialogConfig::new(id),
        }
    }

    dialog_builders!();
}

impl ParentElement for AlertDialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.config.children.extend(elements);
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        render_dialog(self.config, true, window, cx)
    }
}

/// Builds the gpui-base host with the Fluent scrim and card.
///
/// Focus handover mirrors `Popover`: the first frame the dialog reports open
/// records `window.focused` and focuses the host handle; the first closed
/// frame gives it back only while focus is still inside the dialog, so a
/// click that moved focus elsewhere is not undone. All of it lives in window
/// keyed state because the wrapper is `RenderOnce`.
fn render_dialog(
    mut config: DialogConfig,
    alert: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = config.id.clone();
    let store = window.use_keyed_state(
        SharedString::from(format!("dialog-open-{id:?}")),
        cx,
        |_, _| config.default_open,
    );
    let is_open = config.open.unwrap_or_else(|| *store.read(cx));
    let controlled = config.open.is_some();
    let theme = FluentTheme::global(cx);
    let surface = spec::dialog::dialog(&theme);

    let now = cx.background_executor().now();
    let reduce_motion = cx.reduce_motion();
    let motion = window.use_keyed_state(
        ElementId::from((id.clone(), "dialog-motion")),
        cx,
        |_, _| DialogMotion::default(),
    );
    let (visibility, animating) = motion.update(cx, |motion, _| {
        motion.update(is_open, reduce_motion, now, &theme)
    });
    if animating {
        window.request_animation_frame();
    }
    // An alert is always modal, whatever the builder recorded.
    let non_modal = config.non_modal && !alert;
    let modal = !non_modal;

    // Focus handover, mirroring `Popover`: opening records the previous focus
    // and moves it into the host; closing returns it only while focus is still
    // inside, so a click that moved focus elsewhere is not undone.
    let focus = window.use_keyed_state(
        SharedString::from(format!("dialog-focus-{id:?}")),
        cx,
        |_, cx| cx.focus_handle(),
    );
    let previous = window.use_keyed_state(
        SharedString::from(format!("dialog-previous-focus-{id:?}")),
        cx,
        |_, _| None::<FocusHandle>,
    );
    let was_open = window.use_keyed_state(
        SharedString::from(format!("dialog-was-open-{id:?}")),
        cx,
        |_, _| false,
    );
    let panel_focus = focus.read(cx).clone();
    let previously_open = *was_open.read(cx);
    if is_open && !previously_open && !window.is_inert() {
        // GPUI cannot enumerate the card's focusable children, so the caller
        // can name the first interactive element instead of focusing the card.
        let target = config
            .initial_focus
            .as_ref()
            .unwrap_or(&panel_focus)
            .clone();
        let previous = previous.clone();
        let claim_focus = move |window: &mut Window, cx: &mut App| {
            let current = window.focused(cx);
            previous.update(cx, |slot, _| *slot = current);
            target.focus(window, cx);
        };
        was_open.update(cx, |open, _| *open = true);
        if non_modal {
            // Wait until the draw has registered the deferred traps and installed
            // its focus tree. A modal that opens in the same frame (in either
            // render order) owns the keyboard before this lower layer can claim it.
            window.defer(cx, move |window, cx| {
                if *was_open.read(cx) && gpui_base::active_focus_trap(window, cx).is_none() {
                    claim_focus(window, cx);
                }
            });
        } else {
            claim_focus(window, cx);
        }
    } else if !is_open && previously_open {
        let restore = previous.update(cx, |slot, _| slot.take());
        // Focus counts as "still inside" when it sits in the card subtree or on
        // the caller-named initial target, which may be a handle the card does
        // not own.
        let inside = panel_focus.contains_focused(window, cx)
            || config
                .initial_focus
                .as_ref()
                .is_some_and(|initial| initial.contains_focused(window, cx));
        if inside && let Some(handle) = restore {
            handle.focus(window, cx);
        }
        was_open.update(cx, |open, _| *open = false);
    }

    // Keep one zero-height slot in the parent's flex flow even when the
    // absolute host is absent.
    let slot = div().h(px(0.));
    if !is_open && !animating {
        return slot.into_any_element();
    }

    // The content row owns its scroll offset. It lives in keyed state because
    // the wrapper is `RenderOnce`: a fresh handle each frame would forget the
    // offset on the next repaint.
    let scroll = window.use_keyed_state(
        SharedString::from(format!("dialog-scroll-{id:?}")),
        cx,
        |_, _| ScrollHandle::new(),
    );
    let scroll = scroll.read(cx).clone();

    // Report every request through the caller's callback first, then drive the
    // uncontrolled store; a controlled caller decides itself by re-rendering
    // with a new `open` value. Callers that need the base's imperative handle
    // can drive `gpui_base::Dialog` themselves; the wrapper exposes no handle.

    let report = {
        let store = store.clone();
        let on_change = config.on_open_change.clone();
        move |open: bool, reason: DialogChangeReason, window: &mut Window, cx: &mut App| {
            if let Some(handler) = on_change.as_ref() {
                handler(open, reason, window, cx);
            }
            if !controlled {
                store.update(cx, |state, cx| {
                    *state = open;
                    cx.notify();
                });
            }
        }
    };

    // Header: title plus the close button Fluent asks for when the dialog has
    // no footer action that dismisses it. The button dispatches the same
    // `Cancel` action Escape uses, so `on_cancel` can veto it and the change is
    // reported with `DialogChangeReason::Cancel`.
    let show_close = !alert && config.close_button.unwrap_or(non_modal);
    let title = config.title_element.take().or_else(|| {
        config
            .title
            .clone()
            .map(|title| div().child(title).into_any_element())
    });
    let header = if title.is_some() || show_close {
        let mut header = div()
            .flex()
            .flex_none()
            .items_start()
            .justify_between()
            .w_full();
        if let Some(title) = title {
            header = header.child(
                div().flex_1().min_w(px(0.)).child(
                    gpui_base::DialogTitle::new()
                        .text_size(surface.title_size)
                        .line_height(surface.title_line_height)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                ),
            );
        }
        if show_close {
            // The host binds Enter to its `Confirm` action for every focus
            // descendant, so a focused close button would otherwise confirm the
            // dialog. Answer `Confirm` on this wrapper first and turn it into
            // `Cancel`; the host's own Confirm never runs.
            let cancel = panel_focus.clone();
            header = header.child(
                div()
                    .key_context("DialogClose")
                    .on_action(move |_: &gpui_base::actions::Confirm, window, cx| {
                        cx.stop_propagation();
                        // Dispatch from the host, not from whatever holds focus:
                        // the press and the release may straddle a focus change.
                        cancel.dispatch_action(&gpui_base::actions::Cancel, window, cx);
                    })
                    .child(
                        crate::Button::new(ElementId::from((id.clone(), "dialog-close")))
                            .icon(crate::FluentIcon::Dismiss)
                            .icon_only()
                            .appearance(crate::ButtonAppearance::Subtle)
                            .accessibility_label("Close")
                            .on_click({
                                let cancel = panel_focus.clone();
                                move |_, window, cx| {
                                    cancel.dispatch_action(&gpui_base::actions::Cancel, window, cx);
                                }
                            }),
                    ),
            );
        }
        Some(header)
    } else {
        None
    };

    // The card scrolls only its content row; the header and the footer stay
    // visible. Fluent's `DialogBody` is bounded by the viewport minus the
    // surface padding on both edges.
    let viewport = window.viewport_size();
    // Fluent's short-window fallback (`@media (max-height: 359px)`): the card
    // cannot fit its header and footer around any content, so the whole surface
    // scrolls and the content row keeps its natural height instead of collapsing
    // to nothing.
    let short = viewport.height < px(360.);
    let footer_present = !config.footer.is_empty();
    let body_max_height = viewport.height - surface.padding - surface.padding;
    let mut body = div()
        .id(ElementId::from((id.clone(), "dialog-content")))
        .text_size(surface.body_size)
        .line_height(surface.body_line_height)
        .children(config.children);
    if short {
        // The surface scrolls, so the content row keeps its natural height
        // instead of being squeezed into whatever is left over.
        body = body.flex_none();
    } else {
        body = body
            .flex_1()
            .min_h(px(0.))
            .max_h(body_max_height)
            .overflow_y_scroll()
            .track_scroll(&scroll);
    }
    let footer = div()
        .flex()
        .flex_none()
        .flex_wrap()
        .justify_end()
        .gap(surface.footer_gap)
        .children(config.footer);

    // The surface itself scrolls below 360px, so its offset needs the same
    // keyed-state treatment as the content row.
    let surface_scroll = window
        .use_keyed_state(
            ElementId::from((id.clone(), "dialog-surface-scroll")),
            cx,
            |_, _| ScrollHandle::new(),
        )
        .read(cx)
        .clone();

    let mut rows: Vec<AnyElement> = Vec::new();
    if let Some(header) = header {
        rows.push(header.into_any_element());
    }
    rows.push(body.into_any_element());
    if footer_present {
        rows.push(footer.into_any_element());
    }

    // Without a footer the card keeps the extra bottom padding the usage
    // guidance asks for, so the last line does not sit against the edge.
    let card = DialogPopup::new()
        .flex()
        .flex_col()
        .gap(surface.content_gap)
        .w(surface.max_width)
        .max_w(viewport.width)
        .min_w(surface.min_width.min(viewport.width))
        .p(surface.padding)
        .pb(if footer_present {
            surface.padding
        } else {
            surface.padding_without_footer
        })
        .rounded(surface.radius)
        .bg(surface.background)
        .text_color(surface.foreground)
        .shadow(surface.shadow.to_vec())
        .max_h(viewport.height);
    // In a short window the header and the footer travel with the content
    // inside the card's padding, which is what Fluent's surface-level
    // `overflow-y: auto` does; above 360px only the content row scrolls.
    let popup = if short {
        card.child(
            div()
                .id(ElementId::from((id.clone(), "dialog-surface")))
                .flex()
                .flex_col()
                .gap(surface.content_gap)
                .flex_1()
                .min_h(px(0.))
                .overflow_y_scroll()
                .track_scroll(&surface_scroll)
                .children(rows),
        )
    } else {
        card.children(rows)
    };
    let popup = if animating {
        Scaled::new(
            spec::dialog::surface_scale(visibility.surface),
            visibility.surface,
            popup,
        )
        .into_any_element()
    } else {
        popup.into_any_element()
    };

    // A non-modal dialog has no scrim and no outside-press dismissal: the page
    // behind stays interactive, so a press there must reach it instead of
    // closing the card.
    let backdrop = modal.then(|| {
        DialogBackdrop::new()
            .absolute()
            .size_full()
            .bg(spec::dialog::scrim_at(surface.scrim, visibility.scrim))
            .into_any_element()
    });

    // `AlertDialog` is the base's own specialization: `Role::AlertDialog`, no
    // backdrop dismissal. Escape is additionally cut because a forced choice
    // must come from one of the footer actions.
    macro_rules! finish {
        ($host:expr) => {{
            let mut host = $host;
            if let Some(on_ok) = config.on_ok {
                host = host.on_ok(move |event, window, cx| on_ok(event, window, cx));
            }
            if let Some(on_cancel) = config.on_cancel {
                host = host.on_cancel(move |event, window, cx| on_cancel(event, window, cx));
            }
            if let Some(on_close) = config.on_close {
                host = host.on_close(move |event, window, cx| on_close(event, window, cx));
            }
            if let Some(label) = config.a11y_label.clone().or_else(|| config.title.clone()) {
                host = host.accessibility_label(label);
            }
            host = host.host_id(id.clone());
            host.into_any_element()
        }};
    }

    let host = if alert {
        finish!(
            gpui_base::AlertDialog::new(cx)
                .trap_focus(is_open)
                .on_open_change(report)
                .focus_handle(panel_focus)
                .when_some(backdrop, |host, backdrop| host.backdrop(backdrop))
                .popup(popup)
                .close_on_escape(false)
        )
    } else {
        finish!(
            gpui_base::Dialog::new(cx)
                .on_open_change(report)
                .focus_handle(panel_focus)
                .aria_modal(modal)
                .non_modal_layout(non_modal)
                .close_on_backdrop_press(modal)
                .trap_focus(modal && is_open)
                .when_some(backdrop, |host, backdrop| host.backdrop(backdrop))
                .popup(popup)
        )
    };

    // Reuse the host layout and element IDs through exit. The inert scope
    // follows its deferred draw, so the page is interactive as soon as open
    // becomes false, even while the card and scrim are still visible.
    if is_open {
        slot.child(host).into_any_element()
    } else {
        slot.child(Inert::new(host)).into_any_element()
    }
}

#[cfg(test)]
mod tests;
