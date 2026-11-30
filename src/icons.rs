//! Exact-size Fluent System Icons from the pinned upstream SVG pack.

use std::{
    io::{self, Read},
    sync::OnceLock,
};

use flate2::read::ZlibDecoder;

const INDEX: &str = include_str!("../assets/fluent-icons.tsv");
const PACK: &[u8] = include_bytes!("../assets/fluent-icons.zlib");

// Standalone SVGs keep title-bar startup independent of the full catalog.
pub(crate) const CHROME_APPS_SVG: &str = include_str!("../assets/apps-16-regular.svg");
pub(crate) const CHROME_BACK_SVG: &str = include_str!("../assets/arrow-left-16-regular.svg");
pub(crate) const CHROME_NAVIGATION_SVG: &str = include_str!("../assets/navigation-16-regular.svg");

/// The authored Fluent System Icons visual variants.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum IconStyle {
    Color,
    Filled,
    Light,
    Regular,
}

impl IconStyle {
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Filled => "Filled",
            Self::Light => "Light",
            Self::Regular => "Regular",
        }
    }
}

/// Direction of an SVG shipped explicitly for just one reading direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum IconDirection {
    Ltr,
    Rtl,
}

/// One authored icon variant, with no implicit size or style fallback.
#[derive(Clone, Copy, Debug)]
pub struct IconVariant {
    pub name: &'static str,
    pub size: u16,
    pub style: IconStyle,
    pub direction: Option<IconDirection>,
    offset: usize,
    len: usize,
}

impl IconVariant {
    /// Decompress just this SVG. Most monochrome icons use `currentColor`.
    pub fn svg_markup(self) -> io::Result<String> {
        let mut markup = String::new();
        ZlibDecoder::new(&PACK[self.offset..][..self.len]).read_to_string(&mut markup)?;
        Ok(markup)
    }

    fn key(self) -> (&'static str, u16, IconStyle, Option<IconDirection>) {
        (self.name, self.size, self.style, self.direction)
    }
}

/// Every upstream SVG variant, sorted by name, authored size, style and direction.
pub fn icon_catalog() -> &'static [IconVariant] {
    static CATALOG: OnceLock<Vec<IconVariant>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        INDEX
            .lines()
            .map(|line| {
                let mut entry = line.split('\t');
                let [name, size, style, direction, offset, len] =
                    std::array::from_fn(|_| entry.next().expect("generated icon index column"));
                IconVariant {
                    name,
                    size: size.parse().expect("generated icon size"),
                    style: match style {
                        "regular" => IconStyle::Regular,
                        "filled" => IconStyle::Filled,
                        "color" => IconStyle::Color,
                        "light" => IconStyle::Light,
                        _ => unreachable!("generated icon style"),
                    },
                    direction: match direction {
                        "" => None,
                        "ltr" => Some(IconDirection::Ltr),
                        "rtl" => Some(IconDirection::Rtl),
                        _ => unreachable!("generated icon direction"),
                    },
                    offset: offset.parse().expect("generated icon offset"),
                    len: len.parse().expect("generated icon length"),
                }
            })
            .collect()
    })
}

/// Look up an exact authored variant without decompressing it.
pub fn icon_variant(
    name: &str,
    size: u16,
    style: IconStyle,
    direction: Option<IconDirection>,
) -> Option<IconVariant> {
    let catalog = icon_catalog();
    let index = catalog
        .binary_search_by(|icon| icon.key().cmp(&(name, size, style, direction)))
        .ok()?;
    Some(catalog[index])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pinned_variants_are_sorted_and_decode() {
        let catalog = icon_catalog();
        assert_eq!(catalog.len(), 20_957);
        assert!(catalog.windows(2).all(|pair| pair[0].key() < pair[1].key()));
        let mut offset = 0;
        for icon in catalog {
            assert_eq!(icon.offset, offset);
            offset += icon.len;
            let markup = icon.svg_markup().expect(icon.name);
            assert!(markup.starts_with("<svg") && markup.ends_with("</svg>"));
        }
        assert_eq!(offset, PACK.len());
    }

    #[test]
    fn title_bar_assets_match_the_authored_16_dip_regular_variants() {
        for (name, markup) in [
            ("apps", CHROME_APPS_SVG),
            ("arrow_left", CHROME_BACK_SVG),
            ("navigation", CHROME_NAVIGATION_SVG),
        ] {
            let variant = icon_variant(name, 16, IconStyle::Regular, None).unwrap();
            assert_eq!(variant.svg_markup().unwrap(), markup.trim());
            assert!(markup.contains("currentColor"));
        }
    }

    #[test]
    fn lookup_preserves_artwork_sizes_styles_and_direction() {
        assert!(icon_variant("apps", 17, IconStyle::Regular, None).is_none());
        assert!(
            icon_variant("add_circle", 24, IconStyle::Color, None)
                .unwrap()
                .svg_markup()
                .unwrap()
                .contains("linearGradient")
        );
        assert!(icon_variant("arrow_down", 32, IconStyle::Light, None).is_some());
        assert!(
            icon_variant(
                "clipboard_task_list",
                20,
                IconStyle::Regular,
                Some(IconDirection::Rtl)
            )
            .is_some()
        );
    }
}
