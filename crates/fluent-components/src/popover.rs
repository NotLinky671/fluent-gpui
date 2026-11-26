//! Fluent 2 `Popover`.
//!
//! The trigger publishes its window-space bounds during prepaint. A deferred
//! positioner reads those bounds later in the **same frame**, placing the panel
//! above the normal tree without inheriting its clipping. Reading the anchor in
//! `render` instead would make the panel lag behind its trigger during scrolling.

use fluent_core::gpui_compat::StyledExt as _;
use fluent_core::gpui_compat::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window, div,
};
use fluent_core::spec::feedback;
use fluent_theme::FluentTheme;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AvailableSpace, Bounds, Display, Div, Element, GlobalElementId, Hitbox, InspectorElementId,
    LayoutId, Pixels, Point, Position, Size, Style, deferred, point, px, size,
};

use std::{cell::Cell, cell::RefCell, rc::Rc};

/// Shared only by the trigger and its panel for one rendered element tree.
/// Both callbacks run during prepaint, so no cross-frame state is necessary.
type TriggerBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

/// Current painted hitbox, including ancestor masks and higher-priority overlays.
pub(crate) type PanelHitbox = Rc<RefCell<Option<Hitbox>>>;

struct PublishedPanel {
    element: Div,
    hitbox: PanelHitbox,
}

impl IntoElement for PublishedPanel {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for PublishedPanel {
    type RequestLayoutState = <Div as Element>::RequestLayoutState;
    type PrepaintState = Option<Hitbox>;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.element)
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        self.element.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.element.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let hitbox = self
            .element
            .prepaint(id, inspector_id, bounds, state, window, cx);
        *self.hitbox.borrow_mut() = hitbox.clone();
        hitbox
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element
            .paint(id, inspector_id, bounds, state, hitbox, window, cx);
    }
}

/// Painted window bounds of content-owned overlays that belong to the same
/// floating surface, indexed by depth from the panel.
///
/// A submenu extends past the popover panel's own bounds, so the panel hitbox
/// alone would call a press on it "outside" and dismiss the overlay. Content that
/// paints beyond the panel publishes its regions here; entries are `None` until
/// that depth has been painted and are rebuilt each render.
pub(crate) type InteriorRegions = Rc<RefCell<Vec<Option<Bounds<Pixels>>>>>;

/// Decides whether an outside press should be ignored instead of dismissing.
///
/// A surface that re-anchors on its own right press must not be closed by the
/// dismissal that same press would otherwise trigger. Callers that install
/// nothing keep the plain "any press outside dismisses" behaviour. The window
/// lets a filter query the actual hitbox instead of guessing from a rectangle.
pub type OutsidePressFilter = Rc<dyn Fn(&gpui::MouseDownEvent, &Window) -> bool>;

/// Direction requested by a Tab close. `Dismiss` carries no direction, so the
/// menu emits a dedicated action and the popover consumes it once, after the
/// panel has left the frame.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TabHandoff {
    Next,
    Prev,
}

/// A window-space point the panel hangs from instead of a trigger's bounds.
///
/// A context menu has no trigger element: it opens where the press happened, so
/// the press writes the point and the deferred positioner reads it in the same
/// frame the panel is measured.
pub type PointAnchor = Rc<Cell<Option<Point<Pixels>>>>;

struct PopoverPositioner {
    trigger_bounds: TriggerBounds,
    /// Set for a point-anchored surface; wins over `trigger_bounds`.
    anchor_point: Option<PointAnchor>,
    /// Written back during prepaint so the panel's own mouse-out handler knows
    /// where the surface ended up.
    panel_bounds: TriggerBounds,
    panel: AnyElement,
    geometry: fluent_core::spec::popover::PopoverSpec,
    placement: TriggerPlacement,
    min_anchor_width: Option<Pixels>,
}

#[derive(Clone, Copy, Default)]
enum TriggerPlacement {
    #[default]
    BelowStart,
    PreferBelowStart,
    BelowEnd,
}

/// Clamp against the inset viewport from the outset, rather than applying the
/// margin only after crossing the window edge (which introduces an 8px jump).
fn panel_origin(
    trigger: Bounds<Pixels>,
    panel_size: Size<Pixels>,
    viewport: Size<Pixels>,
    margin: Pixels,
    gap: Pixels,
    placement: TriggerPlacement,
) -> Point<Pixels> {
    let fit = |desired: Pixels, panel: Pixels, viewport: Pixels| {
        desired.clamp(margin, (viewport - panel - margin).max(margin))
    };
    let (x, y) = match placement {
        TriggerPlacement::BelowStart => (trigger.left(), trigger.bottom() + gap),
        TriggerPlacement::PreferBelowStart | TriggerPlacement::BelowEnd => {
            let below = trigger.bottom() + gap;
            let above = trigger.top() - gap - panel_size.height;
            let y = if below + panel_size.height > viewport.height - margin && above >= margin {
                above
            } else {
                below
            };
            let x = match placement {
                TriggerPlacement::BelowEnd => trigger.right() - panel_size.width,
                _ => trigger.left(),
            };
            (x, y)
        }
    };
    point(
        fit(x, panel_size.width, viewport.width),
        fit(y, panel_size.height, viewport.height),
    )
}

impl IntoElement for PopoverPositioner {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for PopoverPositioner {
    type RequestLayoutState = Option<LayoutId>;
    type PrepaintState = bool;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        // Only matching surfaces wait for the measured trigger before layout.
        let panel_layout = self
            .min_anchor_width
            .is_none()
            .then(|| self.panel.request_layout(window, cx));
        let layout = window.request_layout(
            Style {
                position: Position::Absolute,
                display: Display::Flex,
                ..Style::default()
            },
            panel_layout,
            cx,
        );
        (layout, panel_layout)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        panel_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        // Deferred prepaint runs after the trigger's measurement callback. Do
        // not capture a copy of these bounds in render/request_layout.
        let pointer = self.anchor_point.as_ref().and_then(|point| point.get());
        let trigger = self.trigger_bounds.get();
        let margin = self.geometry.viewport_margin + window.client_inset().unwrap_or_default();
        let panel = if let Some(min_width) = self.min_anchor_width {
            let Some(trigger) = trigger else {
                return false;
            };
            let available = (window.viewport_size().width - margin - margin).max(px(0.));
            let width = trigger.size.width.max(min_width).min(available);
            let size = self.panel.layout_as_root(
                size(AvailableSpace::Definite(width), AvailableSpace::MinContent),
                window,
                cx,
            );
            Bounds::new(window.pixel_snap_point(window.element_offset()), size)
        } else {
            window.layout_bounds(panel_layout.expect("normal panel requested layout"))
        };
        let origin = match (pointer, trigger) {
            (Some(pointer), _) => fluent_core::spec::menu::context_menu_origin(
                pointer,
                panel.size,
                window.viewport_size(),
                margin,
            ),
            (None, Some(trigger)) => panel_origin(
                trigger,
                panel.size,
                window.viewport_size(),
                margin,
                self.geometry.anchor_gap,
                self.placement,
            ),
            (None, None) => return false,
        };
        // layout_bounds includes the pixel-snapped ancestor scroll offset.
        // Replace that offset, preserving GPUI's physical-pixel snapping rather
        // than rounding a relative displacement to whole logical pixels.
        let offset = window.pixel_snap_point(window.element_offset()) + origin - panel.origin;
        self.panel_bounds.set(Some(Bounds::new(origin, panel.size)));
        window.with_absolute_element_offset(offset, |window| self.panel.prepaint(window, cx));
        true
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _panel_layout: &mut Self::RequestLayoutState,
        positioned: &mut bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        if *positioned {
            self.panel.paint(window, cx);
        }
    }
}

/// Called with the new open state whenever the popover shows or hides.
pub type OpenChangeHandler = std::rc::Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A Fluent 2 popover: a floating panel anchored below a trigger.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<AnyElement>,
    stretch_trigger_height: bool,
    placement: TriggerPlacement,
    content: Option<AnyElement>,
    /// Whether `Popover` draws the panel surface, or the content brings its own.
    draw_surface: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChangeHandler>,
    focus: Option<gpui::FocusHandle>,
    /// Focus to fall back to when the panel closes and nothing owned focus when
    /// it opened, so the keyboard never strands on an unmounted panel.
    restore_focus: Option<gpui::FocusHandle>,
    /// A point the panel hangs from instead of the trigger's measured bounds.
    anchor_point: Option<PointAnchor>,
    /// Extra window-space regions owned by the content but part of this floating
    /// surface. Used only for the outside-press test, never for placement.
    interior: Option<InteriorRegions>,
    outside_press: Option<OutsidePressFilter>,
    min_anchor_width: Option<Pixels>,
    panel_hitbox: Option<PanelHitbox>,
    style: StyleRefinement,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            stretch_trigger_height: false,
            placement: TriggerPlacement::default(),
            content: None,
            draw_surface: true,
            open: None,
            default_open: false,
            on_open_change: None,
            focus: None,
            restore_focus: None,
            anchor_point: None,
            interior: None,
            outside_press: None,
            min_anchor_width: None,
            panel_hitbox: None,
            style: StyleRefinement::default(),
        }
    }

    /// The element that toggles the popover.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Pass a flex row’s height through every in-flow trigger wrapper. The
    /// out-of-flow panel cannot affect the trigger’s height.
    pub(crate) fn stretch_trigger_height(mut self) -> Self {
        self.stretch_trigger_height = true;
        self
    }

    /// Align the panel to the trigger’s trailing edge, with no vertical gap.
    pub(crate) fn below_end(mut self) -> Self {
        self.placement = TriggerPlacement::BelowEnd;
        self
    }

    /// Anchors the panel to a window-space point instead of the trigger.
    ///
    /// The positioner reads the point during prepaint, so the caller can write
    /// it in the same frame as the press and the panel opens exactly there,
    /// with no frame at the old position.
    pub fn anchor_point(mut self, anchor: PointAnchor) -> Self {
        self.anchor_point = Some(anchor);
        self
    }

    /// The floating panel's body.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Ignore an outside press that this returns true for.
    /// The filter receives the event and window to query the actual hitbox.
    ///
    /// A surface that re-anchors on the press it received inside its own
    /// attached area needs this: the dismissal runs before the press reaches
    /// the area, so without it the panel would close and reopen, reporting
    /// `false` then `true` for what the user sees as one move.
    pub fn ignore_outside_press(mut self, filter: OutsidePressFilter) -> Self {
        self.outside_press = Some(filter);
        self
    }

    /// Whether `Popover` draws the panel surface behind the content.
    ///
    /// Panels that bring their own surface ([`Menu`](crate::Menu) does) must turn
    /// this off: otherwise the panel padding, radius, background and shadow stack
    /// a second card around the content and inset its rows.
    pub fn draw_panel_surface(mut self, draw: bool) -> Self {
        self.draw_surface = draw;
        self
    }

    pub(crate) fn match_trigger_width(mut self, min_width: Pixels) -> Self {
        self.min_anchor_width = Some(min_width);
        self.placement = TriggerPlacement::PreferBelowStart;
        self
    }

    pub(crate) fn publish_panel_hitbox(mut self, hitbox: PanelHitbox) -> Self {
        self.panel_hitbox = Some(hitbox);
        self
    }

    /// Controlled open state: the caller owns it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Uncontrolled initial state.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Focus handle used for keyboard dismissal.
    ///
    /// Escape only reaches the popover while focus is inside it, so an overlay
    /// must own a focus handle to be dismissable from the keyboard.
    pub fn track_focus(mut self, focus: &gpui::FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Focus to return to when the panel closes and nothing else had focus.
    ///
    /// The panel remembers what owned focus when it opened and gives it back on
    /// close. A trigger that can be opened by a click before anything is focused
    /// has no such owner; without this fallback the keyboard would be left on a
    /// panel that is about to be unmounted.
    pub fn restore_focus(mut self, focus: &gpui::FocusHandle) -> Self {
        self.restore_focus = Some(focus.clone());
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(handler));
        self
    }

    /// Adds content-owned regions that count as inside this popover.
    ///
    /// The outside-press test compares the press against the panel's own bounds.
    /// Content that paints beyond them ([`Menu`](crate::Menu)'s submenus do)
    /// publishes those painted bounds here so pressing them is not a dismissal;
    /// it does not change placement or focus handling.
    pub(crate) fn interior_regions(mut self, regions: InteriorRegions) -> Self {
        self.interior = Some(regions);
        self
    }
}

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let geometry = fluent_core::spec::popover::resolve(&theme);
        let surface = feedback::tooltip(&theme);
        let shadow = surface.shadow.to_vec();
        let draw_surface = self.draw_surface;

        let store = window.use_keyed_state(
            SharedString::from(format!("popover-open-{:?}", self.id)),
            cx,
            |_, _| self.default_open,
        );
        let is_open = self.open.unwrap_or_else(|| *store.read(cx));
        let controlled = self.open.is_some();

        let trigger_bounds = TriggerBounds::default();

        let trap_id = SharedString::from(format!("popover-trap-{:?}", self.id));
        let trigger = self.trigger.map(|trigger| trigger.into_any_element());
        let content = self.content;
        let style = self.style;
        let on_change = self.on_open_change;
        let focus = self.focus.clone();
        let self_restore = self.restore_focus.clone();

        // Focus handover. Opening moves focus into the panel and remembers what
        // had it; closing gives it back only if it is still inside, so a click
        // that focused something else is not undone.
        let tab_handoff = window.use_keyed_state(
            SharedString::from(format!("popover-tab-handoff-{:?}", self.id)),
            cx,
            |_, _| None::<TabHandoff>,
        );
        if let Some(panel_focus) = focus.as_ref() {
            let previous = window.use_keyed_state(
                SharedString::from(format!("popover-previous-focus-{:?}", self.id)),
                cx,
                |_, _| None::<gpui::FocusHandle>,
            );
            let was_open = window.use_keyed_state(
                SharedString::from(format!("popover-was-open-{:?}", self.id)),
                cx,
                |_, _| false,
            );
            let previously_open = *was_open.read(cx);
            if is_open {
                // Every close request forces a frame. If this frame still
                // shows the panel, the controlled caller rejected (or has not
                // synchronously accepted) that request; the direction belongs
                // to that request only, so it is dropped here. A later close
                // therefore restores focus without advancing.
                tab_handoff.update(cx, |slot, _| *slot = None);
                if !previously_open {
                    // A trigger that was not focused when it opened the panel
                    // still has somewhere to give the keyboard back to.
                    let current = window
                        .focused(cx)
                        .or_else(|| self_restore.as_ref().cloned());
                    previous.update(cx, |slot, _| *slot = current);
                    panel_focus.focus(window, cx);
                    was_open.update(cx, |open, _| *open = true);
                }
            } else if previously_open {
                let restore = previous.update(cx, |slot, _| slot.take());
                // Taking focus from somewhere the user has just clicked would
                // be wrong; both restoration and Tab handoff require that the
                // panel still owns focus when the close is rendered.
                let inside = panel_focus.contains_focused(window, cx);
                let direction = tab_handoff.update(cx, |slot, _| slot.take());
                let missing_restore = restore.is_none();
                if inside && let Some(handle) = restore {
                    handle.focus(window, cx);
                }
                was_open.update(cx, |open, _| *open = false);
                if inside {
                    // No saved handle means the panel was opened without a
                    // focused trigger. Leaving focus on the unmounted panel
                    // would strand it: the closed handle has no dispatch path,
                    // so even the root Tab binding stops matching. Advance to
                    // the first real stop instead; a Tab direction still wins.
                    let handoff = direction.or(missing_restore.then_some(TabHandoff::Next));
                    if let Some(direction) = handoff {
                        // `on_next_frame` runs at the start of the following
                        // frame, after this frame committed `rendered_frame`
                        // without the panel. Advancing here instead would use
                        // the still-open tab-stop map and could visit a control
                        // that is leaving.
                        window.on_next_frame(move |window, cx| match direction {
                            TabHandoff::Next => window.focus_next(cx),
                            TabHandoff::Prev => window.focus_prev(cx),
                        });
                    }
                }
            }
        }

        // One close path for every surface: record whether Tab asked for a
        // direction, flip the uncontrolled store, and report once. Escape and
        // outside presses pass `None` so they never take the handoff.
        let close_with = {
            let store = store.clone();
            let on_change = on_change.clone();
            let tab_handoff = tab_handoff.clone();
            Rc::new(
                move |direction: Option<TabHandoff>, window: &mut Window, cx: &mut App| {
                    tab_handoff.update(cx, |slot, _| *slot = direction);
                    store.update(cx, |open, cx| {
                        if *open {
                            *open = false;
                            cx.notify();
                        }
                    });
                    if let Some(handler) = on_change.as_ref() {
                        handler(false, window, cx);
                    }
                    // A controlled caller may leave its `open` prop true or
                    // unchanged. Force the frame anyway: if it still renders
                    // open, the request is dropped there; if it renders closed,
                    // the close edge consumes the direction. Never wait for a
                    // later, unrelated close to decide by time.
                    window.refresh();
                },
            ) as Rc<dyn Fn(Option<TabHandoff>, &mut Window, &mut App)>
        };

        let panel_focus = focus.clone();
        let stretch_trigger_height = self.stretch_trigger_height;
        let anchor = div()
            .when(stretch_trigger_height, |el| el.flex().items_stretch())
            .on_children_prepainted({
                let trigger_bounds = trigger_bounds.clone();
                move |children, _, _| {
                    trigger_bounds.set(children.first().copied());
                }
            })
            .child(
                div()
                    .id(self.id)
                    .when(stretch_trigger_height, |el| el.flex().items_stretch())
                    .when(is_open, |el| {
                        let dismiss = close_with.clone();
                        let next = close_with.clone();
                        let prev = close_with.clone();
                        el.on_action(move |_: &crate::Dismiss, window, cx| {
                            dismiss(None, window, cx)
                        })
                        .on_action(move |_: &crate::DismissAndFocusNext, window, cx| {
                            next(Some(TabHandoff::Next), window, cx)
                        })
                        .on_action(
                            move |_: &crate::DismissAndFocusPrev, window, cx| {
                                prev(Some(TabHandoff::Prev), window, cx)
                            },
                        )
                    })
                    .when(!controlled, |el| {
                        let store = store.clone();
                        let on_change = on_change.clone();
                        let tab_handoff = tab_handoff.clone();
                        el.on_click(move |_, window, cx| {
                            // A pointer close is not a Tab handoff, even if a
                            // controlled caller ignored an earlier Tab request.
                            tab_handoff.update(cx, |slot, _| *slot = None);
                            let mut next = false;
                            store.update(cx, |open, cx| {
                                *open = !*open;
                                next = *open;
                                cx.notify();
                            });
                            if let Some(handler) = on_change.as_ref() {
                                handler(next, window, cx);
                            }
                        })
                    })
                    // Deliberately not `track_focus`: the trigger owns its own
                    // focus node (or none), while the panel handle belongs to
                    // the panel's trap. Sharing one handle kept the registered
                    // trap "active" after close because the wrapper was still
                    // focused, so FluentRoot kept wrapping Tab.
                    .key_context(crate::OVERLAY_KEY_CONTEXT)
                    .when_some(trigger, |el, trigger| el.child(trigger)),
            );

        let anchor_point = self.anchor_point.clone();
        let panel_bounds: TriggerBounds = TriggerBounds::default();
        let close_bounds = panel_bounds.clone();
        let interior = self.interior.clone();

        div()
            .when(stretch_trigger_height, |el| el.flex().items_stretch())
            .child(anchor)
            .when(is_open, |el| {
                let mut panel = div().whitespace_nowrap();
                if draw_surface {
                    panel = panel
                        .min_w(geometry.min_width)
                        .rounded(geometry.radius)
                        .bg(surface.background)
                        .text_color(surface.foreground)
                        .p(geometry.padding)
                        .shadow(shadow);
                }
                // Blocking here is what makes "clicks inside the panel keep it
                // open" true rather than merely intended by paint order.
                panel = panel.occlude().key_context(crate::OVERLAY_KEY_CONTEXT);
                if self.min_anchor_width.is_some() {
                    panel = panel.w_full();
                }
                {
                    let close = close_with.clone();
                    let close_bounds = close_bounds.clone();
                    let close_trigger = trigger_bounds.clone();
                    let interior = interior.clone();
                    let ignore = self.outside_press.clone();
                    panel = panel.on_mouse_down_out(move |event, window, cx| {
                        // Content can extend beyond the panel's own hitbox (a
                        // menu submenu does). If the press landed on one of the
                        // regions it published, it is inside this surface: do
                        // not treat it as a dismissal.
                        let inside_content = interior.as_ref().is_some_and(|regions| {
                            regions
                                .borrow()
                                .iter()
                                .flatten()
                                .any(|bounds| bounds.contains(&event.position))
                        });
                        if inside_content {
                            return;
                        }
                        // A surface that re-anchors on its own right press asks
                        // for that press to read as a move, not a dismissal.
                        if ignore.as_ref().is_some_and(|filter| filter(event, window)) {
                            return;
                        }
                        // A press that lands on the trigger belongs to the trigger's
                        // own toggle. Closing here too would report the same press
                        // twice and reopen what the user just dismissed.
                        let on_trigger = close_bounds
                            .get()
                            .map(|panel| !panel.contains(&event.position))
                            .unwrap_or(false)
                            && close_trigger
                                .get()
                                .map(|trigger| trigger.contains(&event.position))
                                .unwrap_or(false);
                        if on_trigger {
                            return;
                        }
                        close(None, window, cx);
                    });
                }
                // Escape must work from inside the panel too: once focus moves
                // here the trigger wrapper is no longer an ancestor of the
                // focused element, so its handler cannot receive the action.
                // Tab uses the same surface but carries a handoff direction.
                {
                    let dismiss = close_with.clone();
                    let next = close_with.clone();
                    let prev = close_with.clone();
                    panel = panel
                        .on_action(move |_: &crate::Dismiss, window, cx| dismiss(None, window, cx))
                        .on_action(move |_: &crate::DismissAndFocusNext, window, cx| {
                            next(Some(TabHandoff::Next), window, cx)
                        })
                        .on_action(move |_: &crate::DismissAndFocusPrev, window, cx| {
                            prev(Some(TabHandoff::Prev), window, cx)
                        });
                }
                if let Some(content) = content {
                    panel = panel.child(content);
                }
                // With a focus handle the panel also traps Tab, so the keyboard
                // stays in the popover instead of walking into the page behind it.
                // Without one there is nothing to trap around.
                let panel: AnyElement = match panel_focus.as_ref() {
                    Some(panel_focus) => {
                        use gpui_base::FocusTrapElement as _;
                        panel.focus_trap(trap_id, panel_focus).into_any_element()
                    }
                    None => match self.panel_hitbox {
                        Some(hitbox) => PublishedPanel {
                            element: panel,
                            hitbox,
                        }
                        .into_any_element(),
                        None => panel.into_any_element(),
                    },
                };
                // Menus/popovers remain above the window caption controls (50)
                // and modal hosts (10 + layer), as gpui-base popups do.
                el.child(
                    deferred(PopoverPositioner {
                        trigger_bounds,
                        anchor_point,
                        panel_bounds,
                        panel,
                        geometry,
                        placement: self.placement,
                        min_anchor_width: self.min_anchor_width,
                    })
                    .with_priority(gpui_base::POPUP_PRIORITY),
                )
            })
            .refine_style(&style)
    }
}
#[cfg(test)]
mod dismissal_tests;

#[cfg(test)]
mod coordination_tests;
#[cfg(test)]
mod focus_probe_tests;
#[cfg(test)]
mod focus_trap_tests;
#[cfg(test)]
mod tests;
