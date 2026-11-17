//! Window-level behaviour of `AvatarGroup`: the row geometry in both layouts,
//! the overflow trigger, the panel it opens and the accessibility tree.
//!
//! The spec module already proves the breakpoints; here the question is whether
//! the component lays the spec out, keeps the panel's state and publishes the
//! nodes a screen reader needs.

use fluent_core::spec::avatar::AvatarSize;
use fluent_core::spec::avatar_group::AvatarGroupLayout;
use fluent_theme::FluentTheme;
use gpui::{
    AppContext as _, Context, InputEvent as _, IntoElement, Modifiers, MouseButton,
    ParentElement as _, PlatformInput, Point, Render, Styled as _, TestAppContext, Window,
    WindowHandle, div, point, px, size,
};

use crate::avatar::Avatar;
use crate::avatar_group::AvatarGroup;

/// A painted quad distilled to the numbers the assertions need.
#[derive(Clone, Copy, Debug)]
struct Quad {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    border: f32,
    bg: Option<gpui::Hsla>,
}

fn open<V: Render + 'static>(cx: &mut TestAppContext, view: V) -> WindowHandle<V> {
    cx.update(|cx| FluentTheme::web_light().install(cx));
    cx.update(fluent_core::gpui_compat::init_base);
    let handle = cx.open_window(size(px(900.), px(700.)), move |_, _| view);
    cx.run_until_parked();
    draw(cx, handle);
    handle
}

fn draw<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) {
    for _ in 0..2 {
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
        cx.run_until_parked();
    }
}

fn quads<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Vec<Quad> {
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        window
            .painted_quads()
            .into_iter()
            .map(|quad| Quad {
                x: quad.bounds.origin.x.0 / scale,
                y: quad.bounds.origin.y.0 / scale,
                w: quad.bounds.size.width.0 / scale,
                h: quad.bounds.size.height.0 / scale,
                radius: quad.corner_radii.top_left.0 / scale,
                border: quad.border_widths.left.0 / scale,
                bg: quad.background.as_solid(),
            })
            .collect()
    })
    .unwrap()
}

fn same_color(a: gpui::Hsla, b: gpui::Hsla) -> bool {
    (a.h - b.h).abs() < 0.0001
        && (a.s - b.s).abs() < 0.0001
        && (a.l - b.l).abs() < 0.0001
        && (a.a - b.a).abs() < 0.0001
}

fn is_circle(quad: &Quad) -> bool {
    (quad.radius - quad.w / 2.).abs() < 1.
}

/// The avatar discs in paint order: initials avatars share the neutral
/// `colorNeutralBackground6` fill and the circular radius.
fn discs<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Vec<Quad> {
    let neutral = FluentTheme::web_light().tokens().color.neutral_background_6;
    let mut discs: Vec<Quad> = quads(cx, handle)
        .into_iter()
        .filter(|quad| quad.bg.is_some_and(|bg| same_color(bg, neutral)) && is_circle(quad))
        .collect();
    discs.sort_by(|a, b| a.x.total_cmp(&b.x));
    discs
}

/// The `+N` trigger: the only bordered circle in the group.
fn trigger<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Option<Quad> {
    quads(cx, handle)
        .into_iter()
        .find(|quad| quad.border > 0. && is_circle(quad))
}

/// The open overflow panel: the 220px surface the group anchors under its
/// trigger. Its alpha is what the reveal animates.
fn panel<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> Option<Quad> {
    quads(cx, handle)
        .into_iter()
        .filter(|quad| (quad.w - 220.).abs() < 1.5 && quad.h > 40. && quad.bg.is_some())
        .max_by(|a, b| a.h.total_cmp(&b.h))
}

fn advance(cx: &mut TestAppContext, millis: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(millis));
    cx.run_until_parked();
}

fn move_to<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<gpui::Pixels>,
) {
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(gpui::MouseMoveEvent {
                position,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })
    .unwrap();
}

fn press<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
    position: Point<gpui::Pixels>,
) {
    move_to(cx, handle, position);
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            gpui::MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(gpui::MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

fn a11y<V: Render + 'static>(
    cx: &mut TestAppContext,
    handle: WindowHandle<V>,
) -> serde_json::Value {
    cx.enable_accessibility();
    draw(cx, handle);
    let json = cx
        .update_window(handle.into(), |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("the activated window publishes a tree");
    serde_json::from_str(&json).unwrap()
}

fn roles(tree: &serde_json::Value, role: &str) -> Vec<serde_json::Value> {
    tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .filter(|node| node["aria"]["role"].as_str() == Some(role))
        .cloned()
        .collect()
}

fn members(count: usize) -> Vec<Avatar> {
    (0..count)
        .map(|index| Avatar::new(format!("Member {index}")).size(AvatarSize::ExtraLarge))
        .collect()
}

struct RowView {
    layout: AvatarGroupLayout,
}

impl Render for RowView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(16.)).child(
            AvatarGroup::new(members(4))
                .size(AvatarSize::ExtraLarge)
                .layout(self.layout),
        )
    }
}

#[gpui::test]
fn the_spread_layout_leaves_the_upstream_gap_between_discs(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        RowView {
            layout: AvatarGroupLayout::Spread,
        },
    );
    let discs = discs(cx, handle);
    assert_eq!(discs.len(), 4, "four avatars paint four discs: {discs:?}");
    for pair in discs.windows(2) {
        let step = pair[1].x - pair[0].x;
        assert!(
            (step - 84.).abs() < 0.6,
            "a 64px spread group steps 64 + 20px: {step}"
        );
    }
}

#[gpui::test]
fn the_stack_layout_overlaps_the_discs(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        RowView {
            layout: AvatarGroupLayout::Stack,
        },
    );
    let discs = discs(cx, handle);
    assert_eq!(discs.len(), 4, "four avatars paint four discs: {discs:?}");
    for pair in discs.windows(2) {
        let step = pair[1].x - pair[0].x;
        assert!(
            (step - 56.).abs() < 0.6,
            "a 64px stack group steps 64 - 8px: {step}"
        );
    }
}

struct OverflowView {
    count: usize,
    max_inline_items: usize,
}

impl Render for OverflowView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(16.)).child(
            AvatarGroup::new(members(self.count))
                .size(AvatarSize::ExtraLarge)
                .max_inline_items(self.max_inline_items),
        )
    }
}

#[gpui::test]
fn a_group_at_the_limit_has_no_overflow_trigger(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 5,
            max_inline_items: 5,
        },
    );
    assert_eq!(discs(cx, handle).len(), 5);
    assert!(
        trigger(cx, handle).is_none(),
        "five members fit five slots, so nothing overflows"
    );
}

#[gpui::test]
fn seven_members_keep_four_inline_and_overflow_three(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 7,
            max_inline_items: 5,
        },
    );
    assert_eq!(discs(cx, handle).len(), 4, "four of the seven stay inline");
    let trigger = trigger(cx, handle).expect("the fifth slot is the trigger");
    assert!(
        (trigger.w - 64.).abs() < 0.6,
        "the trigger matches the avatar diameter: {}",
        trigger.w
    );
    assert!(
        (trigger.border - 3.).abs() < 0.6,
        "a 64px group borders its trigger at strokeWidthThicker: {}",
        trigger.border
    );

    let tree = a11y(cx, handle);
    let buttons = roles(&tree, "Button");
    assert_eq!(
        buttons.len(),
        1,
        "the trigger is the group's only button, tree: {tree}"
    );
    assert_eq!(
        buttons[0]["aria"]["label"].as_str(),
        Some("+3 more"),
        "the trigger names how many members it hides"
    );
    let groups = roles(&tree, "Group");
    assert_eq!(groups.len(), 1, "one group node, tree: {tree}");
    assert_eq!(
        groups[0]["aria"]["label"].as_str(),
        Some("7 people"),
        "the group counts its members"
    );
}

#[gpui::test]
fn the_trigger_opens_a_panel_listing_the_hidden_members(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 7,
            max_inline_items: 5,
        },
    );
    let trigger = trigger(cx, handle).expect("the trigger is painted");
    press(cx, handle, point(px(trigger.x + 32.), px(trigger.y + 32.)));

    let tree = a11y(cx, handle);
    let lists = roles(&tree, "List");
    assert_eq!(lists.len(), 1, "the panel holds one list, tree: {tree}");
    let items = roles(&tree, "ListItem");
    assert_eq!(items.len(), 3, "three members overflow, tree: {tree}");

    // The panel draws the hidden members at half the group's diameter.
    let small = quads(cx, handle)
        .into_iter()
        .filter(|quad| (quad.w - 32.).abs() < 0.6 && is_circle(quad))
        .count();
    assert!(
        small >= 3,
        "three 32px avatars sit in the panel, painted: {:?}",
        quads(cx, handle)
            .iter()
            .map(|quad| quad.w)
            .collect::<Vec<_>>()
    );
}

#[gpui::test]
fn a_press_outside_the_panel_closes_it_again(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 7,
            max_inline_items: 5,
        },
    );
    let trigger = trigger(cx, handle).expect("the trigger is painted");
    press(cx, handle, point(px(trigger.x + 32.), px(trigger.y + 32.)));
    assert_eq!(
        roles(&a11y(cx, handle), "List").len(),
        1,
        "the press opened the panel"
    );

    press(cx, handle, point(px(880.), px(660.)));
    let tree = a11y(cx, handle);
    assert!(
        roles(&tree, "List").is_empty(),
        "a press far outside dismisses the panel, tree: {tree}"
    );
}
#[gpui::test]
fn the_overflow_panel_fades_in_when_it_opens(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 7,
            max_inline_items: 5,
        },
    );
    let trigger = trigger(cx, handle).expect("the trigger is painted");
    press(cx, handle, point(px(trigger.x + 32.), px(trigger.y + 32.)));

    // Laid out at its final size from the first frame; only the alpha ramps.
    let first = panel(cx, handle).expect("the panel must be laid out");
    let first_alpha = first.bg.expect("the panel paints a surface").a;
    assert!(
        first_alpha < 0.01,
        "the panel starts transparent, got alpha {first_alpha}"
    );

    // 120 ms into a 350 ms ramp the quartic ease-out is at ~0.81.
    advance(cx, 120);
    draw(cx, handle);
    let during = panel(cx, handle).expect("the panel is partially visible mid-fade");
    let during_alpha = during.bg.expect("surface").a;
    assert!(
        during_alpha > 0.5 && during_alpha < 0.99,
        "the fade must be partway through, got alpha {during_alpha}"
    );
    assert!(
        (during.h - first.h).abs() < 0.6,
        "the panel must not grow: {} vs {} tall",
        first.h,
        during.h
    );

    advance(cx, 400);
    draw(cx, handle);
    let settled = panel(cx, handle).expect("the panel is visible");
    assert_eq!(
        settled.bg.expect("surface").a,
        1.0,
        "the fade must finish fully opaque"
    );
    assert!(
        first.y < settled.y,
        "the panel starts higher and settles down: first {}, settled {}",
        first.y,
        settled.y
    );
}

#[gpui::test]
fn reopening_the_panel_plays_the_fade_again(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 7,
            max_inline_items: 5,
        },
    );
    let trigger = trigger(cx, handle).expect("the trigger is painted");
    let spot = point(px(trigger.x + 32.), px(trigger.y + 32.));
    press(cx, handle, spot);
    advance(cx, 400);
    draw(cx, handle);
    assert_eq!(
        panel(cx, handle).expect("open").bg.expect("surface").a,
        1.0,
        "the first opening finishes opaque"
    );

    press(cx, handle, point(px(880.), px(660.)));
    assert!(panel(cx, handle).is_none(), "the outside press closed it");

    press(cx, handle, spot);
    let reopened = panel(cx, handle).expect("reopened");
    assert!(
        reopened.bg.expect("surface").a < 0.01,
        "a second opening starts transparent again, got alpha {}",
        reopened.bg.expect("surface").a
    );
}

#[gpui::test]
fn reduce_motion_opens_the_panel_without_a_fade(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        OverflowView {
            count: 7,
            max_inline_items: 5,
        },
    );
    cx.update(|cx| cx.set_reduce_motion(true));
    let trigger = trigger(cx, handle).expect("the trigger is painted");
    press(cx, handle, point(px(trigger.x + 32.), px(trigger.y + 32.)));

    assert_eq!(
        panel(cx, handle).expect("open").bg.expect("surface").a,
        1.0,
        "reduce-motion shows the panel at full opacity at once"
    );
}
