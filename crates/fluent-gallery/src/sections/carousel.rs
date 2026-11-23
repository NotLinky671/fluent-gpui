//! Carousels: the steps nav, the gallery nav, and an autoplay with its pause
//! switch. Every slide here is a plain coloured panel so the shapes are easy to
//! read; the component does not care what a slide holds.
use super::*;

impl Gallery {
    pub(crate) fn carousel_section(
        &mut self,
        _cx: &mut Context<Self>,
        theme: &FluentTheme,
    ) -> AnyElement {
        let t = theme.tokens();

        let title = |text: &'static str| {
            div()
                .text_size(t.font_size.base_300)
                .font_weight(t.font_weight.semibold)
                .child(text)
        };
        let caption = |text: &'static str| {
            div()
                .text_size(t.font_size.base_200)
                .text_color(t.color.neutral_foreground_2)
                .child(text)
        };
        let slide =
            |index: usize, label: &'static str, background: gpui::Hsla, foreground: gpui::Hsla| {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .gap(px(4.))
                    .p(px(16.))
                    .rounded(t.radius.medium)
                    .bg(background)
                    .child(
                        div()
                            .text_size(t.font_size.base_400)
                            .font_weight(t.font_weight.semibold)
                            .text_color(foreground)
                            .child(label.to_owned()),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(foreground)
                            .child(format!("Slide {}", index + 1)),
                    )
            };

        // 1. Steps navigation, with the next slide peeking in from the right.
        let steps = Carousel::new("carousel-steps")
            .slide(slide(
                0,
                "Hero banner",
                t.color.brand_background,
                t.color.neutral_foreground_on_brand,
            ))
            .slide(slide(
                1,
                "Release notes",
                t.color.neutral_background_3,
                t.color.neutral_foreground_1,
            ))
            .slide(slide(
                2,
                "Get started",
                t.color.neutral_background_5,
                t.color.neutral_foreground_1,
            ))
            .peek(px(24.))
            .nav(CarouselNavType::Steps);

        // 2. Thumbnails instead of steps.
        let gallery = Carousel::new("carousel-gallery")
            .slide(slide(
                0,
                "Harbour",
                t.color.brand_background,
                t.color.neutral_foreground_on_brand,
            ))
            .slide(slide(
                1,
                "Hillside",
                t.color.neutral_background_3,
                t.color.neutral_foreground_1,
            ))
            .slide(slide(
                2,
                "Studio",
                t.color.neutral_background_5,
                t.color.neutral_foreground_1,
            ))
            .nav(CarouselNavType::Gallery)
            .nav_appearance(CarouselNavAppearance::Brand)
            .thumbnail(div().size_full().bg(t.color.brand_background))
            .thumbnail(div().size_full().bg(t.color.neutral_background_3))
            .thumbnail(div().size_full().bg(t.color.neutral_background_5));

        // 3. Autoplay: it starts paused, and a pause switch sits beside the steps.
        let autoplay = Carousel::new("carousel-autoplay")
            .slide(slide(
                0,
                "What's new",
                t.color.brand_background,
                t.color.neutral_foreground_on_brand,
            ))
            .slide(slide(
                1,
                "Tips and tricks",
                t.color.neutral_background_3,
                t.color.neutral_foreground_1,
            ))
            .autoplay(std::time::Duration::from_secs(4))
            .layout(CarouselLayout::Overlay);

        div()
            .flex()
            .flex_col()
            .gap(px(28.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(title("Carousel"))
                    .child(caption(
                        "One tab stop for the whole nav row; the arrow keys move the selection.",
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(caption("Steps, and the next slide peeking in"))
                    .child(steps.w(px(560.)).h(px(200.))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(caption("A gallery of thumbnails"))
                    .child(gallery.w(px(560.)).h(px(200.))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(caption("Autoplay, starting paused, with the nav overlaid"))
                    .child(autoplay.w(px(560.)).h(px(200.))),
            )
            .into_any_element()
    }
}
