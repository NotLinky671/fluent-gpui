//! Behaviour of the breadcrumb trail: pointer fills, activation, and what the
//! accessibility tree receives.

use std::cell::RefCell;
use std::rc::Rc;

use fluent_core::gpui_compat::{
    Context, ElementId, Hsla, InteractiveElement, ParentElement, Render, SharedString, Styled,
    Window, div, px,
};
use fluent_core::spec::breadcrumb;
use fluent_icons::FluentIcon;
use fluent_theme::FluentTheme;
use gpui::{
    AppContext, InputEvent, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, TestAppContext, WindowHandle, point,
};

use super::{Breadcrumb, BreadcrumbItem};
use crate::root::FluentRoot;

type Log = Rc<RefCell<Vec<&'static str>>>;

/// The trails under test, with a log of the crumbs that fired.
struct TrailView {
    size: breadcrumb::BreadcrumbSize,
    only_current: bool,
    log: Log,
}

impl Render for TrailView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let log = self.log.clone();

        let trail = if self.only_current {
            Breadcrumb::new("probe").size(self.size).item(
                BreadcrumbItem::new("Fluent").current().on_click({
                    let log = log.clone();
                    move |_, _| log.borrow_mut().push("Fluent")
                }),
            )
        } else {
            Breadcrumb::new("probe")
                .size(self.size)
                .item(
                    BreadcrumbItem::new("Home")
                        .icon(FluentIcon::Home)
                        .on_click({
                            let log = log.clone();
                            move |_, _| log.borrow_mut().push("Home")
                        }),
                )
                .item(BreadcrumbItem::new("Projects").on_click({
                    let log = log.clone();
                    move |_, _| log.borrow_mut().push("Projects")
                }))
                .item(BreadcrumbItem::new("Fluent").current())
        };

        let second = self.size;
        let second_log = log.clone();

        FluentRoot::new().child(
            div()
                .id(ElementId::Name(SharedString::from("trail-page")))
                .size_full()
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(trail)
                .child(
                    Breadcrumb::new("side")
                        .size(second)
                        .item(BreadcrumbItem::new("Disabled").disabled(true))
                        .item(
                            BreadcrumbItem::new("Enabled")
                                .on_click(move |_, _| second_log.borrow_mut().push("Enabled")),
                        ),
                ),
        )
    }
}

fn open(
    cx: &mut TestAppContext,
    size: breadcrumb::BreadcrumbSize,
    only_current: bool,
) -> (WindowHandle<TrailView>, Log) {
    cx.update(|cx| {
        fluent_core::gpui_compat::init_base(cx);
        FluentTheme::web_light().install(cx);
        cx.set_reduce_motion(true);
    });
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let handle = cx.open_window(gpui::size(px(420.), px(320.)), {
        let log = log.clone();
        move |_, _cx| TrailView {
            size,
            only_current,
            log,
        }
    });
    (handle, log)
}

fn draw(cx: &mut TestAppContext, handle: WindowHandle<TrailView>) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn hover(cx: &mut TestAppContext, handle: WindowHandle<TrailView>, x: f32, y: f32) {
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(x), px(y)),
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    draw(cx, handle);
}

fn press(cx: &mut TestAppContext, handle: WindowHandle<TrailView>, x: f32, y: f32) {
    hover(cx, handle, x, y);
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: point(px(x), px(y)),
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: point(px(x), px(y)),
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

/// `(colour, x, y)` in logical pixels for every monochrome SVG sprite — icons
/// and dividers both paint as sprites.
fn sprite_origins(
    cx: &mut TestAppContext,
    handle: WindowHandle<TrailView>,
) -> Vec<(Hsla, f32, f32)> {
    cx.update_window(handle.into(), |_, window, _| {
        let scale = window.scale_factor();
        window
            .painted_monochrome_sprites()
            .into_iter()
            .map(|sprite| {
                (
                    sprite.color,
                    sprite.bounds.origin.x.0 / scale,
                    sprite.bounds.origin.y.0 / scale,
                )
            })
            .collect()
    })
    .unwrap()
}
/// `(role, label)` for every node the platform published.
fn a11y_nodes(cx: &mut TestAppContext, handle: WindowHandle<TrailView>) -> Vec<(String, String)> {
    cx.enable_accessibility();
    draw(cx, handle);
    draw(cx, handle);
    let json = cx
        .update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.debug_a11y_tree_json()
        })
        .unwrap()
        .expect("the accessibility tree is published");
    let tree: serde_json::Value = serde_json::from_str(&json).expect("the tree is JSON");
    tree["nodes"]
        .as_object()
        .expect("nodes is an object")
        .values()
        .map(|node| {
            let role = node["aria"]["role"]
                .as_str()
                .unwrap_or_default()
                .to_lowercase();
            let label = node["aria"]["label"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            (role, label)
        })
        .collect()
}

#[gpui::test]
fn a_hovered_crumb_paints_a_fill_as_tall_as_its_size(cx: &mut TestAppContext) {
    for (size, expected) in [
        (breadcrumb::BreadcrumbSize::Small, 24.0),
        (breadcrumb::BreadcrumbSize::Medium, 32.0),
        (breadcrumb::BreadcrumbSize::Large, 40.0),
    ] {
        let (handle, _log) = open(cx, size, false);
        draw(cx, handle);
        let theme = cx.update(|cx| FluentTheme::global(cx).clone());
        let hover_fill = breadcrumb::spec(&theme, size).colors.hover_background;

        hover(cx, handle, 40., 24. + expected / 2.);

        let heights: Vec<f32> = cx
            .update_window(handle.into(), |_, window, _| {
                let scale = window.scale_factor();
                window
                    .painted_quads()
                    .into_iter()
                    .filter_map(|quad| {
                        let colour = quad.background.as_solid()?;
                        (colour == hover_fill).then_some(quad.bounds.size.height.0 / scale)
                    })
                    .collect()
            })
            .unwrap();

        assert!(
            heights.iter().any(|height| (height - expected).abs() < 0.6),
            "a {size:?} crumb must hover at {expected} DIP tall, got {heights:?}"
        );
    }
}

#[gpui::test]
fn a_hover_fill_follows_the_crumb_and_does_not_run_the_width_of_the_trail(cx: &mut TestAppContext) {
    let (handle, _log) = open(cx, breadcrumb::BreadcrumbSize::Medium, false);
    draw(cx, handle);
    let theme = cx.update(|cx| FluentTheme::global(cx).clone());
    let hover_fill = breadcrumb::spec(&theme, breadcrumb::BreadcrumbSize::Medium)
        .colors
        .hover_background;

    hover(cx, handle, 40., 40.);

    let widths: Vec<f32> = cx
        .update_window(handle.into(), |_, window, _| {
            let scale = window.scale_factor();
            window
                .painted_quads()
                .into_iter()
                .filter_map(|quad| {
                    let colour = quad.background.as_solid()?;
                    (colour == hover_fill).then_some(quad.bounds.size.width.0 / scale)
                })
                .collect()
        })
        .unwrap();

    assert!(
        widths.iter().all(|width| *width < 200.),
        "the fill belongs to one crumb, not to the whole trail: {widths:?}"
    );
    assert!(!widths.is_empty(), "the hovered crumb must paint a fill");
}

#[gpui::test]
fn clicking_a_crumb_runs_its_handler(cx: &mut TestAppContext) {
    let (handle, log) = open(cx, breadcrumb::BreadcrumbSize::Medium, false);
    draw(cx, handle);

    press(cx, handle, 40., 40.);

    let entries = log.borrow().clone();
    assert_eq!(
        entries,
        vec!["Home"],
        "clicking the first crumb must run it"
    );
}

#[gpui::test]
fn the_current_crumb_ignores_clicks_and_never_lifts(cx: &mut TestAppContext) {
    let (handle, log) = open(cx, breadcrumb::BreadcrumbSize::Medium, true);
    draw(cx, handle);
    let theme = cx.update(|cx| FluentTheme::global(cx).clone());
    let colors = breadcrumb::spec(&theme, breadcrumb::BreadcrumbSize::Medium).colors;

    hover(cx, handle, 40., 40.);
    press(cx, handle, 40., 40.);

    assert!(
        log.borrow().is_empty(),
        "the current crumb has no handler to run"
    );
    let painted: Vec<_> = cx
        .update_window(handle.into(), |_, window, _| {
            window
                .painted_quads()
                .into_iter()
                .filter_map(|quad| quad.background.as_solid())
                .collect::<Vec<_>>()
        })
        .unwrap();
    assert!(
        !painted.contains(&colors.hover_background),
        "the current crumb must not paint the hover fill"
    );
    assert!(
        !painted.contains(&colors.pressed_background),
        "the current crumb must not paint the pressed fill"
    );
}

#[gpui::test]
fn a_disabled_crumb_ignores_clicks(cx: &mut TestAppContext) {
    let (handle, log) = open(cx, breadcrumb::BreadcrumbSize::Medium, false);
    draw(cx, handle);

    // The second trail starts at y = 24 (padding) + 32 (first trail) + 12 (gap),
    // so its first crumb is the disabled one.
    press(cx, handle, 40., 84.);

    assert!(
        log.borrow().is_empty(),
        "a disabled crumb must not fire: {:?}",
        log.borrow()
    );
}

#[gpui::test]
fn a_trail_publishes_a_navigation_list_with_one_item_per_crumb(cx: &mut TestAppContext) {
    let (handle, _log) = open(cx, breadcrumb::BreadcrumbSize::Medium, false);
    draw(cx, handle);

    let nodes = a11y_nodes(cx, handle);
    let count = |role: &str| {
        nodes
            .iter()
            .filter(|(found, _)| found.eq_ignore_ascii_case(role))
            .count()
    };

    assert_eq!(count("navigation"), 2, "one landmark per trail: {nodes:?}");
    assert_eq!(count("list"), 2, "each trail is a list: {nodes:?}");
    assert_eq!(count("listitem"), 5, "3 + 2 crumbs: {nodes:?}");
    assert_eq!(
        count("link"),
        3,
        "two ancestors in the first trail, one in the second: {nodes:?}"
    );
    assert!(
        nodes.iter().any(|(_, label)| label == "Breadcrumb"),
        "the landmark needs its accessible name: {nodes:?}"
    );
    assert!(
        nodes.iter().any(|(_, label)| label == "Projects"),
        "clickable crumbs publish their label: {nodes:?}"
    );
}

#[gpui::test]
fn the_divider_is_hidden_from_the_tree(cx: &mut TestAppContext) {
    let (handle, _log) = open(cx, breadcrumb::BreadcrumbSize::Medium, false);
    draw(cx, handle);

    let nodes = a11y_nodes(cx, handle);
    assert!(
        !nodes
            .iter()
            .any(|(role, label)| role == "image" || label.to_lowercase().contains("chevron")),
        "chevrons are decoration: {nodes:?}"
    );
}

#[gpui::test]
fn hovering_a_crumb_tints_its_icon(cx: &mut TestAppContext) {
    let (handle, _log) = open(cx, breadcrumb::BreadcrumbSize::Medium, false);
    draw(cx, handle);
    let theme = cx.update(|cx| FluentTheme::global(cx).clone());
    let colours = breadcrumb::spec(&theme, breadcrumb::BreadcrumbSize::Medium).colors;

    // The first crumb carries the icon; the fill test above already pins that
    // (40, 40) lands on it. The icon box sits inside the first trail's row.
    let icon_box = |list: &[(Hsla, f32, f32)], colour: Hsla| {
        list.iter().any(|(painted, x, y)| {
            *painted == colour && *x >= 24. && *x <= 80. && *y >= 24. && *y <= 56.
        })
    };

    let resting = sprite_origins(cx, handle);
    assert!(
        icon_box(&resting, colours.foreground),
        "the icon starts on the resting foreground: {resting:?}"
    );

    hover(cx, handle, 40., 40.);

    let hovered = sprite_origins(cx, handle);
    assert!(
        icon_box(&hovered, colours.hover_foreground),
        "hovering must tint the icon with the hover foreground: {hovered:?}"
    );

    // Holding the button down takes the icon to the pressed foreground too.
    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: point(px(40.), px(40.)),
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
    draw(cx, handle);

    let pressed = sprite_origins(cx, handle);
    assert!(
        icon_box(&pressed, colours.pressed_foreground),
        "pressing must tint the icon with the pressed foreground: {pressed:?}"
    );

    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position: point(px(40.), px(40.)),
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
}
