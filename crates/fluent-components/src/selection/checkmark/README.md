# Checkbox checkmark artwork

These two files are the upstream Fluent System Icons drawings, copied verbatim
by `node scripts/snapshot-icons.mjs --checkmark-marks` and compiled into the
checkbox with `include_bytes!`. They are not part of the shared 20px icon
tables: Fluent swaps the artwork with the box size, so the 16px box needs the
12px drawing and the 20px box the 16px one.

| File | Used by | Upstream path |
| --- | --- | --- |
| `ic_fluent_checkmark_12_filled.svg` | the 16px box (`ControlSize::Medium`) | `assets/Checkmark/SVG/ic_fluent_checkmark_12_filled.svg` |
| `ic_fluent_checkmark_16_filled.svg` | the 20px box (`ControlSize::Large`) | `assets/Checkmark/SVG/ic_fluent_checkmark_16_filled.svg` |

Source: [`microsoft/fluentui-system-icons`](https://github.com/microsoft/fluentui-system-icons)
(`main`), MIT licensed — see [LICENSE](./LICENSE). Do not edit these files by
hand; rerun the snapshot script instead.
