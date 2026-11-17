//! Default identities follow the current element's structural position.
//!
//! GPUI restores that position for layout and prepaint, including cache misses
//! rendered late in prepaint. Text, component render counts and bounds never
//! participate, and no FluentRoot reset is needed. Callers supply explicit ids
//! for items whose identity must follow data across insertion or reordering.

#[cfg(test)]
mod tests;

use fluent_core::gpui_compat::{ElementId, Window};

pub(crate) fn at(kind: &'static str, window: &Window) -> ElementId {
    window.automatic_element_id(kind)
}
