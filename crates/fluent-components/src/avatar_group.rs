//! Fluent 2 [AvatarGroup]: a row of [Avatar]s that overlap, spread or collapse
//! into a "+N" trigger with a panel of the members it hides.
//!
//! Geometry, the overflow partition and the panel metrics come from
//! [fluent_core::spec::avatar_group]; this module lays the row out, owns the
//! panel's open state and paints the separators.
//!
//! Upstream's third layout, `pie`, is not implemented: it divides one circle
//! with CSS `clip-path` plus a `scale(0.5)` transform on the right-hand
//! avatars, and this GPUI snapshot only clips rectangles. The gap is recorded
//! in `docs/subsystems/avatar.md` and
//! `docs/validation/avatar-group-2026-11-17.md`.

use fluent_core::gpui_compat::StyledExt as _;
use fluent_core::spec::avatar::{self, AvatarShape, AvatarSize, AvatarStyle};
use fluent_core::spec::avatar_group::{self, AvatarGroupLayout};
use fluent_core::spec::feedback;
use fluent_theme::FluentTheme;
use gpui::{
    App, BoxShadow, ElementId, Hsla, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, div, point, px,
};

use crate::Avatar;
use crate::popover::Popover;

/// The overflow panel's state: whether it is open and how many times it has
/// been opened.
///
/// The counter is what restarts the reveal. The panel only exists while it is
/// open, so a fresh mount cannot be detected from the element tree; counting
/// the openings gives the animation a generation to key on.
#[derive(Clone, Copy, Debug, Default)]
struct OpenState {
    open: bool,
    opens: u64,
}

/// A Fluent 2 avatar group.
#[derive(IntoElement)]
pub struct AvatarGroup {
    members: Vec<Avatar>,
    size: AvatarSize,
    layout: AvatarGroupLayout,
    max_inline_items: usize,
    default_open: bool,
    label: Option<SharedString>,
    separator_color: Option<Hsla>,
    id: Option<ElementId>,
    style: StyleRefinement,
}

impl AvatarGroup {
    /// Groups `members` in the spread layout at the [Avatar] default size.
    pub fn new(members: impl IntoIterator<Item = Avatar>) -> Self {
        Self {
            members: members.into_iter().collect(),
            size: AvatarSize::Medium,
            layout: AvatarGroupLayout::Spread,
            max_inline_items: 5,
            default_open: false,
            label: None,
            separator_color: None,
            id: None,
            style: StyleRefinement::default(),
        }
    }

    /// The diameter of every avatar in the group. Upstream reads it from the
    /// items; here one value keeps the row and the separators consistent.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn layout(mut self, layout: AvatarGroupLayout) -> Self {
        self.layout = layout;
        self
    }

    /// How many avatars fit in the row before the `+N` trigger takes the last
    /// slot. Upstream defaults to 5.
    pub fn max_inline_items(mut self, items: usize) -> Self {
        self.max_inline_items = items;
        self
    }

    /// Whether the overflow panel starts open. Mostly useful for fixtures
    /// and for panels an app wants to show without a click.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The group's accessible name. Defaults to the member count.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The colour of the ring the stack layout paints between avatars.
    /// Defaults to `colorNeutralBackground2`, like upstream's box shadow.
    pub fn separator_color(mut self, color: Hsla) -> Self {
        self.separator_color = Some(color);
        self
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
}

impl Styled for AvatarGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AvatarGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = FluentTheme::global(cx);
        let tokens = theme.tokens();
        let total = self.members.len();
        let spec = avatar_group::group(&theme, self.size, self.layout);
        let partition = avatar_group::partition(total, self.max_inline_items);

        let id = self
            .id
            .unwrap_or_else(|| crate::identity::at("avatar-group", window));
        // The trigger's focus node outlives a render, so the keyboard can come
        // back to it after the panel closes.
        let trigger_focus = window
            .use_keyed_state(
                SharedString::from(format!("avatar-group-focus-{id}")),
                cx,
                |_, cx| cx.focus_handle(),
            )
            .read(cx)
            .clone();
        let open_store = window.use_keyed_state(
            SharedString::from(format!("avatar-group-open-{id}")),
            cx,
            |_, _| OpenState {
                open: self.default_open,
                opens: 0,
            },
        );
        let open_state = *open_store.read(cx);
        let open = open_state.open;

        let separator = self
            .separator_color
            .unwrap_or(tokens.color.neutral_background_2);
        let label = self.label.unwrap_or_else(|| {
            if total == 1 {
                SharedString::from("1 person")
            } else {
                SharedString::from(format!("{total} people"))
            }
        });

        let mut members = self.members;
        let hidden: Vec<Avatar> = members.drain(..partition.overflow).collect();

        let mut row = div()
            .id(id.clone())
            .flex()
            .items_center()
            .role(Role::Group)
            .aria_label(label);

        for (index, member) in members.into_iter().enumerate() {
            let square = member.avatar_shape() == AvatarShape::Square;
            let radius = if square {
                avatar::avatar(
                    &theme,
                    &AvatarStyle {
                        size: self.size,
                        shape: AvatarShape::Square,
                        ..Default::default()
                    },
                )
                .radius
            } else {
                tokens.radius.circular
            };
            let avatar = member.size(self.size);
            let mut slot = div().size(self.size.pixels()).rounded(radius);
            if index > 0 {
                slot = slot.ml(spec.step);
            }
            if self.layout == AvatarGroupLayout::Stack {
                // Upstream paints the gap with
                // `0 0 0 <strokeWidth> colorNeutralBackground2`: a ring outside
                // the avatar, so the next avatar covers the previous one's edge
                // and only the page-coloured rim stays visible.
                slot = slot.shadow(vec![BoxShadow {
                    color: separator,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: spec.separator,
                    inset: false,
                }]);
            }
            row = row.child(slot.child(avatar));
        }

        if partition.overflow > 0 {
            let tooltip = feedback::tooltip(&theme);
            let trigger_id = ElementId::Name(SharedString::from(format!("{id}-more")));

            let trigger = match spec.trigger_border {
                width if width == px(2.) => div().border_2(),
                width if width == px(3.) => div().border_3(),
                width if width == px(4.) => div().border_4(),
                _ => div().border_1(),
            }
            .id(trigger_id)
            .size(self.size.pixels())
            .rounded(tokens.radius.circular)
            .bg(tokens.color.neutral_background_1)
            .border_color(tokens.color.neutral_stroke_1)
            .text_color(tokens.color.neutral_foreground_1)
            .text_size(spec.trigger_font_size)
            .line_height(spec.trigger_line_height)
            .font_weight(tokens.font_weight.semibold)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .cursor_pointer()
            .tab_stop(true)
            .track_focus(&trigger_focus)
            .role(Role::Button)
            .aria_label(format!("+{} more", partition.overflow))
            .aria_expanded(open)
            .hover(|style| style.bg(tokens.color.neutral_background_1_hover))
            .active(|style| style.bg(tokens.color.neutral_background_1_pressed))
            .focus_visible(|style| style.border_color(tokens.color.stroke_focus_2))
            .on_click({
                let open_store = open_store.clone();
                move |_, window, cx| {
                    open_store.update(cx, |slot, cx| {
                        slot.open = !slot.open;
                        if slot.open {
                            slot.opens += 1;
                        }
                        cx.notify();
                    });
                    window.refresh();
                }
            })
            .on_key_down({
                let open_store = open_store.clone();
                move |event: &gpui::KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    if !matches!(key, "enter" | "space" | "escape") {
                        return;
                    }
                    let open = open_store.read(cx).open;
                    if key == "escape" {
                        if !open {
                            return;
                        }
                        open_store.update(cx, |slot, cx| {
                            slot.open = false;
                            cx.notify();
                        });
                    } else {
                        open_store.update(cx, |slot, cx| {
                            slot.open = !slot.open;
                            if slot.open {
                                slot.opens += 1;
                            }
                            cx.notify();
                        });
                    }
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .child(format!("+{}", partition.overflow));

            let mut list = div()
                .id(ElementId::Name(SharedString::from(format!(
                    "{id}-overflow"
                ))))
                .role(Role::List)
                .flex()
                .flex_col()
                .w_full();
            for (index, member) in hidden.into_iter().enumerate() {
                let name = SharedString::from(member.name().to_owned());
                list = list.child(
                    div()
                        .id(ElementId::named_usize(
                            SharedString::from(format!("{id}-row")),
                            index,
                        ))
                        .role(Role::ListItem)
                        .flex()
                        .items_center()
                        .gap(spec.entry_gap)
                        .p(spec.entry_padding)
                        .child(member.size(spec.entry_size))
                        .child(
                            div()
                                .text_size(tokens.font_size.base_300)
                                .line_height(tokens.line_height.base_300)
                                .text_color(tokens.color.neutral_foreground_1)
                                .child(name),
                        ),
                );
            }

            let panel = div()
                .id(ElementId::Name(SharedString::from(format!("{id}-panel"))))
                .w(spec.panel_width)
                .min_h(spec.panel_min_height)
                .max_h(spec.panel_max_height)
                .p(spec.panel_padding)
                .rounded(tooltip.radius)
                .bg(tooltip.background)
                .shadow(tooltip.shadow.to_vec())
                .overflow_y_scroll()
                .child(list);
            // The panel is mounted only while it is open, so opening it is the
            // moment to start the surface reveal; `opens` gives it a generation
            // that changes once per opening rather than once per frame.
            let panel = crate::motion::surface_reveal(
                panel,
                SharedString::from(format!("avatar-group-reveal-{id}")),
                open_state.opens,
                window,
                cx,
            );

            let popover =
                Popover::new(ElementId::Name(SharedString::from(format!("{id}-popover"))))
                    .trigger(trigger)
                    .content(panel)
                    .draw_panel_surface(false)
                    .open(open)
                    .on_open_change({
                        let open_store = open_store.clone();
                        move |next, window, cx| {
                            open_store.update(cx, |slot, cx| {
                                if slot.open != next {
                                    slot.open = next;
                                    if next {
                                        slot.opens += 1;
                                    }
                                }
                                cx.notify();
                            });
                            window.refresh();
                        }
                    });

            // Upstream merges the group-child spacing into the trigger too, so
            // the "+N" keeps the row's rhythm instead of butting against the
            // last avatar.
            row = row.child(div().ml(spec.step).child(popover));
        }

        row.refine_style(&self.style)
    }
}

#[cfg(test)]
mod tests;
