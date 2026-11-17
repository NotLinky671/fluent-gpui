//! Fluent System Icons (MIT), embedded as raw SVG bytes.
//!
//! This crate is pure data: it has no GPUI dependency, so it can be used from
//! any layer. The rendering element lives in `fluent-components::icon` and
//! feeds [`FluentIcon::svg`] into `svg().data(..)`, which needs no
//! `AssetSource` registration and therefore cannot clash with the host
//! application's own assets (ADR-0005).
//!
//! Only icons the components actually use have their SVG bytes embedded; add more
//! by editing `scripts/snapshot-icons.mjs` and re-running `cargo xtask gen-icons`.
//! Every icon the family publishes is listed in [`CATALOG`] whether or not its
//! bytes are embedded, so callers can ask about a name before using it.

#[rustfmt::skip]
mod generated;

pub use generated::FluentIcon;

mod all;

mod catalog;

pub use all::{ALL, ALL_SIZE, AllEntry};
pub use catalog::{CATALOG, CatalogEntry, SIZES};

/// The embedded 20px SVG bytes of one icon, by snake_case name and style.
///
/// Returns `None` when the icon has no 20px rendition upstream or when that
/// style is missing. This is the bulk counterpart of [`FluentIcon::svg`]: every
/// 20px icon is here, while [`FluentIcon`] only names the ones the components
/// reference by type.
pub fn svg(snake: &str, style: IconStyle) -> Option<&'static [u8]> {
    ALL.binary_search_by(|entry| entry.snake.cmp(snake))
        .ok()
        .map(|index| &ALL[index])
        .and_then(|entry| entry.svg(style))
}

/// Looks up one icon by its snake_case name.
///
/// The catalog covers every icon Fluent System Icons publishes, including the
/// ones whose SVG bytes are not embedded. It answers whether a name exists,
/// which sizes it comes in, and whether there is a colour rendition.
pub fn find(snake: &str) -> Option<&'static CatalogEntry> {
    CATALOG
        .binary_search_by(|entry| entry.snake.cmp(snake))
        .ok()
        .map(|index| &CATALOG[index])
}

/// Fluent icon style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconStyle {
    #[default]
    Regular,
    Filled,
}

impl FluentIcon {
    /// Raw SVG bytes for one style.
    pub fn bytes(self, style: IconStyle) -> &'static [u8] {
        self.svg(style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_both_styles() {
        assert!(!FluentIcon::ALL.is_empty());
        for icon in FluentIcon::ALL {
            for style in [IconStyle::Regular, IconStyle::Filled] {
                let svg = icon.svg(style);
                assert!(
                    svg.starts_with(b"<svg"),
                    "{} {:?} is not an svg",
                    icon.name(),
                    style
                );
                assert!(svg.len() > 100, "{} {:?} looks empty", icon.name(), style);
            }
        }
    }

    #[test]
    fn the_bulk_entries_are_sorted_for_binary_search() {
        for pair in ALL.windows(2) {
            assert!(
                pair[0].snake < pair[1].snake,
                "{} must sort before {}",
                pair[0].snake,
                pair[1].snake
            );
        }
    }

    #[test]
    fn every_embedded_icon_really_holds_an_svg() {
        assert!(ALL.len() > 2000, "the bulk snapshot looks truncated");
        for entry in ALL {
            let svg = entry
                .svg(IconStyle::Regular)
                .or_else(|| entry.svg(IconStyle::Filled))
                .unwrap_or_else(|| panic!("{} has no bytes at all", entry.snake));
            assert!(
                svg.starts_with(b"<svg") && svg.ends_with(b"</svg>"),
                "{} is not a whole svg",
                entry.snake
            );
        }
    }

    #[test]
    fn every_catalog_icon_with_a_twenty_is_embedded() {
        for entry in CATALOG {
            let listed = entry.has_size(IconStyle::Regular, ALL_SIZE)
                || entry.has_size(IconStyle::Filled, ALL_SIZE);
            let embedded = svg(entry.snake, IconStyle::Regular).is_some()
                || svg(entry.snake, IconStyle::Filled).is_some();
            assert_eq!(
                listed, embedded,
                "{} disagrees between the catalog and the bytes",
                entry.snake
            );
        }
    }

    #[test]
    fn the_builtin_icons_are_the_same_bytes() {
        let embedded = svg("home", IconStyle::Filled).expect("home has a filled 20px svg");
        assert_eq!(embedded, FluentIcon::Home.svg(IconStyle::Filled));
    }

    #[test]
    fn the_two_styles_are_different_drawings() {
        let regular = svg("home", IconStyle::Regular).expect("home has a regular svg");
        let filled = svg("home", IconStyle::Filled).expect("home has a filled svg");
        assert_ne!(regular, filled);
    }

    #[test]
    fn an_icon_without_a_twenty_has_no_bytes() {
        let missing = CATALOG.iter().find(|entry| {
            !entry.has_size(IconStyle::Regular, ALL_SIZE)
                && !entry.has_size(IconStyle::Filled, ALL_SIZE)
        });
        let missing = missing.expect("some icon is only published at other sizes");
        assert!(svg(missing.snake, IconStyle::Regular).is_none());
        assert!(svg(missing.snake, IconStyle::Filled).is_none());
    }

    #[test]
    fn the_catalog_is_sorted_for_binary_search() {
        for pair in CATALOG.windows(2) {
            assert!(
                pair[0].snake < pair[1].snake,
                "{} must sort before {}",
                pair[0].snake,
                pair[1].snake
            );
        }
    }

    #[test]
    fn every_embedded_icon_is_in_the_catalog_at_twenty() {
        assert!(CATALOG.len() > 2000, "the catalog looks truncated");
        for icon in FluentIcon::ALL {
            let entry = find(icon.name())
                .unwrap_or_else(|| panic!("{} is missing from the catalog", icon.name()));
            for style in [IconStyle::Regular, IconStyle::Filled] {
                assert!(
                    entry.has_size(style, 20),
                    "{} {style:?} has no 20px rendition in the catalog",
                    icon.name()
                );
            }
        }
    }

    #[test]
    fn sizes_come_out_in_ascending_order() {
        let entry = find("access_time").expect("access_time is a Fluent icon");
        let sizes: Vec<u16> = entry.sizes(IconStyle::Regular).collect();
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(entry.has_size(IconStyle::Regular, 20));
        assert!(!entry.has_size(IconStyle::Regular, 48));
    }

    #[test]
    fn the_best_size_rounds_up_and_falls_back_to_the_largest() {
        let entry = find("access_time").expect("access_time is a Fluent icon");
        assert_eq!(entry.best_size(IconStyle::Regular, 13), Some(20));
        assert_eq!(entry.best_size(IconStyle::Regular, 96), Some(24));
    }

    #[test]
    fn lookups_are_case_sensitive() {
        assert!(find("access_time").is_some());
        assert!(find("Access_Time").is_none());
    }

    #[test]
    fn names_are_stable_snake_case() {
        assert_eq!(FluentIcon::ChevronDown.name(), "chevron_down");
        assert_eq!(FluentIcon::MoreHorizontal.name(), "more_horizontal");
        assert_eq!(FluentIcon::CheckmarkCircle.name(), "checkmark_circle");
    }
}
