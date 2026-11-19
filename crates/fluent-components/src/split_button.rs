//! Fluent 2 `SplitButton`: a primary action with its siblings in a menu.
//!
//! The two halves are ordinary buttons that share one border: the primary keeps
//! its rounded left corners and squares off on the right, the menu half does the
//! mirror image and draws no left border, so the primary's right border is the
//! divider the Fluent stylesheet asks for. The primary appearance paints it
//! in a contrasting on-brand stroke, not the transparent outer stroke.
//!
//! The menu half is a [`crate::MenuDropdown`] whose trigger is that arrow, which
//! is the same object [`crate::MenuTrigger`] builds — open state, focus return,
//! Tab hand-off and Escape all keep working through the existing popover
//! lifecycle instead of a second implementation.
//!
//! The usage guidance that has no rendering counterpart here: a split button's
//! primary action must not be repeated in its menu, and a menu item that drops a
//! word from the primary label (primary "New message", item "Event") must carry
//! the full wording, because this GPUI snapshot publishes no
//! `aria-describedby`. Write the item labels in full instead.

use crate::icon::Icon;
use crate::menu::{Menu, MenuDropdown};
use fluent_core::gpui_compat::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use fluent_core::spec::ControlSize;
use fluent_core::spec::button as button_spec;
use fluent_core::spec::button::ButtonAppearance;
use fluent_icons::FluentIcon;
use fluent_theme::FluentTheme;

/// Click handler shape, matching `gpui_base::Button::on_click`.
pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Called with the state the caller should move to. A controlled caller can
/// refuse the request by leaving its value alone, so the component never keeps
/// the open state for it.
pub type SplitOpenHandler = std::rc::Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A Fluent 2 split button.
///
/// ```
/// use fluent_components::{Menu, MenuItem, SplitButton};
///
/// let menu = Menu::new("accept-menu")
///     .item(MenuItem::new("in-person", "Accept in person"))
///     .item(MenuItem::new("virtual", "Accept virtually"));
/// SplitButton::new("accept", "Accept", menu);
/// ```
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    label: SharedString,
    appearance: ButtonAppearance,
    size: ControlSize,
    icon: Option<FluentIcon>,
    menu: Menu,
    open: Option<bool>,
    default_open: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    on_open_change: Option<SplitOpenHandler>,
    a11y_label: Option<SharedString>,
    menu_label: Option<SharedString>,
    theme: Option<FluentTheme>,
}

impl SplitButton {
    /// Creates a split button whose primary action is `label` and whose other
    /// actions live in `menu`. `id` must stay stable across renders.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, menu: Menu) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            appearance: ButtonAppearance::Primary,
            size: ControlSize::Medium,
            icon: None,
            menu,
            open: None,
            default_open: false,
            disabled: false,
            on_click: None,
            on_open_change: None,
            a11y_label: None,
            menu_label: None,
            theme: None,
        }
    }

    pub fn appearance(mut self, appearance: ButtonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Icon for the primary half, before its label.
    pub fn icon(mut self, icon: FluentIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks both halves disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controlled open state of the menu half.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Accessible name for the primary half.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    /// Accessible name for the menu half. Defaults to "More options".
    pub fn menu_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.menu_label = Some(label.into());
        self
    }

    /// Primary action.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    /// Reports open requests from the menu half, in both controlled and
    /// uncontrolled use.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(handler));
        self
    }

    pub fn theme(mut self, theme: &FluentTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl RenderOnce for SplitButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store = window.use_keyed_state(
            SharedString::from(format!("split-button-open-{}", self.id)),
            cx,
            |_, _| self.default_open,
        );
        let open = self.open.unwrap_or_else(|| *store.read(cx));
        let menu_focus = window
            .use_keyed_state(
                SharedString::from(format!("split-button-menu-focus-{}", self.id)),
                cx,
                |_, cx| cx.focus_handle().tab_stop(true),
            )
            .read(cx)
            .clone();
        // The arrow's own handle: the popover restores focus here while it still
        // owns the panel, which is also what lets its Tab hand-off run.
        let arrow_focus = window
            .use_keyed_state(
                SharedString::from(format!("split-button-arrow-focus-{}", self.id)),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();

        // Fluent gives both halves one control height. The text half cannot be
        // trusted to reach it on its own: its label is laid out with the font's
        // own line box (measured 30.67 px for a medium button), not with the
        // token's 20 px line height, while the icon half lands on exactly
        // `padding * 2 + line_height + border * 2`. Set that shared minimum,
        // but let a taller label set the height of the entire row.
        let theme = self
            .theme
            .clone()
            .unwrap_or_else(|| FluentTheme::global(cx));
        let metrics = button_spec::resolve(
            &theme,
            &button_spec::ButtonProps {
                size: self.size,
                appearance: self.appearance,
                ..Default::default()
            },
        )
        .metrics;
        let control_height =
            metrics.padding_y * 2.0 + metrics.line_height + metrics.border_width * 2.0;

        let (arrow_min_width, chevron_size) = button_spec::split_arrow_metrics(self.size);
        let divider = button_spec::split_divider(&theme, self.appearance, self.disabled);
        let primary_id = ElementId::from(SharedString::from(format!("{}-primary", self.id)));
        let mut primary = crate::Button::new(primary_id)
            .theme(&theme)
            .trailing_border(divider)
            .appearance(self.appearance)
            .size(self.size)
            .disabled(self.disabled)
            .child(self.label.clone())
            // Square off the side that meets the menu half; the focus ring
            // follows the same corners, as the stylesheet's `:focus-visible`
            // rules do for the focused side.
            .rounded_tr(px(0.))
            .rounded_br(px(0.))
            .min_h(control_height)
            .stretch_height();
        if let Some(icon) = self.icon {
            primary = primary.icon(icon);
        }
        if let Some(label) = self.a11y_label {
            primary = primary.accessibility_label(label);
        }
        if let Some(handler) = self.on_click {
            primary = primary.on_click(handler);
        }

        let arrow_id = ElementId::from(SharedString::from(format!("{}-menu", self.id)));
        let mut arrow = crate::Button::new(arrow_id)
            .theme(&theme)
            .menu_expanded(open)
            .appearance(self.appearance)
            .size(self.size)
            .disabled(self.disabled)
            .icon_only()
            .track_focus(&arrow_focus)
            .rounded_tl(px(0.))
            .rounded_bl(px(0.))
            // The primary's right border is the divider; a second one here
            // would double it.
            .border_l(px(0.))
            .min_h(control_height)
            .min_w(arrow_min_width)
            .stretch_height()
            .child(Icon::new(FluentIcon::ChevronDown).size(chevron_size))
            .on_click({
                let store = store.clone();
                let on_change = self.on_open_change.clone();
                let controlled_open = self.open;
                move |_, window, cx| {
                    // Same rule as `MenuTrigger`: toggle from the value on
                    // screen, so a controlled caller that rejected the last
                    // request still gets the opposite of what it renders.
                    let current = controlled_open.unwrap_or_else(|| *store.read(cx));
                    let next = !current;
                    store.update(cx, |slot, _| *slot = next);
                    if let Some(handler) = on_change.as_ref() {
                        handler(next, window, cx);
                    }
                    window.refresh();
                }
            });
        arrow = arrow.accessibility_label(
            self.menu_label
                .clone()
                .unwrap_or_else(|| SharedString::from("More options")),
        );

        let dropdown = MenuDropdown::new(
            ElementId::from(SharedString::from(format!("{}-dropdown", self.id))),
            arrow,
            self.menu.compact_split_actions(),
        )
        .open(open)
        .stretch_trigger_height()
        .below_end_flush()
        .restore_focus(&arrow_focus)
        .track_focus(&menu_focus)
        .on_open_change({
            let store = store.clone();
            let on_change = self.on_open_change.clone();
            move |next, window, cx| {
                store.update(cx, |slot, _| *slot = next);
                if let Some(handler) = on_change.as_ref() {
                    handler(next, window, cx);
                }
            }
        });

        // Stretch on the cross axis, all the way through both trigger trees
        // to the painted buttons. Each half retains its own intrinsic width.
        div().flex().items_stretch().child(primary).child(dropdown)
    }
}

#[cfg(test)]
mod tests;
