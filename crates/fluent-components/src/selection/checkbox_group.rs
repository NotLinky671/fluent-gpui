//! Semantic grouping for sets of Fluent checkboxes.
use super::*;
use gpui::{Role, StatefulInteractiveElement as _};

/// A labelled set of independent [Checkbox]es.
///
/// The group publishes `Role::Group` with its accessible name and stacks its
/// checkboxes in a column. Each checkbox keeps its own name and state.
/// To add a "select all" parent, derive a separate [Checkbox]'s state from the
/// children and update their values in the parent's change handler.
#[derive(IntoElement)]
pub struct CheckboxGroup {
    id: ElementId,
    label: Option<SharedString>,
    size: Option<ControlSize>,
    items: Vec<Checkbox>,
    style: StyleRefinement,
}

impl CheckboxGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            size: None,
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Accessible name for the group, e.g. "Notification methods".
    ///
    /// Fluent asks for a descriptive group label. When a visible heading is
    /// shown too — as the gallery does — pass the same words, so the
    /// announcement and the heading agree. The heading itself is the caller's
    /// element: this container stays free of prose and keeps only the group
    /// semantics.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Applies a size to every checkbox in the group.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.items.push(checkbox);
        self
    }
}

impl Styled for CheckboxGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CheckboxGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut group = div()
            .id(self.id)
            .role(Role::Group)
            .flex()
            .flex_col()
            .gap(FluentTheme::global(cx).tokens().spacing.vertical.s)
            .refine_style(&self.style);
        if let Some(label) = self.label {
            group = group.aria_label(label);
        }
        for mut item in self.items {
            if let Some(size) = self.size {
                item.size = size;
            }
            group = group.child(item);
        }
        group
    }
}
