use super::*;

impl Gallery {
    pub(crate) fn selection_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // A select-all parent has no state of its own: it reports what its
        // options say. Mixed means "some, not all"; activating it selects all.
        let selected = [self.checkbox_email, self.checkbox_sms]
            .into_iter()
            .filter(|on| *on)
            .count();
        let all_state = if selected == 0 {
            CheckboxState::Unchecked
        } else if selected == 2 {
            CheckboxState::Checked
        } else {
            CheckboxState::Mixed
        };

        let theme = FluentTheme::global(cx);
        let t = theme.tokens();

        let selection_section = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(
                Checkbox::new("cb-a")
                    .checked(self.checkbox_a)
                    .label("Send me product updates")
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.checkbox_a = *value;
                        cx.notify();
                    })),
            )
            .child(
                // Uncontrolled: keeps its own state, no caller state needed.
                Checkbox::new("cb-b")
                    .default_checked(true)
                    .label("Uncontrolled (starts checked)"),
            )
            .child(
                Checkbox::new("cb-c")
                    .checked(true)
                    .disabled(true)
                    .label("Disabled and checked"),
            )
            .child(
                // Several independent options share one accessible group name;
                // the group owns no state, each option keeps its own. Fluent
                // labels a group with visible text, so the heading is rendered
                // here and the same words name the group for assistive tech.
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .font_weight(t.font_weight.semibold)
                            .text_color(t.color.neutral_foreground_1)
                            .child("Notify me about"),
                    )
                    .child(
                        CheckboxGroup::new("cb-notify")
                            .accessibility_label("Notify me about")
                            .checkbox(
                                Checkbox::new("cb-news")
                                    .label("Product news")
                                    .default_checked(true),
                            )
                            .checkbox(Checkbox::new("cb-offers").label("Offers and discounts"))
                            .checkbox(
                                Checkbox::new("cb-events").label("Upcoming events and webinars"),
                            ),
                    ),
            )
            .child(
                // Parent selects or clears its children; the gap between them is
                // the Fluent indentation that shows the relationship.
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        Checkbox::new("cb-all")
                            .label("Email and text notifications")
                            .state(all_state)
                            .on_state_change(cx.listener(|this, next, _, cx| {
                                let select = *next == CheckboxState::Checked;
                                this.checkbox_email = select;
                                this.checkbox_sms = select;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .pl(px(24.))
                            .child(
                                Checkbox::new("cb-email")
                                    .label("Email")
                                    .checked(self.checkbox_email)
                                    .on_change(cx.listener(|this, value, _, cx| {
                                        this.checkbox_email = *value;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Checkbox::new("cb-text")
                                    .label("Text message")
                                    .checked(self.checkbox_sms)
                                    .on_change(cx.listener(|this, value, _, cx| {
                                        this.checkbox_sms = *value;
                                        cx.notify();
                                    })),
                            ),
                    ),
            )
            .child(
                Radio::new("radio-0")
                    .checked(self.radio_choice == 0)
                    .label("Option A")
                    .on_change(cx.listener(|this, _, _, cx| {
                        this.radio_choice = 0;
                        cx.notify();
                    })),
            )
            .child(
                Radio::new("radio-1")
                    .checked(self.radio_choice == 1)
                    .label("Option B (selected)")
                    .on_change(cx.listener(|this, _, _, cx| {
                        this.radio_choice = 1;
                        cx.notify();
                    })),
            )
            .child(
                Radio::new("radio-2")
                    .checked(false)
                    .disabled(true)
                    .label("Option C (disabled)"),
            );

        selection_section.into_any_element()
    }

    pub(crate) fn combobox_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = FluentTheme::global(cx);
        let t = theme.tokens();
        let fruits = || {
            [
                ComboboxOption::new("apple", "Apple"),
                ComboboxOption::new("banana", "Banana"),
                ComboboxOption::new("cherry", "Cherry").content(|| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child("Cherry")
                        .child("樱桃")
                }),
                ComboboxOption::new("grape", "Grape"),
                ComboboxOption::new("kiwi", "Kiwi (unavailable)").disabled(true),
                ComboboxOption::new("pear", "Pear"),
            ]
        };
        let accepted = if self.combobox_controlled_selected.is_empty() {
            "No values selected".to_owned()
        } else {
            self.combobox_controlled_selected.join(", ").to_string()
        };

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(
                div()
                    .text_size(t.font_size.base_200)
                    .font_weight(t.font_weight.semibold)
                    .text_color(t.color.neutral_foreground_1)
                    .child("Combobox"),
            )
            .child(
                // Single-select: choosing writes the option text into the field
                // and closes the list. The placeholder is independent of the
                // visible label above it.
                Combobox::new(&self.combobox_single)
                    .label("Fruit")
                    .placeholder("Search fruit")
                    .options(fruits()),
            )
            .child(
                // Uncontrolled multi-select: toggling keeps the list and the
                // typed query intact, so the checkboxes show the selection.
                Combobox::new(&self.combobox_multi)
                    .label("Fruit to buy")
                    .placeholder("Search fruit")
                    .multiselect(true)
                    .default_selected(["apple", "pear"])
                    .options(fruits()),
            )
            .child(
                // Controlled multi-select: the page owns the accepted values and
                // renders them separately; the query stays in the field.
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        Combobox::new(&self.combobox_controlled)
                            .label("Controlled fruit")
                            .placeholder("Add fruit")
                            .multiselect(true)
                            .selected(self.combobox_controlled_selected.iter().cloned())
                            .options(fruits())
                            .on_change(cx.listener(|this, values: &[SharedString], _, cx| {
                                this.combobox_controlled_selected = values.to_vec();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(t.font_size.base_200)
                            .text_color(t.color.neutral_foreground_2)
                            .child(format!("Selected: {accepted}")),
                    ),
            )
            .child(
                Combobox::new(&self.combobox_freeform)
                    .label("Other fruit")
                    .placeholder("Type a new fruit and press Enter")
                    .allow_freeform(true)
                    .options(fruits()),
            )
            .child(
                Combobox::new(&self.combobox_disabled)
                    .label("Disabled fruit")
                    .placeholder("Search fruit")
                    .disabled(true)
                    .options(fruits()),
            )
            .into_any_element()
    }

    pub(crate) fn switch_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let switch_section = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(
                Switch::new("sw-a")
                    .checked(self.switch_a)
                    .label("Enable notifications")
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.switch_a = *value;
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("sw-b")
                    .checked(self.switch_b)
                    .label("Compact mode")
                    .on_change(cx.listener(|this, value, _, cx| {
                        this.switch_b = *value;
                        cx.notify();
                    })),
            )
            .child(
                // Uncontrolled: the switch keeps its own state, no caller state needed.
                Switch::new("sw-small")
                    .size(ControlSize::Small)
                    .default_checked(true)
                    .label("Small switch"),
            )
            .child(
                Switch::new("sw-disabled")
                    .checked(true)
                    .disabled(true)
                    .label("Disabled switch"),
            );

        switch_section.into_any_element()
    }

    pub(crate) fn misc_section(&mut self) -> AnyElement {
        let misc_section = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(
                div()
                    .flex()
                    .gap(px(16.))
                    .child(Link::new("link-1", "Default link"))
                    .child(
                        Link::new("link-2", "Subtle link")
                            .appearance(fluent_ui::LinkAppearance::Subtle),
                    )
                    .child(Link::new("link-3", "Disabled link").disabled(true)),
            )
            .child(Divider::new())
            .child(
                Divider::new()
                    .appearance(fluent_ui::DividerAppearance::Brand)
                    .inset(px(24.)),
            )
            .child(Divider::new().appearance(fluent_ui::DividerAppearance::Subtle))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(
                        Button::new("tooltip-btn")
                            .tooltip("Saves the current document")
                            .accessibility_label("Hover for tooltip")
                            .child("Hover for tooltip"),
                    )
                    // Static preview of the surface, since screenshots cannot hover.
                    .child(TooltipSurface::new("Saves the current document")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    // Opened by default so a screenshot can show the panel.
                    .child(
                        Popover::new("popover-demo")
                            .default_open(true)
                            .trigger(
                                Button::new("popover-trigger")
                                    .accessibility_label("Open popover")
                                    .child("Open popover"),
                            )
                            .content("Popover content"),
                    )
                    // Reproduction for popover positioning inside a scroll
                    // container: scroll this column to the middle row.
                    .child(
                        div()
                            .id("popover-scroll-probe")
                            .h(px(120.))
                            .w(px(260.))
                            .overflow_y_scroll()
                            .border_1()
                            .border_color(Hsla::black().opacity(0.12))
                            .rounded(px(4.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .p(px(8.))
                                    .child(div().h(px(36.)).child("spacer 1"))
                                    .child(
                                        Popover::new("popover-scroll-demo")
                                            .default_open(true)
                                            .trigger(
                                                Button::new("popover-scroll-trigger")
                                                    .accessibility_label("Scroll me")
                                                    .child("Scroll me"),
                                            )
                                            .content("Anchored panel"),
                                    )
                                    .child(div().h(px(60.)).child("spacer 2")),
                            ),
                    )
                    .child(
                        Menu::new("menu-panel")
                            .header(MenuHeader::new("Actions"))
                            .item(MenuItem::new("menu-edit", "Edit").icon(FluentIcon::Settings))
                            .item(MenuItem::new("menu-dup", "Duplicate"))
                            .separator()
                            .header(MenuHeader::new("View"))
                            .item(MenuItem::new("menu-wrap", "Word wrap").checked(true))
                            .item(MenuItem::new("menu-minimap", "Minimap").checked(false))
                            .separator()
                            .header(MenuHeader::new("Sort by"))
                            .item(MenuItem::new("menu-sort-name", "Name").selected(true))
                            .item(MenuItem::new("menu-sort-date", "Date").selected(false))
                            .separator()
                            .item(MenuItem::new("menu-arch", "Archive").disabled(true))
                            .item(MenuItem::new("menu-del", "Delete").danger(true)),
                    ),
            )
            .child(
                div().p(px(16.)).child(
                    MenuDropdown::new(
                        "menu-dropdown",
                        Button::new("menu-dropdown-trigger")
                            .accessibility_label("Open menu")
                            .child("Open menu"),
                        Menu::new("menu-dropdown-panel")
                            .item(MenuItem::new("dd-rename", "Rename").icon(FluentIcon::Settings))
                            .item(MenuItem::new("dd-copy", "Copy"))
                            .separator()
                            .item(MenuItem::new("dd-delete", "Delete").danger(true)),
                    )
                    .default_open(true),
                ),
            )
            .child(
                // A trigger that owns its own open state, a group whose heading
                // must not become a keyboard stop, a two-line row, and the
                // checkable wrappers.
                div()
                    .p(px(16.))
                    .flex()
                    .flex_wrap()
                    .gap(px(12.))
                    .child(MenuTrigger::new(
                        "gallery-menu-trigger",
                        "Menu trigger",
                        Menu::new("gallery-menu-trigger-panel")
                            .group(
                                MenuGroup::new("Editing")
                                    .item(MenuItem::new("gallery-trigger-undo", "Undo"))
                                    .item(
                                        MenuItem::new("gallery-trigger-redo", "Redo")
                                            .secondary("Ctrl+Y"),
                                    ),
                            )
                            .separator()
                            .item(
                                MenuItemCheckbox::new("gallery-trigger-wrap", "Word wrap")
                                    .checked(true),
                            )
                            .item(
                                MenuItemRadio::new("gallery-trigger-name", "Sort by name")
                                    .selected(true),
                            )
                            .item(MenuItemRadio::new("gallery-trigger-date", "Sort by date")),
                    )),
            )
            .child(
                // Taller than the window on purpose: the panel caps itself and
                // the rows scroll, the window does not grow.
                div().p(px(16.)).child(MenuTrigger::new(
                    "gallery-menu-trigger-tall",
                    "Tall menu",
                    {
                        let mut tall = Menu::new("gallery-menu-tall-panel");
                        for index in 0..24 {
                            tall = tall.item(MenuItem::new(
                                format!("gallery-menu-tall-{}", index),
                                format!("Item {}", index + 1),
                            ));
                        }
                        tall
                    },
                )),
            );

        misc_section.into_any_element()
    }

    pub(crate) fn tabs_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let tabs_section = div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .p(px(16.))
            .child(
                TabList::new("gallery-tabs")
                    .track_focus(&self.tab_focus)
                    .selected(self.tab_index)
                    .on_change(cx.listener(|this, index, _, cx| {
                        this.tab_index = *index;
                        cx.notify();
                    }))
                    .tab(TabItem::new("gallery-tab-overview", "Overview"))
                    .tab(TabItem::new("gallery-tab-activity", "Activity"))
                    .tab(TabItem::new("gallery-tab-archived", "Archived").disabled(true))
                    .tab(TabItem::new("gallery-tab-settings", "Settings")),
            )
            .child(
                div().w(px(200.)).child(
                    // The two strips have different tab counts, so they keep
                    // separate selections; sharing one index made the shorter
                    // strip jump back to its first tab.
                    TabList::new("gallery-tabs-vertical")
                        .track_focus(&self.vertical_tab_focus)
                        .vertical()
                        .selected(self.vertical_tab_index)
                        .on_change(cx.listener(|this, index, _, cx| {
                            this.vertical_tab_index = *index;
                            cx.notify();
                        }))
                        .tab(TabItem::new("gallery-vtab-overview", "Overview"))
                        .tab(TabItem::new("gallery-vtab-activity", "Activity"))
                        .tab(TabItem::new("gallery-vtab-settings", "Settings")),
                ),
            );

        tabs_section.into_any_element()
    }

    pub(crate) fn accordion_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Body copy sits inside the panel, which already carries Fluent's 12px
        // side margins; the bottom padding is the only spacing the demo adds.
        let body = |text: &'static str| div().pb(px(12.)).child(text);

        let single = Accordion::new("gallery-accordion-single")
            .default_open_items([0])
            .item(
                AccordionItem::new("gallery-accordion-overview", "Overview").content(body(
                    "One panel is open at a time. Opening another closes it.",
                )),
            )
            .item(
                AccordionItem::new("gallery-accordion-details", "Details").content(body(
                    "Headers are buttons: click, Enter and Space toggle them.",
                )),
            )
            .item(
                AccordionItem::new("gallery-accordion-policy", "Policy (disabled)")
                    .disabled(true)
                    .content(body("A disabled header takes no focus and no click.")),
            );

        let multiple = Accordion::new("gallery-accordion-multiple")
            .multiple(true)
            .collapsible(true)
            .default_open_items([0, 2])
            .item(
                AccordionItem::new("gallery-accordion-multi-a", "Multiple")
                    .content(body("Every panel opens on its own.")),
            )
            .item(
                AccordionItem::new("gallery-accordion-multi-b", "Collapsible")
                    .content(body("A second click on an open header closes it.")),
            )
            .item(
                AccordionItem::new("gallery-accordion-multi-c", "Both together")
                    .content(body("Two panels start open here.")),
            );

        let small = Accordion::new("gallery-accordion-small")
            .size(AccordionSize::Small)
            .item(
                AccordionItem::new("gallery-accordion-small-home", "Home")
                    .icon(FluentIcon::Home)
                    .content(body("The small size is 32px tall instead of 44px.")),
            )
            .item(
                AccordionItem::new("gallery-accordion-small-settings", "Settings")
                    .icon(FluentIcon::Settings)
                    .content(body("An item can carry a leading icon.")),
            );

        let accordion_section = div().flex().flex_col().gap(px(16.)).p(px(16.)).child(
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(px(24.))
                .child(div().w(px(320.)).child(single))
                .child(div().w(px(320.)).child(multiple))
                .child(div().w(px(320.)).child(small)),
        );

        let _ = cx;
        accordion_section.into_any_element()
    }

    pub(crate) fn breadcrumb_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let trail = |id: &'static str, size: BreadcrumbSize| {
            Breadcrumb::new(id)
                .size(size)
                .item(BreadcrumbItem::new("Home").on_click(|_, _| ()))
                .item(
                    BreadcrumbItem::new("Projects")
                        .icon_named_bundled("calendar_month")
                        .on_click(|_, _| ()),
                )
                .item(BreadcrumbItem::new("Fluent").current())
        };

        let breadcrumb_section = div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .p(px(16.))
            .child(trail("gallery-breadcrumb-small", BreadcrumbSize::Small))
            .child(trail("gallery-breadcrumb-medium", BreadcrumbSize::Medium))
            .child(trail("gallery-breadcrumb-large", BreadcrumbSize::Large))
            .child(
                // A disabled crumb keeps its place but takes no focus or click.
                Breadcrumb::new("gallery-breadcrumb-disabled")
                    .item(BreadcrumbItem::new("Home").on_click(|_, _| ()))
                    .item(BreadcrumbItem::new("Archived").disabled(true))
                    .item(BreadcrumbItem::new("Report").current()),
            );

        let _ = cx;
        breadcrumb_section.into_any_element()
    }
    pub(crate) fn feedback_section(&mut self) -> AnyElement {
        let feedback_section = div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .p(px(16.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    // Every color at the default filled appearance.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(Badge::new("Brand"))
                            .child(Badge::new("Danger").color(BadgeColor::Danger))
                            .child(Badge::new("Important").color(BadgeColor::Important))
                            .child(Badge::new("Informative").color(BadgeColor::Informative))
                            .child(Badge::new("Severe").color(BadgeColor::Severe))
                            .child(Badge::new("Subtle").color(BadgeColor::Subtle))
                            .child(Badge::new("Success").color(BadgeColor::Success))
                            .child(Badge::new("Warning").color(BadgeColor::Warning)),
                    )
                    // The four appearances on the same color.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(Badge::new("Filled"))
                            .child(Badge::new("Ghost").appearance(BadgeAppearance::Ghost))
                            .child(Badge::new("Outline").appearance(BadgeAppearance::Outline))
                            .child(Badge::new("Tint").appearance(BadgeAppearance::Tint)),
                    )
                    // Six sizes: the two dot sizes carry no text.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(Badge::dot())
                            .child(Badge::dot().color(BadgeColor::Success))
                            .child(Badge::new("Small").size(BadgeSize::Small))
                            .child(Badge::new("Medium"))
                            .child(Badge::new("Large").size(BadgeSize::Large))
                            .child(Badge::new("Extra large").size(BadgeSize::ExtraLarge)),
                    )
                    // Three shapes and the icon slot on both sides.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(Badge::new("Circular"))
                            .child(Badge::new("Rounded").shape(BadgeShape::Rounded))
                            .child(
                                Badge::new("Square")
                                    .shape(BadgeShape::Square)
                                    .appearance(BadgeAppearance::Tint),
                            )
                            .child(Badge::new("New").icon(FluentIcon::Checkmark))
                            .child(
                                Badge::new("New")
                                    .icon(FluentIcon::Add)
                                    .icon_position(BadgeIconPosition::After),
                            )
                            .child(
                                Badge::new("")
                                    .icon(FluentIcon::Info)
                                    .appearance(BadgeAppearance::Outline)
                                    .label("Information"),
                            ),
                    )
                    // Counters: hidden at zero, clamped at the overflow count,
                    // plus the dot form.
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(CounterBadge::new(0))
                            .child(CounterBadge::new(5))
                            .child(CounterBadge::new(0).show_zero(true))
                            .child(CounterBadge::new(120))
                            .child(CounterBadge::new(120).color(BadgeColor::Danger))
                            .child(CounterBadge::new(3).dot(true)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .w(px(320.))
                    .child(ProgressBar::new(25.))
                    .child(ProgressBar::new(60.))
                    .child(ProgressBar::new(100.).appearance(ProgressAppearance::Success))
                    .child(ProgressBar::new(40.).appearance(ProgressAppearance::Error))
                    .child(ProgressBar::new(0.).indeterminate()),
            )
            .child(
                div().flex().items_end().gap(px(8.)).children(
                    AvatarSize::ALL
                        .into_iter()
                        .map(|size| Avatar::new("Ada Lovelace").size(size)),
                ),
            )
            .child(
                // Every presence state at the largest badge tier.
                div().flex().items_center().gap(px(12.)).children(
                    [
                        (Presence::Available, "Ada Lovelace"),
                        (Presence::Away, "Grace Hopper"),
                        (Presence::Busy, "Alan Turing"),
                        (Presence::DoNotDisturb, "Katherine Johnson"),
                        (Presence::Offline, "Edsger Dijkstra"),
                        (Presence::OutOfOffice, "Barbara Liskov"),
                        (Presence::Unknown, "Donald Knuth"),
                        (Presence::Blocked, "Margaret Hamilton"),
                    ]
                    .into_iter()
                    .map(|(presence, name)| {
                        Avatar::new(name)
                            .size(AvatarSize::ExtraLarge)
                            .presence(presence)
                    }),
                ),
            )
            .child(
                // Ring, inactivity, square shape, brand and colorful.
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(
                        Avatar::new("Ada Lovelace")
                            .size(AvatarSize::ExtraLarge)
                            .active(AvatarActive::Active),
                    )
                    .child(
                        Avatar::new("Grace Hopper")
                            .size(AvatarSize::ExtraLarge)
                            .active(AvatarActive::Inactive),
                    )
                    .child(
                        Avatar::new("Alan Turing")
                            .size(AvatarSize::ExtraLarge)
                            .shape(AvatarShape::Square),
                    )
                    .child(
                        Avatar::new("Katherine Johnson")
                            .size(AvatarSize::ExtraLarge)
                            .color(AvatarColor::Brand),
                    )
                    .child(
                        Avatar::new("Edsger Dijkstra")
                            .size(AvatarSize::ExtraLarge)
                            .color(AvatarColor::Colorful),
                    ),
            )
            .child(
                // Groups in both layouts, plus the +N trigger the third one
                // grows once its five slots are full.
                div()
                    .flex()
                    .items_center()
                    .gap(px(32.))
                    .child(AvatarGroup::new(controls_group_members()).size(AvatarSize::ExtraLarge))
                    .child(
                        AvatarGroup::new(controls_group_members())
                            .size(AvatarSize::ExtraLarge)
                            .layout(AvatarGroupLayout::Stack),
                    )
                    .child(
                        AvatarGroup::new(controls_group_members())
                            .size(AvatarSize::ExtraLarge)
                            .max_inline_items(3),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(Spinner::new().size(SpinnerSize::Tiny))
                    .child(Spinner::new().size(SpinnerSize::ExtraSmall))
                    .child(Spinner::new().size(SpinnerSize::Small))
                    .child(Spinner::new().size(SpinnerSize::Medium))
                    .child(
                        Spinner::new()
                            .size(SpinnerSize::Medium)
                            .label("Loading your files"),
                    ),
            );

        feedback_section.into_any_element()
    }
}

/// The four names the avatar-group rows share.
fn controls_group_members() -> Vec<Avatar> {
    [
        "Ada Lovelace",
        "Grace Hopper",
        "Alan Turing",
        "Katherine Johnson",
    ]
    .into_iter()
    .map(Avatar::new)
    .collect()
}
