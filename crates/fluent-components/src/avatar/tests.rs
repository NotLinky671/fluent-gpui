//! Window-level behaviour of `Avatar`: the painted discs, ring, badge and the
//! accessibility node.
//!
//! These tests render real elements and read what the window actually painted
//! and published. The spec module already proves the breakpoints; here the
//! question is whether the component wires the spec to pixels and to the
//! accesskit tree.

use fluent_core::spec::avatar::{AvatarActive, AvatarColor, AvatarShape, AvatarSize, Presence};
use fluent_theme::FluentTheme;
use gpui::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    Window, WindowHandle, div, px, size,
};

use crate::avatar::Avatar;

/// A painted quad distilled to the numbers the assertions need.
#[derive(Clone, Copy, Debug)]
struct Quad {
    x: f32,
    y: f32,
    w: f32,
    radius: f32,
    border: f32,
    bg: Option<gpui::Hsla>,
    border_color: gpui::Hsla,
}

fn open<V: Render + 'static>(cx: &mut TestAppContext, view: V) -> WindowHandle<V> {
    cx.update(|cx| FluentTheme::web_light().install(cx));
    cx.update(fluent_core::gpui_compat::init_base);
    let handle = cx.open_window(size(px(640.), px(640.)), move |_, _| view);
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
                radius: quad.corner_radii.top_left.0 / scale,
                border: quad.border_widths.left.0 / scale,
                bg: quad.background.as_solid(),
                border_color: quad.border_color,
            })
            .collect()
    })
    .unwrap()
}

fn sprites<V: Render + 'static>(cx: &mut TestAppContext, handle: WindowHandle<V>) -> usize {
    cx.update_window(handle.into(), |_, window, _| {
        window.painted_monochrome_sprites().len()
    })
    .unwrap()
}

fn same_color(a: gpui::Hsla, b: gpui::Hsla) -> bool {
    (a.h - b.h).abs() < 0.0001
        && (a.s - b.s).abs() < 0.0001
        && (a.l - b.l).abs() < 0.0001
        && (a.a - b.a).abs() < 0.0001
}

struct SizesView;

impl Render for SizesView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut row = div().flex().flex_wrap().gap(px(8.));
        for size in AvatarSize::ALL {
            row = row.child(Avatar::new("Ada Lovelace").size(size));
        }
        div().p(px(8.)).child(row)
    }
}

#[gpui::test]
fn every_upstream_size_paints_a_disc_of_its_own_diameter(cx: &mut TestAppContext) {
    let handle = open(cx, SizesView);
    let theme = FluentTheme::web_light();
    let neutral = theme.tokens().color.neutral_background_6;
    let widths: Vec<f32> = quads(cx, handle)
        .into_iter()
        .filter(|quad| quad.bg.is_some_and(|bg| same_color(bg, neutral)))
        .map(|quad| quad.w)
        .collect();
    for size in AvatarSize::ALL {
        let expected: f32 = size.pixels().into();
        assert!(
            widths.iter().any(|width| (width - expected).abs() < 0.5),
            "the {expected}px avatar must paint a {expected}px disc, painted widths: {widths:?}"
        );
    }
}

struct RingView {
    size: AvatarSize,
}

impl Render for RingView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(self.size)
                .active(AvatarActive::Active),
        )
    }
}

#[gpui::test]
fn an_active_avatar_paints_a_ring_outside_the_disc(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        RingView {
            size: AvatarSize::Size96,
        },
    );
    let theme = FluentTheme::web_light();
    let ring_color = theme.tokens().color.brand_stroke_1;
    let ring_width = f32::from(theme.tokens().stroke_width.thickest);
    let quads = quads(cx, handle);
    let ring = quads.iter().find(|quad| {
        quad.border > 0.0
            && quad.border_color == ring_color
            && (quad.w - (96.0 + 2.0 * ring_width)).abs() < 0.5
    });
    assert!(
        ring.is_some(),
        "a 96px active avatar must paint a {ring_width}px ring at 104px, painted: {quads:?}"
    );
}

#[gpui::test]
fn an_unset_avatar_paints_no_ring(cx: &mut TestAppContext) {
    struct View;
    impl Render for View {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .p(px(8.))
                .child(Avatar::new("Ada Lovelace").size(AvatarSize::Size96))
        }
    }
    let handle = open(cx, View);
    let quads = quads(cx, handle);
    assert!(
        quads.iter().all(|quad| quad.w <= 96.5),
        "an unset avatar must stay inside its 96px box, painted: {quads:?}"
    );
}

struct InactiveView;

impl Render for InactiveView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(AvatarSize::Size96)
                .active(AvatarActive::Inactive),
        )
    }
}

#[gpui::test]
fn an_inactive_avatar_fades_and_paints_no_ring(cx: &mut TestAppContext) {
    let handle = open(cx, InactiveView);
    let theme = FluentTheme::web_light();
    let ring_color = theme.tokens().color.brand_stroke_1;
    let quads = quads(cx, handle);
    let disc = quads
        .iter()
        .find(|quad| quad.bg.is_some() && (quad.w - 96.0).abs() < 0.5)
        .expect("the inactive avatar still paints its 96px disc");
    let alpha = disc.bg.unwrap().a;
    assert!(
        (alpha - 0.8).abs() < 0.02,
        "an inactive avatar must paint at 80% opacity, painted alpha {alpha}"
    );
    assert!(
        quads
            .iter()
            .all(|quad| quad.w <= 96.5 || quad.border_color != ring_color),
        "an inactive avatar must not paint the active ring, painted: {quads:?}"
    );
}

struct BadgeView {
    presence: Presence,
}

impl Render for BadgeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(AvatarSize::Size96)
                .presence(self.presence),
        )
    }
}

#[gpui::test]
fn a_presence_badge_sits_in_the_bottom_right_corner(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        BadgeView {
            presence: Presence::Available,
        },
    );
    let theme = FluentTheme::web_light();
    let page = theme.tokens().color.neutral_background_1;
    let green = theme.tokens().color.palette_light_green_foreground_3;
    let quads = quads(cx, handle);
    let disc = quads
        .iter()
        .find(|quad| quad.w >= 95.5 && quad.w <= 96.5)
        .expect("the avatar disc");
    let ring = quads
        .iter()
        .find(|quad| quad.bg.is_some_and(|bg| same_color(bg, page)) && (quad.w - 32.0).abs() < 0.5)
        .unwrap_or_else(|| panic!("a 96px avatar needs a 32px badge gap, painted: {quads:?}"));
    assert!(
        (ring.x - (disc.x + 96.0 - 28.0 - 2.0)).abs() < 0.5
            && (ring.y - (disc.y + 96.0 - 28.0 - 2.0)).abs() < 0.5,
        "the badge must hug the bottom-right corner: disc at ({}, {}), badge at ({}, {})",
        disc.x,
        disc.y,
        ring.x,
        ring.y
    );
    assert!(
        quads
            .iter()
            .any(|quad| quad.bg.is_some_and(|bg| same_color(bg, green))
                && (quad.w - 28.0).abs() < 0.5),
        "the available badge must paint its 28px green disc, painted: {quads:?}"
    );
}

#[gpui::test]
fn an_offline_badge_is_hollow(cx: &mut TestAppContext) {
    let handle = open(
        cx,
        BadgeView {
            presence: Presence::Offline,
        },
    );
    let theme = FluentTheme::web_light();
    let neutral = theme.tokens().color.neutral_foreground_3;
    let quads = quads(cx, handle);
    assert!(
        quads.iter().any(|quad| {
            quad.border > 0.0 && quad.border_color == neutral && (quad.w - 28.0).abs() < 0.5
        }),
        "an offline badge must be a stroked 28px disc, painted: {quads:?}"
    );
}

struct BadgeSizeView {
    avatar: AvatarSize,
    presence: Presence,
}

impl Render for BadgeSizeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(self.avatar)
                .presence(self.presence),
        )
    }
}

/// The page shows through a ring of `badgeGap` around the badge, so the painted
/// page disc is the badge diameter plus twice that gap, at every size.
#[gpui::test]
fn the_badge_paints_a_page_gap_as_wide_as_the_fluent_badge_gap(cx: &mut TestAppContext) {
    let theme = FluentTheme::web_light();
    let page = theme.tokens().color.neutral_background_1;
    let green = theme.tokens().color.palette_light_green_foreground_3;

    for (avatar, badge, gap) in [
        (AvatarSize::Size96, 28.0, 2.0),
        (AvatarSize::Size40, 12.0, 1.0),
    ] {
        let handle = open(
            cx,
            BadgeSizeView {
                avatar,
                presence: Presence::Available,
            },
        );
        let quads = quads(cx, handle);
        let disc = quads
            .iter()
            .find(|quad| quad.bg.is_some_and(|bg| same_color(bg, green)))
            .unwrap_or_else(|| panic!("a {badge}px badge disc, painted: {quads:?}"));
        let gap_quad = quads
            .iter()
            .find(|quad| {
                quad.bg.is_some_and(|bg| same_color(bg, page))
                    && (quad.w - (badge + 2.0 * gap)).abs() < 0.5
            })
            .unwrap_or_else(|| {
                panic!(
                    "a {badge}px badge needs a {}px page gap, painted: {quads:?}",
                    badge + 2.0 * gap
                )
            });
        assert!(
            (disc.w - badge).abs() < 0.5,
            "{avatar:?} must paint a {badge}px disc, got {}",
            disc.w
        );
        assert!(
            (disc.x - (gap_quad.x + gap)).abs() < 0.5 && (disc.y - (gap_quad.y + gap)).abs() < 0.5,
            "{avatar:?} must centre its disc inside the gap: disc at ({}, {}), gap at ({}, {})",
            disc.x,
            disc.y,
            gap_quad.x,
            gap_quad.y
        );
    }
}

struct InitialsView {
    name: &'static str,
}

impl Render for InitialsView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(8.))
            .child(Avatar::new(self.name).size(AvatarSize::Large))
    }
}

#[gpui::test]
fn a_name_paints_initials_and_an_empty_name_paints_the_person_icon(cx: &mut TestAppContext) {
    let named = open(
        cx,
        InitialsView {
            name: "Ada Lovelace",
        },
    );
    assert_eq!(
        sprites(cx, named),
        0,
        "initials are text, not the Person svg"
    );
    let anonymous = open(cx, InitialsView { name: "" });
    assert_eq!(
        sprites(cx, anonymous),
        1,
        "an avatar without a name must fall back to the Person icon"
    );
}

struct ShapeView {
    shape: AvatarShape,
    size: AvatarSize,
}

impl Render for ShapeView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(self.size)
                .shape(self.shape),
        )
    }
}

#[gpui::test]
fn a_square_avatar_paints_the_smaller_corner_radius(cx: &mut TestAppContext) {
    let square = open(
        cx,
        ShapeView {
            shape: AvatarShape::Square,
            size: AvatarSize::Large,
        },
    );
    let theme = FluentTheme::web_light();
    let expected: f32 = theme.tokens().radius.medium.into();
    let quads = quads(cx, square);
    let disc = quads
        .iter()
        .find(|quad| (quad.w - 48.0).abs() < 0.5 && quad.bg.is_some())
        .expect("the square avatar disc");
    assert!(
        (disc.radius - expected).abs() < 0.5,
        "a 48px square avatar must paint a {expected}px corner radius, painted {}",
        disc.radius
    );
}

struct PaletteView;

impl Render for PaletteView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(AvatarSize::Large)
                .color(AvatarColor::Colorful),
        )
    }
}

#[gpui::test]
fn a_colorful_avatar_paints_one_of_the_palette_backgrounds(cx: &mut TestAppContext) {
    let handle = open(cx, PaletteView);
    let theme = FluentTheme::web_light();
    let expected = fluent_core::spec::avatar::avatar_palette_for("Ada Lovelace");
    let background = expected.background(&theme.tokens().color);
    let quads = quads(cx, handle);
    assert!(
        quads
            .iter()
            .any(|quad| quad.bg.is_some_and(|bg| same_color(bg, background))),
        "a colorful avatar must paint the hash-selected palette background, painted: {quads:?}"
    );
}

struct A11yView;

impl Render for A11yView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Ada Lovelace")
                .size(AvatarSize::Large)
                .active(AvatarActive::Active)
                .presence(Presence::Available),
        )
    }
}

#[gpui::test]
fn the_avatar_publishes_an_image_node_with_the_name_status_and_state(cx: &mut TestAppContext) {
    let handle = open(cx, A11yView);
    cx.enable_accessibility();
    draw(cx, handle);
    let json = cx
        .update_window(handle.into(), |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("the activated window publishes a tree");
    let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
    let nodes: Vec<&serde_json::Value> = tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .filter(|node| node["aria"]["role"].as_str() == Some("Image"))
        .collect();
    assert_eq!(nodes.len(), 1, "one image node, tree: {tree}");
    assert_eq!(
        nodes[0]["aria"]["label"].as_str(),
        Some("Ada Lovelace available active"),
        "the accessible name must carry the name, status and state, tree: {tree}"
    );
}

struct SameNameView;

impl Render for SameNameView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(8.))
            .flex()
            .gap(px(8.))
            .child(Avatar::new("Grace Hopper").size(AvatarSize::Large))
            .child(Avatar::new("Grace Hopper").size(AvatarSize::Large))
    }
}

#[gpui::test]
fn two_avatars_with_the_same_name_each_publish_a_node(cx: &mut TestAppContext) {
    let handle = open(cx, SameNameView);
    cx.enable_accessibility();
    draw(cx, handle);
    let json = cx
        .update_window(handle.into(), |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("the activated window publishes a tree");
    let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
    let nodes: Vec<&serde_json::Value> = tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .filter(|node| node["aria"]["role"].as_str() == Some("Image"))
        .collect();
    assert_eq!(
        nodes.len(),
        2,
        "two identically named avatars must each publish a node, tree: {tree}"
    );

    let mut ids: Vec<&str> = nodes
        .iter()
        .filter_map(|node| node["accesskit_id"].as_str())
        .collect();
    ids.sort_unstable();
    let unique = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), unique, "the two avatars share a node id");
}

struct ShapeRingView {
    shape: AvatarShape,
}

impl Render for ShapeRingView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(8.)).child(
            Avatar::new("Grace Hopper")
                .size(AvatarSize::Large)
                .shape(self.shape)
                .active(AvatarActive::Active),
        )
    }
}

/// The ring has to be concentric with the shape it surrounds: the disc and the
/// ring differ by exactly the ring's thickness, on a square as much as a circle.
#[gpui::test]
fn the_active_ring_follows_the_shape_it_surrounds(cx: &mut TestAppContext) {
    let theme = FluentTheme::web_light();
    let ring_color = theme.tokens().color.brand_stroke_1;
    let circular = theme.tokens().radius.circular.as_f32();

    for shape in [AvatarShape::Square, AvatarShape::Circular] {
        let handle = open(cx, ShapeRingView { shape });
        let quads = quads(cx, handle);

        let ring = quads
            .iter()
            .find(|quad| quad.border > 0.0 && quad.border_color == ring_color && quad.w > 48.5)
            .unwrap_or_else(|| panic!("a {shape:?} active avatar must paint a ring: {quads:?}"));
        let disc = quads
            .iter()
            .find(|quad| quad.w <= 48.5 && quad.w > 40.0 && quad.border == 0.0)
            .unwrap_or_else(|| panic!("a {shape:?} avatar must paint its disc: {quads:?}"));

        assert!(
            (ring.radius - (disc.radius + ring.border)).abs() < 0.5,
            "the {shape:?} ring must follow the disc's radius: ring {} vs disc {} + border {}",
            ring.radius,
            disc.radius,
            ring.border
        );

        if shape == AvatarShape::Square {
            assert!(
                disc.radius < 8.0,
                "a 48px square avatar has a small radius, got {}",
                disc.radius
            );
            assert!(
                ring.radius < circular,
                "a square ring must not be painted as a circle: {}",
                ring.radius
            );
        } else {
            assert!(
                disc.radius > 20.0,
                "a 48px circular avatar is a circle, got {}",
                disc.radius
            );
        }
    }
}
