use nsh_core::{element::input, prelude::*};

use crate::Accessibility;

/// State modifiers for a native text input.
#[derive(Default)]
pub struct TextInputOptions {
    /// Mask the entered text.
    pub masked: Prop<bool>,
    /// Allow selection and copying.
    pub readonly: Prop<bool>,
    /// Disable the control.
    pub disabled: Prop<bool>,
}

/// A labeled, controlled single-line input with native selection and editing.
pub fn text_input(
    label: &'static str,
    placeholder: &'static str,
    value: Signal<String>,
    options: TextInputOptions,
    on_select: impl Fn((u32, u32)) + 'static,
    on_submit: impl Fn(&str) + 'static,
) -> impl IntoElement {
    text_input_with_focus(
        label,
        placeholder,
        value,
        options,
        signal(None),
        on_select,
        on_submit,
    )
}

pub(crate) fn text_input_with_focus(
    label: &'static str,
    placeholder: &'static str,
    value: Signal<String>,
    options: TextInputOptions,
    focused: Signal<Option<bool>>,
    on_select: impl Fn((u32, u32)) + 'static,
    on_submit: impl Fn(&str) + 'static,
) -> impl IntoElement {
    let palette = Accessibility::current().palette;
    let TextInputOptions {
        masked,
        readonly,
        disabled,
    } = options;
    let plain = element_ref();
    let secure = element_ref();
    let selection = signal((0, 0));
    let on_select = std::rc::Rc::new(on_select);
    let on_submit = std::rc::Rc::new(on_submit);

    effect(move || {
        let is_masked = masked.get();
        let previous_focus = untracked(|| focused.get());
        if previous_focus.is_some_and(|previous| previous != is_masked)
            && !untracked(|| disabled.get())
        {
            let (start, end) = untracked(|| selection.get());
            let next = if is_masked { secure } else { plain };
            after_answer(move || {
                next.set_selection(start, end);
                next.focus();
            });
        }
    });

    let editor = |is_secure, handle| {
        let active = move || masked.get() == is_secure;
        let on_select = on_select.clone();
        let on_submit = on_submit.clone();
        // Keep both RichEdit hosts mounted. Replacing a live host can release
        // its COM object during native paint and reenter NSH's window procedure.
        view()
            .absolute()
            .inset_0()
            .opacity(move || f32::from(active()))
            .accessibility_elements_hidden(move || !active())
            .pointer_events(move || {
                if active() {
                    PointerEvents::Auto
                } else {
                    PointerEvents::None
                }
            })
            .child(
                input()
                    .element_ref(&handle)
                    .label(label)
                    .value(move || if active() { value.get() } else { String::new() })
                    .placeholder(placeholder)
                    .masked(is_secure)
                    .readonly(readonly)
                    .disabled(move || disabled.get() || !active())
                    .focusable(move || active() && !disabled.get())
                    .on_change(move |text: &str| {
                        if active() {
                            value.set(text.to_owned());
                        }
                    })
                    .on_selection_change(move |event: &Selection| {
                        if active() && focused.get() == Some(is_secure) {
                            let range = (event.start, event.end);
                            selection.set(range);
                            on_select(range);
                        }
                    })
                    .on_submit(move |value: &str| {
                        if active() {
                            on_submit(value);
                        }
                    })
                    .on_focus(move || focused.set(Some(is_secure)))
                    .on_blur(move || {
                        if focused.get() == Some(is_secure) {
                            focused.set(None);
                        }
                    })
                    .h_full()
                    .px_3()
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(move || {
                        rgb(if focused.get() == Some(is_secure) {
                            palette.focus
                        } else {
                            palette.border
                        })
                    })
                    .bg(move || {
                        rgb(if disabled.get() {
                            palette.disabled_surface
                        } else {
                            palette.surface
                        })
                    })
                    .text_size(px(14.0))
                    .text_color(move || {
                        rgb(if disabled.get() {
                            palette.disabled_text
                        } else {
                            palette.ink
                        })
                    })
                    .placeholder_color(rgb(palette.muted)),
            )
    };
    view()
        .gap_1()
        .child(text(label).text_size(px(14.0)).text_color(rgb(palette.ink)))
        .child(
            view()
                .relative()
                .h(px(32.0))
                .child(editor(false, plain))
                .child(editor(true, secure)),
        )
}
