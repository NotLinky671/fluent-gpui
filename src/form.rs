//! Fluent field chrome and a controlled native multiline editor.

use nsh_core::{element::Input, geometry::percentage, prelude::*};

use crate::accessibility::{Accessibility, Palette};

/// Position of the label at the default (medium) size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Validation feedback. Only an error marks the editor invalid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationMessage {
    Error(&'static str),
    Warning(&'static str),
    Success(&'static str),
}

const ERROR_BORDER: AdaptiveColor = AdaptiveColor::rgb(0xd13438, 0xf18b8e);

impl ValidationMessage {
    fn parts(self) -> (&'static str, &'static str, AdaptiveColor) {
        match self {
            Self::Error(message) => ("Error", message, AdaptiveColor::rgb(0xbc2f32, 0xf18b8e)),
            Self::Warning(message) => ("Warning", message, AdaptiveColor::rgb(0xc43501, 0xfaa06b)),
            Self::Success(message) => ("Success", message, AdaptiveColor::rgb(0x0e700e, 0x72c772)),
        }
    }
}

/// Shared label, help and validation settings for a field and its editor.
#[derive(Default)]
pub struct FieldOptions {
    pub orientation: FieldOrientation,
    pub required: bool,
    pub disabled: Prop<bool>,
    pub hint: Option<&'static str>,
    pub validation: Prop<Option<ValidationMessage>>,
}

/// Binding passed to the editor built by [fluent_field]. Use one editor per field.
#[derive(Clone, Copy)]
pub struct FieldControl {
    label: &'static str,
    required: bool,
    hint: Option<&'static str>,
    disabled: Prop<bool>,
    validation: Prop<Option<ValidationMessage>>,
    editor: Stored<Option<ElementRef>>,
}

impl FieldControl {
    /// Focuses the current editor if the field is enabled and attached.
    pub fn focus(self) {
        if !self.disabled.get()
            && let Some(editor) = self.editor.get()
        {
            editor.focus();
        }
    }

    /// Attaches an editor for label activation and applies its accessible name,
    /// current description, invalid state and disabled behavior.
    pub fn bind_input(self, input: Input) -> Input {
        let editor = element_ref();
        self.set_editor(editor);
        self.describe_input(input.element_ref(&editor))
            .disabled(move || self.disabled())
            .focusable(move || !self.disabled())
    }

    pub(crate) fn set_editor(self, editor: ElementRef) {
        self.editor.replace(Some(editor));
    }

    pub(crate) fn disabled(self) -> bool {
        self.disabled.get()
    }

    pub(crate) fn invalid(self) -> bool {
        matches!(self.validation.get(), Some(ValidationMessage::Error(_)))
    }

    pub(crate) fn describe_input(self, input: Input) -> Input {
        input
            .label(self.label)
            .hint(move || -> SharedString {
                let mut parts = Vec::new();
                if self.required {
                    parts.push("Required.".to_owned());
                }
                if let Some(hint) = self.hint {
                    parts.push(hint.to_owned());
                }
                if let Some(message) = self.validation.get() {
                    let (kind, message, _) = message.parts();
                    parts.push(format!("{kind}: {message}"));
                }
                parts.join(" ").into()
            })
            .accessibility_state(move || AccessibilityState {
                invalid: self.invalid(),
                ..Default::default()
            })
    }
}

/// A medium label with an optional required marker and label-to-editor binding.
/// Pass the field's own label and state when supplying a binding.
pub fn fluent_label(
    label: &'static str,
    required: bool,
    disabled: impl Into<Prop<bool>>,
    target: Option<FieldControl>,
) -> impl IntoElement {
    let palette = Accessibility::current().palette;
    let disabled = disabled.into();
    let mut row = view().flex_row().items_start().gap_1().child(
        text(label)
            .font_weight(FontWeight::SEMIBOLD)
            .line_height(px(20.0))
            .text_size(px(14.0))
            .text_color(move || {
                if disabled.get() {
                    palette.disabled_text
                } else {
                    palette.ink
                }
            }),
    );
    if required {
        row = row.child(
            text("*")
                .accessibility_elements_hidden(true)
                .line_height(px(20.0))
                .text_size(px(14.0))
                .text_color(move || {
                    if disabled.get() {
                        palette.disabled_text
                    } else if palette.high_contrast {
                        palette.ink
                    } else {
                        ERROR_BORDER
                    }
                }),
        );
    }
    if let Some(target) = target {
        // The bound editor already exposes the same name and required hint.
        row = row
            .focusable(false)
            .accessibility_elements_hidden(true)
            .on_press(move || {
                if !disabled.get() {
                    target.focus();
                }
            });
    }
    row
}

/// Lays out one labeled editor, keeping hint and validation with the editor.
pub fn fluent_field<E: IntoElement>(
    label: &'static str,
    options: FieldOptions,
    editor: impl FnOnce(FieldControl) -> E,
) -> impl IntoElement {
    let palette = Accessibility::current().palette;
    let control = FieldControl {
        label,
        required: options.required,
        hint: options.hint,
        disabled: options.disabled,
        validation: options.validation,
        editor: stored(None),
    };
    let label = fluent_label(label, options.required, options.disabled, Some(control));
    let mut body = view().min_w(px(0.0)).gap(px(2.0)).child(editor(control));
    if let Some(hint) = options.hint {
        body = body.child(text(hint).text_size(px(12.0)).text_color(palette.muted));
    }
    body = body.child(when(
        move || control.validation.get().is_some(),
        move || {
            text(move || -> String {
                control
                    .validation
                    .get()
                    .map_or_else(String::new, |message| {
                        let (kind, message, _) = message.parts();
                        format!("{kind}: {message}")
                    })
            })
            .text_size(px(12.0))
            .text_color(move || {
                if palette.high_contrast {
                    palette.ink
                } else {
                    control
                        .validation
                        .get()
                        .map_or(palette.ink, |message| message.parts().2)
                }
            })
        },
    ));
    match options.orientation {
        FieldOrientation::Vertical => view().w_full().gap_1().child(label).child(body),
        FieldOrientation::Horizontal => view()
            .w_full()
            .flex_row()
            .items_start()
            .gap_3()
            .child(
                view()
                    .w(percentage(0.33))
                    .flex_shrink_0()
                    .pt_1()
                    .child(label),
            )
            .child(body.flex_1()),
    }
}

/// Surface treatment of the medium multiline editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextareaAppearance {
    #[default]
    Outline,
    Filled,
    FilledDarker,
    FilledLighter,
}

/// Configuration of a controlled, medium multiline editor.
#[derive(Default)]
pub struct TextareaOptions {
    pub appearance: TextareaAppearance,
    pub placeholder: &'static str,
    pub readonly: Prop<bool>,
}

pub(crate) fn editor_border(
    palette: Palette,
    focused: bool,
    invalid: bool,
    disabled: bool,
    resting: bool,
) -> AdaptiveColor {
    if disabled {
        palette.section_border
    } else if focused {
        palette.focus
    } else if invalid && !palette.high_contrast {
        ERROR_BORDER
    } else if resting || invalid || palette.high_contrast {
        palette.border
    } else {
        AdaptiveColor::TRANSPARENT
    }
}

/// A native controlled multiline field. Enter inserts a line break; keyboard
/// focus traversal follows the native NSH backend (Tab moves on Windows).
pub fn fluent_textarea(
    field: FieldControl,
    value: Signal<String>,
    options: TextareaOptions,
) -> impl IntoElement {
    let palette = Accessibility::current().palette;
    let focused = signal(false);
    let background = move || {
        if field.disabled() {
            palette.disabled_surface
        } else if palette.high_contrast {
            palette.surface
        } else {
            match options.appearance {
                TextareaAppearance::Outline | TextareaAppearance::FilledLighter => palette.surface,
                TextareaAppearance::Filled => AdaptiveColor::TRANSPARENT,
                TextareaAppearance::FilledDarker => palette.canvas,
            }
        }
    };
    field
        .bind_input(nsh_core::element::input())
        .multiline(true)
        .value(value)
        .placeholder(options.placeholder)
        .readonly(options.readonly)
        .on_change(move |text: &str| {
            if !field.disabled() && !options.readonly.get() {
                value.set(text.to_owned());
            }
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .w_full()
        .min_h(px(52.0))
        .max_h(px(152.0))
        .px_3()
        .py(px(6.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(move || {
            editor_border(
                palette,
                focused.get(),
                field.invalid(),
                field.disabled(),
                options.appearance == TextareaAppearance::Outline,
            )
        })
        .border_b(move || px(if focused.get() { 2.0 } else { 1.0 }))
        .bg(background)
        .line_height(px(20.0))
        .text_size(px(14.0))
        .text_color(move || {
            if field.disabled() {
                palette.disabled_text
            } else {
                palette.ink
            }
        })
        .placeholder_color(move || color(palette.muted))
}
