use nsh_core::{LiveRegion, prelude::*};

use crate::{
    TextInputOptions,
    accessibility::Palette,
    combobox::{ComboboxOption, fluent_combobox},
    controls::{ButtonAppearance, fluent_button},
    form::{
        FieldOptions, FieldOrientation, TextareaAppearance, TextareaOptions, ValidationMessage,
        fluent_field, fluent_textarea,
    },
    text_input_in_field,
};

const CATEGORIES: [(&str, &str, bool); 5] = [
    ("bug", "Bug report", false),
    ("billing", "Billing (unavailable)", true),
    ("feature", "Feature request", false),
    ("chinese", "中文支持", false),
    ("other", "Other feedback", false),
];

const NAME_ERROR: &str = "Enter a display name.";
const NOTES_ERROR: &str = "Enter feedback before sending.";
const NOTES_WARNING: &str = "More detail may help us understand the feedback.";

fn required(value: &str, message: &'static str) -> Option<ValidationMessage> {
    value
        .trim()
        .is_empty()
        .then_some(ValidationMessage::Error(message))
}

fn notes_validation(notes: &str) -> Option<ValidationMessage> {
    required(notes, NOTES_ERROR).or_else(|| {
        (notes.trim().chars().count() < 12).then_some(ValidationMessage::Warning(NOTES_WARNING))
    })
}

fn payload_summary(name: &str, notes: &str, category: Option<&str>) -> String {
    let lines = notes.trim().lines().count();
    let unit = if lines == 1 { "line" } else { "lines" };
    let name = name.trim();
    match category {
        Some(category) => format!("Feedback received for {name} ({lines} {unit}, {category})."),
        None => format!("Feedback received for {name} ({lines} {unit})."),
    }
}

pub(crate) fn feedback_form(palette: Palette) -> impl IntoElement {
    let name = signal(String::new());
    let notes = signal(String::new());
    let category = signal(None::<SharedString>);
    let reference = signal("Gallery preview — no data is sent.".to_owned());
    let attempted = signal(false);
    let result = signal("No feedback submitted yet.".to_owned());
    let name_binding = stored(None::<crate::form::FieldControl>);
    let notes_binding = stored(None);
    let name_validation = computed(move || {
        attempted
            .get()
            .then(|| required(&name.get(), NAME_ERROR))
            .flatten()
    });
    let notes_validation = computed(move || {
        attempted
            .get()
            .then(|| notes_validation(&notes.get()))
            .flatten()
    });

    let submit = move || {
        attempted.set(true);
        let name_value = name.get();
        let notes_value = notes.get();
        let first_invalid = if name_value.trim().is_empty() {
            name_binding.get()
        } else if notes_value.trim().is_empty() {
            notes_binding.get()
        } else {
            None
        };
        if let Some(field) = first_invalid {
            result.set("Complete the required fields.".to_owned());
            after_answer(move || field.focus());
        } else {
            let selected = category.get();
            let title = selected.as_ref().and_then(|value| {
                CATEGORIES
                    .iter()
                    .find_map(|(id, title, _)| (value.as_ref() == *id).then_some(*title))
            });
            result.set(payload_summary(&name_value, &notes_value, title));
        }
    };

    view()
        .gap_3()
        .child(fluent_field(
            "Your name",
            FieldOptions {
                required: true,
                hint: Some("This name appears in the local confirmation."),
                validation: name_validation.into(),
                ..Default::default()
            },
            move |field| {
                name_binding.replace(Some(field));
                text_input_in_field(
                    field,
                    "e.g. Morgan",
                    name,
                    TextInputOptions::default(),
                    |_| {},
                    |_| {},
                )
            },
        ))
        .child(fluent_combobox(
            "Feedback category",
            "Search categories (optional)",
            CATEGORIES
                .iter()
                .map(|(id, title, disabled)| ComboboxOption::new(*id, *title).disabled(*disabled))
                .collect::<Vec<_>>(),
            category,
            false,
            move |value| category.set(Some(value)),
        ))
        .child(fluent_field(
            "Your feedback",
            FieldOptions {
                required: true,
                hint: Some("Enter starts a new line. Tab moves to the next field."),
                validation: notes_validation.into(),
                ..Default::default()
            },
            move |field| {
                notes_binding.replace(Some(field));
                fluent_textarea(
                    field,
                    notes,
                    TextareaOptions {
                        placeholder: "What should we improve?",
                        ..Default::default()
                    },
                )
            },
        ))
        .child(fluent_field(
            "Reference",
            FieldOptions {
                orientation: FieldOrientation::Horizontal,
                ..Default::default()
            },
            move |field| {
                fluent_textarea(
                    field,
                    reference,
                    TextareaOptions {
                        appearance: TextareaAppearance::FilledDarker,
                        readonly: true.into(),
                        ..Default::default()
                    },
                )
            },
        ))
        .child(view().items_start().child(fluent_button(
            "Submit feedback",
            ButtonAppearance::Primary,
            false,
            submit,
        )))
        .child(
            text(move || result.get())
                .accessibility_live_region(|| LiveRegion::Polite)
                .text_size(px(13.0))
                .text_color(rgb(palette.ink)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feedback_validation_distinguishes_whitespace_warnings_and_valid_text() {
        assert_eq!(
            required(" \n ", NAME_ERROR),
            Some(ValidationMessage::Error(NAME_ERROR))
        );
        assert_eq!(
            notes_validation(" \n "),
            Some(ValidationMessage::Error(NOTES_ERROR))
        );
        assert_eq!(
            notes_validation("短评"),
            Some(ValidationMessage::Warning(NOTES_WARNING))
        );
        assert_eq!(notes_validation("First line\nSecond line"), None);
        assert_eq!(
            payload_summary(" Morgan ", "\nFirst line\nSecond line\n", None),
            "Feedback received for Morgan (2 lines)."
        );
    }
}
