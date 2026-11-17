//! Fluent 2 `Badge`, `ProgressBar`, `Spinner` and the tooltip surfaces.

use fluent_core::gpui_compat::StyledExt as _;
use std::time::{Duration, Instant};

use crate::Icon;
use fluent_core::gpui_compat::{
    App, Context, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div, px, relative,
};
use fluent_core::spec::feedback::{
    self, BadgeAppearance, BadgeColor, BadgeShape, BadgeSize, ProgressAppearance, SpinnerSize,
};
use fluent_icons::FluentIcon;
use fluent_theme::FluentTheme;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, AnyView, AppContext as _, ElementId, InteractiveElement as _, PathBuilder, Render,
    StatefulInteractiveElement as _, canvas, point,
};

/// Where a badge's icon sits relative to its text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeIconPosition {
    #[default]
    Before,
    After,
}

/// A Fluent 2 badge.
#[derive(IntoElement)]
pub struct Badge {
    text: Option<SharedString>,
    appearance: BadgeAppearance,
    color: BadgeColor,
    size: BadgeSize,
    shape: BadgeShape,
    icon: Option<FluentIcon>,
    icon_position: BadgeIconPosition,
    element_id: Option<ElementId>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Badge {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: Some(text.into()),
            appearance: BadgeAppearance::Filled,
            color: BadgeColor::Brand,
            size: BadgeSize::Medium,
            shape: BadgeShape::Circular,
            icon: None,
            icon_position: BadgeIconPosition::Before,
            element_id: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// A badge with no text: the 6px dot size upstream draws for status
    /// indicators. It is a shape, not a counter, so a value-less badge cannot
    /// announce a number.
    pub fn dot() -> Self {
        Self {
            text: None,
            size: BadgeSize::Tiny,
            ..Self::new("")
        }
    }

    pub fn appearance(mut self, appearance: BadgeAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: BadgeShape) -> Self {
        self.shape = shape;
        self
    }

    /// A decorative icon rendered at the size's icon slot (6px on the dot
    /// sizes up to 20px on extra-large), before or after the text. Icon-only
    /// badges need a label so the meaning is not carried by the glyph alone.
    pub fn icon(mut self, icon: FluentIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn icon_position(mut self, icon_position: BadgeIconPosition) -> Self {
        self.icon_position = icon_position;
        self
    }

    /// Accessible name announced by assistive technology. Badges never take
    /// focus, so this is the only way their text reaches a screen reader.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Pin this badge's accessibility node to an explicit element id.
    ///
    /// A badge without one takes its identity from where it sits in the tree,
    /// so two badges showing the same text still publish two nodes. Pass an id
    /// when the badge must keep the same node across reorders; the caller then
    /// owns its uniqueness.
    pub fn element_id(mut self, id: impl Into<ElementId>) -> Self {
        self.element_id = Some(id.into());
        self
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let spec = feedback::badge(&theme, self.appearance, self.color, self.size, self.shape);
        let text = self.text.filter(|text| !text.is_empty());
        // Equal names still have distinct positions; changing the label does not
        // replace the node. Explicit application-owned identity takes precedence.
        let id = self.element_id.or_else(|| {
            self.label
                .as_ref()
                .map(|_| crate::identity::at("badge", window))
        });
        BadgeParts {
            spec,
            text,
            icon: self.icon,
            icon_position: self.icon_position,
            id,
            label: self.label,
            style: self.style,
        }
        .render(&theme)
    }
}

/// A Fluent 2 counter badge: the numeral form, hiding itself at zero and
/// clamping at the overflow count ("99+").
#[derive(IntoElement)]
pub struct CounterBadge {
    count: u32,
    overflow_count: u32,
    show_zero: bool,
    dot: bool,
    appearance: BadgeAppearance,
    color: BadgeColor,
    size: BadgeSize,
    shape: BadgeShape,
    element_id: Option<ElementId>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl CounterBadge {
    pub fn new(count: u32) -> Self {
        Self {
            count,
            overflow_count: 99,
            show_zero: false,
            dot: false,
            appearance: BadgeAppearance::Filled,
            color: BadgeColor::Brand,
            size: BadgeSize::Medium,
            shape: BadgeShape::Circular,
            element_id: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Largest count shown verbatim; anything above renders as
    /// "overflow_count+".
    pub fn overflow_count(mut self, overflow_count: u32) -> Self {
        self.overflow_count = overflow_count;
        self
    }

    /// Render the zero state instead of hiding it.
    pub fn show_zero(mut self, show_zero: bool) -> Self {
        self.show_zero = show_zero;
        self
    }

    /// Render only the dot: the shape stays, the numeral does not. Upstream
    /// leaves the badge childless in that mode, so a dot still shows at zero and
    /// announces nothing unless [`Self::label`] gives it a name.
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn appearance(mut self, appearance: BadgeAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: BadgeShape) -> Self {
        self.shape = shape;
        self
    }

    /// Accessible name; defaults to the rendered count. A dot has no count to
    /// announce, so it stays decorative unless this is set.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Pin this badge's accessibility node to an explicit element id. See
    /// [`Badge::element_id`] for when that is worth doing.
    pub fn element_id(mut self, id: impl Into<ElementId>) -> Self {
        self.element_id = Some(id.into());
        self
    }
}

impl Styled for CounterBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CounterBadge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let counted = feedback::counter_text(self.count, self.overflow_count, self.show_zero);
        // Upstream hides the badge when there is no numeral to show, except in
        // dot mode, where the dot is the whole point.
        if counted.is_none() && !self.dot {
            return div().into_any_element();
        }
        let size = if self.dot { BadgeSize::Tiny } else { self.size };
        let spec = feedback::badge(&theme, self.appearance, self.color, size, self.shape);
        // The dot is a shape: the numeral must not reach the visual layer, and
        // the accessible name is a separate decision.
        let text = if self.dot {
            None
        } else {
            counted.clone().map(SharedString::from)
        };
        let label = self.label.or_else(|| {
            if self.dot {
                None
            } else {
                counted.map(SharedString::from)
            }
        });
        let id = self.element_id.or_else(|| {
            label
                .as_ref()
                .map(|_| crate::identity::at("counter-badge", window))
        });
        BadgeParts {
            spec,
            text,
            icon: None,
            icon_position: BadgeIconPosition::Before,
            id,
            label,
            style: self.style,
        }
        .render(&theme)
    }
}

/// The resolved pieces of one badge, shared by `Badge` and `CounterBadge`.
struct BadgeParts {
    spec: feedback::BadgeSpec,
    text: Option<SharedString>,
    icon: Option<FluentIcon>,
    icon_position: BadgeIconPosition,
    id: Option<ElementId>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl BadgeParts {
    /// Renders a resolved badge. Shared by Badge and CounterBadge so the two
    /// cannot drift in padding, radius or icon spacing.
    fn render(self, theme: &FluentTheme) -> AnyElement {
        let Self {
            spec,
            text,
            icon,
            icon_position,
            id,
            label,
            style,
        } = self;
        // Upstream fills the icon slot from the font-size; here the slot size is
        // explicit so the SVG box matches the size table instead of the text.
        let icon = icon.map(|icon| Icon::new(icon).size(spec.icon_size).into_any_element());
        let text = text.map(|text| text.into_any_element());

        let mut el = div()
            .flex()
            .items_center()
            .justify_center()
            .h(spec.height)
            .rounded(spec.radius)
            .border(spec.border_width)
            .border_color(spec.border)
            .bg(spec.background)
            .text_color(spec.foreground)
            .text_size(spec.font_size)
            .line_height(spec.height)
            .font_weight(theme.tokens().font_weight.semibold)
            .px(spec.padding_x);
        el = match spec.width {
            Some(width) => el.w(width),
            None => el.min_w(spec.min_width),
        };
        if icon.is_some() {
            el = el.gap(spec.icon_gap);
        }
        let (first, second) = match icon_position {
            BadgeIconPosition::Before => (icon, text),
            BadgeIconPosition::After => (text, icon),
        };
        let el = el
            .when_some(first, |el, child| el.child(child))
            .when_some(second, |el, child| el.child(child))
            .refine_style(&style);
        // Badges take no focus, so the accessible identity is attached after the
        // visual styling: the label exists for assistive tech alone. Any labelled
        // badge publishes a node; an explicit id only pins which node it is, so
        // leaving it out must not remove the node from the tree. The id has to be
        // applied first: `role` only exists on a stateful element.
        match (id, label) {
            (Some(id), Some(label)) => el
                .id(id)
                .role(gpui::accesskit::Role::Image)
                .aria_label(label)
                .into_any_element(),
            _ => el.into_any_element(),
        }
    }
}

/// A Fluent 2 progress bar.
#[derive(IntoElement)]
pub struct ProgressBar {
    value: f32,
    appearance: ProgressAppearance,
    indeterminate: bool,
    style: StyleRefinement,
}

impl ProgressBar {
    /// `value` is a percentage in 0..=100.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0., 100.),
            appearance: ProgressAppearance::Default,
            indeterminate: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn appearance(mut self, appearance: ProgressAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// An unknown-duration progress: `value` is ignored and a segment sweeps
    /// across the track on a loop.
    pub fn indeterminate(mut self) -> Self {
        self.indeterminate = true;
        self
    }
}

impl Styled for ProgressBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let spec = feedback::progress(&theme, self.appearance);

        let track = div()
            .relative()
            .h(spec.height)
            .w_full()
            .rounded(spec.radius)
            .bg(spec.track)
            .refine_style(&self.style);

        if self.indeterminate {
            // Fluent's indeterminate bar sweeps across on a loop: a fixed-width
            // segment whose insets travel from off the left edge to off the
            // right.
            //
            // The phase is read from the clock on every frame rather than from
            // `with_animation`: in this GPUI snapshot an animation's progress
            // never advances (the menu reveal hit the same wall and had to be
            // driven by time), so an animated bar would simply stand still.
            //
            // The policy is explicit for reduced motion: the same segment is
            // parked at the fixed reduced-motion inset with no loop.
            let segment = move |left_edge: f32, right_edge: f32| {
                // Clamping both edges to the track keeps the segment inside
                // without a clip, which would square off the rounded ends.
                div()
                    .absolute()
                    .left(relative(left_edge))
                    .right(relative(1.0 - right_edge))
                    .top(px(0.))
                    .bottom(px(0.))
                    .rounded(spec.radius)
                    .bg(spec.bar)
            };
            if !feedback::indeterminate_animation_allowed(cx.reduce_motion()) {
                let (left_edge, right_edge) = feedback::indeterminate_segment_reduced_insets();
                return track
                    .child(segment(left_edge, right_edge))
                    .into_any_element();
            }
            let id = ElementId::Name(format!("progress-{:?}", self.appearance).into());
            let phase = loop_phase(window, cx, &id, INDETERMINATE_PERIOD);
            let (left_edge, right_edge) = feedback::indeterminate_segment_insets(phase);
            return track
                .child(segment(left_edge, right_edge))
                .into_any_element();
        }

        track
            .child(
                div()
                    .h_full()
                    .w(relative(self.value / 100.0))
                    .rounded(spec.radius)
                    .bg(spec.bar),
            )
            .into_any_element()
    }
}

/// How long one indeterminate sweep takes.
///
/// Approximation: the upstream stylesheet does not publish this period as a
/// token, and no official recording has been measured yet. The value is kept
/// from the previous implementation so the change under review only alters
/// whether the bar moves at all.
const INDETERMINATE_PERIOD: Duration = Duration::from_millis(2000);

/// The phase (0..1) of a looping animation, driven by the wall clock.
///
/// Each id keeps its own start instant, so two spinners that appear at
/// different times are not forced into the same phase — matching CSS, where an
/// animation starts when its element is created. Every frame that is still
/// animating asks for the next one; without that request a `RenderOnce`
/// component would be painted once and never again.
fn loop_phase(window: &mut Window, cx: &mut App, id: &ElementId, period: Duration) -> f32 {
    let state = window.use_keyed_state(id.clone(), cx, |_, _| LoopStart(None));
    let now = cx.background_executor().now();
    let start = match state.read(cx).0 {
        Some(start) => start,
        None => {
            state.update(cx, |slot, _| slot.0 = Some(now));
            now
        }
    };
    window.request_animation_frame();
    let elapsed = now.saturating_duration_since(start).as_secs_f32();
    (elapsed / period.as_secs_f32()).fract()
}

/// Start instant of a looping animation, stored per element id.
struct LoopStart(Option<Instant>);

/// A Fluent 2 spinner: a stroked ring with a sweeping brand arc.
#[derive(IntoElement)]
pub struct Spinner {
    id: Option<ElementId>,
    size: SpinnerSize,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            id: None,
            size: SpinnerSize::Medium,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// An explicit element id. Only needed when the derived default
    /// (`spinner-{size}-{label}`) could collide, e.g. two spinners that share
    /// both size and label.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Accessible name announced by assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Spinner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let spec = feedback::spinner(&theme, self.size);

        // `div()` becomes a StatefulInteractiveElement once it carries an id;
        // the id is also what accesskit needs before `role`/`aria_label`
        // produce a node. A shared literal id would collide when more than one
        // spinner is on screen, so the default derives from size + label and
        // callers can still override with `Spinner::id`.
        let id = self
            .id
            .unwrap_or_else(|| spinner_element_id(self.size, self.label.as_ref()));
        let mut el = div()
            .id(id.clone())
            .size(spec.diameter)
            .role(gpui::accesskit::Role::ProgressIndicator);
        if let Some(label) = self.label {
            el = el.aria_label(label);
        }
        let el = el.refine_style(&self.style);

        // The phase comes from the clock, not from `with_animation`: in this
        // GPUI snapshot an animation's progress never advances, so the ring
        // used to be painted once and never move again.
        let (start, sweep) = if feedback::spinner_animation_allowed(cx.reduce_motion()) {
            let ease = theme.tokens().curve.easy_ease;
            let phase = loop_phase(window, cx, &id, feedback::SPINNER_PERIOD);
            feedback::spinner_arc(phase, ease)
        } else {
            // Reduced motion freezes the ring on the static two-thirds arc.
            // Upstream only slows the ring here (1.5s -> 1.8s) but keeps
            // turning it; an object that never stops moving is exactly what
            // the preference exists to suppress.
            feedback::spinner_reduced_arc()
        };

        el.child(
            // A canvas has no intrinsic size: without this it gets the parent's
            // width and zero height, and `paint_spinner` returns early on a
            // zero radius — the ring would never be painted at all.
            canvas(
                move |_, _, _| (),
                move |bounds, _, window, _| paint_spinner(bounds, spec, start, sweep, window),
            )
            .size_full(),
        )
        .into_any_element()
    }
}

/// Paints the track ring and the indicator arc.
///
/// `start` and `sweep` are degrees clockwise from 12 o'clock, both resolved by
/// [`fluent_core::spec::feedback::spinner_arc`] so the shape stays on the
/// measured upstream keyframes instead of being re-derived here.
fn paint_spinner(
    bounds: gpui::Bounds<Pixels>,
    spec: feedback::SpinnerSpec,
    start: f32,
    sweep: f32,
    window: &mut Window,
) {
    let center = bounds.center();
    let radius = (bounds.size.width.min(bounds.size.height) - spec.stroke_width) / 2.0;
    if radius <= px(0.) {
        return;
    }

    // Track: a full stroked circle drawn as two half arcs.
    let mut track = PathBuilder::stroke(spec.stroke_width);
    let right = point(center.x + radius, center.y);
    let left = point(center.x - radius, center.y);
    track.move_to(right);
    track.arc_to(point(radius, radius), px(0.), true, true, left);
    track.arc_to(point(radius, radius), px(0.), true, true, right);
    if let Ok(path) = track.build() {
        window.paint_path(path, spec.track);
    }

    // Indicator: an arc that both turns and stretches. The sweep changes every
    // frame, so the large-arc flag has to follow it; hard-coding it would make
    // the ring snap the moment the arc passed 180 degrees.
    let (sx, sy) = circle_point(start);
    let (ex, ey) = circle_point(start + sweep);
    let mut arc = PathBuilder::stroke(spec.stroke_width);
    arc.move_to(point(center.x + radius * sx, center.y + radius * sy));
    arc.arc_to(
        point(radius, radius),
        px(0.),
        sweep > 180.0,
        true,
        point(center.x + radius * ex, center.y + radius * ey),
    );
    if let Ok(path) = arc.build() {
        window.paint_path(path, spec.indicator);
    }
}

/// Point on a unit circle at `degrees` clockwise from 12 o'clock (y down).
fn circle_point(degrees: f32) -> (f32, f32) {
    let rad = degrees.to_radians();
    (rad.sin(), -rad.cos())
}

/// Default element id: `spinner-{size}-{label}`.
///
/// Pure so callers can predict it; `Spinner::id` overrides. Two spinners that
/// share both size and label still collide, which is why the explicit builder
/// exists.
fn spinner_element_id(size: SpinnerSize, label: Option<&SharedString>) -> ElementId {
    let name = match label {
        Some(label) if !label.is_empty() => {
            format!("spinner-{size:?}-{}", label.as_ref())
        }
        _ => format!("spinner-{size:?}"),
    };
    ElementId::Name(name.into())
}

/// The Fluent 2 avatar lives in [`crate::avatar`]; the re-export keeps the old
/// `feedback::Avatar` path working.
pub use crate::avatar::Avatar;

/// The Fluent tooltip surface. Rendered by [`TooltipView`] and reusable as a
/// static preview.
#[derive(IntoElement)]
pub struct TooltipSurface {
    text: SharedString,
}

impl TooltipSurface {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl RenderOnce for TooltipSurface {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let spec = feedback::tooltip(&theme);
        div()
            .bg(spec.background)
            .text_color(spec.foreground)
            .text_size(spec.font_size)
            .line_height(spec.line_height)
            .px(spec.padding_x)
            .pt(spec.padding_top)
            .pb(spec.padding_bottom)
            .rounded(spec.radius)
            .max_w(spec.max_width)
            .shadow(spec.shadow.to_vec())
            .child(self.text)
    }
}

/// The tooltip view GPUI instantiates for `InteractiveElement::tooltip`.
pub struct TooltipView {
    text: SharedString,
}

impl TooltipView {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl Render for TooltipView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        TooltipSurface::new(self.text.clone())
    }
}

/// Builds the closure expected by `InteractiveElement::tooltip`.
///
/// ```ignore
/// div().id("save").tooltip(tooltip("Save document")).child(button)
/// ```
pub fn tooltip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |_, cx| cx.new(|_| TooltipView { text: text.clone() }).into()
}

#[cfg(test)]
mod tests;
