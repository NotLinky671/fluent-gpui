//! Checkbox artwork from Fluent System Icons. Refresh with
//! `node scripts/snapshot-icons.mjs --checkmark-marks`.

use fluent_core::spec::ControlSize;

/// Fluent uses the 12px filled drawing in the 16px box and the 16px drawing in
/// the 20px box. `Small` shares the checkbox geometry of `Medium`.
pub(super) fn checkmark_filled(size: ControlSize) -> &'static [u8] {
    match size {
        ControlSize::Small | ControlSize::Medium => {
            include_bytes!("checkmark/ic_fluent_checkmark_12_filled.svg")
        }
        ControlSize::Large => include_bytes!("checkmark/ic_fluent_checkmark_16_filled.svg"),
    }
}
