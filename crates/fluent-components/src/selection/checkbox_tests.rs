//! GPUI and accessibility regressions for the Fluent checkbox.
use super::*;
use crate::{FluentIcon, FluentRoot, Icon};
use fluent_core::spec::selection::CheckboxState;
use gpui::{
    AppContext, Context, Entity, FocusHandle, InputEvent as _, KeyBinding, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    PlatformInput, Point, Render, TestAppContext, WindowHandle, point, px, size,
};
use std::{cell::RefCell, rc::Rc};

struct Single {
    controlled: bool,
    state: CheckboxState,
    default_state: CheckboxState,
    disabled: bool,
    states: Rc<RefCell<Vec<CheckboxState>>>,
    values: Rc<RefCell<Vec<bool>>>,
    before: FocusHandle,
    after: FocusHandle,
}

impl Render for Single {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let states = self.states.clone();
        let values = self.values.clone();
        let mut checkbox = Checkbox::new("cb")
            .label("Send me product updates")
            .accessibility_label("Product updates fallback")
            .on_state_change(move |state, _, _| states.borrow_mut().push(*state))
            .on_change(move |value, _, _| values.borrow_mut().push(*value));
        checkbox = if self.controlled {
            checkbox.state(self.state)
        } else {
            checkbox.default_state(self.default_state)
        };
        checkbox = checkbox.disabled(self.disabled);

        FluentRoot::new().child(
            div()
                .flex()
                .flex_col()
                .p(px(20.))
                .child(div().id("before").track_focus(&self.before).h(px(20.)))
                .child(checkbox)
                .child(div().id("after").track_focus(&self.after).h(px(20.))),
        )
    }
}

fn init(cx: &mut TestAppContext) {
    cx.update(|cx| FluentTheme::web_light().install(cx));
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([
            KeyBinding::new("tab", crate::FocusNext, Some(crate::ROOT_KEY_CONTEXT)),
            KeyBinding::new("shift-tab", crate::FocusPrev, Some(crate::ROOT_KEY_CONTEXT)),
        ])
    });
}

fn open(
    cx: &mut TestAppContext,
    controlled: bool,
    state: CheckboxState,
    default_state: CheckboxState,
    disabled: bool,
) -> (WindowHandle<Single>, Entity<Single>) {
    init(cx);
    let handle = cx.open_window(size(px(400.), px(300.)), |_, cx| Single {
        controlled,
        state,
        default_state,
        disabled,
        states: Default::default(),
        values: Default::default(),
        before: cx.focus_handle().tab_stop(true),
        after: cx.focus_handle().tab_stop(true),
    });
    cx.enable_accessibility();
    cx.run_until_parked();
    let view = cx
        .update_window(handle.into(), |root, _, _| {
            root.downcast::<Single>().unwrap()
        })
        .unwrap();
    (handle, view)
}

fn draw<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
) -> serde_json::Value {
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
    let text = cx
        .update_window(handle.into(), |_, window, _| {
            window
                .debug_a11y_tree_json()
                .expect("the accessibility tree is published")
        })
        .unwrap();
    serde_json::from_str(&text).unwrap()
}

fn node_named<'a>(tree: &'a serde_json::Value, label: &str) -> &'a serde_json::Value {
    tree["nodes"]
        .as_object()
        .expect("nodes is an object")
        .values()
        .find(|node| node["aria"]["label"] == label)
        .unwrap_or_else(|| panic!("no accessibility node named {label}"))
}

fn toggled(tree: &serde_json::Value, label: &str) -> String {
    node_named(tree, label)["aria"]["toggled"]
        .as_str()
        .expect("the checkbox publishes a toggled state")
        .to_string()
}

/// The actions the node advertises. The accessibility debug tree has no
/// `disabled` field, so this is how a control proves it is not actionable.
fn actions(tree: &serde_json::Value, label: &str) -> Vec<String> {
    node_named(tree, label)["aria"]["on_action"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn move_pointer<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<Pixels>,
    pressed_button: Option<gpui::MouseButton>,
) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position,
                pressed_button,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
}

fn press_pointer<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<Pixels>,
) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                position,
                button: gpui::MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
}

fn release_pointer<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<Pixels>,
) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            MouseUpEvent {
                position,
                button: gpui::MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
}

fn click<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<Pixels>,
) {
    move_pointer(cx, handle, position, None);
    press_pointer(cx, handle, position);
    release_pointer(cx, handle, position);
}

fn key(cx: &mut TestAppContext, handle: WindowHandle<Single>, key: &'static str) {
    cx.update_window(handle.into(), |_, window, cx| {
        let keystroke = Keystroke::parse(key).unwrap();
        window.dispatch_event(
            PlatformInput::KeyDown(KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            }),
            cx,
        );
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn states(view: &Entity<Single>, cx: &mut TestAppContext) -> Vec<CheckboxState> {
    view.read_with(cx, |view, _| view.states.borrow().clone())
}

fn values(view: &Entity<Single>, cx: &mut TestAppContext) -> Vec<bool> {
    view.read_with(cx, |view, _| view.values.borrow().clone())
}

#[gpui::test]
fn the_visible_label_takes_precedence_over_the_fallback_name(cx: &mut TestAppContext) {
    let (handle, _) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Unchecked,
        false,
    );
    let tree = draw(cx, handle);
    let node = node_named(&tree, "Send me product updates");
    assert_eq!(node["aria"]["role"], "CheckBox");
    assert_eq!(node["aria"]["toggled"], "False");
}

#[gpui::test]
fn all_three_states_are_published_to_accessibility(cx: &mut TestAppContext) {
    for (state, expected) in [
        (CheckboxState::Unchecked, "False"),
        (CheckboxState::Checked, "True"),
        (CheckboxState::Mixed, "Mixed"),
    ] {
        let (handle, _) = open(cx, true, state, CheckboxState::Unchecked, false);
        assert_eq!(
            toggled(&draw(cx, handle), "Send me product updates"),
            expected
        );
    }
}

#[gpui::test]
fn mixed_becomes_checked_and_checked_clears_on_pointer_activation(cx: &mut TestAppContext) {
    let (handle, view) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Mixed,
        false,
    );
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "Mixed"
    );

    // The indicator sits at p20 + half of its 16px box.
    click(cx, handle, point(px(28.), px(48.)));
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "True"
    );

    click(cx, handle, point(px(28.), px(48.)));
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "False"
    );

    assert_eq!(
        states(&view, cx),
        vec![CheckboxState::Checked, CheckboxState::Unchecked]
    );
    // The bool handler never reports a mixed box as checked.
    assert_eq!(values(&view, cx), vec![true, false]);
}

#[gpui::test]
fn space_activates_a_focused_mixed_checkbox_once(cx: &mut TestAppContext) {
    let (handle, view) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Mixed,
        false,
    );
    let focus = view.read_with(cx, |view, _| view.before.clone());
    cx.update_window(handle.into(), |_, window, cx| focus.focus(window, cx))
        .unwrap();
    cx.run_until_parked();

    key(cx, handle, "tab");
    key(cx, handle, "space");
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "True"
    );
    assert_eq!(states(&view, cx), vec![CheckboxState::Checked]);
    assert_eq!(values(&view, cx), vec![true]);
}

#[gpui::test]
fn clicking_the_visible_label_activates_the_checkbox(cx: &mut TestAppContext) {
    // Only the indicator used to be exercised. Fluent makes the whole row,
    // label included, the click target, and the label is the usual aim.
    let (handle, view) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Unchecked,
        false,
    );
    draw(cx, handle);
    // The label starts after the 16px box at x=36 plus the label gap.
    click(cx, handle, point(px(80.), px(48.)));
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "True"
    );
    assert_eq!(values(&view, cx), vec![true]);
}

#[gpui::test]
fn a_controlled_checkbox_rejects_the_request_and_keeps_its_state(cx: &mut TestAppContext) {
    let (handle, view) = open(
        cx,
        true,
        CheckboxState::Mixed,
        CheckboxState::Unchecked,
        false,
    );
    click(cx, handle, point(px(28.), px(48.)));
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "Mixed"
    );
    // The application still hears the request so it can decide to move the value.
    assert_eq!(states(&view, cx), vec![CheckboxState::Checked]);
    assert_eq!(values(&view, cx), vec![true]);
}

#[gpui::test]
fn a_disabled_checkbox_ignores_pointer_and_keyboard(cx: &mut TestAppContext) {
    let (handle, view) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Mixed,
        true,
    );
    click(cx, handle, point(px(28.), px(48.)));
    key(cx, handle, "tab");
    key(cx, handle, "space");
    assert_eq!(
        toggled(&draw(cx, handle), "Send me product updates"),
        "Mixed"
    );
    assert!(states(&view, cx).is_empty());
    assert!(values(&view, cx).is_empty());
}

#[gpui::test]
fn a_disabled_checkbox_advertises_no_click_or_focus_action(cx: &mut TestAppContext) {
    let (disabled, _) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Unchecked,
        true,
    );
    let disabled_tree = draw(cx, disabled);
    let disabled_actions = actions(&disabled_tree, "Send me product updates");
    assert!(
        !disabled_actions.iter().any(|action| action == "Click"),
        "a disabled checkbox must not accept Click, got {disabled_actions:?}"
    );
    assert!(
        !disabled_actions.iter().any(|action| action == "Focus"),
        "a disabled checkbox must not be focusable, got {disabled_actions:?}"
    );

    // The same control enabled does advertise them, so the assertion above is
    // about the disabled state and not about the debug tree dropping actions.
    let (enabled, _) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Unchecked,
        false,
    );
    let enabled_actions = actions(&draw(cx, enabled), "Send me product updates");
    assert!(
        enabled_actions.iter().any(|action| action == "Click"),
        "an enabled checkbox accepts Click, got {enabled_actions:?}"
    );
}

#[gpui::test]
fn the_focus_ring_paints_for_keyboard_focus_without_moving_the_layout(cx: &mut TestAppContext) {
    let (handle, view) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Unchecked,
        false,
    );
    let ring = |cx: &mut TestAppContext| {
        let focus = FluentTheme::web_light().tokens().color.stroke_focus_2;
        cx.update_window(handle.into(), |_, window, _| {
            window
                .painted_shadows()
                .into_iter()
                .filter(|shadow| shadow.color == focus && shadow.inset == 0)
                .count()
        })
        .unwrap()
    };
    let indicator = |cx: &mut TestAppContext| {
        cx.update_window(handle.into(), |_, window, _| {
            let scale = window.scale_factor();
            window
                .painted_quads()
                .into_iter()
                .filter(|quad| {
                    let w = quad.bounds.size.width.0 / scale;
                    let h = quad.bounds.size.height.0 / scale;
                    (w - 16.).abs() < 0.5 && (h - 16.).abs() < 0.5 && quad.border_widths.left.0 > 0.
                })
                .map(|quad| (quad.bounds.origin.x.0, quad.bounds.origin.y.0))
                .collect::<Vec<_>>()
        })
        .unwrap()
    };

    draw(cx, handle);
    assert_eq!(ring(cx), 0, "an unfocused checkbox paints no ring");
    let before = indicator(cx);

    let focus = view.read_with(cx, |view, _| view.before.clone());
    cx.update_window(handle.into(), |_, window, cx| focus.focus(window, cx))
        .unwrap();
    cx.run_until_parked();
    key(cx, handle, "tab");
    draw(cx, handle);
    assert_eq!(ring(cx), 1, "keyboard focus paints one focus ring");
    assert_eq!(
        indicator(cx),
        before,
        "the ring is painted outside the layout, so the box never moves"
    );

    // A pointer press is not a keyboard press, so the ring goes away.
    click(cx, handle, point(px(28.), px(48.)));
    draw(cx, handle);
    assert_eq!(ring(cx), 0, "a pointer press must not keep the focus ring");
}

#[gpui::test]
fn a_wrapped_label_keeps_the_indicator_on_its_first_line(cx: &mut TestAppContext) {
    const MARKER: u32 = 0x123456;
    struct Labels;

    impl Render for Labels {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            FluentRoot::new().child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(20.))
                    .child(
                        Checkbox::new("short")
                            .label("Email")
                            .w(px(120.))
                            .line_height(px(20.))
                            .bg(gpui::rgb(MARKER)),
                    )
                    .child(
                        Checkbox::new("long")
                            .label("Send notifications for email and text messages")
                            .w(px(120.))
                            .line_height(px(20.))
                            .bg(gpui::rgb(MARKER)),
                    ),
            )
        }
    }

    init(cx);
    let handle = cx.open_window(size(px(400.), px(300.)), |_, _| Labels);
    cx.enable_accessibility();
    draw(cx, handle);
    let (rows, positions) = cx
        .update_window(handle.into(), |_, window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            let row_heights = quads
                .iter()
                .filter(|quad| quad.background.as_solid() == Some(gpui::rgb(MARKER).into()))
                .map(|quad| quad.bounds.size.height.0)
                .collect::<Vec<_>>();
            let mut indicator_positions = quads
                .iter()
                .filter(|quad| {
                    let width = quad.bounds.size.width.0 / scale;
                    let height = quad.bounds.size.height.0 / scale;
                    (width - 16.).abs() < 0.5
                        && (height - 16.).abs() < 0.5
                        && quad.border_widths.left.0 > 0.
                })
                .map(|quad| (quad.bounds.origin.x.0, quad.bounds.origin.y.0))
                .collect::<Vec<_>>();
            indicator_positions.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            indicator_positions.dedup();
            (row_heights, indicator_positions)
        })
        .unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows[1] > rows[0], "the second label wraps");
    assert_eq!(positions.len(), 2);
    assert_eq!(
        positions[0].1, positions[1].1,
        "the second box stays on the first line"
    );
}

/// The border colour of the 16px indicator, which the spec paints from the
/// pressed/resting token set.
fn indicator_border<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
) -> gpui::Hsla {
    let scale = cx
        .update_window(handle.into(), |_, window, _| window.scale_factor())
        .unwrap();
    cx.update_window(handle.into(), |_, window, _| {
        window
            .painted_quads()
            .into_iter()
            .find(|quad| {
                let w = quad.bounds.size.width.0 / scale;
                let h = quad.bounds.size.height.0 / scale;
                (w - 16.).abs() < 0.5 && (h - 16.).abs() < 0.5 && quad.border_widths.left.0 > 0.
            })
            .map(|quad| quad.border_color)
            .expect("the checkbox indicator paints a bordered 16px box")
    })
    .unwrap()
}

fn settle_animation(cx: &mut TestAppContext) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(500));
}

#[gpui::test]
fn a_press_dragged_outside_does_not_keep_the_pressed_colours(cx: &mut TestAppContext) {
    let (handle, view) = open(
        cx,
        false,
        CheckboxState::Unchecked,
        CheckboxState::Unchecked,
        false,
    );
    let tokens = FluentTheme::web_light().tokens().color;

    draw(cx, handle);
    assert_eq!(
        indicator_border(cx, handle),
        tokens.neutral_stroke_accessible,
        "an idle checkbox uses the resting stroke"
    );

    // Press and hold: the border moves to the pressed token.
    press_pointer(cx, handle, point(px(28.), px(48.)));
    settle_animation(cx);
    draw(cx, handle);
    assert_eq!(
        indicator_border(cx, handle),
        tokens.neutral_stroke_accessible_pressed,
        "holding the press paints the pressed stroke"
    );

    // Drag out and release outside: GPUI never delivers an inside mouse-up, so
    // the control has to clear its own pressed flag.
    move_pointer(
        cx,
        handle,
        point(px(380.), px(280.)),
        Some(gpui::MouseButton::Left),
    );
    release_pointer(cx, handle, point(px(380.), px(280.)));
    settle_animation(cx);
    draw(cx, handle);
    assert_eq!(
        indicator_border(cx, handle),
        tokens.neutral_stroke_accessible,
        "releasing outside returns the border to the resting stroke"
    );
    assert!(
        values(&view, cx).is_empty(),
        "a release outside must not activate the checkbox"
    );
}

struct Group {
    before: FocusHandle,
}

impl Render for Group {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        FluentRoot::new().child(
            div()
                .flex()
                .flex_col()
                .p(px(20.))
                .gap(px(12.))
                .child(div().id("before").track_focus(&self.before).h(px(20.)))
                .child(
                    CheckboxGroup::new("notify")
                        .accessibility_label("Notification methods")
                        .checkbox(Checkbox::new("email").label("Email"))
                        .checkbox(
                            Checkbox::new("sms")
                                .label("SMS")
                                .default_state(CheckboxState::Mixed),
                        )
                        .checkbox(Checkbox::new("push").label("Push").disabled(true)),
                ),
        )
    }
}

#[gpui::test]
fn a_named_group_labels_its_options_without_owning_them(cx: &mut TestAppContext) {
    init(cx);
    let handle = cx.open_window(size(px(400.), px(320.)), |_, cx| Group {
        before: cx.focus_handle().tab_stop(true),
    });
    cx.enable_accessibility();
    cx.run_until_parked();

    let tree = draw(cx, handle);
    assert_eq!(
        node_named(&tree, "Notification methods")["aria"]["role"],
        "Group"
    );
    // Each option keeps its own accessible name and state; the group owns neither.
    assert_eq!(toggled(&tree, "Email"), "False");
    assert_eq!(toggled(&tree, "SMS"), "Mixed");
    assert_eq!(toggled(&tree, "Push"), "False");
    for label in ["Email", "SMS", "Push"] {
        assert_eq!(node_named(&tree, label)["aria"]["role"], "CheckBox");
    }
    // The group is a container, not a control: it advertises no click of its
    // own, so activating an option cannot be mistaken for activating the set.
    assert!(
        !actions(&tree, "Notification methods")
            .iter()
            .any(|action| action == "Click"),
        "a group must not be clickable itself"
    );
}

/// A checkbox drawn without text still needs a name; the caller supplies one.
struct IconOnly;

impl Render for IconOnly {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        FluentRoot::new().child(
            div().p(px(20.)).child(
                Checkbox::new("row-4")
                    .accessibility_label("Select row 4")
                    .default_checked(true),
            ),
        )
    }
}

#[gpui::test]
fn a_checkbox_without_visible_text_uses_its_explicit_accessible_name(cx: &mut TestAppContext) {
    init(cx);
    let handle = cx.open_window(size(px(400.), px(300.)), |_, _| IconOnly);
    cx.enable_accessibility();
    cx.run_until_parked();

    let tree = draw(cx, handle);
    let node = node_named(&tree, "Select row 4");
    assert_eq!(node["aria"]["role"], "CheckBox");
    assert_eq!(node["aria"]["toggled"], "True");
}

/// A checked checkbox beside two copies of the shared 20px `Checkmark` icon,
/// all asking for the same display size.
struct Glyph {
    size: ControlSize,
    mark_size: f32,
}

impl Render for Glyph {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reference = || Icon::new(FluentIcon::Checkmark).size(px(self.mark_size));
        FluentRoot::new().child(
            div()
                .flex()
                .items_center()
                .gap(px(40.))
                .p(px(20.))
                .child(Checkbox::new("glyph").size(self.size).checked(true))
                .child(reference())
                .child(reference()),
        )
    }
}

/// `(left edge, display width, atlas tile)` of every painted glyph, left to
/// right. Two glyphs that resolved to one tile are the same artwork.
fn painted_glyphs(cx: &mut TestAppContext, handle: WindowHandle<Glyph>) -> Vec<(f32, f32, u32)> {
    draw(cx, handle);
    settle_animation(cx);
    draw(cx, handle);
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        let mut glyphs: Vec<(f32, f32, u32)> = window
            .painted_monochrome_sprites()
            .into_iter()
            .map(|sprite| {
                (
                    sprite.bounds.origin.x.0 / scale,
                    sprite.bounds.size.width.0 / scale,
                    sprite.tile.tile_id.0,
                )
            })
            .collect();
        glyphs.sort_by(|left, right| left.0.total_cmp(&right.0));
        glyphs
    })
    .unwrap()
}

/// The regression this guards: the checkbox used to paint the shared 20px
/// `Checkmark` icon scaled down, which thins the stroke. Drawing that same
/// artwork at the same element size resolves to the same atlas tile, so the
/// checkbox's tile must differ from the reference icon's while both keep the
/// 12px / 16px box layout.
#[gpui::test]
fn the_checkmark_is_not_the_shared_twenty_pixel_icon_scaled_down(cx: &mut TestAppContext) {
    for (control_size, mark) in [(ControlSize::Medium, 12.), (ControlSize::Large, 16.)] {
        init(cx);
        let handle = cx.open_window(size(px(320.), px(120.)), |_, _| Glyph {
            size: control_size,
            mark_size: mark,
        });
        cx.enable_accessibility();
        cx.run_until_parked();

        let glyphs = painted_glyphs(cx, handle);
        assert_eq!(
            glyphs.len(),
            3,
            "{control_size:?} must paint the checkbox checkmark and both reference icons"
        );
        let (_, checkbox_width, checkbox_tile) = glyphs[0];
        let (_, first_icon, first_tile) = glyphs[1];
        let (_, second_icon, second_tile) = glyphs[2];
        assert_eq!(
            (checkbox_width, first_icon, second_icon),
            (mark, mark, mark),
            "{control_size:?} keeps the {mark}px mark box for every glyph"
        );
        // Premise of the check below: the same artwork at the same size resolves
        // to one atlas tile, so different tiles mean different artwork.
        assert_eq!(
            first_tile, second_tile,
            "{control_size:?} must reuse one tile for two identical 20px icons"
        );
        assert_ne!(
            checkbox_tile, first_tile,
            "{control_size:?} must draw Fluent's per-size checkmark artwork, not the shared 20px drawing"
        );
    }
}
