use nsh_core::{element::input, prelude::*};

use crate::{
    FluentTheme,
    form::{FieldControl, editor_border},
};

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

/// Like [text_input], with focus reporting for the active editor.
/// The signal holds the editor masking state while focused, or `None` when blurred.
pub fn text_input_with_focus(
    label: &'static str,
    placeholder: &'static str,
    value: Signal<String>,
    options: TextInputOptions,
    focused: Signal<Option<bool>>,
    on_select: impl Fn((u32, u32)) + 'static,
    on_submit: impl Fn(&str) + 'static,
) -> impl IntoElement {
    text_input_impl(
        Some(label),
        None,
        placeholder,
        value,
        options,
        focused,
        (on_select, on_submit),
    )
}

/// Uses the field's visible label, validation and help with the native editor.
pub fn text_input_in_field(
    field: FieldControl,
    placeholder: &'static str,
    value: Signal<String>,
    options: TextInputOptions,
    on_select: impl Fn((u32, u32)) + 'static,
    on_submit: impl Fn(&str) + 'static,
) -> impl IntoElement {
    text_input_impl(
        None,
        Some(field),
        placeholder,
        value,
        options,
        signal(None),
        (on_select, on_submit),
    )
}

fn text_input_impl(
    label: Option<&'static str>,
    field: Option<FieldControl>,
    placeholder: &'static str,
    value: Signal<String>,
    options: TextInputOptions,
    focused: Signal<Option<bool>>,
    (on_select, on_submit): (impl Fn((u32, u32)) + 'static, impl Fn(&str) + 'static),
) -> impl IntoElement {
    let palette = FluentTheme::current().palette;
    let TextInputOptions {
        masked,
        readonly,
        disabled,
    } = options;
    let plain = element_ref();
    let secure = element_ref();
    let is_disabled = move || disabled.get() || field.is_some_and(FieldControl::disabled);
    let selection = signal((0, 0));
    let on_select = std::rc::Rc::new(on_select);
    let on_submit = std::rc::Rc::new(on_submit);

    effect(move || {
        let is_masked = masked.get();
        let next = if is_masked { secure } else { plain };
        if let Some(field) = field {
            field.set_editor(next);
        }
        let previous_focus = untracked(|| focused.get());
        if previous_focus.is_some_and(|previous| previous != is_masked) && !untracked(is_disabled) {
            let (start, end) = untracked(|| selection.get());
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
        let editor = input().element_ref(&handle);
        let editor = if let Some(field) = field {
            field.describe_input(editor)
        } else {
            editor.label(label.unwrap_or_default())
        };
        // Keep both RichEdit hosts mounted. Replacing a live host can release
        // its COM object during native paint and reenter NSH's window procedure.
        view()
            .absolute()
            .inset_0()
            .opacity(move || f32::from(active()))
            .accessibility_elements_hidden(move || !active())
            .style_when(
                move || !active(),
                |style| style.pointer_events(PointerEvents::None),
            )
            .child(
                editor
                    .value(move || if active() { value.get() } else { String::new() })
                    .placeholder(placeholder)
                    .masked(is_secure)
                    .readonly(readonly)
                    .disabled(move || is_disabled() || !active())
                    .focusable(move || active() && !is_disabled())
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
                        if let Some(field) = field {
                            return editor_border(
                                palette,
                                focused.get() == Some(is_secure),
                                field.invalid(),
                                is_disabled(),
                                true,
                            );
                        }
                        if focused.get() == Some(is_secure) {
                            palette.focus
                        } else {
                            palette.border
                        }
                    })
                    .bg(move || {
                        if is_disabled() {
                            palette.disabled_surface
                        } else {
                            palette.surface
                        }
                    })
                    .text_size(px(14.0))
                    .text_color(move || {
                        if is_disabled() {
                            palette.disabled_text
                        } else {
                            palette.ink
                        }
                    })
                    .placeholder_color(move || color(palette.muted)),
            )
    };
    view()
        .gap_1()
        .children(label.map(|label| text(label).text_size(px(14.0)).text_color(palette.ink)))
        .child(
            view()
                .relative()
                .h(px(32.0))
                .child(editor(false, plain))
                .child(editor(true, secure)),
        )
}
