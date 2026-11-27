//! A subtree that keeps its pixels but leaves the interaction order.
//!
//! Fluent carousels keep every slide mounted so the track can move without
//! rebuilding; the slides outside the viewport are still painted-but-clipped.
//! Those slides must not be reachable with Tab, must not answer the pointer and
//! must not appear in the accessibility tree — the `inert` attribute of HTML.
//!
//! GPUI has no per-subtree switch, so [`fluent_core::gpui_compat::Window`] gained
//! `with_inert`, which drops hit boxes, tab stops and accessibility nodes for the
//! duration of a call while leaving painting alone. The scope also covers layout,
//! when child components can render and request focus.

use fluent_core::gpui_compat::{AnyElement, App, ElementId, IntoElement, Window};
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Pixels};

/// Wraps one element so it paints normally but is invisible to the pointer, the
/// keyboard and assistive technology.
pub(crate) struct Inert(AnyElement);

impl Inert {
    /// Marks `element` and everything below it as inert.
    pub(crate) fn new(element: impl IntoElement) -> Self {
        Self(element.into_any_element())
    }
}

impl IntoElement for Inert {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Inert {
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
        (
            window.with_inert(|window| self.0.request_layout(window, cx)),
            (),
        )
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
        window.with_inert(|window| {
            self.0.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_inert(|window| self.0.paint(window, cx));
    }
}
