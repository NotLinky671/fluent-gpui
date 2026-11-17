//! Fluent icon element.
//!
//! Renders Fluent System Icons SVG data through GPUI's `svg()` element. Colour is
//! inherited from the surrounding text style unless [`Icon::color`] is set, so
//! an icon inside a button follows the button's hover/pressed foreground for
//! free.

use fluent_core::gpui_compat::{
    App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, div, px, svg,
};
use fluent_icons::{FluentIcon, IconStyle};
use gpui::{Transformation, radians};

/// Where an [`Icon`] gets its bytes from.
enum Source {
    /// One of the icons the components reference by type.
    Builtin(FluentIcon),
    /// Any name in [`fluent_icons::CATALOG`], resolved to the embedded 20px SVG.
    Named(SharedString),
}

/// A single Fluent icon.
#[derive(IntoElement)]
pub struct Icon {
    source: Source,
    style: IconStyle,
    size: Pixels,
    color: Option<Hsla>,
    rotation: Option<f32>,
}

impl Icon {
    /// Creates a 20px regular icon.
    pub fn new(icon: FluentIcon) -> Self {
        Self {
            source: Source::Builtin(icon),
            style: IconStyle::Regular,
            size: px(20.),
            color: None,
            rotation: None,
        }
    }

    /// Creates an icon from any name in the catalog, by snake_case.
    ///
    /// The 20px rendition is embedded for every icon that publishes one, so this
    /// draws any Fluent System Icon without a per-icon enum. Names are matched
    /// exactly: `"arrow_left"`, not `"Arrow Left"`. An unknown name, or one with
    /// no 20px rendition, draws nothing rather than a placeholder.
    pub fn named(name: impl Into<SharedString>) -> Self {
        Self {
            source: Source::Named(name.into()),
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
        let data = match &self.source {
            Source::Builtin(icon) => Some(icon.svg(self.style)),
            Source::Named(name) => fluent_icons::svg(name.as_ref(), self.style),
        };
        let Some(data) = data else {
            return div().into_any_element();
        };

        // Svg needs an explicit colour. Resolve the surrounding text style here
        // so inherited hover/pressed styles and caller overrides also tint icons.
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let mut icon = svg().data(data).w(self.size).h(self.size).text_color(color);
        if let Some(rotation) = self.rotation {
            icon = icon.with_transformation(Transformation::rotate(radians(rotation)));
        }
        icon.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use fluent_theme::FluentTheme;
    use gpui::{
        AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, Window, WindowHandle, div, px, size,
    };

    use super::{FluentIcon, Icon};

    /// One icon, chosen either by type or by catalog name.
    struct Sheet {
        name: Option<&'static str>,
    }

    impl Render for Sheet {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let icon = match self.name {
                Some(name) => Icon::named(name),
                None => Icon::new(FluentIcon::Home),
            };
            div().size_full().child(icon.size(px(20.)))
        }
    }

    fn open(cx: &mut TestAppContext) -> WindowHandle<Sheet> {
        cx.update(|cx| FluentTheme::web_light().install(cx));
        cx.update(fluent_core::gpui_compat::init_base);
        let handle = cx.open_window(size(px(120.), px(120.)), |_, _| Sheet { name: None });
        cx.run_until_parked();
        handle
    }

    fn sprites(cx: &mut TestAppContext, handle: WindowHandle<Sheet>) -> usize {
        for _ in 0..2 {
            cx.update_window(handle.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .unwrap();
            cx.run_until_parked();
        }
        cx.update_window(handle.into(), |_, window, _| {
            window.painted_monochrome_sprites().len()
        })
        .unwrap()
    }

    #[gpui::test]
    fn a_named_icon_paints_the_same_sprite_as_the_typed_one(cx: &mut TestAppContext) {
        let handle = open(cx);
        let typed = sprites(cx, handle);
        assert_eq!(typed, 1, "the typed icon must paint one sprite");

        handle
            .update(cx, |view, _, _| view.name = Some("home"))
            .unwrap();
        assert_eq!(sprites(cx, handle), typed, "home must draw the same sprite");
    }

    #[gpui::test]
    fn a_name_outside_the_catalog_paints_nothing(cx: &mut TestAppContext) {
        let handle = open(cx);
        handle
            .update(cx, |view, _, _| {
                view.name = Some("this_icon_does_not_exist")
            })
            .unwrap();
        assert_eq!(sprites(cx, handle), 0, "an unknown name draws no sprite");
    }
}
