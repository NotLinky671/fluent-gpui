//! Fluent 2 `Card`.
//!
//! A card is a surface that holds one concept: an optional preview, a header
//! (image, title, description, action), body content and a footer. Geometry and
//! colours come from [`fluent_core::spec::card`]; this file owns the layout of
//! the slots, the pointer and keyboard model, and the focus ring.
//!
//! Three details come straight from `useCardStyles`:
//!
//! - The 1px ring is drawn *over* the content, the way upstream's `::after`
//!   pseudo-element sits above the preview. GPUI paints a border under the
//!   children of the same element, so the ring is a child painted last.
//! - The focus ring replaces that border with a 2px `colorStrokeFocus2` outline
//!   inset to the card edge. GPUI resolves a `focus_visible` style from the
//!   focus handle an element tracks, so the ring element tracks the card's
//!   handle rather than being focusable itself.
//! - A preview bleeds past the padding with negative margins, and the card
//!   clips it with `overflow: hidden`.
//!
//! Selection is caller-owned, like [`crate::Button::checked`]: clicking a
//! selectable card requests the next value through [`Card::on_select`] and the
//! card never flips it by itself. Upstream hides a real checkbox inside the
//! card; here the card itself publishes `CheckBox` + `aria_toggled`, because we
//! cannot nest a focusable input that would not fight the card's own tab stop.

use std::rc::Rc;

use fluent_core::gpui_compat::{
    AnyElement, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    StyledExt as _, Window, div,
};
use fluent_core::spec::card::{self, CardAppearance, CardOrientation, CardProps};
use fluent_theme::FluentTheme;
use gpui::KeyDownEvent;
use gpui::accesskit::Toggled;
use gpui::prelude::FluentBuilder as _;

/// Select handler: receives the value the caller should adopt.
pub type SelectHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Click handler shape, matching [`crate::Button::on_click`].
pub type CardClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// What a pointer click and the keyboard both run once the card activates.
pub type ActivateHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// One child of a card, kept apart so the card can lay each kind out.
enum Slot {
    Header(AnyElement),
    Preview(AnyElement),
    Body(AnyElement),
    Footer(AnyElement),
}

impl Slot {
    fn is_preview(&self) -> bool {
        matches!(self, Slot::Preview(_))
    }

    fn into_element(self) -> AnyElement {
        match self {
            Slot::Header(element) | Slot::Preview(element) | Slot::Body(element) => element,
            Slot::Footer(element) => element,
        }
    }
}

/// A Fluent 2 card.
///
/// ```
/// use fluent_components::{Button, Card, CardAppearance, CardFooter, CardHeader};
/// use gpui::ParentElement as _;
///
/// Card::new("deck")
///     .appearance(CardAppearance::Filled)
///     .header(CardHeader::new().title("Presentation deck").description("Mona Kane"))
///     .child("Quarterly review")
///     .footer(CardFooter::new().child(Button::new("open").child("Open")));
/// ```
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    props: CardProps,
    slots: Vec<Slot>,
    style: StyleRefinement,
    floating_action: Option<AnyElement>,
    on_click: Option<CardClickHandler>,
    on_select: Option<SelectHandler>,
    a11y_label: Option<SharedString>,
    theme: Option<FluentTheme>,
}

impl Card {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            props: CardProps::default(),
            slots: Vec::new(),
            style: StyleRefinement::default(),
            floating_action: None,
            on_click: None,
            on_select: None,
            a11y_label: None,
            theme: None,
        }
    }

    pub fn appearance(mut self, appearance: CardAppearance) -> Self {
        self.props.appearance = appearance;
        self
    }

    pub fn size(mut self, size: fluent_core::spec::ControlSize) -> Self {
        self.props.size = size;
        self
    }

    pub fn orientation(mut self, orientation: CardOrientation) -> Self {
        self.props.orientation = orientation;
        self
    }

    /// The whole surface performs the action passed to [`Card::on_click`].
    ///
    /// Upstream calls this an interactive card: it gets hover and pressed
    /// surfaces, an elevated shadow on hover, a pointer cursor and a tab stop.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.props.interactive = interactive;
        self
    }

    /// The card takes part in a selection.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.props.selectable = selectable;
        self
    }

    /// Selection value on screen. Controlled: see [`Card::on_select`].
    pub fn selected(mut self, selected: bool) -> Self {
        self.props.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.props.disabled = disabled;
        self
    }

    pub fn header(mut self, header: CardHeader) -> Self {
        self.slots.push(Slot::Header(header.into_any_element()));
        self
    }

    pub fn preview(mut self, preview: CardPreview) -> Self {
        self.slots.push(Slot::Preview(preview.into_any_element()));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.slots.push(Slot::Body(child.into_any_element()));
        self
    }

    pub fn footer(mut self, footer: CardFooter) -> Self {
        self.slots.push(Slot::Footer(footer.into_any_element()));
        self
    }

    /// `floatingAction`: pinned to the top-end corner, above the preview.
    pub fn floating_action(mut self, action: impl IntoElement) -> Self {
        self.floating_action = Some(action.into_any_element());
        self
    }

    /// Requests the selection the caller should adopt. The card never flips it.
    pub fn on_select(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Accessible name. A selectable card should include its state in the name
    /// only if the assistive stack ignores `aria_toggled`.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    pub fn theme(mut self, theme: FluentTheme) -> Self {
        self.theme = Some(theme);
        self
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self
            .theme
            .clone()
            .unwrap_or_else(|| FluentTheme::global(cx));
        let props = self.props;
        let spec = card::resolve(&theme, &props);
        let orientation = props.orientation;

        let focus = window
            .use_keyed_state(
                SharedString::from(format!("card-focus-{:?}", self.id)),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone();
        let hovered_state = crate::interaction::flag(
            SharedString::from(format!("card-hovered-{:?}", self.id)),
            window,
            cx,
        );
        let pressed_state = crate::interaction::flag(
            SharedString::from(format!("card-pressed-{:?}", self.id)),
            window,
            cx,
        );

        // Only a card that does something reacts to the pointer: upstream's
        // `interactive` styles hang off having event handlers.
        let live = (props.interactive || props.selectable) && !props.disabled;
        let hovered = live && *hovered_state.read(cx);
        let pressed = live && *pressed_state.read(cx);

        let surface = if pressed {
            spec.pressed_surface(&props)
        } else if hovered {
            spec.hover_surface(&props)
        } else {
            spec.surface(&props)
        };
        let ring = if pressed {
            spec.pressed_border(&props)
        } else if hovered {
            spec.hover_border(&props)
        } else {
            spec.border(&props)
        };
        let text = if hovered {
            spec.hover_text(&props)
        } else {
            spec.text(&props)
        };
        let elevation = if hovered {
            spec.hover_elevation(&props)
        } else {
            spec.elevation(&props)
        };

        let count = self.slots.len();
        let mut row: Vec<AnyElement> = Vec::new();
        let mut group: Vec<AnyElement> = Vec::new();
        let mut stack: Vec<AnyElement> = Vec::new();

        for (index, slot) in self.slots.into_iter().enumerate() {
            let bleed =
                card::preview_bleed(spec.padding, orientation, index == 0, index + 1 == count);
            if slot.is_preview() {
                let element = div()
                    .flex_shrink_0()
                    .mt(bleed.top)
                    .mr(bleed.right)
                    .mb(bleed.bottom)
                    .ml(bleed.left)
                    .child(slot.into_element())
                    .into_any_element();
                match orientation {
                    CardOrientation::Vertical => stack.push(element),
                    CardOrientation::Horizontal => {
                        if !group.is_empty() {
                            row.push(column(std::mem::take(&mut group)));
                        }
                        row.push(element);
                    }
                }
            } else {
                let element = slot.into_element();
                match orientation {
                    CardOrientation::Vertical => stack.push(element),
                    CardOrientation::Horizontal => group.push(element),
                }
            }
        }
        if orientation == CardOrientation::Horizontal && !group.is_empty() {
            row.push(column(group));
        }

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex()
            .gap(spec.gap)
            .p(spec.padding)
            .rounded(spec.radius)
            .overflow_hidden()
            .bg(surface)
            .text_color(text)
            .refine_style(&self.style);

        root = match orientation {
            CardOrientation::Vertical => root.flex_col(),
            CardOrientation::Horizontal => root.flex_row().items_stretch(),
        };

        if !elevation.is_empty() {
            root = root.shadow(elevation);
        }

        if orientation == CardOrientation::Horizontal {
            root = root.children(row);
        } else {
            root = root.children(stack);
        }

        // The 1px ring sits above the content, like upstream's `::after`.
        root = root.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(spec.radius)
                .border(spec.border_width)
                .border_color(ring),
        );

        if let Some(action) = self.floating_action {
            root = root.child(
                div()
                    .absolute()
                    .top(spec.floating_action_inset)
                    .right(spec.floating_action_inset)
                    .child(action),
            );
        }

        // The focus ring tracks the card's handle, so it paints when the card
        // itself is focus-visible without becoming a second tab stop.
        let focus_ring = spec.focus_ring;
        let focus_width = spec.focus_width;
        root = root.child(
            div()
                .id(ElementId::Name(
                    format!("card-focus-ring-{:?}", self.id).into(),
                ))
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded(spec.radius)
                .track_focus(&focus)
                .focus_visible(move |style| style.border(focus_width).border_color(focus_ring)),
        );

        root = root.role(if props.selectable {
            Role::CheckBox
        } else {
            Role::Group
        });
        if props.selectable {
            root = root.aria_toggled(if props.selected {
                Toggled::True
            } else {
                Toggled::False
            });
        }
        if let Some(label) = self.a11y_label.clone() {
            root = root.aria_label(label);
        }

        if !live {
            return root;
        }

        let activate: ActivateHandler = {
            let select = self.on_select.clone();
            let click = self.on_click.clone();
            let selected = props.selected;
            Rc::new(move |window: &mut Window, cx: &mut App| {
                if let Some(select) = select.as_ref() {
                    select(!selected, window, cx);
                }
                if let Some(click) = click.as_ref() {
                    click(&ClickEvent::default(), window, cx);
                }
            })
        };
        let click_activate = activate.clone();
        let key_activate = activate;
        let release_state = pressed_state.clone();

        root.tab_stop(true)
            .track_focus(&focus)
            .cursor_pointer()
            .on_hover(move |hovered, _, cx| {
                crate::interaction::set(&hovered_state, *hovered, cx);
            })
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                crate::interaction::set(&pressed_state, true, cx);
            })
            .on_mouse_up(gpui::MouseButton::Left, move |_, _, cx| {
                crate::interaction::set(&release_state, false, cx);
            })
            .on_click(move |_, window, cx| click_activate(window, cx))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    key_activate(window, cx);
                }
            })
    }
}

/// Stacks the non-preview slots beside a preview on a horizontal card.
fn column(elements: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .justify_center()
        .children(elements)
        .into_any_element()
}

/// Fluent `CardHeader`: image, title, optional description, optional action.
#[derive(IntoElement)]
pub struct CardHeader {
    image: Option<AnyElement>,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    action: Option<AnyElement>,
    style: StyleRefinement,
}

impl CardHeader {
    pub fn new() -> Self {
        Self {
            image: None,
            title: None,
            description: None,
            action: None,
            style: StyleRefinement::default(),
        }
    }

    /// `CardPreview`-style thumbnail at the start of the header.
    pub fn image(mut self, image: impl IntoElement) -> Self {
        self.image = Some(image.into_any_element());
        self
    }

    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Second line. Upstream switches the header from flex to grid when this is
    /// present, spanning the image over both lines.
    pub fn description(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// Pinned to the end of the header row.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl Default for CardHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for CardHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let gap = card::resolve(&theme, &CardProps::default()).header_gap;

        let mut texts = div().flex().flex_col().flex_1();
        if let Some(title) = self.title {
            texts = texts.child(title);
        }
        if let Some(description) = self.description {
            texts = texts.child(description);
        }

        div()
            .flex()
            .items_center()
            .gap(gap)
            .when_some(self.image, |row, image| row.child(image))
            .child(texts)
            .when_some(self.action, |row, action| row.child(action))
            .refine_style(&self.style)
    }
}

/// Fluent `CardFooter`: a row of actions, with the last one pushed to the end.
#[derive(IntoElement)]
pub struct CardFooter {
    children: Vec<AnyElement>,
    action: Option<AnyElement>,
    style: StyleRefinement,
}

impl CardFooter {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            action: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// `margin-left: auto` in the stylesheet: pushed to the far end.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl Default for CardFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for CardFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardFooter {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let gap = card::resolve(&theme, &CardProps::default()).footer_gap;

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(gap)
            .flex_shrink_0()
            .children(self.children)
            .when_some(self.action, |row, action| {
                row.child(div().ml_auto().child(action))
            })
            .refine_style(&self.style)
    }
}

/// Fluent `CardPreview`: the slot the card pulls past its own padding.
#[derive(IntoElement)]
pub struct CardPreview {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CardPreview {
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for CardPreview {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for CardPreview {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardPreview {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let _ = window;
        div()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .children(self.children)
            .refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests;
