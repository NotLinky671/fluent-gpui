use super::*;

impl Gallery {
    pub(crate) fn card_section(
        &mut self,
        cx: &mut Context<Self>,
        theme: &FluentTheme,
    ) -> AnyElement {
        let t = theme.tokens();
        let weak = cx.entity().downgrade();
        let row_label = |text: &'static str| {
            div()
                .w(px(96.))
                .text_color(t.color.neutral_foreground_3)
                .child(text)
        };

        let title = |text: &'static str| {
            div()
                .text_size(t.font_size.base_300)
                .font_weight(t.font_weight.semibold)
                .child(text)
        };
        let subtitle = |text: &'static str| {
            div()
                .text_size(t.font_size.base_200)
                .text_color(t.color.neutral_foreground_2)
                .child(text)
        };

        // 1. The four appearances at medium: filled, filled alternative,
        //    outline and subtle.
        let mut appearances = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .child(row_label("appearance"));
        for (slot, appearance) in [
            (0usize, CardAppearance::Filled),
            (1, CardAppearance::FilledAlternative),
            (2, CardAppearance::Outline),
            (3, CardAppearance::Subtle),
        ] {
            appearances = appearances.child(
                Card::new(("card-appearance", slot))
                    .appearance(appearance)
                    .w(px(220.))
                    .header(
                        CardHeader::new()
                            .title(title("Presentation deck"))
                            .description(subtitle("Mona Kane")),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(t.color.neutral_foreground_2)
                            .child("Quarterly review, 24 slides"),
                    )
                    .footer(
                        CardFooter::new()
                            .child(Button::new(("card-action", slot)).child("Action"))
                            .action(
                                Button::new(("card-more", slot))
                                    .appearance(ButtonAppearance::Subtle)
                                    .icon(FluentIcon::MoreHorizontal)
                                    .icon_only()
                                    .accessibility_label("More actions"),
                            ),
                    ),
            );
        }

        // 2. The three sizes, all filled, all with the same content.
        let mut sizes = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .child(row_label("size"));
        for (slot, size) in [ControlSize::Small, ControlSize::Medium, ControlSize::Large]
            .into_iter()
            .enumerate()
        {
            sizes = sizes.child(
                Card::new(("card-size", slot))
                    .size(size)
                    .header(
                        CardHeader::new()
                            .title(title("Presentation deck"))
                            .description(subtitle("Mona Kane")),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(t.color.neutral_foreground_2)
                            .child(size_name(size)),
                    ),
            );
        }

        // 3. A horizontal card: the preview takes the start, the header and the
        //    footer stack beside it.
        let horizontal = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .child(row_label("horizontal"))
            .child(
                Card::new("card-horizontal")
                    .orientation(CardOrientation::Horizontal)
                    .w(px(420.))
                    .h(px(132.))
                    .preview(
                        CardPreview::new()
                            .h_full()
                            .child(div().w(px(96.)).h_full().bg(t.color.brand_background)),
                    )
                    .header(
                        CardHeader::new()
                            .title(title("Team offsite 2020"))
                            .description(subtitle("Onedrive > Files")),
                    )
                    .footer(
                        CardFooter::new()
                            .child(subtitle("Automated"))
                            .action(subtitle("3290")),
                    ),
            );

        // 4. Selection: the caller owns both flags, exactly like Button::checked.
        let mut selection = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .child(row_label("selectable"));
        for slot in 0..2usize {
            let on = self.card_selected[slot];
            selection = selection.child(
                Card::new(("card-select", slot))
                    .w(px(220.))
                    .selectable(true)
                    .selected(on)
                    .header(
                        CardHeader::new()
                            .title(title("App Name"))
                            .description(subtitle("Developer")),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(t.color.neutral_foreground_2)
                            .child("Bring your team together to drive innovation."),
                    )
                    .on_select({
                        let weak = weak.clone();
                        move |next, _, cx| {
                            weak.update(cx, |this, cx| {
                                this.card_selected[slot] = next;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            );
        }

        // 5. Interaction and the disabled state side by side.
        let states = div()
            .flex()
            .items_start()
            .gap(px(12.))
            .child(row_label("interactive"))
            .child(
                Card::new("card-interactive")
                    .w(px(220.))
                    .interactive(true)
                    .header(
                        CardHeader::new()
                            .title(title("App Name"))
                            .description(subtitle("Developer")),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(t.color.neutral_foreground_2)
                            .child("Click anywhere on the card."),
                    )
                    .floating_action(
                        Button::new("card-floating")
                            .appearance(ButtonAppearance::Subtle)
                            .icon(FluentIcon::MoreHorizontal)
                            .icon_only()
                            .accessibility_label("More actions"),
                    )
                    .on_click({
                        let weak = weak.clone();
                        move |_, _, cx| {
                            weak.update(cx, |this, cx| {
                                this.clicks += 1;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            )
            .child(
                Card::new("card-disabled")
                    .w(px(220.))
                    .interactive(true)
                    .disabled(true)
                    .header(
                        CardHeader::new()
                            .title(title("App Name"))
                            .description(subtitle("Developer")),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .child("This card cannot be used."),
                    ),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .p(px(16.))
            .children([appearances, sizes, horizontal, selection, states])
            .into_any_element()
    }
}
