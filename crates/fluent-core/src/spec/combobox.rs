//! Fluent 2 `Combobox` metrics and colours.
//!
//! The closed field is a Fluent input, so the field geometry and colours come
//! from [`crate::spec::input`]. The option list is a menu-like surface; option
//! rows reuse [`crate::spec::menu`] so a Combobox and a Menu cannot drift
//! apart. Only the multi-select indicator is specific to this component.

use fluent_theme::FluentTheme;

use crate::spec::ControlSize;
use crate::spec::input::{self, InputProps, InputSpec};
use crate::spec::menu::{self, MenuItemProps, MenuItemSpec, MenuSurfaceSpec};

/// What the caller can vary on the closed field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComboboxFieldProps {
    pub size: ControlSize,
    pub disabled: bool,
    pub invalid: bool,
}

/// Resolved appearance of one option row.
#[derive(Clone, Copy, Debug)]
pub struct ComboboxOptionSpec {
    /// Menu item metrics shared with [`crate::spec::menu`].
    pub row: MenuItemSpec,
    /// Side of the multi-select checkbox.
    pub check_size: crate::gpui_compat::Pixels,
    pub check_radius: crate::gpui_compat::Pixels,
    pub check_border_width: crate::gpui_compat::Pixels,
    /// Checked box fill, matching a checked Fluent checkbox.
    pub check_background: crate::gpui_compat::Hsla,
    pub check_border: crate::gpui_compat::Hsla,
    /// Mark colour on a checked box.
    pub check_mark: crate::gpui_compat::Hsla,
    /// Border of an unchecked box.
    pub unchecked_border: crate::gpui_compat::Hsla,
    /// Checked box fill when the option is disabled.
    pub disabled_check_background: crate::gpui_compat::Hsla,
    pub disabled_check_border: crate::gpui_compat::Hsla,
    /// Mark colour on a disabled checked box.
    pub disabled_check_mark: crate::gpui_compat::Hsla,
    /// Row fill while the pointer is over it.
    pub hover_background: crate::gpui_compat::Hsla,
    /// Outline of the keyboard-current row, independent of its fill.
    pub active_border: crate::gpui_compat::Hsla,
    pub active_border_width: crate::gpui_compat::Pixels,
    /// Row fill for a selected option before hover/active wins.
    pub selected_background: crate::gpui_compat::Hsla,
}

/// Resolves the closed input field.
pub fn field(theme: &FluentTheme, props: &ComboboxFieldProps) -> InputSpec {
    input::resolve(
        theme,
        &InputProps {
            size: props.size,
            disabled: props.disabled,
            invalid: props.invalid,
            ..Default::default()
        },
    )
}

/// Resolves the floating option list surface.
pub fn surface(theme: &FluentTheme) -> MenuSurfaceSpec {
    menu::surface(theme)
}

/// Resolves one option row.
pub fn option(theme: &FluentTheme, disabled: bool) -> ComboboxOptionSpec {
    let t = theme.tokens();
    let c = &t.color;
    let row = menu::item(
        theme,
        &MenuItemProps {
            danger: false,
            disabled,
        },
    );

    ComboboxOptionSpec {
        row,
        check_size: crate::gpui_compat::px(16.),
        check_radius: t.radius.small,
        check_border_width: t.stroke_width.thin,
        check_background: c.compound_brand_background,
        check_border: c.compound_brand_background,
        check_mark: c.neutral_foreground_inverted,
        unchecked_border: c.neutral_stroke_accessible,
        disabled_check_background: c.neutral_background_disabled,
        disabled_check_border: c.neutral_stroke_disabled,
        disabled_check_mark: c.neutral_foreground_disabled,
        hover_background: row.hover_background,
        active_border: c.stroke_focus_2,
        active_border_width: t.stroke_width.thick,
        selected_background: c.neutral_background_1_selected,
    }
}

/// Background of an option row: pointer hover, then selected, then rest.
pub fn row_background(
    spec: &ComboboxOptionSpec,
    hovered: bool,
    selected: bool,
) -> crate::gpui_compat::Hsla {
    if hovered {
        spec.hover_background
    } else if selected {
        spec.selected_background
    } else {
        spec.row.background
    }
}

/// Maximum list height: the window, less both viewport margins.
pub fn max_height(
    viewport_height: crate::gpui_compat::Pixels,
    viewport_margin: crate::gpui_compat::Pixels,
) -> crate::gpui_compat::Pixels {
    menu::max_height(viewport_height, viewport_margin)
}

#[cfg(test)]
mod tests {
    use fluent_theme::FluentTheme;

    use super::*;

    fn theme() -> FluentTheme {
        FluentTheme::web_light()
    }

    #[test]
    fn the_field_is_the_fluent_input_at_each_size() {
        for (size, height) in [
            (ControlSize::Small, 24.),
            (ControlSize::Medium, 32.),
            (ControlSize::Large, 40.),
        ] {
            let spec = field(
                &theme(),
                &ComboboxFieldProps {
                    size,
                    ..Default::default()
                },
            );
            assert_eq!(spec.metrics.height, crate::gpui_compat::px(height));
        }
    }

    #[test]
    fn a_disabled_field_uses_the_disabled_rest_colours() {
        let t = theme();
        let spec = field(
            &t,
            &ComboboxFieldProps {
                disabled: true,
                ..Default::default()
            },
        );
        assert_eq!(spec.rest.background, t.tokens().color.neutral_background_1);
        assert_eq!(
            spec.disabled.background,
            t.tokens().color.transparent_background
        );
        assert_eq!(
            spec.disabled.border,
            t.tokens().color.neutral_stroke_disabled
        );
    }

    #[test]
    fn options_are_32px_menu_rows_with_12px_inset() {
        let spec = option(&theme(), false);
        assert_eq!(spec.row.height, crate::gpui_compat::px(32.));
        assert_eq!(spec.row.padding_x, crate::gpui_compat::px(12.));
        assert_eq!(spec.row.radius, crate::gpui_compat::px(4.));
    }

    #[test]
    fn the_list_reuses_the_menu_surface() {
        let t = theme();
        let surface = surface(&t);
        let menu = menu::surface(&t);
        assert_eq!(surface.background, menu.background);
        assert_eq!(surface.padding, menu.padding);
        assert_eq!(surface.radius, menu.radius);
    }

    #[test]
    fn keyboard_focus_has_an_outline_independent_of_row_fill() {
        let t = theme();
        let spec = option(&t, false);
        assert_eq!(spec.active_border, t.tokens().color.stroke_focus_2);
        assert_eq!(spec.active_border_width, crate::gpui_compat::px(2.));
        assert_eq!(row_background(&spec, true, true), spec.hover_background);
        assert_eq!(row_background(&spec, false, true), spec.selected_background);
        assert_eq!(row_background(&spec, false, false), spec.row.background);
    }

    #[test]
    fn the_multiselect_indicator_matches_a_checked_checkbox() {
        let t = theme();
        let spec = option(&t, false);
        assert_eq!(spec.check_size, crate::gpui_compat::px(16.));
        assert_eq!(
            spec.check_background,
            t.tokens().color.compound_brand_background
        );
        assert_eq!(
            spec.check_mark,
            t.tokens().color.neutral_foreground_inverted
        );

        let disabled = option(&t, true);
        assert_eq!(
            disabled.disabled_check_background,
            t.tokens().color.neutral_background_disabled
        );
        assert_eq!(
            disabled.disabled_check_border,
            t.tokens().color.neutral_stroke_disabled
        );
        assert_eq!(
            disabled.disabled_check_mark,
            t.tokens().color.neutral_foreground_disabled
        );
    }

    #[test]
    fn the_list_is_capped_to_the_window_less_both_margins() {
        assert_eq!(
            max_height(crate::gpui_compat::px(600.), crate::gpui_compat::px(8.)),
            crate::gpui_compat::px(584.)
        );
    }
}
