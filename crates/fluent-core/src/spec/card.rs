//! Fluent 2 `Card` geometry, appearance palettes and slot layout.
//!
//! Upstream (`useCardStyles` in `@fluentui/react-card@9.7.4`) draws the card as
//! a flex container whose padding and gap are both `--fui-Card--size`, with a
//! 1px `::after` ring so the stroke never takes part in layout. Sizes map to
//! small 8px / `borderRadiusSmall` (2px), medium 12px / `borderRadiusMedium`
//! (4px), large 16px / `borderRadiusLarge` (6px).
//!
//! The stylesheet declares no transitions for the surface, so hover and press
//! resolve to discrete colours: there is nothing to animate.
//!
//! Values are taken from the stylesheet and cross-checked against the rendered
//! page (medium: padding 12, gap 12, radius 4, `shadow4`, text
//! `colorNeutralForeground1`, transparent 1px ring).

use crate::gpui_compat::{BoxShadow, Hsla, Pixels, px};
use crate::spec::ControlSize;
use fluent_theme::FluentTheme;

/// How far a preview bleeds past the card padding on each edge.
///
/// Negative margins, matching upstream: a vertical card pulls every preview
/// left and right by the padding, and the first/last one to the outer edge; a
/// horizontal card does the same on the block axis. The card clips them with
/// `overflow: hidden`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardBleed {
    pub top: Pixels,
    pub right: Pixels,
    pub bottom: Pixels,
    pub left: Pixels,
}

/// Fluent `CardAppearance`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardAppearance {
    /// `colorNeutralBackground1` with `shadow4`.
    #[default]
    Filled,
    /// `colorNeutralBackground2` with `shadow4`.
    FilledAlternative,
    /// Transparent with a `colorNeutralStroke1` ring and no elevation.
    Outline,
    /// `colorSubtleBackground`, no elevation, no ring.
    Subtle,
}

/// Fluent `CardOrientation`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardOrientation {
    /// Header, body and footer stacked.
    #[default]
    Vertical,
    /// Header and body left to right, centred on the block axis.
    Horizontal,
}

/// Everything the card's appearance depends on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CardProps {
    pub size: ControlSize,
    pub appearance: CardAppearance,
    pub orientation: CardOrientation,
    /// The card surface itself performs an action.
    pub interactive: bool,
    /// The card participates in a selection.
    pub selectable: bool,
    pub selected: bool,
    pub disabled: bool,
}

/// Colours for one appearance, in every state the stylesheet defines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardColors {
    pub background: Hsla,
    pub hover_background: Hsla,
    pub pressed_background: Hsla,
    pub selected_background: Hsla,
    pub disabled_background: Hsla,
    pub foreground: Hsla,
    pub hover_foreground: Hsla,
    pub selected_foreground: Hsla,
    pub disabled_foreground: Hsla,
    pub border: Hsla,
    pub hover_border: Hsla,
    pub pressed_border: Hsla,
    pub selected_border: Hsla,
    pub disabled_border: Hsla,
}

/// Resolved card surface.
#[derive(Clone, Debug, PartialEq)]
pub struct CardSpec {
    /// `--fui-Card--size`: padding and gap are the same number.
    pub padding: Pixels,
    pub gap: Pixels,
    /// `--fui-Card--border-radius`.
    pub radius: Pixels,
    /// `strokeWidthThin`, drawn over the content and clipped to the radius.
    pub border_width: Pixels,
    /// `strokeWidthThick`, the focus ring inside the card edge.
    pub focus_width: Pixels,
    pub colors: CardColors,
    /// `shadow4` for the raised appearances; `None` for outline and subtle.
    pub shadow: Option<[BoxShadow; 2]>,
    /// `shadow8`, applied while the interactive surface is hovered.
    pub hover_shadow: Option<[BoxShadow; 2]>,
    /// `shadow2`, applied while disabled.
    pub disabled_shadow: [BoxShadow; 2],
    pub focus_ring: Hsla,
    /// `top: 4px; right: 4px` for `floatingAction` (mirrored for RTL).
    pub floating_action_inset: Pixels,
    /// `--fui-CardHeader--gap` (12px).
    pub header_gap: Pixels,
    /// `CardFooter` row gap (12px).
    pub footer_gap: Pixels,
}

impl CardSpec {
    /// Background at rest: disabled wins over selected wins over the appearance.
    pub fn surface(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_background
        } else if props.selected {
            c.selected_background
        } else {
            c.background
        }
    }

    /// Background under the pointer. A selected card keeps its selected colour,
    /// which is what upstream's `…InteractiveSelected:hover` rules say.
    pub fn hover_surface(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_background
        } else if props.selected {
            c.selected_background
        } else {
            c.hover_background
        }
    }

    /// Background while pressed. Selected again keeps its colour: upstream only
    /// restyles the background on `:active` for the unselected states.
    pub fn pressed_surface(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_background
        } else if props.selected {
            c.selected_background
        } else {
            c.pressed_background
        }
    }

    /// The 1px ring colour.
    pub fn border(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_border
        } else if props.selected {
            c.selected_border
        } else {
            c.border
        }
    }

    /// Ring colour under the pointer.
    pub fn hover_border(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_border
        } else if props.selected {
            c.selected_border
        } else {
            c.hover_border
        }
    }

    /// Ring colour while pressed.
    pub fn pressed_border(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_border
        } else if props.selected {
            c.selected_border
        } else {
            c.pressed_border
        }
    }

    /// Text colour, which interactive cards animate with the surface.
    pub fn text(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_foreground
        } else {
            c.foreground
        }
    }

    /// Text colour under the pointer.
    pub fn hover_text(&self, props: &CardProps) -> Hsla {
        let c = &self.colors;
        if props.disabled {
            c.disabled_foreground
        } else if props.selected {
            c.selected_foreground
        } else {
            c.hover_foreground
        }
    }

    /// Elevation at rest.
    pub fn elevation(&self, props: &CardProps) -> Vec<BoxShadow> {
        if props.disabled {
            self.disabled_shadow.to_vec()
        } else {
            self.shadow
                .as_ref()
                .map(|shadow| shadow.to_vec())
                .unwrap_or_default()
        }
    }

    /// Elevation under the pointer: `shadow8` when the appearance has a shadow.
    pub fn hover_elevation(&self, props: &CardProps) -> Vec<BoxShadow> {
        if props.disabled {
            self.disabled_shadow.to_vec()
        } else {
            self.hover_shadow
                .as_ref()
                .or(self.shadow.as_ref())
                .map(|shadow| shadow.to_vec())
                .unwrap_or_default()
        }
    }
}

/// Resolves the card surface for `props`.
pub fn resolve(theme: &FluentTheme, props: &CardProps) -> CardSpec {
    let t = theme.tokens();
    let c = &t.color;

    let (padding, radius) = match props.size {
        ControlSize::Small => (px(8.), t.radius.small),
        ControlSize::Medium => (px(12.), t.radius.medium),
        ControlSize::Large => (px(16.), t.radius.large),
    };

    // The 1px ring is always there; only `outline` gives it a visible colour,
    // which is what the rendered page shows for a filled card (a fully
    // transparent `::after` border).
    let (shadow, hover_shadow) = match props.appearance {
        CardAppearance::Filled | CardAppearance::FilledAlternative => {
            (Some(t.shadow.s4.clone()), Some(t.shadow.s8.clone()))
        }
        CardAppearance::Outline | CardAppearance::Subtle => (None, None),
    };

    let colors = match props.appearance {
        CardAppearance::Filled => CardColors {
            background: c.neutral_background_1,
            hover_background: c.neutral_background_1_hover,
            pressed_background: c.neutral_background_1_pressed,
            selected_background: c.neutral_background_1_selected,
            disabled_background: c.neutral_background_disabled,
            foreground: c.neutral_foreground_1,
            hover_foreground: c.neutral_foreground_1_hover,
            selected_foreground: c.neutral_foreground_1_selected,
            disabled_foreground: c.neutral_foreground_disabled,
            border: c.transparent_background,
            hover_border: c.transparent_background,
            pressed_border: c.transparent_background,
            selected_border: c.transparent_background,
            disabled_border: c.neutral_stroke_disabled,
        },
        CardAppearance::FilledAlternative => CardColors {
            background: c.neutral_background_2,
            hover_background: c.neutral_background_2_hover,
            pressed_background: c.neutral_background_2_pressed,
            selected_background: c.neutral_background_2_selected,
            disabled_background: c.neutral_background_disabled,
            // The second surface styles its text with `Foreground2`.
            foreground: c.neutral_foreground_2,
            hover_foreground: c.neutral_foreground_2_hover,
            selected_foreground: c.neutral_foreground_2_selected,
            disabled_foreground: c.neutral_foreground_disabled,
            border: c.transparent_background,
            hover_border: c.transparent_background,
            pressed_border: c.transparent_background,
            selected_border: c.transparent_background,
            disabled_border: c.neutral_stroke_disabled,
        },
        CardAppearance::Outline => CardColors {
            background: c.transparent_background,
            hover_background: c.transparent_background_hover,
            pressed_background: c.transparent_background_pressed,
            selected_background: c.transparent_background_selected,
            // `outlineDisabled` keeps the transparent surface and only swaps the
            // ring, so the disabled background is the transparent one too.
            disabled_background: c.transparent_background,
            foreground: c.neutral_foreground_1,
            hover_foreground: c.neutral_foreground_1_hover,
            selected_foreground: c.neutral_foreground_1_selected,
            disabled_foreground: c.neutral_foreground_disabled,
            border: c.neutral_stroke_1,
            hover_border: c.neutral_stroke_1_hover,
            pressed_border: c.neutral_stroke_1_pressed,
            selected_border: c.neutral_stroke_1_selected,
            disabled_border: c.neutral_stroke_disabled,
        },
        CardAppearance::Subtle => CardColors {
            background: c.subtle_background,
            hover_background: c.subtle_background_hover,
            pressed_background: c.subtle_background_pressed,
            selected_background: c.subtle_background_selected,
            disabled_background: c.neutral_background_disabled,
            foreground: c.neutral_foreground_1,
            hover_foreground: c.neutral_foreground_1_hover,
            selected_foreground: c.neutral_foreground_1_selected,
            disabled_foreground: c.neutral_foreground_disabled,
            border: c.transparent_background,
            hover_border: c.transparent_background,
            pressed_border: c.transparent_background,
            selected_border: c.transparent_background,
            disabled_border: c.neutral_stroke_disabled,
        },
    };

    CardSpec {
        padding,
        gap: padding,
        radius,
        border_width: t.stroke_width.thin,
        focus_width: t.stroke_width.thick,
        colors,
        shadow,
        hover_shadow,
        disabled_shadow: t.shadow.s2.clone(),
        focus_ring: c.stroke_focus_2,
        floating_action_inset: px(4.),
        header_gap: px(12.),
        footer_gap: px(12.),
    }
}

/// Bleed for a `CardPreview`, as negative margins.
pub fn preview_bleed(
    padding: Pixels,
    orientation: CardOrientation,
    first: bool,
    last: bool,
) -> CardBleed {
    let none = px(0.);
    let outer = -padding;
    match orientation {
        CardOrientation::Vertical => CardBleed {
            top: if first { outer } else { none },
            right: outer,
            bottom: if last { outer } else { none },
            left: outer,
        },
        CardOrientation::Horizontal => CardBleed {
            top: outer,
            right: if last { outer } else { none },
            bottom: outer,
            left: if first { outer } else { none },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> FluentTheme {
        FluentTheme::web_light()
    }

    fn card(appearance: CardAppearance) -> CardProps {
        CardProps {
            appearance,
            interactive: true,
            ..Default::default()
        }
    }

    #[test]
    fn sizes_follow_the_stylesheet() {
        let theme = theme();
        let t = theme.tokens();
        let spec = |size| {
            resolve(
                &theme,
                &CardProps {
                    size,
                    ..Default::default()
                },
            )
        };
        let small = spec(ControlSize::Small);
        assert_eq!(small.padding, px(8.));
        assert_eq!(small.gap, px(8.));
        assert_eq!(small.radius, t.radius.small);

        let medium = spec(ControlSize::Medium);
        assert_eq!(medium.padding, px(12.));
        assert_eq!(medium.radius, t.radius.medium);

        let large = spec(ControlSize::Large);
        assert_eq!(large.padding, px(16.));
        assert_eq!(large.radius, t.radius.large);
    }

    #[test]
    fn a_medium_card_matches_the_rendered_page() {
        // Measured on fluent2.microsoft.design: padding 12, gap 12, radius 4,
        // shadow4, `::after` transparent, text `colorNeutralForeground1`.
        let theme = theme();
        let spec = resolve(&theme, &card(CardAppearance::Filled));
        let t = theme.tokens();
        assert_eq!(spec.padding, px(12.));
        assert_eq!(spec.gap, px(12.));
        assert_eq!(spec.radius, px(4.));
        assert_eq!(spec.shadow, Some(t.shadow.s4.clone()));
        assert_eq!(spec.hover_shadow, Some(t.shadow.s8.clone()));
        assert_eq!(spec.border_width, px(1.));
        assert_eq!(spec.focus_width, px(2.));
        assert_eq!(spec.colors.background, t.color.neutral_background_1);
        assert_eq!(spec.colors.foreground, t.color.neutral_foreground_1);
        assert_eq!(spec.colors.border, t.color.transparent_background);
        assert_eq!(spec.focus_ring, t.color.stroke_focus_2);
        assert_eq!(spec.header_gap, px(12.));
        assert_eq!(spec.footer_gap, px(12.));
        assert_eq!(spec.floating_action_inset, px(4.));
    }

    #[test]
    fn each_appearance_uses_its_own_surface() {
        let theme = theme();
        let t = theme.tokens();
        let filled = resolve(&theme, &card(CardAppearance::Filled));
        assert_eq!(filled.colors.background, t.color.neutral_background_1);
        assert!(filled.shadow.is_some());

        let alternative = resolve(&theme, &card(CardAppearance::FilledAlternative));
        assert_eq!(alternative.colors.background, t.color.neutral_background_2);
        assert_eq!(alternative.colors.foreground, t.color.neutral_foreground_2);
        assert!(alternative.shadow.is_some());

        let outline = resolve(&theme, &card(CardAppearance::Outline));
        assert_eq!(outline.colors.background, t.color.transparent_background);
        assert_eq!(outline.colors.border, t.color.neutral_stroke_1);
        assert_eq!(outline.colors.hover_border, t.color.neutral_stroke_1_hover);
        assert_eq!(
            outline.colors.pressed_border,
            t.color.neutral_stroke_1_pressed
        );
        assert_eq!(
            outline.colors.selected_border,
            t.color.neutral_stroke_1_selected
        );
        assert!(outline.shadow.is_none());

        let subtle = resolve(&theme, &card(CardAppearance::Subtle));
        assert_eq!(subtle.colors.background, t.color.subtle_background);
        assert!(subtle.shadow.is_none());
    }

    #[test]
    fn selected_cards_keep_their_selected_surface_under_the_pointer() {
        let spec = resolve(&theme(), &card(CardAppearance::Filled));
        let selected = CardProps {
            selected: true,
            ..card(CardAppearance::Filled)
        };
        assert_eq!(spec.surface(&selected), spec.colors.selected_background);
        assert_eq!(
            spec.hover_surface(&selected),
            spec.colors.selected_background
        );
        assert_eq!(
            spec.pressed_surface(&selected),
            spec.colors.selected_background
        );
        assert_eq!(spec.hover_text(&selected), spec.colors.selected_foreground);

        let idle = card(CardAppearance::Filled);
        assert_ne!(spec.hover_surface(&idle), spec.surface(&idle));
        assert_eq!(spec.pressed_surface(&idle), spec.colors.pressed_background);
    }

    #[test]
    fn a_disabled_card_wins_over_every_other_state() {
        let theme = theme();
        let t = theme.tokens();
        let spec = resolve(&theme, &card(CardAppearance::Filled));
        let disabled = CardProps {
            disabled: true,
            selected: true,
            ..card(CardAppearance::Filled)
        };
        assert_eq!(spec.surface(&disabled), t.color.neutral_background_disabled);
        assert_eq!(
            spec.hover_surface(&disabled),
            t.color.neutral_background_disabled
        );
        assert_eq!(spec.text(&disabled), t.color.neutral_foreground_disabled);
        assert_eq!(spec.border(&disabled), t.color.neutral_stroke_disabled);
        assert_eq!(spec.elevation(&disabled), t.shadow.s2.to_vec());

        // `outline` keeps its transparent surface while disabled and only
        // swaps the ring, matching `outlineDisabled`.
        let outline = resolve(&theme, &card(CardAppearance::Outline));
        let outline_disabled = CardProps {
            disabled: true,
            ..card(CardAppearance::Outline)
        };
        assert_eq!(
            outline.surface(&outline_disabled),
            t.color.transparent_background
        );
        assert_eq!(
            outline.border(&outline_disabled),
            t.color.neutral_stroke_disabled
        );
    }

    #[test]
    fn a_horizontal_card_bleeds_on_the_block_axis() {
        let pad = px(12.);
        let vertical = preview_bleed(pad, CardOrientation::Vertical, true, false);
        assert_eq!(vertical.top, px(-12.));
        assert_eq!(vertical.right, px(-12.));
        assert_eq!(vertical.left, px(-12.));
        assert_eq!(vertical.bottom, px(0.));

        let horizontal = preview_bleed(pad, CardOrientation::Horizontal, false, true);
        assert_eq!(horizontal.top, px(-12.));
        assert_eq!(horizontal.bottom, px(-12.));
        assert_eq!(horizontal.left, px(0.));
        assert_eq!(horizontal.right, px(-12.));
    }
}
