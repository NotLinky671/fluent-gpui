//! Fluent icon element.
//!
//! Renders [`FluentIcon`] SVG data through GPUI's `svg()` element. Colour is
//! inherited from the surrounding text style unless [`Icon::color`] is set, so
//! an icon inside a button follows the button's hover/pressed foreground for
//! free.

use fluent_core::gpui_compat::{
    App, Hsla, IntoElement, Pixels, RenderOnce, Styled, Window, px, svg,
};
use fluent_icons::{FluentIcon, IconStyle};
use gpui::{Transformation, radians};

/// A single Fluent icon.
#[derive(IntoElement)]
pub struct Icon {
    icon: FluentIcon,
    style: IconStyle,
    size: Pixels,
    color: Option<Hsla>,
    rotation: Option<f32>,
}

impl Icon {
    /// Creates a 20px regular icon.
    pub fn new(icon: FluentIcon) -> Self {
        Self {
            icon,
            style: IconStyle::Regular,
            size: px(20.),
            color: None,
            rotation: None,
        }
    }

    /// Switches between regular and filled.
    pub fn style(mut self, style: IconStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the icon box; Fluent uses 20px (small/medium) and 24px (large).
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Overrides the inherited text colour.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Rotates the glyph clockwise around its centre, in radians.
    ///
    /// GPUI has no transform on layout elements, but its SVG element takes a
    /// rotation matrix, which is what Fluent's chevron uses when a panel opens.
    pub fn rotation(mut self, radians: f32) -> Self {
        self.rotation = Some(radians);
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        // Svg needs an explicit colour. Resolve the surrounding text style here
        // so inherited hover/pressed styles and caller overrides also tint icons.
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let mut icon = svg()
            .data(self.icon.svg(self.style))
            .w(self.size)
            .h(self.size)
            .text_color(color);
        if let Some(rotation) = self.rotation {
            icon = icon.with_transformation(Transformation::rotate(radians(rotation)));
        }
        icon
    }
}
