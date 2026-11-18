//! Fluent 2 `Breadcrumb`.
//!
//! Geometry and colours come from [`fluent_core::spec::breadcrumb`]; this file
//! only lays the trail out and owns the pointer and keyboard model.
//!
//! The trail follows `@fluentui/react-breadcrumb@9.4.8`: a `<nav>` wrapping a
//! list, one slot per crumb with a chevron before every crumb except the first,
//! and a trailing crumb that is the current page. Upstream marks that crumb with
//! `aria-current="page"` and `aria-disabled="true"`; this snapshot's `Div` has
//! no `aria_current`, so the current crumb is rendered as an unfocusable label
//! instead: it keeps `fontWeightSemibold`, paints no hover or pressed fill, and
//! never runs a handler. The pointer model is the upstream subtle button:
//! transparent at rest, `subtleBackgroundHover` / `subtleBackgroundPressed` with
//! neutral label and brand icon foregrounds in those states, and a focus ring
//! only for keyboard focus. Bundled icons also switch to their filled artwork
//! while hovered or pressed.
//!
//! Crumbs are rendered directly rather than with [`crate::Button`] because the
//! crumb must honour `min-width: unset`: the button component keeps Fluent's
//! 64 / 96 DIP minimum, which would make a short trail far wider than the
//! design. See `docs/subsystems/breadcrumb.md`.

use fluent_core::gpui_compat::StyledExt as _;
use fluent_core::gpui_compat::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window,
    div, px,
};
use fluent_core::spec::breadcrumb::{self, BreadcrumbSize};
use fluent_icons::{FluentIcon, IconStyle};
use fluent_theme::FluentTheme;
use gpui::{BoxShadow, MouseButton, point};

use crate::icon::Icon;

/// Runs when a clickable crumb is activated by pointer or keyboard.
pub type CrumbClick = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// The artwork in front of a crumb's label.
///
/// The library keeps a small enum of glyphs for the components that need one,
/// and the catalog holds every Fluent System Icon by name. A crumb may want
/// either: `Home` is built in, `calendar_month` is only in the catalog.
#[derive(Clone, Copy)]
enum CrumbMark {
    Glyph(FluentIcon),
    Named(&'static str),
    Bundled(&'static str),
}

/// One step of the trail.
pub struct BreadcrumbItem {
    label: SharedString,
    mark: Option<CrumbMark>,
    current: bool,
    disabled: bool,
    on_click: Option<CrumbClick>,
}

impl BreadcrumbItem {
    /// A crumb with a label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            mark: None,
            current: false,
            disabled: false,
            on_click: None,
        }
    }

    /// An icon before the label, the way `BreadcrumbButton` takes `icon`.
    pub fn icon(mut self, icon: FluentIcon) -> Self {
        self.mark = Some(CrumbMark::Glyph(icon));
        self
    }

    /// Any catalog icon before the label, by snake_case name.
    ///
    /// This is the same artwork `Icon::named` draws; it exists here so a trail
    /// can use an icon the component set does not happen to include. A name
    /// that is not in the catalog draws nothing and keeps the slot empty, so a
    /// typo shows up as a missing icon rather than as a different one.
    pub fn icon_named(mut self, name: &'static str) -> Self {
        self.mark = Some(CrumbMark::Named(name));
        self
    }

    /// Uses a catalog icon pair, like Fluent's `bundleIcon(Filled, Regular)`.
    ///
    /// Clickable crumbs show the regular artwork at rest and the filled artwork
    /// when hovered or pressed. If only one 20px style exists, it is used for
    /// both states. Unknown names draw nothing.
    pub fn icon_named_bundled(mut self, name: &'static str) -> Self {
        self.mark = Some(CrumbMark::Bundled(name));
        self
    }

    /// Marks this crumb as the page the trail ends on.
    ///
    /// The current crumb is semibold, is not a tab stop, and never paints a
    /// hover or pressed fill, matching the upstream `current` variant.
    pub fn current(mut self) -> Self {
        self.current = true;
        self
    }

    /// Disables the crumb without making it the current one.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Runs when the crumb is clicked or activated from the keyboard.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl From<&str> for BreadcrumbItem {
    fn from(label: &str) -> Self {
        Self::new(label)
    }
}

impl From<SharedString> for BreadcrumbItem {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// A trail of crumbs, ending on the current page.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: SharedString,
    size: BreadcrumbSize,
    items: Vec<BreadcrumbItem>,
    divider: FluentIcon,
    label: SharedString,
    style: StyleRefinement,
}

impl Breadcrumb {
    /// A trail with a required element id.
    ///
    /// The id prefixes every crumb's element id, so a page can name two trails
    /// without their crumbs sharing accessibility nodes.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: Default::default(),
            items: Vec::new(),
            divider: FluentIcon::ChevronRight,
            label: SharedString::from("Breadcrumb"),
            style: StyleRefinement::default(),
        }
    }

    /// Crumb size: 24, 32 or 40 DIP tall.
    pub fn size(mut self, size: BreadcrumbSize) -> Self {
        self.size = size;
        self
    }

    /// Appends one crumb.
    pub fn item(mut self, item: impl Into<BreadcrumbItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Replaces the chevron between crumbs.
    pub fn divider(mut self, icon: FluentIcon) -> Self {
        self.divider = icon;
        self
    }

    /// The accessible name of the navigation landmark.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Overrides the resolved style, as every component in this crate does.
    pub fn refine_style(mut self, style: &StyleRefinement) -> Self {
        self.style = style.clone();
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let spec = breadcrumb::spec(&theme, self.size);
        let metrics = spec.metrics;
        let colors = spec.colors;
        let ring_span = px(f32::from(theme.tokens().stroke_width.thick));

        let trail_id = ElementId::Name(SharedString::from(format!("{}-trail", self.id)));
        let mut trail = div().id(trail_id).flex().items_center();
        trail = trail.role(Role::List);

        for (index, item) in self.items.into_iter().enumerate() {
            let BreadcrumbItem {
                label: text,
                mark,
                current,
                disabled,
                on_click,
            } = item;

            let slot_id = ElementId::Name(SharedString::from(format!("{}-slot-{index}", self.id)));
            let mut slot = div().id(slot_id).flex().items_center();
            slot = slot.role(Role::ListItem);

            if index > 0 {
                let divider = Icon::new(self.divider)
                    .size(metrics.divider_size)
                    .color(colors.foreground);
                // The chevron is decoration: a screen reader should read the
                // crumb labels, not "chevron right" between each pair.
                let divider_id =
                    ElementId::Name(SharedString::from(format!("{}-divider-{index}", self.id)));
                slot = slot.child(div().id(divider_id).flex().aria_hidden(true).child(divider));
            }

            let weight = if current {
                spec.weights.current
            } else {
                spec.weights.item
            };

            // A crumb tints its icon and its label together. The icon keeps an
            // explicit colour because GPUI applies `.hover()`/`.active()` while
            // painting, after the SVG was already built, so an inherited colour
            // would stay at the resting value while the label changed.
            let inert_colour = if disabled {
                colors.disabled_foreground
            } else {
                colors.foreground
            };
            let clickable = !current && !disabled && on_click.is_some();
            let flags = if clickable {
                Some((
                    crate::interaction::flag(
                        ElementId::Name(SharedString::from(format!("{}-hover-{index}", self.id))),
                        window,
                        cx,
                    ),
                    crate::interaction::flag(
                        ElementId::Name(SharedString::from(format!("{}-press-{index}", self.id))),
                        window,
                        cx,
                    ),
                ))
            } else {
                None
            };
            let (hovered, pressed) = flags
                .as_ref()
                .map(|(hover, press)| (*hover.read(cx), *press.read(cx)))
                .unwrap_or((false, false));
            let colour = if !clickable {
                inert_colour
            } else if pressed {
                colors.pressed_foreground
            } else if hovered {
                colors.hover_foreground
            } else {
                colors.foreground
            };

            // Subtle buttons keep neutral labels but give their icons a brand
            // foreground on hover/press. SVGs need that colour explicitly.
            let icon_colour = if !clickable {
                inert_colour
            } else if pressed {
                colors.pressed_icon_foreground
            } else if hovered {
                colors.hover_icon_foreground
            } else {
                colors.foreground
            };

            let mut crumb = div()
                .flex()
                .items_center()
                .h(metrics.height)
                .px(metrics.padding_x)
                .rounded(metrics.radius)
                .text_size(metrics.font_size)
                .line_height(metrics.line_height)
                .font_weight(weight)
                .text_color(colour);

            if let Some(mark) = mark {
                let art = match mark {
                    CrumbMark::Glyph(glyph) => Icon::new(glyph),
                    CrumbMark::Named(name) => Icon::named(name),
                    CrumbMark::Bundled(name) => {
                        let (preferred, alternate) = if hovered || pressed {
                            (IconStyle::Filled, IconStyle::Regular)
                        } else {
                            (IconStyle::Regular, IconStyle::Filled)
                        };
                        let style = if fluent_icons::svg(name, preferred).is_some() {
                            preferred
                        } else {
                            alternate
                        };
                        Icon::named(name).style(style)
                    }
                };
                crumb = crumb
                    .gap(metrics.icon_gap)
                    .child(art.size(metrics.icon_size).color(icon_colour));
            }

            crumb = crumb.child(text.clone());

            let element: AnyElement = match (flags, on_click) {
                (Some((hover_flag, press_flag)), Some(click)) => {
                    let crumb_id =
                        ElementId::Name(SharedString::from(format!("{}-crumb-{index}", self.id)));

                    let focus: FocusHandle = window
                        .use_keyed_state(
                            SharedString::from(format!("{}-focus-{index}", self.id)),
                            cx,
                            |_, cx| cx.focus_handle().tab_stop(true),
                        )
                        .read(cx)
                        .clone();

                    let hover = colors.hover_background;
                    let pressed_background = colors.pressed_background;
                    let ring_colour = colors.focus_ring;
                    let hover_enter = hover_flag.clone();
                    let hover_leave = hover_flag.clone();
                    let press_down = press_flag.clone();
                    let press_up = press_flag.clone();
                    let press_cancel = press_flag.clone();

                    crumb
                        .id(crumb_id)
                        .role(Role::Link)
                        .aria_label(text)
                        .tab_stop(true)
                        .track_focus(&focus)
                        .cursor_pointer()
                        .hover(move |style| style.bg(hover))
                        .active(move |style| style.bg(pressed_background))
                        .on_hover(move |value, _, cx| {
                            crate::interaction::set(&hover_enter, *value, cx);
                        })
                        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                            crate::interaction::set(&press_down, true, cx);
                        })
                        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                            crate::interaction::set(&press_up, false, cx);
                        })
                        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                            crate::interaction::set(&press_cancel, false, cx);
                        })
                        .on_mouse_down_out(move |_, _, cx| {
                            crate::interaction::set(&hover_leave, false, cx);
                        })
                        .on_click(move |_, window, cx| click(window, cx))
                        .focus_visible(move |style| {
                            // A paint-only ring keeps the crumb and the rest of
                            // the trail in place when keyboard focus arrives.
                            style.shadow(vec![BoxShadow {
                                color: ring_colour,
                                offset: point(px(0.), px(0.)),
                                blur_radius: px(0.),
                                spread_radius: ring_span,
                                inset: true,
                            }])
                        })
                        .into_any_element()
                }
                // The current crumb, a disabled crumb and a crumb without a
                // handler are all inert: no tab stop, no fill, no handler.
                _ => crumb.into_any_element(),
            };
            slot = slot.child(element);
            trail = trail.child(slot);
        }

        div()
            .id(ElementId::Name(self.id.clone()))
            .flex()
            .items_center()
            .role(Role::Navigation)
            .aria_label(self.label)
            .child(trail)
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests;
