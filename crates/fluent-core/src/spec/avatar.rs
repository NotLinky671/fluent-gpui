//! Fluent 2 `Avatar` geometry, colour ramps and initials.
//!
//! Values come from `@fluentui/react-avatar@9.11.10`
//! (`useAvatarStyles.styles.js`, `useAvatarStyles_unstable.js`, `useAvatar.js` and
//! `getInitials.js`), which is what the design guidance on
//! fluent2.microsoft.design describes:
//!
//! - fourteen diameters from 16px to 128px, with the default at 32px;
//! - a type ramp of six steps keyed off the diameter, `semibold` weight;
//! - `circular` by default, `square` stepping the radius tokens 2/4/6/8;
//! - `neutral`, `brand`, `colorful` and the thirty named palette colours;
//! - an active ring whose width climbs 2/3/4 and whose colour is the palette
//!   `borderActive`, plus an optional shadow for the non-ring appearances;
//! - initials that keep the first letter of the first word and, for two- or
//!   three-word names, the first letter of the last word -- middle names are
//!   skipped exactly like upstream;
//! - a presence badge sized in six steps relative to the avatar.
//!
//! One thing cannot be reproduced in this GPUI snapshot and is recorded in
//! `docs/validation/avatar-2026-11-17.md`: the badge notch is a CSS mask on
//! the image/initials layer, and there is no mask primitive here, so the badge
//! is separated by its own 1px `colorNeutralBackground1` ring instead.

use fluent_theme::FluentTheme;
use fluent_tokens::ColorTokens;
use gpui::BoxShadow;

use crate::gpui_compat::{Hsla, Pixels, px};

/// The diameter ramp of `Avatar` (the upstream `size` prop in pixels).
///
/// The first four variants predate the Fluent 2 audit and keep their names; the
/// numeric ones cover the rest of the upstream scale. `Medium` (32px) is the
/// default, matching Fluent's own default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    Size16,
    Size20,
    Small,
    Size28,
    #[default]
    Medium,
    Size36,
    Size40,
    Large,
    Size56,
    ExtraLarge,
    Size72,
    Size96,
    Size120,
    Size128,
}

impl AvatarSize {
    /// Every size, ascending: the order the upstream scale documents.
    pub const ALL: [Self; 14] = [
        Self::Size16,
        Self::Size20,
        Self::Small,
        Self::Size28,
        Self::Medium,
        Self::Size36,
        Self::Size40,
        Self::Large,
        Self::Size56,
        Self::ExtraLarge,
        Self::Size72,
        Self::Size96,
        Self::Size120,
        Self::Size128,
    ];

    /// The diameter in device-independent pixels.
    pub fn pixels(self) -> Pixels {
        px(match self {
            Self::Size16 => 16.,
            Self::Size20 => 20.,
            Self::Small => 24.,
            Self::Size28 => 28.,
            Self::Medium => 32.,
            Self::Size36 => 36.,
            Self::Size40 => 40.,
            Self::Large => 48.,
            Self::Size56 => 56.,
            Self::ExtraLarge => 64.,
            Self::Size72 => 72.,
            Self::Size96 => 96.,
            Self::Size120 => 120.,
            Self::Size128 => 128.,
        })
    }
}

/// `shape`: a circle, or a rounded square whose radius grows with the size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarShape {
    #[default]
    Circular,
    Square,
}

/// The thirty named Fluent palette colours accepted by `AvatarColor::Palette`.
///
/// The order is upstream's `avatarColors` array, which `color="colorful"`
/// indexes into with a hash of the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarPalette {
    DarkRed,
    Cranberry,
    Red,
    Pumpkin,
    Peach,
    Marigold,
    Gold,
    Brass,
    Brown,
    Forest,
    Seafoam,
    DarkGreen,
    LightTeal,
    Teal,
    Steel,
    Blue,
    RoyalBlue,
    Cornflower,
    Navy,
    Lavender,
    Purple,
    Grape,
    Lilac,
    Pink,
    Magenta,
    Plum,
    Beige,
    Mink,
    Platinum,
    Anchor,
}

impl AvatarPalette {
    /// Upstream's `avatarColors` order, which the hash indexes.
    pub const ALL: [Self; 30] = [
        Self::DarkRed,
        Self::Cranberry,
        Self::Red,
        Self::Pumpkin,
        Self::Peach,
        Self::Marigold,
        Self::Gold,
        Self::Brass,
        Self::Brown,
        Self::Forest,
        Self::Seafoam,
        Self::DarkGreen,
        Self::LightTeal,
        Self::Teal,
        Self::Steel,
        Self::Blue,
        Self::RoyalBlue,
        Self::Cornflower,
        Self::Navy,
        Self::Lavender,
        Self::Purple,
        Self::Grape,
        Self::Lilac,
        Self::Pink,
        Self::Magenta,
        Self::Plum,
        Self::Beige,
        Self::Mink,
        Self::Platinum,
        Self::Anchor,
    ];

    /// `colorPalette<Name>Background2`.
    pub fn background(self, c: &ColorTokens) -> Hsla {
        match self {
            Self::DarkRed => c.palette_dark_red_background_2,
            Self::Cranberry => c.palette_cranberry_background_2,
            Self::Red => c.palette_red_background_2,
            Self::Pumpkin => c.palette_pumpkin_background_2,
            Self::Peach => c.palette_peach_background_2,
            Self::Marigold => c.palette_marigold_background_2,
            Self::Gold => c.palette_gold_background_2,
            Self::Brass => c.palette_brass_background_2,
            Self::Brown => c.palette_brown_background_2,
            Self::Forest => c.palette_forest_background_2,
            Self::Seafoam => c.palette_seafoam_background_2,
            Self::DarkGreen => c.palette_dark_green_background_2,
            Self::LightTeal => c.palette_light_teal_background_2,
            Self::Teal => c.palette_teal_background_2,
            Self::Steel => c.palette_steel_background_2,
            Self::Blue => c.palette_blue_background_2,
            Self::RoyalBlue => c.palette_royal_blue_background_2,
            Self::Cornflower => c.palette_cornflower_background_2,
            Self::Navy => c.palette_navy_background_2,
            Self::Lavender => c.palette_lavender_background_2,
            Self::Purple => c.palette_purple_background_2,
            Self::Grape => c.palette_grape_background_2,
            Self::Lilac => c.palette_lilac_background_2,
            Self::Pink => c.palette_pink_background_2,
            Self::Magenta => c.palette_magenta_background_2,
            Self::Plum => c.palette_plum_background_2,
            Self::Beige => c.palette_beige_background_2,
            Self::Mink => c.palette_mink_background_2,
            Self::Platinum => c.palette_platinum_background_2,
            Self::Anchor => c.palette_anchor_background_2,
        }
    }

    /// `colorPalette<Name>Foreground2`.
    pub fn foreground(self, c: &ColorTokens) -> Hsla {
        match self {
            Self::DarkRed => c.palette_dark_red_foreground_2,
            Self::Cranberry => c.palette_cranberry_foreground_2,
            Self::Red => c.palette_red_foreground_2,
            Self::Pumpkin => c.palette_pumpkin_foreground_2,
            Self::Peach => c.palette_peach_foreground_2,
            Self::Marigold => c.palette_marigold_foreground_2,
            Self::Gold => c.palette_gold_foreground_2,
            Self::Brass => c.palette_brass_foreground_2,
            Self::Brown => c.palette_brown_foreground_2,
            Self::Forest => c.palette_forest_foreground_2,
            Self::Seafoam => c.palette_seafoam_foreground_2,
            Self::DarkGreen => c.palette_dark_green_foreground_2,
            Self::LightTeal => c.palette_light_teal_foreground_2,
            Self::Teal => c.palette_teal_foreground_2,
            Self::Steel => c.palette_steel_foreground_2,
            Self::Blue => c.palette_blue_foreground_2,
            Self::RoyalBlue => c.palette_royal_blue_foreground_2,
            Self::Cornflower => c.palette_cornflower_foreground_2,
            Self::Navy => c.palette_navy_foreground_2,
            Self::Lavender => c.palette_lavender_foreground_2,
            Self::Purple => c.palette_purple_foreground_2,
            Self::Grape => c.palette_grape_foreground_2,
            Self::Lilac => c.palette_lilac_foreground_2,
            Self::Pink => c.palette_pink_foreground_2,
            Self::Magenta => c.palette_magenta_foreground_2,
            Self::Plum => c.palette_plum_foreground_2,
            Self::Beige => c.palette_beige_foreground_2,
            Self::Mink => c.palette_mink_foreground_2,
            Self::Platinum => c.palette_platinum_foreground_2,
            Self::Anchor => c.palette_anchor_foreground_2,
        }
    }

    /// `colorPalette<Name>BorderActive`, used by the active ring.
    pub fn border_active(self, c: &ColorTokens) -> Hsla {
        match self {
            Self::DarkRed => c.palette_dark_red_border_active,
            Self::Cranberry => c.palette_cranberry_border_active,
            Self::Red => c.palette_red_border_active,
            Self::Pumpkin => c.palette_pumpkin_border_active,
            Self::Peach => c.palette_peach_border_active,
            Self::Marigold => c.palette_marigold_border_active,
            Self::Gold => c.palette_gold_border_active,
            Self::Brass => c.palette_brass_border_active,
            Self::Brown => c.palette_brown_border_active,
            Self::Forest => c.palette_forest_border_active,
            Self::Seafoam => c.palette_seafoam_border_active,
            Self::DarkGreen => c.palette_dark_green_border_active,
            Self::LightTeal => c.palette_light_teal_border_active,
            Self::Teal => c.palette_teal_border_active,
            Self::Steel => c.palette_steel_border_active,
            Self::Blue => c.palette_blue_border_active,
            Self::RoyalBlue => c.palette_royal_blue_border_active,
            Self::Cornflower => c.palette_cornflower_border_active,
            Self::Navy => c.palette_navy_border_active,
            Self::Lavender => c.palette_lavender_border_active,
            Self::Purple => c.palette_purple_border_active,
            Self::Grape => c.palette_grape_border_active,
            Self::Lilac => c.palette_lilac_border_active,
            Self::Pink => c.palette_pink_border_active,
            Self::Magenta => c.palette_magenta_border_active,
            Self::Plum => c.palette_plum_border_active,
            Self::Beige => c.palette_beige_border_active,
            Self::Mink => c.palette_mink_border_active,
            Self::Platinum => c.palette_platinum_border_active,
            Self::Anchor => c.palette_anchor_border_active,
        }
    }
}

/// `color`: where the background/foreground pair comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarColor {
    #[default]
    Neutral,
    Brand,
    /// Indexes [`AvatarPalette::ALL`] with [`avatar_palette_for`].
    Colorful,
    Palette(AvatarPalette),
}

/// `active`: whether the ring (or shadow) is drawn, and whether the avatar dims.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarActive {
    #[default]
    Unset,
    Active,
    Inactive,
}

/// `activeAppearance`: the decoration an `Active` avatar gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarActiveAppearance {
    #[default]
    Ring,
    Shadow,
    RingShadow,
}

impl AvatarActiveAppearance {
    fn draws_ring(self) -> bool {
        matches!(self, Self::Ring | Self::RingShadow)
    }

    fn draws_shadow(self) -> bool {
        matches!(self, Self::Shadow | Self::RingShadow)
    }
}

/// `badge`: the presence glyph drawn in the bottom-end corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presence {
    Available,
    Away,
    Busy,
    DoNotDisturb,
    Offline,
    OutOfOffice,
    Unknown,
    Blocked,
}

impl Presence {
    /// The status text, used for the accessible name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Away => "away",
            Self::Busy => "busy",
            Self::DoNotDisturb => "do not disturb",
            Self::Offline => "offline",
            Self::OutOfOffice => "out of office",
            Self::Unknown => "unknown",
            Self::Blocked => "blocked",
        }
    }

    /// Whether the badge is a hollow outline (offline/unknown) instead of a filled dot.
    pub fn is_hollow(self) -> bool {
        matches!(self, Self::Offline | Self::Unknown)
    }

    /// The badge colour from the status palette.
    pub fn color(self, c: &ColorTokens) -> Hsla {
        match self {
            Self::Available => c.palette_light_green_foreground_3,
            Self::Away => c.palette_marigold_background_3,
            Self::Busy | Self::DoNotDisturb | Self::Blocked => c.palette_red_background_3,
            Self::OutOfOffice => c.palette_berry_foreground_3,
            Self::Offline | Self::Unknown => c.neutral_foreground_3,
        }
    }
}

/// The inputs a caller can vary; the theme supplies everything else.
#[derive(Clone, Copy, Debug, Default)]
pub struct AvatarStyle<'a> {
    pub size: AvatarSize,
    pub shape: AvatarShape,
    pub color: AvatarColor,
    pub active: AvatarActive,
    pub active_appearance: AvatarActiveAppearance,
    pub presence: Option<Presence>,
    /// Seeds `color="colorful"`; upstream hashes `idForColor ?? name ?? ""`.
    pub seed: &'a str,
}

/// The active ring, drawn outside the layout box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvatarRingSpec {
    pub width: Pixels,
    pub color: Hsla,
}

impl AvatarRingSpec {
    /// How far the ring reaches outside the avatar, used for the absolute inset.
    pub fn inset(self) -> Pixels {
        self.width
    }
}

/// The presence badge's size and ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AvatarBadgeSpec {
    pub status: Presence,
    /// Outer diameter of the badge.
    pub diameter: Pixels,
    /// Upstream's `badgeGap`: the notch carved out of the avatar behind the badge.
    pub gap: Pixels,
    pub color: Hsla,
    pub hollow: bool,
}

/// The resolved avatar.
#[derive(Clone, Debug)]
pub struct AvatarSpec {
    pub size: Pixels,
    pub font_size: Pixels,
    pub radius: Pixels,
    pub background: Hsla,
    pub foreground: Hsla,
    /// `firstInitialOnly` -- true for the 16px avatar.
    pub first_initial_only: bool,
    /// The fallback `Person` glyph, or the badge glyph, size.
    pub icon_size: Pixels,
    pub ring: Option<AvatarRingSpec>,
    pub shadow: Option<[BoxShadow; 2]>,
    /// `active="inactive"` dims the avatar; upstream also scales it to 87.5%.
    pub inactive: bool,
    pub badge: Option<AvatarBadgeSpec>,
}

/// Resolve the avatar for `theme`.
pub fn avatar(theme: &FluentTheme, style: &AvatarStyle<'_>) -> AvatarSpec {
    let t = theme.tokens();
    let c = &t.color;
    let diameter = style.size.pixels();
    let size_px: f32 = diameter.into();

    let (background, foreground) = match style.color {
        AvatarColor::Neutral => (c.neutral_background_6, c.neutral_foreground_3),
        AvatarColor::Brand => (
            c.brand_background_static,
            c.neutral_foreground_static_inverted,
        ),
        AvatarColor::Colorful => {
            let palette = avatar_palette_for(style.seed);
            (palette.background(c), palette.foreground(c))
        }
        AvatarColor::Palette(palette) => (palette.background(c), palette.foreground(c)),
    };

    let radius = match style.shape {
        AvatarShape::Circular => t.radius.circular,
        AvatarShape::Square => {
            if size_px <= 24. {
                t.radius.small
            } else if size_px <= 48. {
                t.radius.medium
            } else if size_px <= 72. {
                t.radius.large
            } else {
                t.radius.x_large
            }
        }
    };

    let first_initial_only = size_px <= 16.;

    let ring = if style.active == AvatarActive::Active && style.active_appearance.draws_ring() {
        let width = if size_px <= 48. {
            t.stroke_width.thick
        } else if size_px <= 64. {
            t.stroke_width.thicker
        } else {
            t.stroke_width.thickest
        };
        let color = match style.color {
            AvatarColor::Palette(palette) => palette.border_active(c),
            _ => c.brand_stroke_1,
        };
        Some(AvatarRingSpec { width, color })
    } else {
        None
    };

    let shadow = if style.active == AvatarActive::Active && style.active_appearance.draws_shadow() {
        Some(if size_px <= 28. {
            t.shadow.s4.clone()
        } else if size_px <= 48. {
            t.shadow.s8.clone()
        } else if size_px <= 64. {
            t.shadow.s16.clone()
        } else {
            t.shadow.s28.clone()
        })
    } else {
        None
    };

    let badge = style.presence.map(|status| {
        let (diameter, gap) = badge_metrics(size_px, &t.stroke_width);
        AvatarBadgeSpec {
            status,
            diameter,
            gap,
            color: status.color(c),
            hollow: status.is_hollow(),
        }
    });

    AvatarSpec {
        size: diameter,
        font_size: font_size_for(&t.font_size, size_px),
        radius,
        background,
        foreground,
        first_initial_only,
        icon_size: icon_size_for(size_px),
        ring,
        shadow,
        inactive: style.active == AvatarActive::Inactive,
        badge,
    }
}

fn badge_metrics(size_px: f32, stroke: &fluent_tokens::StrokeWidthTokens) -> (Pixels, Pixels) {
    if size_px >= 96. {
        (px(28.), stroke.thick)
    } else if size_px >= 64. {
        (px(20.), stroke.thick)
    } else if size_px >= 56. {
        (px(16.), stroke.thin)
    } else if size_px >= 40. {
        (px(12.), stroke.thin)
    } else if size_px >= 28. {
        (px(10.), stroke.thin)
    } else {
        (px(6.), stroke.thin)
    }
}

pub(crate) fn font_size_for(tokens: &fluent_tokens::FontSizeTokens, size_px: f32) -> Pixels {
    if size_px <= 24. {
        tokens.base_100
    } else if size_px <= 28. {
        tokens.base_200
    } else if size_px <= 40. {
        tokens.base_300
    } else if size_px <= 56. {
        tokens.base_400
    } else if size_px <= 96. {
        tokens.base_500
    } else {
        tokens.base_600
    }
}

fn icon_size_for(size_px: f32) -> Pixels {
    if size_px <= 16. {
        px(12.)
    } else if size_px <= 24. {
        px(16.)
    } else if size_px <= 40. {
        px(20.)
    } else if size_px <= 48. {
        px(24.)
    } else if size_px <= 56. {
        px(28.)
    } else if size_px <= 72. {
        px(32.)
    } else {
        px(48.)
    }
}

/// Upstream's `getHashCode`, down to its 32-bit JavaScript arithmetic.
pub fn avatar_palette_for(seed: &str) -> AvatarPalette {
    let units: Vec<u16> = seed.encode_utf16().collect();
    let mut hash: i32 = 0;
    for len in (0..units.len()).rev() {
        let ch = i32::from(units[len]);
        let shift = (len % 8) as u32;
        let term = ch.wrapping_shl(shift).wrapping_add(ch >> (8 - shift));
        hash ^= term;
    }
    AvatarPalette::ALL[hash.rem_euclid(AvatarPalette::ALL.len() as i32) as usize]
}

/// Upstream's `getInitials`.
///
/// `first_initial_only` keeps just one letter (the 16px avatar), `is_rtl` swaps
/// the two letters so the name reads right-to-left.
pub fn initials(name: &str, is_rtl: bool, first_initial_only: bool) -> String {
    let cleaned = cleanup_display_name(name);
    if cleaned.is_empty() {
        return String::new();
    }

    let first = cleaned.chars().next().unwrap();
    if is_unsupported_text(first) || is_phone_number(&cleaned) {
        return String::new();
    }

    let words: Vec<&str> = cleaned.split(' ').collect();
    let mut out = String::new();
    if let Some(ch) = words.first().and_then(|w| w.chars().next()) {
        out.extend(ch.to_uppercase());
    }
    // Two words give first + last; three give first + third (the middle name is
    // skipped); four or more keep only the first letter.
    if !first_initial_only {
        let index = match words.len() {
            2 => Some(1),
            3 => Some(2),
            _ => None,
        };
        if let Some(ch) = index.and_then(|index| words[index].chars().next()) {
            out.extend(ch.to_uppercase());
        }
    }

    let mut chars: Vec<char> = out.chars().collect();
    if is_rtl && chars.len() > 1 {
        chars.swap(0, 1);
    }
    chars.into_iter().collect()
}

fn cleanup_display_name(name: &str) -> String {
    let stripped = strip_enclosures(name);
    let filtered: String = stripped
        .chars()
        .filter(|ch| !is_unwanted_char(*ch))
        .collect();
    filtered.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Removes `(...)`, `[...]` and `{...}` spans, including the brackets.
///
/// An opening bracket with no closing partner keeps the rest of the name, which
/// is what upstream's regex callback does with its `$` alternative.
fn strip_enclosures(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i], '(' | '[' | '{') {
            match (i + 1..chars.len()).find(|&j| matches!(chars[j], ')' | ']' | '}')) {
                Some(close) => {
                    i = close + 1;
                    continue;
                }
                None => {
                    out.extend(chars[i..].iter());
                    break;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn is_unwanted_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0000..=0x001F
            | 0x0021..=0x002F
            | 0x003A..=0x0040
            | 0x005B..=0x0060
            | 0x007B..=0x00BF
            | 0x0250..=0x036F
            | 0xE000..=0xFFFF
    )
}

fn is_unsupported_text(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0600..=0x06FF
            | 0x0750..=0x077F
            | 0x08A0..=0x08FF
            | 0x1100..=0x11FF
            | 0x3130..=0x318F
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7AF
            | 0xD7B0..=0xD7FF
            | 0x3040..=0x309F
            | 0x30A0..=0x30FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
    )
}

/// `^(?:\d[\d\s]*\d|\d[\d\s]*(?:ext|x)\s*\d+)$`, case-insensitive.
fn is_phone_number(name: &str) -> bool {
    // Case folding can change byte lengths ("İ" lowercases to two scalar
    // values), so the search and the slicing must both happen on the folded
    // string. Slicing the original with a folded offset panics.
    let lower = name.to_lowercase();
    let (head, tail) = if let Some(pos) = lower.find("ext") {
        (&lower[..pos], Some(&lower[pos + 3..]))
    } else if let Some(pos) = lower.find('x') {
        (&lower[..pos], Some(&lower[pos + 1..]))
    } else {
        (lower.as_str(), None)
    };

    let head = head.trim_end();
    if !head.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return false;
    }
    if !head
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_whitespace())
    {
        return false;
    }

    match tail {
        None => {
            head.chars().last().is_some_and(|c| c.is_ascii_digit())
                && head.chars().filter(|c| c.is_ascii_digit()).count() >= 2
        }
        Some(tail) => {
            let tail = tail.trim_start();
            !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fluent_theme::FluentTheme;

    #[test]
    fn every_size_has_its_fluent_diameter() {
        let expected = [
            (AvatarSize::Size16, 16.),
            (AvatarSize::Size20, 20.),
            (AvatarSize::Small, 24.),
            (AvatarSize::Size28, 28.),
            (AvatarSize::Medium, 32.),
            (AvatarSize::Size36, 36.),
            (AvatarSize::Size40, 40.),
            (AvatarSize::Large, 48.),
            (AvatarSize::Size56, 56.),
            (AvatarSize::ExtraLarge, 64.),
            (AvatarSize::Size72, 72.),
            (AvatarSize::Size96, 96.),
            (AvatarSize::Size120, 120.),
            (AvatarSize::Size128, 128.),
        ];
        for (size, diameter) in expected {
            assert_eq!(size.pixels(), px(diameter), "{size:?}");
        }
        assert_eq!(AvatarSize::default(), AvatarSize::Medium);
    }

    #[test]
    fn type_ramp_steps_at_the_fluent_breakpoints() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let font = |size| {
            avatar(
                &theme,
                &AvatarStyle {
                    size,
                    ..Default::default()
                },
            )
            .font_size
        };
        assert_eq!(font(AvatarSize::Size16), t.font_size.base_100);
        assert_eq!(font(AvatarSize::Small), t.font_size.base_100);
        assert_eq!(font(AvatarSize::Size28), t.font_size.base_200);
        assert_eq!(font(AvatarSize::Medium), t.font_size.base_300);
        assert_eq!(font(AvatarSize::Size40), t.font_size.base_300);
        assert_eq!(font(AvatarSize::Large), t.font_size.base_400);
        assert_eq!(font(AvatarSize::Size56), t.font_size.base_400);
        assert_eq!(font(AvatarSize::ExtraLarge), t.font_size.base_500);
        assert_eq!(font(AvatarSize::Size96), t.font_size.base_500);
        assert_eq!(font(AvatarSize::Size128), t.font_size.base_600);
    }

    #[test]
    fn square_avatars_step_the_radius_tokens() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let radius = |size| {
            avatar(
                &theme,
                &AvatarStyle {
                    size,
                    shape: AvatarShape::Square,
                    ..Default::default()
                },
            )
            .radius
        };
        assert_eq!(radius(AvatarSize::Small), t.radius.small);
        assert_eq!(radius(AvatarSize::Medium), t.radius.medium);
        assert_eq!(radius(AvatarSize::Large), t.radius.medium);
        assert_eq!(radius(AvatarSize::Size72), t.radius.large);
        assert_eq!(radius(AvatarSize::Size96), t.radius.x_large);
        assert_eq!(
            avatar(&theme, &AvatarStyle::default()).radius,
            t.radius.circular
        );
    }

    #[test]
    fn ring_only_follows_active_and_its_width_grows() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let neutral = avatar(
            &theme,
            &AvatarStyle {
                active: AvatarActive::Active,
                ..Default::default()
            },
        );
        assert_eq!(
            neutral.ring,
            Some(AvatarRingSpec {
                width: t.stroke_width.thick,
                color: t.color.brand_stroke_1,
            })
        );
        let large = avatar(
            &theme,
            &AvatarStyle {
                size: AvatarSize::ExtraLarge,
                active: AvatarActive::Active,
                ..Default::default()
            },
        );
        assert_eq!(large.ring.unwrap().width, t.stroke_width.thicker);
        let huge = avatar(
            &theme,
            &AvatarStyle {
                size: AvatarSize::Size128,
                active: AvatarActive::Active,
                ..Default::default()
            },
        );
        assert_eq!(huge.ring.unwrap().width, t.stroke_width.thickest);

        let inactive = avatar(
            &theme,
            &AvatarStyle {
                active: AvatarActive::Inactive,
                active_appearance: AvatarActiveAppearance::RingShadow,
                ..Default::default()
            },
        );
        assert!(inactive.inactive);
        assert!(inactive.ring.is_none());
        assert!(inactive.shadow.is_none());
    }

    #[test]
    fn palette_ring_uses_border_active() {
        let theme = FluentTheme::web_light();
        let ring = avatar(
            &theme,
            &AvatarStyle {
                color: AvatarColor::Palette(AvatarPalette::Cranberry),
                active: AvatarActive::Active,
                ..Default::default()
            },
        )
        .ring
        .unwrap();
        assert_eq!(
            ring.color,
            theme.tokens().color.palette_cranberry_border_active
        );
    }

    #[test]
    fn shadow_ramps_with_the_diameter() {
        let theme = FluentTheme::web_light();
        let t = theme.tokens();
        let shadow = |size| {
            avatar(
                &theme,
                &AvatarStyle {
                    size,
                    active: AvatarActive::Active,
                    active_appearance: AvatarActiveAppearance::Shadow,
                    ..Default::default()
                },
            )
            .shadow
        };
        assert_eq!(shadow(AvatarSize::Size28), Some(t.shadow.s4.clone()));
        assert_eq!(shadow(AvatarSize::Large), Some(t.shadow.s8.clone()));
        assert_eq!(shadow(AvatarSize::ExtraLarge), Some(t.shadow.s16.clone()));
        assert_eq!(shadow(AvatarSize::Size128), Some(t.shadow.s28.clone()));
    }

    #[test]
    fn badge_metrics_follow_the_avatar_size() {
        let theme = FluentTheme::web_light();
        let badge = |size| {
            let spec = avatar(
                &theme,
                &AvatarStyle {
                    size,
                    presence: Some(Presence::Available),
                    ..Default::default()
                },
            );
            spec.badge.unwrap()
        };
        assert_eq!(badge(AvatarSize::Size16).diameter, px(6.));
        assert_eq!(badge(AvatarSize::Size28).diameter, px(10.));
        assert_eq!(badge(AvatarSize::Size40).diameter, px(12.));
        assert_eq!(badge(AvatarSize::Size56).diameter, px(16.));
        assert_eq!(badge(AvatarSize::ExtraLarge).diameter, px(20.));
        assert_eq!(badge(AvatarSize::Size128).diameter, px(28.));
        assert!(!badge(AvatarSize::Size128).hollow);
    }

    #[test]
    fn badge_colours_come_from_the_status_palette() {
        let theme = FluentTheme::web_light();
        let c = &theme.tokens().color;
        let color = |presence| {
            avatar(
                &theme,
                &AvatarStyle {
                    presence: Some(presence),
                    ..Default::default()
                },
            )
            .badge
            .unwrap()
            .color
        };
        assert_eq!(
            color(Presence::Available),
            c.palette_light_green_foreground_3
        );
        assert_eq!(color(Presence::Away), c.palette_marigold_background_3);
        assert_eq!(color(Presence::Busy), c.palette_red_background_3);
        assert_eq!(color(Presence::OutOfOffice), c.palette_berry_foreground_3);
        assert_eq!(color(Presence::Offline), c.neutral_foreground_3);
        assert!(Presence::Unknown.is_hollow());
        assert!(!Presence::Away.is_hollow());
    }

    #[test]
    fn colorful_is_hash_stable_and_in_range() {
        let theme = FluentTheme::web_light();
        for name in ["Ada Lovelace", "Grace Hopper", "Jean Bartik", "", "张伟"] {
            let first = avatar(
                &theme,
                &AvatarStyle {
                    color: AvatarColor::Colorful,
                    seed: name,
                    ..Default::default()
                },
            );
            let second = avatar(
                &theme,
                &AvatarStyle {
                    color: AvatarColor::Colorful,
                    seed: name,
                    ..Default::default()
                },
            );
            assert_eq!(first.background, second.background);
        }
        assert_eq!(avatar_palette_for(""), AvatarPalette::ALL[0]);
    }

    #[test]
    fn a_unicode_capital_does_not_panic_in_the_phone_check() {
        // "İ" lowercases to two scalars, so a folded offset no longer indexes
        // the original string. Slicing the original with it panics.
        assert_eq!(initials("İpek X", false, false), "İX");
        assert_eq!(initials("İpek Yılmaz", false, false), "İY");
        assert_eq!(initials("İPEK", true, false), "İ");
    }

    #[test]
    fn non_ascii_names_keep_their_own_letters() {
        assert_eq!(initials("Élodie Durand", false, false), "ÉD");
        assert_eq!(initials("Анна Петрова", false, false), "АП");
        assert_eq!(initials("Ana María López", false, false), "AL");
        // Scripts the avatar cannot render fall back to no initials at all.
        assert_eq!(initials("王小明", false, false), "");
    }

    #[test]
    fn phone_numbers_are_recognised_after_case_folding() {
        for number in [
            "555 0100",
            "555 0100 ext 99",
            "555 0100 x99",
            "555 x 12",
            "555 0100 EXT 9",
        ] {
            assert_eq!(initials(number, false, false), "", "{number}");
        }

        // An "x" that starts a word is a name, not an extension.
        assert_eq!(initials("Ximena", false, false), "X");
        assert_eq!(initials("Ana Ximenes", false, false), "AX");
    }
    #[test]
    fn initials_match_the_fluent_algorithm() {
        assert_eq!(initials("Ada Lovelace", false, false), "AL");
        assert_eq!(initials("Ada King Lovelace", false, false), "AL");
        // Four or more words keep only the leading initial.
        assert_eq!(initials("Ada King Byron Lovelace", false, false), "A");
        assert_eq!(initials("Ada Lovelace", false, true), "A");
        assert_eq!(initials("Ada Lovelace", true, false), "LA");
        assert_eq!(initials("  ada   lovelace  ", false, false), "AL");
        assert_eq!(initials("Ada (Byron) Lovelace", false, false), "AL");
        assert_eq!(initials("(555) 123-4567", false, false), "");
        assert_eq!(initials("12345", false, false), "");
        assert_eq!(initials("", false, false), "");
        assert_eq!(initials("   ", false, false), "");
        assert_eq!(initials("张伟", false, false), "");
        assert_eq!(initials("あだ", false, false), "");
        assert_eq!(initials("ada", false, false), "A");
        assert_eq!(initials("12345 ext 67", false, false), "");
    }
}
