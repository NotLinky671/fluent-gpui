//! Fluent 2 `Combobox`: an editable text field with a connected option list.
//!
//! The text engine is [`InputState`] through [`crate::TextInput`], so typing,
//! IME, selection, undo and disabled behavior are the native ones. The list is a
//! controlled [`crate::Popover`] owned by an internal view entity, which lets the
//! panel open on the same frame as a click or an arrow key without moving focus
//! out of the editor.
//!
//! Single-select commits the option's text into the field and closes; dismissing
//! the list restores the selected option's text. Multi-select toggles checkboxes,
//! leaves the query and placeholder alone and keeps the list open. With
//! [`Combobox::allow_freeform`], Enter on unmatched text reports
//! [`Combobox::on_freeform`] and leaves that text in the field.

use std::rc::Rc;

use fluent_core::gpui_compat::StyledExt as _;
use fluent_core::gpui_compat::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    RenderOnce, Role, ScrollHandle, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Window, div, px,
};
use fluent_core::spec::ControlSize;
use fluent_core::spec::combobox::{self, ComboboxFieldProps};
use fluent_core::spec::menu;
use fluent_theme::FluentTheme;
use gpui::prelude::FluentBuilder as _;
use gpui::{AppContext as _, EntityInputHandler as _};
use gpui_base::input::{InputEvent, InputState};

use crate::{FluentIcon, Icon, Label, TextInput};

/// Called with a proposed selection. Controlled callers decide whether to accept it.
pub type ComboboxChangeHandler = Rc<dyn Fn(&[SharedString], &mut Window, &mut App) + 'static>;

/// Called when freeform text is submitted and no option matches it.
pub type ComboboxFreeformHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// One option in a [`Combobox`].
///
/// `value` is the stable identity: callbacks, controlled selection and the
/// keyboard current row all use it. `text` is what the list shows, what typing
/// matches, and what a single-select field displays after the option is chosen.
/// Values must be unique within an option list. Localizing the label need not
/// change the identity.
#[derive(Clone)]
pub struct ComboboxOption {
    value: SharedString,
    text: SharedString,
    disabled: bool,
    content: Option<Rc<dyn Fn() -> AnyElement>>,
}

impl ComboboxOption {
    pub fn new(value: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            text: text.into(),
            disabled: false,
            content: None,
        }
    }

    /// Replaces the visual contents of the option's label slot. Create a fresh
    /// element on each call; the original text remains the accessible name,
    /// filter key and single-select display. Keep the contents non-interactive.
    pub fn content<E: IntoElement>(mut self, build: impl Fn() -> E + 'static) -> Self {
        self.content = Some(Rc::new(move || build().into_any_element()));
        self
    }

    /// A disabled option stays visible and announced, but cannot be chosen and
    /// is skipped by arrow navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A Fluent 2 combobox.
///
/// ```
/// use fluent_components::{Combobox, ComboboxOption};
/// use gpui::{AppContext as _, Window};
/// use gpui_base::input::InputState;
///
/// fn build(window: &mut Window, cx: &mut gpui::App) {
///     let input = cx.new(|cx| InputState::new(window, cx).placeholder("Pick a fruit"));
///     let _field = Combobox::new(&input)
///         .label("Fruit")
///         .options([
///             ComboboxOption::new("apple", "Apple"),
///             ComboboxOption::new("banana", "Banana"),
///         ]);
/// }
/// ```
#[derive(IntoElement)]
pub struct Combobox {
    input: Entity<InputState>,
    options: Vec<ComboboxOption>,
    label: Option<SharedString>,
    placeholder: Option<SharedString>,
    a11y_label: Option<SharedString>,
    size: ControlSize,
    disabled: Option<bool>,
    invalid: bool,
    multiselect: bool,
    allow_freeform: bool,
    selected: Option<Vec<SharedString>>,
    default_selected: Option<Vec<SharedString>>,
    open: Option<bool>,
    default_open: bool,
    on_change: Option<ComboboxChangeHandler>,
    on_freeform: Option<ComboboxFreeformHandler>,
    on_open_change: Option<crate::popover::OpenChangeHandler>,
    style: StyleRefinement,
}

impl Combobox {
    /// Uses a dedicated, persistent single-line input entity. The combobox owns
    /// its displayed text; set an initial option with [`Self::default_selected`].
    pub fn new(input: &Entity<InputState>) -> Self {
        Self {
            input: input.clone(),
            options: Vec::new(),
            label: None,
            placeholder: None,
            a11y_label: None,
            size: ControlSize::Medium,
            disabled: None,
            invalid: false,
            multiselect: false,
            allow_freeform: false,
            selected: None,
            default_selected: None,
            open: None,
            default_open: false,
            on_change: None,
            on_freeform: None,
            on_open_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Visible label above the field. Use it instead of relying on a
    /// placeholder: the label stays visible after a value is chosen.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Placeholder shown only while the field is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Explicit accessible name. Defaults to the visible label, then
    /// `"Combobox"`.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = ComboboxOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Disables typing, opening and option activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Shows the error border on the closed field.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Shows a checkbox per option and toggles options without closing.
    pub fn multiselect(mut self, multiselect: bool) -> Self {
        self.multiselect = multiselect;
        self
    }

    /// In single-select mode, allows Enter on unmatched text to be submitted through
    /// [`Self::on_freeform`].
    pub fn allow_freeform(mut self, allow: bool) -> Self {
        self.allow_freeform = allow;
        self
    }

    /// Controlled selection. The caller owns the values and must pass the new
    /// list back for the checkboxes and the single-select text to change.
    ///
    /// Rejected choices never become the committed text.
    pub fn selected(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Uncontrolled initial selection. It initializes the component once and is
    /// never reapplied on later frames.
    pub fn default_selected(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_selected = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Controlled open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Uncontrolled initial open state.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Reports a proposed selection. Uncontrolled state accepts it immediately;
    /// controlled state changes only after the caller supplies the new values.
    pub fn on_change(
        mut self,
        handler: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Reports Enter on unmatched text when [`Self::allow_freeform`] is set.
    pub fn on_freeform(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_freeform = Some(Rc::new(handler));
        self
    }

    /// Reports a requested popup transition. A controlled caller must supply the new state.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Combobox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone)]
struct Config {
    options: Vec<ComboboxOption>,
    label: Option<SharedString>,
    placeholder: Option<SharedString>,
    a11y_label: Option<SharedString>,
    size: ControlSize,
    disabled: Option<bool>,
    invalid: bool,
    multiselect: bool,
    allow_freeform: bool,
    selection: Vec<SharedString>,
    selection_controlled: bool,
    open: Option<bool>,
    on_change: Option<ComboboxChangeHandler>,
    on_freeform: Option<ComboboxFreeformHandler>,
    on_open_change: Option<crate::popover::OpenChangeHandler>,
    style: StyleRefinement,
}

#[derive(Clone)]
struct VisibleOption {
    value: SharedString,
    text: SharedString,
    content: Option<Rc<dyn Fn() -> AnyElement>>,
    disabled: bool,
    selected: bool,
}

struct ComboboxView {
    input: Entity<InputState>,
    config: Config,
    /// Owned selection when the caller does not control it.
    selection: Vec<SharedString>,
    open: bool,
    /// The last text typed into the field; `None` means the list is unfiltered.
    query: Option<SharedString>,
    observed_input: SharedString,
    /// Identity of the keyboard-current row. Stable across option list changes.
    active_value: Option<SharedString>,
    /// Whether `active_value` came from an arrow key, which is what makes Space
    /// activate instead of typing a space.
    keyboard_active: bool,
    keyboard_epoch: u64,
    hover_value: Option<SharedString>,
    /// Last submitted freeform value, independent of the in-progress query.
    freeform_text: Option<SharedString>,
    /// A click inside the popup belongs to this input, including scroll and padding.
    popup_hitbox: crate::popover::PanelHitbox,
    scroll: ScrollHandle,
    scroll_shown: Option<SharedString>,
    scroll_served: u64,
}

impl ComboboxView {
    fn new(
        input: Entity<InputState>,
        config: Config,
        default_open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection = config.selection.clone();
        let observed_input = input.read(cx).value();
        let mut this = Self {
            input,
            config,
            selection,
            open: default_open,
            query: None,
            observed_input,
            active_value: None,
            keyboard_active: false,
            keyboard_epoch: 0,
            hover_value: None,
            freeform_text: None,
            popup_hitbox: Default::default(),
            scroll: ScrollHandle::new(),
            scroll_shown: None,
            scroll_served: 0,
        };
        this.apply_placeholder(window, cx);
        this.sync_display_now(window, cx);
        if this.is_open() && !this.is_disabled(cx) {
            this.choose_initial_active(false);
        }
        this
    }

    fn effective_selection(&self) -> &[SharedString] {
        if self.config.selection_controlled {
            &self.config.selection
        } else {
            &self.selection
        }
    }

    fn is_open(&self) -> bool {
        self.config.open.unwrap_or(self.open)
    }

    fn is_disabled(&self, cx: &App) -> bool {
        self.config
            .disabled
            .unwrap_or_else(|| self.input.read(cx).presentation().is_disabled())
    }

    fn is_composing(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.input.update(cx, |input, cx| {
            input.marked_text_range(window, cx).is_some()
        })
    }

    fn label_text(&self) -> SharedString {
        self.config
            .a11y_label
            .clone()
            .or_else(|| self.config.label.clone())
            .unwrap_or_else(|| SharedString::from("Combobox"))
    }

    fn display_text(&self) -> SharedString {
        if self.config.multiselect {
            return SharedString::default();
        }
        if let Some(text) = &self.freeform_text {
            return text.clone();
        }
        let Some(value) = self.effective_selection().first() else {
            return SharedString::default();
        };
        self.config
            .options
            .iter()
            .find(|option| &option.value == value)
            .map_or_else(|| value.clone(), |option| option.text.clone())
    }

    fn apply_placeholder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(placeholder) = self.config.placeholder.clone() else {
            return;
        };
        let current = self.input.read(cx).presentation().placeholder().clone();
        if current != placeholder {
            self.input.update(cx, |state, cx| {
                state.set_placeholder(placeholder, window, cx)
            });
        }
    }

    fn apply_config(&mut self, config: Config, window: &mut Window, cx: &mut Context<Self>) {
        let was_open = self.is_open();
        let previous_display = self.display_text();
        let previous_selection = self.effective_selection().to_vec();
        let same_mode = self.config.multiselect == config.multiselect;
        self.config = config;
        self.apply_placeholder(window, cx);
        if previous_selection != self.effective_selection()
            || !same_mode
            || !self.config.allow_freeform
        {
            self.freeform_text = None;
        }
        let disabled = self.is_disabled(cx);
        if disabled && self.config.open.is_none() {
            self.open = false;
        }
        let now_open = self.is_open();
        if (was_open && !now_open) || !same_mode || (disabled && self.query.is_some()) {
            self.on_closed(window, cx);
        } else if self.query.is_none() && previous_display != self.display_text() {
            self.sync_display_now(window, cx);
        }
        if now_open && !disabled {
            if !was_open && self.query.is_none() && self.active_value.is_none() {
                self.choose_initial_active(false);
            } else if let Some(active) = &self.active_value
                && !self
                    .config
                    .options
                    .iter()
                    .any(|option| &option.value == active && !option.disabled)
            {
                self.active_value = None;
                self.keyboard_active = false;
            }
        }
    }

    fn visible_options(&self) -> Vec<VisibleOption> {
        let config = &self.config;
        let selection = self.effective_selection();
        let query = self
            .query
            .as_ref()
            .map(|query| query.trim().to_lowercase())
            .filter(|query| !query.is_empty());
        config
            .options
            .iter()
            .filter(|option| {
                query
                    .as_ref()
                    .is_none_or(|query| option.text.to_lowercase().contains(query))
            })
            .map(|option| VisibleOption {
                value: option.value.clone(),
                text: option.text.clone(),
                content: option.content.clone(),
                disabled: option.disabled,
                selected: selection.contains(&option.value),
            })
            .collect()
    }

    fn choose_initial_active(&mut self, last: bool) {
        let visible = self.visible_options();
        let selected = self.effective_selection();
        let candidate = visible
            .iter()
            .find(|option| !option.disabled && selected.contains(&option.value))
            .or_else(|| {
                if last {
                    visible.iter().rev().find(|option| !option.disabled)
                } else {
                    visible.iter().find(|option| !option.disabled)
                }
            });
        self.active_value = candidate.map(|option| option.value.clone());
    }

    fn on_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.query = None;
        self.active_value = None;
        self.keyboard_active = false;
        self.hover_value = None;
        self.scroll_shown = None;
        self.sync_display_now(window, cx);
    }

    fn request_open(&mut self, last: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open() || self.is_disabled(cx) {
            return;
        }
        if self.config.open.is_none() {
            self.open = true;
        }
        if self.query.is_none() {
            self.choose_initial_active(last);
        }
        if let Some(handler) = self.config.on_open_change.clone() {
            handler(true, window, cx);
        }
        cx.notify();
    }

    fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_disabled(cx) {
            return;
        }
        if !self.is_open() {
            if self.query.is_some() {
                self.on_closed(window, cx);
                cx.notify();
            }
            return;
        }
        if self.config.open.is_none() {
            self.open = false;
            self.on_closed(window, cx);
        }
        if let Some(handler) = self.config.on_open_change.clone() {
            handler(false, window, cx);
        }
        cx.notify();
    }

    fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_open() {
            self.dismiss(window, cx);
        } else {
            self.request_open(false, window, cx);
        }
    }

    fn move_active(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_disabled(cx) || self.is_composing(window, cx) {
            return;
        }
        if !self.is_open() {
            self.request_open(delta < 0, window, cx);
            if self.query.is_none() {
                self.keyboard_active = self.active_value.is_some();
                self.keyboard_epoch = self.keyboard_epoch.wrapping_add(1);
                cx.notify();
                return;
            }
        }
        let visible = self.visible_options();
        let enabled: Vec<&VisibleOption> =
            visible.iter().filter(|option| !option.disabled).collect();
        if enabled.is_empty() {
            return;
        }
        let current = self
            .active_value
            .as_ref()
            .and_then(|active| enabled.iter().position(|option| &option.value == active));
        let next = match current {
            Some(index) => (index as isize + delta).rem_euclid(enabled.len() as isize) as usize,
            None if delta > 0 => 0,
            None => enabled.len() - 1,
        };
        self.active_value = Some(enabled[next].value.clone());
        self.hover_value = None;
        self.keyboard_active = true;
        self.keyboard_epoch = self.keyboard_epoch.wrapping_add(1);
        cx.notify();
    }

    fn activate_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_disabled(cx) || self.is_composing(window, cx) {
            return;
        }
        if let Some(value) = self.active_value.clone()
            && self
                .visible_options()
                .iter()
                .any(|option| option.value == value && !option.disabled)
        {
            self.commit_option(&value, window, cx);
            return;
        }
        if self.query.is_some() {
            let text = self.input.read(cx).value();
            let folded = text.trim().to_lowercase();
            if let Some(value) = self
                .config
                .options
                .iter()
                .find(|option| !option.disabled && option.text.trim().to_lowercase() == folded)
                .map(|option| option.value.clone())
            {
                self.commit_option(&value, window, cx);
            } else if self.config.allow_freeform && !self.config.multiselect && !folded.is_empty() {
                if !self.config.selection_controlled {
                    self.selection.clear();
                }
                self.freeform_text = Some(text.clone());
                self.active_value = None;
                self.keyboard_active = false;
                self.query = None;
                if let Some(handler) = self.config.on_freeform.clone() {
                    handler(&text, window, cx);
                }
                self.dismiss(window, cx);
            }
        }
    }

    fn commit_option(&mut self, value: &SharedString, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_disabled(cx)
            || !self.is_open()
            || !self
                .config
                .options
                .iter()
                .any(|option| &option.value == value && !option.disabled)
        {
            return;
        }
        let mut next = self.effective_selection().to_vec();
        if self.config.multiselect {
            if let Some(position) = next.iter().position(|item| item == value) {
                next.remove(position);
            } else {
                next.push(value.clone());
            }
        } else {
            next = vec![value.clone()];
            self.freeform_text = None;
            self.query = None;
            self.active_value = Some(value.clone());
        }
        if !self.config.selection_controlled {
            self.selection = next.clone();
        }
        if !self.config.multiselect {
            self.sync_display_now(window, cx);
        }
        if let Some(handler) = self.config.on_change.clone() {
            handler(&next, window, cx);
        }
        if !self.config.multiselect {
            self.dismiss(window, cx);
        }
        cx.notify();
    }

    fn sync_display_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let desired = self.display_text();
        if self.input.read(cx).value() != desired {
            self.input
                .update(cx, |state, cx| state.set_value(desired, window, cx));
        }
        self.observed_input = self.input.read(cx).value();
    }

    fn on_input_event(&mut self, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            InputEvent::Change if !self.is_disabled(cx) => {
                let value = self.input.read(cx).value();
                // The native editor can report a change even if a single-line
                // edit was normalized away (e.g. Enter inserting a newline).
                if value == self.observed_input {
                    return;
                }
                self.observed_input = value.clone();
                self.query = Some(value);
                self.keyboard_active = false;
                self.hover_value = None;
                self.active_value = None;
                self.request_open(false, window, cx);
                cx.notify();
            }
            InputEvent::PressEnter {
                secondary: false,
                shift: false,
            } if self.is_open() || self.query.is_some() => {
                self.activate_current(window, cx);
            }
            InputEvent::Blur if !self.is_open() && self.query.is_some() => {
                self.dismiss(window, cx);
            }
            _ => {}
        }
    }

    fn set_pointer_hover(&mut self, value: Option<SharedString>, cx: &mut Context<Self>) {
        if self.hover_value == value {
            return;
        }
        self.hover_value = value.clone();
        if let Some(value) = value
            && self.active_value.as_ref() != Some(&value)
        {
            self.active_value = Some(value);
            self.keyboard_active = false;
        }
        cx.notify();
    }

    fn render_field(
        &self,
        config: &Config,
        field_spec: &fluent_core::spec::input::InputSpec,
        theme: &FluentTheme,
        cx: &mut Context<Self>,
    ) -> fluent_core::gpui_compat::AnyElement {
        let focus_handle = self.input.read(cx).presentation().focus_handle().clone();
        let disabled = self.is_disabled(cx);
        let text_color = if disabled {
            field_spec.disabled_text
        } else {
            field_spec.text
        };

        let trigger = div()
            .id(SharedString::from(format!(
                "combobox-trigger-{:?}",
                self.input.entity_id()
            )))
            .relative()
            .flex()
            .items_center()
            .w_full()
            .cursor_pointer()
            .on_click({
                let view = cx.entity();
                move |_, window, cx| {
                    view.update(cx, |view, cx| {
                        if view.is_disabled(cx) {
                            return;
                        }
                        if !view.is_open() {
                            view.request_open(false, window, cx);
                        }
                    });
                }
            })
            .child(
                TextInput::new(&self.input)
                    .size(config.size)
                    .invalid(config.invalid)
                    .when_some(config.disabled, TextInput::disabled)
                    .editor_key_context(crate::COMBOBOX_KEY_CONTEXT)
                    .retain_focus_on_outside_press({
                        let hitbox = self.popup_hitbox.clone();
                        move |window| {
                            hitbox
                                .borrow()
                                .as_ref()
                                .is_some_and(|hitbox| hitbox.is_hovered(window))
                        }
                    })
                    .accessibility_role(Role::EditableComboBox)
                    .accessibility_label(self.label_text())
                    .content_after(
                        div()
                            .id(SharedString::from(format!(
                                "combobox-chevron-{:?}",
                                self.input.entity_id()
                            )))
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(16.))
                            .h_full()
                            .text_color(text_color)
                            .when(!disabled, |el| el.cursor_pointer())
                            .on_click({
                                let view = cx.entity();
                                move |_, window, cx| {
                                    cx.stop_propagation();
                                    view.update(cx, |view, cx| {
                                        if !view.is_disabled(cx) {
                                            let focus = view
                                                .input
                                                .read(cx)
                                                .presentation()
                                                .focus_handle()
                                                .clone();
                                            focus.focus(window, cx);
                                            view.toggle(window, cx);
                                        }
                                    });
                                }
                            })
                            .child(Icon::new(FluentIcon::ChevronDown).size(px(12.))),
                    ),
            );

        if let Some(label) = config.label.clone() {
            let gap = fluent_core::spec::field::resolve(theme, config.size).label_gap;
            div()
                .flex()
                .flex_col()
                .gap(gap)
                .w_full()
                .child(
                    Label::new(label)
                        .size(config.size)
                        .disabled(disabled)
                        .for_focus(&focus_handle),
                )
                .child(trigger)
                .into_any_element()
        } else {
            trigger.into_any_element()
        }
    }

    fn render_panel(
        &mut self,
        config: &Config,
        field_spec: &fluent_core::spec::input::InputSpec,
        theme: &FluentTheme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let surface = combobox::surface(theme);
        let shadow = theme.tokens().shadow.s16.to_vec();
        let margin = fluent_core::spec::popover::resolve(theme).viewport_margin
            + window.client_inset().unwrap_or_default();
        let max_height = combobox::max_height(window.viewport_size().height, margin);
        let visible = self.visible_options();

        // Keep the current row in view on keyboard moves, but do not fight a
        // pointer wheel scroll on ordinary repaints.
        if let Some(active) = self.active_value.as_ref()
            && let Some(index) = visible.iter().position(|option| &option.value == active)
        {
            let wanted = self.scroll_shown.as_ref() != Some(active)
                || self.scroll_served != self.keyboard_epoch;
            if wanted {
                self.scroll.scroll_to_item(index);
                self.scroll_shown = Some(active.clone());
                self.scroll_served = self.keyboard_epoch;
            }
        }

        let mut rows = Vec::with_capacity(visible.len());
        for (position, option) in visible.iter().enumerate() {
            let spec = combobox::option(theme, option.disabled);
            let active = !option.disabled
                && self.keyboard_active
                && self.active_value.as_ref() == Some(&option.value);
            let hovered = !option.disabled && self.hover_value.as_ref() == Some(&option.value);
            let background =
                combobox::row_background(&spec, hovered, option.selected && !option.disabled);
            let foreground = if option.disabled {
                spec.row.disabled_foreground
            } else {
                spec.row.foreground
            };

            let leading = config.multiselect.then(|| {
                let (box_background, border, mark) = if option.disabled {
                    (
                        spec.disabled_check_background,
                        spec.disabled_check_border,
                        spec.disabled_check_mark,
                    )
                } else if option.selected {
                    (spec.check_background, spec.check_border, spec.check_mark)
                } else {
                    (
                        fluent_core::gpui_compat::Hsla::transparent_black(),
                        spec.unchecked_border,
                        spec.check_mark,
                    )
                };
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(spec.check_size)
                    .h(spec.check_size)
                    .rounded(spec.check_radius)
                    .flex_shrink_0()
                    .border(spec.check_border_width)
                    .border_color(border)
                    .bg(box_background)
                    .when(option.selected, |el| {
                        el.child(Icon::new(FluentIcon::Checkmark).size(px(12.)).color(mark))
                    })
                    .into_any_element()
            });

            let row = div()
                .id(SharedString::from(format!(
                    "combobox-option-{}",
                    option.value
                )))
                .relative()
                .flex()
                .flex_shrink_0()
                .items_center()
                .h(spec.row.height)
                .px(spec.row.padding_x)
                .gap(spec.row.gap)
                .rounded(spec.row.radius)
                .bg(background)
                .text_color(foreground)
                .text_size(spec.row.font_size)
                .line_height(spec.row.line_height)
                .role(Role::ListBoxOption)
                .aria_label(option.text.clone())
                .aria_selected(option.selected)
                .aria_position_in_set(position + 1)
                .aria_size_of_set(visible.len())
                .a11y_synthetic_children({
                    let disabled = option.disabled;
                    move |builder| {
                        if disabled {
                            builder.parent_node().set_disabled();
                        }
                    }
                })
                .when(!option.disabled, |el| el.cursor_pointer())
                .when_some(leading, |el, leading| el.child(leading))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(option.content.as_ref().map_or_else(
                            || option.text.clone().into_any_element(),
                            |build| build(),
                        )),
                )
                .when(active, |el| {
                    el.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(spec.row.radius)
                            .border(spec.active_border_width)
                            .border_color(spec.active_border),
                    )
                });

            let row = if option.disabled {
                let view = cx.entity();
                row.on_mouse_move(move |_, _, cx| {
                    view.update(cx, |view, cx| view.set_pointer_hover(None, cx));
                })
            } else {
                let view = cx.entity();
                let value = option.value.clone();
                row.on_mouse_move(move |_, _, cx| {
                    let value = value.clone();
                    view.update(cx, |view, cx| {
                        view.set_pointer_hover(Some(value), cx);
                    });
                })
                .on_click({
                    let view = cx.entity();
                    let value = option.value.clone();
                    move |_, window, cx| {
                        view.update(cx, |view, cx| view.commit_option(&value, window, cx));
                    }
                })
            };
            rows.push(row.into_any_element());
        }

        if rows.is_empty() {
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .h(menu::item(theme, &Default::default()).height)
                    .px(surface.padding)
                    .text_color(field_spec.placeholder)
                    .child(SharedString::from("No options"))
                    .into_any_element(),
            );
        }

        let list = div()
            .id(SharedString::from(format!(
                "combobox-list-{:?}",
                self.input.entity_id()
            )))
            .flex()
            .flex_col()
            .gap(px(2.))
            .max_h((max_height - surface.padding - surface.padding).max(px(0.)))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(rows);

        let view = cx.entity();
        div()
            .id(SharedString::from(format!(
                "combobox-panel-{:?}",
                self.input.entity_id()
            )))
            .w_full()
            .max_h(max_height)
            .p(surface.padding)
            .rounded(surface.radius)
            .bg(surface.background)
            .text_color(surface.foreground)
            .shadow(shadow)
            .role(Role::ListBox)
            .aria_label(self.label_text())
            .a11y_synthetic_children({
                let multiselect = config.multiselect;
                move |builder| {
                    if multiselect {
                        builder.parent_node().set_multiselectable();
                    }
                }
            })
            .on_hover(move |hovered, _, cx| {
                if !*hovered {
                    let view = view.clone();
                    view.update(cx, |view, cx| {
                        view.set_pointer_hover(None, cx);
                    });
                }
            })
            .child(list)
    }
}

impl Render for ComboboxView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let config = self.config.clone();
        let theme = FluentTheme::global(cx);
        let field_props = ComboboxFieldProps {
            size: config.size,
            disabled: self.is_disabled(cx),
            invalid: config.invalid,
        };
        let field_spec = combobox::field(&theme, &field_props);
        let is_open = self.is_open() && !field_props.disabled;
        // Never use a hitbox saved from a previous or now-clipped popup.
        *self.popup_hitbox.borrow_mut() = None;
        let label_text = self.label_text();
        let field = self.render_field(&config, &field_spec, &theme, cx);
        let panel = if is_open {
            Some(
                self.render_panel(&config, &field_spec, &theme, window, cx)
                    .into_any_element(),
            )
        } else {
            None
        };

        let view = cx.entity();
        let mut popover = crate::Popover::new(SharedString::from(format!(
            "combobox-popover-{:?}",
            self.input.entity_id()
        )))
        .draw_panel_surface(false)
        .match_trigger_width(combobox::surface(&theme).min_width)
        .publish_panel_hitbox(self.popup_hitbox.clone())
        .trigger(field)
        .open(is_open);
        if let Some(panel) = panel {
            popover = popover.content(panel);
        }
        popover = popover.on_open_change({
            let view = view.clone();
            move |open, window, cx| {
                view.update(cx, |view, cx| {
                    if !open {
                        view.dismiss(window, cx);
                    }
                });
            }
        });

        div()
            .id(SharedString::from(format!(
                "combobox-{:?}",
                self.input.entity_id()
            )))
            .role(Role::ComboBox)
            .aria_label(label_text)
            .aria_expanded(is_open)
            .a11y_synthetic_children(move |builder| {
                let node = builder.parent_node();
                node.set_has_popup(gpui::accesskit::HasPopup::Listbox);
                if field_props.disabled {
                    node.set_disabled();
                }
            })
            .flex()
            .flex_col()
            .w_full()
            .on_action({
                let view = view.clone();
                move |_: &crate::ComboboxNext, window, cx| {
                    view.update(cx, |view, cx| view.move_active(1, window, cx));
                }
            })
            .on_action({
                let view = view.clone();
                move |_: &crate::ComboboxPrev, window, cx| {
                    view.update(cx, |view, cx| view.move_active(-1, window, cx));
                }
            })
            .on_action({
                let view = view.clone();
                move |_: &crate::ComboboxEscape, window, cx| {
                    let handled = view.update(cx, |view, cx| {
                        if (view.is_open() || view.query.is_some())
                            && !view.is_composing(window, cx)
                        {
                            view.dismiss(window, cx);
                            true
                        } else {
                            false
                        }
                    });
                    if !handled {
                        cx.propagate();
                    }
                }
            })
            .on_action({
                let view = view.clone();
                move |_: &crate::ComboboxTab, window, cx| {
                    view.update(cx, |view, cx| view.dismiss(window, cx));
                    crate::root::advance_focus(window, cx, Window::focus_next);
                }
            })
            .on_action({
                let view = view.clone();
                move |_: &crate::ComboboxTabBackward, window, cx| {
                    view.update(cx, |view, cx| view.dismiss(window, cx));
                    crate::root::advance_focus(window, cx, Window::focus_prev);
                }
            })
            .on_key_down(move |event, window, cx| {
                let stroke = &event.keystroke;
                if stroke.key != "space" || stroke.modifiers != gpui::Modifiers::default() {
                    return;
                }
                let activate = view.update(cx, |view, cx| {
                    if !view.keyboard_active || !view.is_open() || view.is_composing(window, cx) {
                        return false;
                    }
                    if !event.is_held {
                        view.activate_current(window, cx);
                    }
                    true
                });
                if activate {
                    cx.stop_propagation();
                }
            })
            .refine_style(&config.style)
            .child(popover)
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selection = self
            .selected
            .clone()
            .or_else(|| self.default_selected.clone())
            .unwrap_or_default();
        let config = Config {
            options: self.options,
            label: self.label,
            placeholder: self.placeholder,
            a11y_label: self.a11y_label,
            size: self.size,
            disabled: self.disabled,
            invalid: self.invalid,
            multiselect: self.multiselect,
            allow_freeform: self.allow_freeform,
            selection,
            selection_controlled: self.selected.is_some(),
            open: self.open,
            on_change: self.on_change,
            on_freeform: self.on_freeform,
            on_open_change: self.on_open_change,
            style: self.style.clone(),
        };
        let view_key = SharedString::from(format!("combobox-view-{:?}", self.input.entity_id()));
        let input = self.input.clone();
        let initial_config = config.clone();
        let default_open = self.default_open;
        let view_state = window.use_keyed_state(view_key, cx, move |window, cx| {
            cx.new(|cx| ComboboxView::new(input, initial_config, default_open, window, cx))
        });
        let view = view_state.read(cx).clone();

        let view_for_sub = view.clone();
        let subscribe_key =
            SharedString::from(format!("combobox-subscribe-{:?}", self.input.entity_id()));
        let input_for_sub = self.input.clone();
        let _subscription = window.use_keyed_state(subscribe_key, cx, move |window, cx| {
            window.subscribe(&input_for_sub, cx, move |_input, event, window, cx| {
                view_for_sub.update(cx, |view, cx| {
                    view.on_input_event(event, window, cx);
                });
            })
        });

        view.update(cx, |view, cx| view.apply_config(config, window, cx));
        view
    }
}

#[cfg(test)]
mod tests;
