//! Fluent 2 `AvatarGroup` layout metrics and the inline/overflow partition.
//!
//! Values come from `@fluentui/react-avatar@9.11.10`
//! (`AvatarGroupItem/useAvatarGroupItemStyles.styles.js` and
//! `AvatarGroupPopover/useAvatarGroupPopoverStyles.styles.js`). The component
//! module only paints them.
//!
//! The `pie` layout is not implemented: upstream divides one circle with CSS
//! `clip-path` and a `scale(0.5)` transform on the right-hand avatars, and this
//! GPUI snapshot has no path clipping. The gap is recorded in
//! `docs/validation/avatar-group-2026-11-17.md` and in the subsystem document.

use fluent_theme::FluentTheme;

use crate::gpui_compat::{Pixels, px};
use crate::spec::avatar::{self, AvatarSize};

/// How the avatars in a group are laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarGroupLayout {
    /// A row with a visible gap between every avatar.
    #[default]
    Spread,
    /// A row where each avatar overlaps the one before it.
    Stack,
}

/// The resolved group geometry.
#[derive(Clone, Copy, Debug)]
pub struct AvatarGroupSpec {
    /// Horizontal step between adjacent avatars. Negative in the stack layout.
    pub step: Pixels,
    /// Page-coloured separator painted around each stacked avatar.
    pub separator: Pixels,
    /// Border width of the overflow trigger.
    pub trigger_border: Pixels,
    pub trigger_font_size: Pixels,
    pub trigger_line_height: Pixels,
    /// Width of the overflow panel, a fixed 220px upstream.
    pub panel_width: Pixels,
    pub panel_min_height: Pixels,
    pub panel_max_height: Pixels,
    pub panel_padding: Pixels,
    /// Padding around one name row inside the panel.
    pub entry_padding: Pixels,
    /// Gap between a row's avatar and its name.
    pub entry_gap: Pixels,
    /// Diameter of the avatars listed in the overflow panel.
    pub entry_size: AvatarSize,
}

/// Resolve the group geometry for `theme`.
pub fn group(theme: &FluentTheme, size: AvatarSize, layout: AvatarGroupLayout) -> AvatarGroupSpec {
    let t = theme.tokens();
    let size_px: f32 = size.pixels().into();

    let step = match layout {
        AvatarGroupLayout::Spread => px(match size_px {
            _ if size_px < 20. => f32::from(t.spacing.horizontal.s),
            _ if size_px < 32. => f32::from(t.spacing.horizontal.m_nudge),
            _ if size_px < 64. => f32::from(t.spacing.horizontal.l),
            _ => f32::from(t.spacing.horizontal.xl),
        }),
        AvatarGroupLayout::Stack => -px(match size_px {
            _ if size_px < 24. => f32::from(t.spacing.horizontal.xxs),
            _ if size_px < 48. => f32::from(t.spacing.horizontal.xs),
            _ if size_px < 96. => f32::from(t.spacing.horizontal.s),
            _ => f32::from(t.spacing.horizontal.l),
        }),
    };

    AvatarGroupSpec {
        step,
        separator: match size_px {
            _ if size_px < 56. => t.stroke_width.thick,
            _ if size_px < 72. => t.stroke_width.thicker,
            _ => t.stroke_width.thickest,
        },
        trigger_border: match size_px {
            _ if size_px < 36. => t.stroke_width.thin,
            _ if size_px < 56. => t.stroke_width.thick,
            _ if size_px < 72. => t.stroke_width.thicker,
            _ => t.stroke_width.thickest,
        },
        trigger_font_size: avatar::font_size_for(&t.font_size, size_px),
        trigger_line_height: line_height_for(&t.line_height, size_px),
        panel_width: px(220.),
        panel_min_height: px(80.),
        panel_max_height: px(220.),
        panel_padding: t.spacing.horizontal.s,
        entry_padding: t.spacing.horizontal.xs,
        entry_gap: t.spacing.horizontal.s,
        entry_size: entry_size_for(size),
    }
}

/// Panel rows draw each member at half the group's diameter, rounded down to the
/// nearest ramp step: upstream renders the popover items at their own size, which
/// defaults to 32px, and the reference design shows the smaller avatars inside
/// the panel.
fn entry_size_for(size: AvatarSize) -> AvatarSize {
    let half: f32 = size.pixels().into();
    let half = half / 2.;
    AvatarSize::ALL
        .iter()
        .rev()
        .copied()
        .find(|candidate| f32::from(candidate.pixels()) <= half)
        .unwrap_or(AvatarSize::Size16)
}

/// How many avatars stay inline and where the overflow slice starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AvatarGroupPartition {
    /// How many members are listed in the overflow panel.
    pub overflow: usize,
    /// Index of the first member kept inline; earlier members are in the panel.
    pub inline_start: usize,
}

/// Upstream keeps the **last** `max_inline_items` members and lists the earlier
/// ones in the panel, reserving one slot for the overflow trigger.
pub fn partition(total: usize, max_inline_items: usize) -> AvatarGroupPartition {
    if total == 0 || max_inline_items == 0 || total <= max_inline_items {
        return AvatarGroupPartition {
            overflow: 0,
            inline_start: 0,
        };
    }
    let keep = max_inline_items.saturating_sub(1).max(1);
    let inline_start = total.saturating_sub(keep);
    AvatarGroupPartition {
        overflow: inline_start,
        inline_start,
    }
}

fn line_height_for(tokens: &fluent_tokens::LineHeightTokens, size_px: f32) -> Pixels {
    match size_px {
        _ if size_px <= 24. => tokens.base_100,
        _ if size_px <= 28. => tokens.base_200,
        _ if size_px <= 40. => tokens.base_300,
        _ if size_px <= 56. => tokens.base_400,
        _ if size_px <= 96. => tokens.base_500,
        _ => tokens.base_600,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(size: AvatarSize, layout: AvatarGroupLayout) -> AvatarGroupSpec {
        group(&FluentTheme::web_light(), size, layout)
    }

    fn px_of(size: AvatarSize) -> f32 {
        size.pixels().into()
    }

    #[test]
    fn spread_steps_through_the_upstream_breakpoints() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        for (size, expected) in [
            (AvatarSize::Size16, t.spacing.horizontal.s),
            (AvatarSize::Size20, t.spacing.horizontal.m_nudge),
            (AvatarSize::Size28, t.spacing.horizontal.m_nudge),
            (AvatarSize::Medium, t.spacing.horizontal.l),
            (AvatarSize::Size56, t.spacing.horizontal.l),
            (AvatarSize::ExtraLarge, t.spacing.horizontal.xl),
            (AvatarSize::Size128, t.spacing.horizontal.xl),
        ] {
            assert_eq!(
                spec(size, AvatarGroupLayout::Spread).step,
                expected,
                "{size:?}"
            );
        }
    }

    #[test]
    fn stack_steps_through_negative_insets() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        for (size, expected) in [
            (AvatarSize::Size16, -t.spacing.horizontal.xxs),
            (AvatarSize::Size28, -t.spacing.horizontal.xs),
            (AvatarSize::ExtraLarge, -t.spacing.horizontal.s),
            (AvatarSize::Size128, -t.spacing.horizontal.l),
        ] {
            let step = spec(size, AvatarGroupLayout::Stack).step;
            assert_eq!(step, expected, "{size:?}");
            assert!(step < px(0.), "{size:?} must overlap");
        }
    }

    #[test]
    fn the_stack_separator_grows_with_the_avatar() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        for (size, expected) in [
            (AvatarSize::Size16, t.stroke_width.thick),
            (AvatarSize::Large, t.stroke_width.thick),
            (AvatarSize::Size56, t.stroke_width.thicker),
            (AvatarSize::Size72, t.stroke_width.thickest),
            (AvatarSize::Size128, t.stroke_width.thickest),
        ] {
            assert_eq!(
                spec(size, AvatarGroupLayout::Stack).separator,
                expected,
                "{size:?}"
            );
        }
    }

    #[test]
    fn the_trigger_border_grows_with_the_avatar() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        for (size, expected) in [
            (AvatarSize::Size16, t.stroke_width.thin),
            (AvatarSize::Medium, t.stroke_width.thin),
            (AvatarSize::Size36, t.stroke_width.thick),
            (AvatarSize::Size56, t.stroke_width.thicker),
            (AvatarSize::Size72, t.stroke_width.thickest),
        ] {
            assert_eq!(
                spec(size, AvatarGroupLayout::Spread).trigger_border,
                expected,
                "{size:?}"
            );
        }
    }

    #[test]
    fn the_trigger_type_follows_the_avatar_ramp() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        for (size, font, line) in [
            (
                AvatarSize::Size16,
                t.font_size.base_100,
                t.line_height.base_100,
            ),
            (
                AvatarSize::Medium,
                t.font_size.base_300,
                t.line_height.base_300,
            ),
            (
                AvatarSize::ExtraLarge,
                t.font_size.base_500,
                t.line_height.base_500,
            ),
            (
                AvatarSize::Size128,
                t.font_size.base_600,
                t.line_height.base_600,
            ),
        ] {
            let resolved = spec(size, AvatarGroupLayout::Spread);
            assert_eq!(resolved.trigger_font_size, font, "{size:?}");
            assert_eq!(resolved.trigger_line_height, line, "{size:?}");
        }
    }

    #[test]
    fn panel_rows_draw_half_size_avatars() {
        for (size, expected) in [
            (AvatarSize::Size16, AvatarSize::Size16),
            (AvatarSize::Medium, AvatarSize::Size16),
            (AvatarSize::ExtraLarge, AvatarSize::Medium),
            (AvatarSize::Size128, AvatarSize::ExtraLarge),
        ] {
            assert_eq!(
                spec(size, AvatarGroupLayout::Spread).entry_size,
                expected,
                "{size:?}"
            );
        }
    }

    #[test]
    fn the_panel_keeps_the_upstream_fixed_size() {
        let resolved = spec(AvatarSize::ExtraLarge, AvatarGroupLayout::Spread);
        assert_eq!(resolved.panel_width, px(220.));
        assert_eq!(resolved.panel_min_height, px(80.));
        assert_eq!(resolved.panel_max_height, px(220.));
        assert_eq!(resolved.panel_padding, px(8.));
        assert_eq!(
            px_of(AvatarSize::ExtraLarge),
            64.,
            "the sample group is 64px"
        );
    }

    #[test]
    fn groups_at_or_below_the_limit_stay_inline() {
        assert_eq!(
            partition(3, 5),
            AvatarGroupPartition {
                overflow: 0,
                inline_start: 0
            }
        );
        assert_eq!(
            partition(5, 5),
            AvatarGroupPartition {
                overflow: 0,
                inline_start: 0
            }
        );
    }

    #[test]
    fn one_past_the_limit_moves_two_into_the_panel() {
        // Upstream: `inlineCount = -(maxInlineItems - 1)`, so six members at
        // `maxInlineItems = 5` keep four inline and the trigger takes the fifth slot.
        assert_eq!(
            partition(6, 5),
            AvatarGroupPartition {
                overflow: 2,
                inline_start: 2
            }
        );
    }

    #[test]
    fn the_newest_members_stay_inline_and_the_earlier_ones_move_into_the_panel() {
        assert_eq!(
            partition(7, 5),
            AvatarGroupPartition {
                overflow: 3,
                inline_start: 3
            }
        );
        // Only four of the seven are drawn in the row: the fifth slot is the trigger.
        assert_eq!(partition(7, 5).inline_start, 3);
    }

    #[test]
    fn degenerate_inputs_do_not_panic() {
        assert_eq!(partition(0, 5).overflow, 0);
        assert_eq!(
            partition(2, 0),
            AvatarGroupPartition {
                overflow: 0,
                inline_start: 0
            }
        );
        assert_eq!(partition(2, 1).overflow, 1);
        assert_eq!(partition(2, 1).inline_start, 1);
    }
}
