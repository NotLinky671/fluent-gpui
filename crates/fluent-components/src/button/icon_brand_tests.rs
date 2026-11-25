//! Fluent brands a *subtle* button's glyph while the pointer is on it, and
//! leaves the label on the neutral hover colour.
//!
//! `useButtonStyles.styles.js` (`@fluentui/react-button@9.11.3`) separates the
//! two: the root's `:hover` writes `colorNeutralForeground2Hover` (a neutral
//! grey) while `:hover .fui-Button__icon` writes
//! `colorNeutralForeground2BrandHover` (the brand blue), and the pressed pair
//! is `colorNeutralForeground2Pressed` / `colorNeutralForeground2BrandPressed`.
//! An icon that merely inherits the text colour therefore stays grey, which is
//! what the carousel's arrows used to do.

use super::*;
use crate::FluentRoot;
use gpui::{
    AppContext, Context, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, PlatformInput,
    Point, Render, TestAppContext, Window, WindowHandle, point, size,
};

/// Where the probe button sits: 20px of page padding, then a 32px icon button.
const ON_BUTTON: (f32, f32) = (36.0, 36.0);

struct View {
    appearance: ButtonAppearance,
    foreground: Option<gpui::Hsla>,
    disabled: bool,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut button = Button::new("icon-probe")
            .appearance(self.appearance)
            .disabled(self.disabled)
            .icon(FluentIcon::Add)
            .icon_only();
        if let Some(foreground) = self.foreground {
            button = button.text_color(foreground);
        }
        FluentRoot::new().child(div().size_full().p(px(20.)).child(button))
    }
}

fn open(cx: &mut TestAppContext, appearance: ButtonAppearance) -> WindowHandle<View> {
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        *fluent_theme::FluentTheme::global_mut(cx) = fluent_theme::FluentTheme::web_light()
    });
    let handle = cx.open_window(size(px(240.), px(160.)), |_, _| View {
        appearance,
        foreground: None,
        disabled: false,
    });
    cx.run_until_parked();
    settle(cx, handle);
    handle
}

/// Runs the colour fade to its end, one 60fps frame at a time.
fn settle(cx: &mut TestAppContext, handle: WindowHandle<View>) {
    for _ in 0..24 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(16));
        cx.run_until_parked();
        cx.update_window(handle.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
        .unwrap();
    }
}

/// The colour actually submitted for the single SVG the probe draws.
fn icon_colour(cx: &mut TestAppContext, handle: WindowHandle<View>) -> gpui::Hsla {
    cx.update_window(handle.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        let sprites = window.painted_monochrome_sprites();
        assert_eq!(sprites.len(), 1, "the probe button draws exactly one icon");
        sprites[0].color
    })
    .unwrap()
}

fn move_pointer(cx: &mut TestAppContext, handle: WindowHandle<View>) {
    let position: Point<gpui::Pixels> = point(px(ON_BUTTON.0), px(ON_BUTTON.1));
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    settle(cx, handle);
}

fn hold_pointer_down(cx: &mut TestAppContext, handle: WindowHandle<View>) {
    let position: Point<gpui::Pixels> = point(px(ON_BUTTON.0), px(ON_BUTTON.1));
    cx.update_window(handle.into(), move |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
    settle(cx, handle);
}

fn same_colour(a: gpui::Hsla, b: gpui::Hsla) -> bool {
    (a.h - b.h).abs() < 0.01
        && (a.s - b.s).abs() < 0.01
        && (a.l - b.l).abs() < 0.01
        && (a.a - b.a).abs() < 0.01
}

#[gpui::test]
fn a_subtle_icon_turns_brand_coloured_while_the_pointer_is_on_it(cx: &mut TestAppContext) {
    let handle = open(cx, ButtonAppearance::Subtle);
    let tokens = fluent_theme::FluentTheme::web_light().tokens().color;

    assert!(
        same_colour(icon_colour(cx, handle), tokens.neutral_foreground_2),
        "at rest a subtle icon is the neutral foreground"
    );

    move_pointer(cx, handle);
    assert!(
        same_colour(
            icon_colour(cx, handle),
            tokens.neutral_foreground_2_brand_hover
        ),
        "hovering must paint the icon in the brand hover colour, not the label's grey"
    );

    hold_pointer_down(cx, handle);
    assert!(
        same_colour(
            icon_colour(cx, handle),
            tokens.neutral_foreground_2_brand_pressed
        ),
        "holding the button must paint the brand pressed colour"
    );
}

#[gpui::test]
fn a_subtle_icon_inherits_the_caller_foreground_outside_active_states(cx: &mut TestAppContext) {
    let handle = open(cx, ButtonAppearance::Subtle);
    let foreground = gpui::rgb(0xff0000).into();
    handle
        .update(cx, |view, _, cx| {
            view.foreground = Some(foreground);
            cx.notify();
        })
        .unwrap();
    settle(cx, handle);
    assert!(same_colour(icon_colour(cx, handle), foreground));

    let tokens = fluent_theme::FluentTheme::web_light().tokens().color;
    move_pointer(cx, handle);
    assert!(same_colour(
        icon_colour(cx, handle),
        tokens.neutral_foreground_2_brand_hover
    ));

    cx.update_window(handle.into(), |_, window, cx| {
        window.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: point(px(5.), px(5.)),
                pressed_button: None,
                modifiers: Modifiers::default(),
            }),
            cx,
        );
    })
    .unwrap();
    settle(cx, handle);
    let exited = icon_colour(cx, handle);
    assert!(
        same_colour(exited, foreground),
        "the unhovered icon fades back: {exited:?}"
    );

    move_pointer(cx, handle);
    hold_pointer_down(cx, handle);
    assert!(same_colour(
        icon_colour(cx, handle),
        tokens.neutral_foreground_2_brand_pressed
    ));

    handle
        .update(cx, |view, _, cx| {
            view.disabled = true;
            cx.notify();
        })
        .unwrap();
    settle(cx, handle);
    assert!(same_colour(icon_colour(cx, handle), foreground));
}

#[gpui::test]
fn a_secondary_icon_keeps_the_label_colour(cx: &mut TestAppContext) {
    // Only `subtle` brands the glyph; every other appearance tints the icon with
    // the label, so this guards against branding every button by accident.
    let handle = open(cx, ButtonAppearance::Secondary);
    let tokens = fluent_theme::FluentTheme::web_light().tokens().color;

    assert!(same_colour(
        icon_colour(cx, handle),
        tokens.neutral_foreground_1
    ));

    move_pointer(cx, handle);
    let hovered = icon_colour(cx, handle);
    assert!(
        same_colour(hovered, tokens.neutral_foreground_1_hover),
        "a secondary icon follows the label's hover colour"
    );
    assert!(
        !same_colour(hovered, tokens.neutral_foreground_2_brand_hover),
        "a secondary icon must not pick up the subtle branding"
    );
}
