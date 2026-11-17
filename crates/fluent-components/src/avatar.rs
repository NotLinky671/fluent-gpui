//! Fluent 2 [Avatar]: a circular or square identity chip with initials, an
//! image, a palette colour, an active ring and a presence badge.
//!
//! The geometry and colours are resolved by [fluent_core::spec::avatar]; this
//! module only paints them. Two upstream details cannot be reproduced here and
//! are called out where they matter: the badge notch is a CSS mask (replaced by
//! the badge's own 1px page-coloured ring), and the presence glyphs are drawn
//! from primitives because the bundled icon set has no presence icons.

use std::sync::Arc;

use fluent_core::gpui_compat::StyledExt as _;

use fluent_core::spec::avatar::{
    self, AvatarActive, AvatarActiveAppearance, AvatarBadgeSpec, AvatarColor, AvatarShape,
    AvatarSize, Presence,
};
use fluent_theme::FluentTheme;
use gpui::{
    AnyElement, App, Bounds, Hsla, Image, ImageFormat, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement, PathBuilder, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement as _, StyleRefinement, Styled, StyledImage as _, Window, div, img,
    point, px,
};

use crate::Icon;
use fluent_icons::FluentIcon;

/// A Fluent 2 avatar.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    id: Option<gpui::ElementId>,
    seed: Option<SharedString>,
    size: AvatarSize,
    shape: AvatarShape,
    color: AvatarColor,
    active: AvatarActive,
    active_appearance: AvatarActiveAppearance,
    presence: Option<Presence>,
    image: Option<Arc<Image>>,
    initials: Option<SharedString>,
    style: StyleRefinement,
}

impl Avatar {
    pub fn new(name: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            id: None,
            seed: None,
            size: AvatarSize::default(),
            shape: AvatarShape::default(),
            color: AvatarColor::default(),
            active: AvatarActive::default(),
            active_appearance: AvatarActiveAppearance::default(),
            presence: None,
            image: None,
            initials: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn color(mut self, color: AvatarColor) -> Self {
        self.color = color;
        self
    }

    pub fn active(mut self, active: AvatarActive) -> Self {
        self.active = active;
        self
    }

    pub fn active_appearance(mut self, appearance: AvatarActiveAppearance) -> Self {
        self.active_appearance = appearance;
        self
    }

    pub fn presence(mut self, presence: Presence) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Shows a bitmap instead of the initials.
    pub fn image(mut self, image: Arc<Image>) -> Self {
        self.image = Some(image);
        self
    }

    /// Shows an encoded bitmap instead of the initials.
    pub fn image_bytes(mut self, format: ImageFormat, bytes: Vec<u8>) -> Self {
        self.image = Some(Arc::new(Image::from_bytes(format, bytes)));
        self
    }

    /// Overrides the derived initials; an empty override falls back to the icon.
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    /// Seeds the [AvatarColor::Colorful] hash (upstream `idForColor`);
    /// defaults to the name.
    pub fn id_for_color(mut self, seed: impl Into<SharedString>) -> Self {
        self.seed = Some(seed.into());
        self
    }

    /// The display name, which [crate::avatar_group::AvatarGroup] uses for its
    /// panel rows.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The shape, which [crate::avatar_group::AvatarGroup] needs to round its
    /// stack separator.
    pub fn avatar_shape(&self) -> AvatarShape {
        self.shape
    }

    /// Overrides the element id; the default follows the element tree position.
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Styled for Avatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Avatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let tokens = theme.tokens();
        let seed = self
            .seed
            .as_ref()
            .map(|seed| seed.as_ref())
            .unwrap_or_else(|| self.name.as_ref());
        let spec = avatar::avatar(
            &theme,
            &avatar::AvatarStyle {
                size: self.size,
                shape: self.shape,
                color: self.color,
                active: self.active,
                active_appearance: self.active_appearance,
                presence: self.presence,
                seed,
            },
        );

        let initials = match &self.initials {
            Some(initials) => initials.clone(),
            None => avatar::initials(&self.name, false, spec.first_initial_only).into(),
        };

        // Upstream's accessible name: the name, else the initials, then the
        // badge status and the active state as trailing words.
        let mut label = String::new();
        if !self.name.is_empty() {
            label.push_str(self.name.as_ref());
        } else {
            label.push_str(initials.as_ref());
        }
        if let Some(badge) = spec.badge {
            if !label.is_empty() {
                label.push(' ');
            }
            label.push_str(badge.status.label());
        }
        match self.active {
            AvatarActive::Active => label.push_str(" active"),
            AvatarActive::Inactive => label.push_str(" inactive"),
            AvatarActive::Unset => {}
        }

        // Position distinguishes repeated names and survives cached redraws.
        // An explicit application-owned id still takes precedence.
        let id = self
            .id
            .unwrap_or_else(|| crate::identity::at("avatar", window));

        let mut el = div()
            .size(spec.size)
            .rounded(spec.radius)
            .bg(spec.background)
            .text_color(spec.foreground)
            .text_size(spec.font_size)
            .font_weight(tokens.font_weight.semibold)
            .line_height(spec.size)
            .flex()
            .items_center()
            .justify_center();

        if let Some(shadow) = spec.shadow.clone() {
            el = el.shadow(shadow.to_vec());
        }
        if spec.inactive {
            el = el.opacity(0.8);
        }

        if let Some(ring) = spec.ring {
            let width = ring.width;
            let outer = px(f32::from(spec.size) + 2.0 * f32::from(width));
            // The ring is concentric with the avatar, so its corner radius has to
            // follow the resolved shape: a circle stays a circle, a square grows
            // by exactly the ring's thickness instead of becoming a circle.
            el = el.child(
                div()
                    .absolute()
                    .top(-width)
                    .left(-width)
                    .size(outer)
                    .rounded(px(spec.radius.as_f32() + width.as_f32()))
                    .border(width)
                    .border_color(ring.color),
            );
        }

        let has_image = self.image.is_some();
        if let Some(image) = self.image {
            el = el.child(
                img(image)
                    .absolute()
                    .top(px(0.))
                    .left(px(0.))
                    .size_full()
                    .rounded(spec.radius)
                    .object_fit(ObjectFit::Cover),
            );
        }

        if !has_image {
            if initials.is_empty() {
                el = el.child(
                    Icon::new(FluentIcon::Person)
                        .size(spec.icon_size)
                        .color(spec.foreground),
                );
            } else {
                el = el.child(initials);
            }
        }

        if let Some(badge) = spec.badge {
            el = el.child(render_badge(&theme, badge));
        }

        let el = el.refine_style(&self.style);
        // The accessible identity comes last: `role` only exists on a stateful
        // element, so the id has to be applied before the role and label.
        el.id(id)
            .role(gpui::accesskit::Role::Image)
            .aria_label(label)
            .into_any_element()
    }
}

/// The badge: a page-coloured ring around a status disc, with the glyph inside.
///
/// Upstream carves a notch of `badgeRadius + badgeGap` out of the avatar with a
/// radial-gradient mask and lets the page show through it, while the badge disc
/// itself keeps `badgeRadius`. This snapshot has no mask, so the same ring is
/// painted behind the badge in the page colour: the footprint grows by
/// [AvatarBadgeSpec::gap] on every side and the visible gap is exactly that
/// width, 1px below 64px avatars and 2px from 64px up.
fn render_badge(theme: &FluentTheme, badge: AvatarBadgeSpec) -> AnyElement {
    let tokens = theme.tokens();
    let gap = badge.gap;
    let edge = tokens.stroke_width.thin;
    let footprint = px(f32::from(badge.diameter) + 2.0 * f32::from(gap));
    let ink = if badge.hollow {
        badge.color
    } else {
        tokens.color.neutral_foreground_static_inverted
    };

    let disc = if badge.hollow {
        div()
            .size(badge.diameter)
            .rounded(tokens.radius.circular)
            .bg(tokens.color.neutral_background_1)
            .border(edge)
            .border_color(badge.color)
    } else {
        div()
            .size(badge.diameter)
            .rounded(tokens.radius.circular)
            .bg(badge.color)
    };

    let disc = if badge.status == Presence::Unknown {
        disc.child(
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(f32::from(badge.diameter) * 0.72))
                .line_height(badge.diameter)
                .text_color(ink)
                .font_weight(tokens.font_weight.bold)
                .child("?"),
        )
    } else {
        disc.child(div().size_full().child(glyph_canvas(badge.status, ink)))
    };

    div()
        .absolute()
        .bottom(px(-f32::from(gap)))
        .right(px(-f32::from(gap)))
        .size(footprint)
        .rounded(tokens.radius.circular)
        .bg(tokens.color.neutral_background_1)
        .p(gap)
        .child(disc)
        .into_any_element()
}

fn glyph_canvas(status: Presence, ink: Hsla) -> impl IntoElement {
    gpui::canvas(
        move |_, _, _| (),
        move |bounds, _, window, _| paint_glyph(bounds, status, ink, window),
    )
    .size_full()
}

/// Paints one status glyph in a unit box scaled to `bounds`.
///
/// The shapes are hand-drawn stand-ins for Fluent's presence icon font: the
/// bundled icon set stops at twenty UI icons and has no presence family.
fn paint_glyph(bounds: Bounds<Pixels>, status: Presence, ink: Hsla, window: &mut Window) {
    let d = f32::from(bounds.size.width.min(bounds.size.height));
    if d <= 0.0 {
        return;
    }
    let origin = bounds.origin;
    let at = |x: f32, y: f32| point(origin.x + px(d * x), origin.y + px(d * y));
    let thin = px(d * 0.1);
    let thick = px(d * 0.16);

    match status {
        Presence::Available => {
            let mut path = PathBuilder::stroke(thin);
            path.move_to(at(0.24, 0.52));
            path.line_to(at(0.42, 0.70));
            path.line_to(at(0.76, 0.30));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::Busy => {
            let mut path = PathBuilder::fill();
            let r = d * 0.16;
            let c = at(0.5, 0.5);
            path.move_to(point(c.x + px(r), c.y));
            path.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x - px(r), c.y),
            );
            path.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x + px(r), c.y),
            );
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::DoNotDisturb => {
            let mut path = PathBuilder::stroke(thick);
            path.move_to(at(0.26, 0.5));
            path.line_to(at(0.74, 0.5));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::Blocked => {
            // A prohibition sign: a circle with a bar across one diagonal.
            let mut path = PathBuilder::stroke(thin);
            let c = at(0.5, 0.5);
            let r = d * 0.3;
            path.move_to(point(c.x + px(r), c.y));
            path.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x - px(r), c.y),
            );
            path.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x + px(r), c.y),
            );
            path.move_to(at(0.29, 0.29));
            path.line_to(at(0.71, 0.71));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::Away => {
            let mut ring = PathBuilder::stroke(thin);
            let c = at(0.5, 0.5);
            let r = d * 0.28;
            ring.move_to(point(c.x + px(r), c.y));
            ring.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x - px(r), c.y),
            );
            ring.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x + px(r), c.y),
            );
            if let Ok(path) = ring.build() {
                window.paint_path(path, ink);
            }
            let mut hands = PathBuilder::stroke(thin);
            hands.move_to(c);
            hands.line_to(at(0.5, 0.24));
            hands.move_to(c);
            hands.line_to(at(0.68, 0.56));
            if let Ok(path) = hands.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::Offline => {
            let mut path = PathBuilder::stroke(thin);
            let c = at(0.5, 0.5);
            let r = d * 0.24;
            path.move_to(point(c.x + px(r), c.y));
            path.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x - px(r), c.y),
            );
            path.arc_to(
                point(px(r), px(r)),
                px(0.),
                true,
                true,
                point(c.x + px(r), c.y),
            );
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::OutOfOffice => {
            let mut path = PathBuilder::stroke(thin);
            path.move_to(at(0.28, 0.72));
            path.line_to(at(0.72, 0.28));
            path.move_to(at(0.46, 0.28));
            path.line_to(at(0.72, 0.28));
            path.line_to(at(0.72, 0.54));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
        Presence::Unknown => {}
    }
}

#[cfg(test)]
mod tests;
