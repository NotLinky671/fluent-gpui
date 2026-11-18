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

fn draw<T: Render>(cx: &mut TestAppContext, handle: WindowHandle<T>) {
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn hover<T: Render>(cx: &mut TestAppContext, handle: WindowHandle<T>, x: f32, y: f32) {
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
    for theme in [
        FluentTheme::web_light(),
        FluentTheme::web_dark(),
        FluentTheme::high_contrast(),
    ] {
        for size in [
            breadcrumb::BreadcrumbSize::Small,
            breadcrumb::BreadcrumbSize::Medium,
            breadcrumb::BreadcrumbSize::Large,
        ] {
            let (handle, _log) = open(cx, size, false);
            cx.update(|cx| theme.install(cx));
            draw(cx, handle);
            let colours = &theme.tokens().color;
            let y = 24. + f32::from(breadcrumb::spec(&theme, size).metrics.height) / 2.;
            let assert_icon = |cx: &mut TestAppContext, expected: Hsla| {
                let sprites = sprite_origins(cx, handle);
                let icon = sprites.iter().find(|(_, x, top)| *x < 80. && *top < 64.);
                assert_eq!(
                    icon.map(|(color, _, _)| *color),
                    Some(expected),
                    "{size:?}: the leading icon must use its own state token: {sprites:?}"
                );
                // The chevrons remain neutral even while the leading icon is branded.
                assert!(
                    sprites
                        .iter()
                        .filter(|(_, x, _)| *x >= 80.)
                        .all(|(color, _, _)| *color == colours.neutral_foreground_2)
                );
            };
            assert_icon(cx, colours.neutral_foreground_2);
            hover(cx, handle, 40., y);
            // Assert upstream tokens directly, not the component's resolved label colour.
            assert_icon(cx, colours.neutral_foreground_2_brand_hover);
            cx.update_window(handle.into(), move |_, window, cx| {
                window.dispatch_event(
                    MouseDownEvent {
                        button: MouseButton::Left,
                        position: point(px(40.), px(y)),
                        modifiers: Modifiers::default(),
                        click_count: 1,
                        first_mouse: false,
                    }
                    .to_platform_input(),
                    cx,
                );
            })
            .unwrap();
            draw(cx, handle);
            assert_icon(cx, colours.neutral_foreground_2_brand_pressed);
            cx.update_window(handle.into(), move |_, window, cx| {
                window.dispatch_event(
                    PlatformInput::MouseUp(MouseUpEvent {
                        button: MouseButton::Left,
                        position: point(px(40.), px(y)),
                        modifiers: Modifiers::default(),
                        click_count: 1,
                    }),
                    cx,
                );
            })
            .unwrap();
            draw(cx, handle);
            assert_icon(cx, colours.neutral_foreground_2_brand_hover);
            hover(cx, handle, 400., 280.);
            assert_icon(cx, colours.neutral_foreground_2);
        }
    }
}

/// Exercise a cancelled click through the same mouse path as a real drag.
#[gpui::test]
fn releasing_outside_a_crumb_clears_its_pressed_foreground(cx: &mut TestAppContext) {
    for size in [
        breadcrumb::BreadcrumbSize::Small,
        breadcrumb::BreadcrumbSize::Medium,
        breadcrumb::BreadcrumbSize::Large,
    ] {
        let (handle, log) = open(cx, size, false);
        draw(cx, handle);
        let y = 24.
            + cx.update(|cx| {
                f32::from(
                    breadcrumb::spec(&FluentTheme::global(cx), size)
                        .metrics
                        .height,
                ) / 2.
            });
        hover(cx, handle, 40., y);
        cx.update_window(handle.into(), move |_, window, cx| {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: point(px(40.), px(y)),
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        draw(cx, handle);
        cx.update_window(handle.into(), |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseMove(MouseMoveEvent {
                    position: point(px(400.), px(280.)),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::default(),
                }),
                cx,
            );
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position: point(px(400.), px(280.)),
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();
        draw(cx, handle);
        let foreground = cx.update(|cx| {
            breadcrumb::spec(&FluentTheme::global(cx), size)
                .colors
                .foreground
        });
        let icons = sprite_origins(cx, handle);
        assert!(
            icons
                .iter()
                .any(|(color, x, y)| *x < 80. && *y < 64. && *color == foreground),
            "{size:?}: cancelled press must restore the resting icon: {icons:?}"
        );
        assert!(
            log.borrow().is_empty(),
            "releasing outside must cancel activation"
        );
        press(cx, handle, 40., y);
        assert_eq!(
            *log.borrow(),
            vec!["Home"],
            "the next click still activates once"
        );
    }
}

#[gpui::test]
fn keyboard_focus_paints_a_ring_without_moving_the_trail(cx: &mut TestAppContext) {
    for size in [
        breadcrumb::BreadcrumbSize::Small,
        breadcrumb::BreadcrumbSize::Medium,
        breadcrumb::BreadcrumbSize::Large,
    ] {
        let (handle, log) = open(cx, size, false);
        draw(cx, handle);
        let y = 24.
            + cx.update(|cx| {
                f32::from(
                    breadcrumb::spec(&FluentTheme::global(cx), size)
                        .metrics
                        .height,
                ) / 2.
            });
        press(cx, handle, 40., y);
        log.borrow_mut().clear();
        let positions = |cx: &mut TestAppContext| {
            let mut positions: Vec<_> = sprite_origins(cx, handle)
                .into_iter()
                .map(|(_, x, y)| (x, y))
                .collect();
            positions.sort_by(|a, b| a.partial_cmp(b).unwrap());
            positions
        };
        let before = positions(cx);
        cx.update_window(handle.into(), |_, window, cx| {
            let keystroke = gpui::Keystroke::parse("enter").unwrap();
            window.dispatch_event(
                PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke: keystroke.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
            window.dispatch_event(PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }), cx);
        })
        .unwrap();
        // Check the first paint after switching input modality.
        draw(cx, handle);
        assert_eq!(
            positions(cx),
            before,
            "{size:?}: keyboard focus must preserve every icon and divider origin"
        );
        assert_eq!(
            *log.borrow(),
            vec!["Home"],
            "Enter must activate the focused crumb exactly once"
        );
        let ring = cx.update(|cx| {
            breadcrumb::spec(&FluentTheme::global(cx), size)
                .colors
                .focus_ring
        });
        let has_ring = cx
            .update_window(handle.into(), |_, window, _| {
                let scale = window.scale_factor();
                window.painted_shadows().iter().any(|shadow| {
                    shadow.inset == 1
                        && shadow.color == ring
                        && ((shadow.bounds.origin.x.0 - shadow.element_bounds.origin.x.0) / scale
                            - 2.)
                            .abs()
                            < 0.1
                        && ((shadow.element_bounds.size.width.0 - shadow.bounds.size.width.0)
                            / scale
                            - 4.)
                            .abs()
                            < 0.1
                })
            })
            .unwrap();
        assert!(
            has_ring,
            "keyboard focus must still paint the 2px inset ring"
        );
    }
}

/// A crumb may take its icon from the whole catalog, not only from the twenty
/// glyphs the component set happens to carry. Both routes must be
/// indistinguishable in the drawing apart from which glyph lands in the slot:
/// one sprite, same origin, same size. A name the catalog does not have draws
/// nothing, so a typo shows up as a missing icon rather than a different one.
#[gpui::test]
fn a_catalog_name_paints_the_icon_slot_like_a_builtin_glyph(cx: &mut TestAppContext) {
    struct MarkView {
        name: Option<&'static str>,
    }

    impl Render for MarkView {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
            let item = match self.name {
                Some(name) => BreadcrumbItem::new("Item").icon_named(name),
                None => BreadcrumbItem::new("Item").icon(FluentIcon::Home),
            };
            FluentRoot::new().child(
                div()
                    .size_full()
                    .p(px(24.))
                    .child(Breadcrumb::new("mark").item(item)),
            )
        }
    }

    cx.update(|cx| {
        fluent_core::gpui_compat::init_base(cx);
        FluentTheme::web_light().install(cx);
        cx.set_reduce_motion(true);
    });

    // `(x, y, width, height)` in logical pixels for each painted SVG sprite.
    let slots = |cx: &mut TestAppContext, name: Option<&'static str>| {
        let handle = cx.open_window(gpui::size(px(300.), px(120.)), move |_, _| MarkView {
            name,
        });
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            let scale = window.scale_factor();
            window
                .painted_monochrome_sprites()
                .into_iter()
                .map(|sprite| {
                    [
                        sprite.bounds.origin.x.0 / scale,
                        sprite.bounds.origin.y.0 / scale,
                        sprite.bounds.size.width.0 / scale,
                        sprite.bounds.size.height.0 / scale,
                    ]
                })
                .collect::<Vec<_>>()
        })
        .unwrap()
    };

    let builtin = slots(cx, None);
    let catalog = slots(cx, Some("calendar_month"));
    let missing = slots(cx, Some("no_such_icon_at_all"));

    assert_eq!(builtin.len(), 1, "a builtin glyph must paint one sprite");
    assert_eq!(
        builtin.len(),
        catalog.len(),
        "a catalog name must paint one sprite in the same slot"
    );
    for (left, right) in builtin[0].iter().zip(catalog[0].iter()) {
        assert!(
            (left - right).abs() < 0.5,
            "the catalog icon must occupy the builtin icon's slot: {builtin:?} vs {catalog:?}"
        );
    }
    assert!(
        missing.is_empty(),
        "an unknown name must leave the slot empty instead of drawing something else"
    );
}

/// The atlas identifies the SVG bytes independently of tint. Compare the
/// actual crumb sprite to reference sprites for both catalog variants.
#[gpui::test]
fn a_bundled_calendar_uses_filled_artwork_only_during_interaction(cx: &mut TestAppContext) {
    struct MarkView(breadcrumb::BreadcrumbSize);

    impl Render for MarkView {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
            let icon_size = breadcrumb::spec(&FluentTheme::global(cx), self.0)
                .metrics
                .icon_size;
            let row = |id, item| Breadcrumb::new(id).size(self.0).item(item);
            let reference = |style| {
                let data = fluent_icons::svg("calendar_month", style).unwrap();
                gpui::svg()
                    .data(data)
                    .w(icon_size)
                    .h(icon_size)
                    .text_color(gpui::black())
            };
            FluentRoot::new().child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .p(px(24.))
                    .child(row(
                        "paired",
                        BreadcrumbItem::new("Projects")
                            .icon_named_bundled("calendar_month")
                            .on_click(|_, _| ()),
                    ))
                    .child(row(
                        "static",
                        BreadcrumbItem::new("Projects")
                            .icon_named("calendar_month")
                            .on_click(|_, _| ()),
                    ))
                    .child(row(
                        "disabled",
                        BreadcrumbItem::new("Projects")
                            .icon_named_bundled("calendar_month")
                            .disabled(true)
                            .on_click(|_, _| ()),
                    ))
                    .child(reference(fluent_icons::IconStyle::Regular))
                    .child(reference(fluent_icons::IconStyle::Filled)),
            )
        }
    }

    let theme = FluentTheme::web_light();
    cx.update(|cx| {
        fluent_core::gpui_compat::init_base(cx);
        theme.install(cx);
        cx.set_reduce_motion(true);
    });
    let colours = &theme.tokens().color;

    for size in [
        breadcrumb::BreadcrumbSize::Small,
        breadcrumb::BreadcrumbSize::Medium,
        breadcrumb::BreadcrumbSize::Large,
    ] {
        let handle = cx.open_window(gpui::size(px(300.), px(280.)), move |_, _| MarkView(size));
        let sprites = |cx: &mut TestAppContext| {
            cx.update_window(handle.into(), |_, window, _| {
                let mut sprites = window.painted_monochrome_sprites();
                sprites.sort_by(|a, b| a.bounds.origin.y.0.total_cmp(&b.bounds.origin.y.0));
                assert_eq!(sprites.len(), 5);
                sprites
            })
            .unwrap()
        };
        draw(cx, handle);
        let rest = sprites(cx);
        let (regular, filled) = (rest[3].tile, rest[4].tile);
        assert_ne!(regular, filled, "the reference SVGs must be distinct");
        assert_eq!(rest[0].tile, regular);
        let y = 24. + f32::from(breadcrumb::spec(&theme, size).metrics.height) / 2.;
        hover(cx, handle, 40., y);
        let hovered = sprites(cx);
        assert_eq!(
            hovered[0].tile, filled,
            "{size:?}: hover must use the filled SVG"
        );
        assert_eq!(hovered[0].bounds, rest[0].bounds);
        assert_eq!(hovered[0].color, colours.neutral_foreground_2_brand_hover);

        cx.update_window(handle.into(), |_, window, cx| {
            window.dispatch_event(
                MouseDownEvent {
                    button: MouseButton::Left,
                    position: point(px(40.), px(y)),
                    modifiers: Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        draw(cx, handle);
        let pressed = sprites(cx);
        assert_eq!(pressed[0].tile, filled);
        assert_eq!(pressed[0].color, colours.neutral_foreground_2_brand_pressed);
        cx.update_window(handle.into(), |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position: point(px(40.), px(y)),
                    modifiers: Modifiers::default(),
                    click_count: 1,
                }),
                cx,
            );
        })
        .unwrap();
        draw(cx, handle);
        assert_eq!(sprites(cx)[0].tile, filled);

        let row_step = (y - 24.) * 2. + 12.;
        hover(cx, handle, 40., y + row_step);
        let static_hovered = sprites(cx);
        assert_eq!(static_hovered[0].tile, regular, "leaving restores regular");
        assert_eq!(static_hovered[1].tile, regular, "unbundled stays regular");
        assert_eq!(
            static_hovered[1].color,
            colours.neutral_foreground_2_brand_hover
        );
        hover(cx, handle, 40., y + 2. * row_step);
        let disabled = sprites(cx);
        assert_eq!(disabled[2].tile, regular, "disabled stays regular");
        assert_eq!(disabled[2].color, colours.neutral_foreground_disabled);
    }
}
