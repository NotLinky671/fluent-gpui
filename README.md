# fluent-ui

A Rust UI component library built to the **Microsoft Fluent 2** visual specification and rendered with **GPUI**. The goal is consistent component appearance, interaction behaviour and developer experience across Windows, macOS and Linux.

**English** | [简体中文](README.zh-CN.md)

> Status: **M1 component foundation is in place; M2 motion and overlay work is in progress**. The API is not stable; current capabilities and unfinished work are listed below.

## Components

This table describes implementation scope, not verification of every platform, interaction or visual state. See the [engineering checklist](docs/code-standards.md) for the separate verification layers.

| Component | Implementation scope | Notes |
|---|---|---|
| `Button` | Foundation | Primary / Secondary / Outline / Subtle / Transparent; size, shape and icon configuration; `Compound` (two lines), `Toggle` (`checked`), `SplitButton` with a flush, end-aligned menu and height-matched halves, and `MenuTrigger` as the menu button. The subtle type's icon turns brand-coloured under the pointer, as the upstream stylesheet specifies. See [button.md](docs/subsystems/button.md) |
| `TextInput` | Foundation | Single line, with leading/trailing content, invalid and disabled states; pressing elsewhere clears focus, and Tab moves between fields |
| `Combobox` | Foundation | Editable filtering with single or multiple selections, optional freeform entry, and controlled selection and popup state. See the [Combobox guide](docs/subsystems/combobox.md) |
| `Textarea` | Foundation | Multi-line, three appearances; pressing elsewhere clears focus; Tab indents by default and `Textarea::tab_behavior(TextareaTabBehavior::Navigate)` makes Tab/Shift+Tab leave the field |
| `Field` / `Label` | Foundation | Vertical and horizontal layout, hint text, Error/Warning/Success validation messages |
| `Checkbox` / `Radio` / `Switch` | Foundation | Controlled/uncontrolled modes; the checkbox publishes a typed `CheckboxState` with an explicit `Mixed` state, takes its accessible name from the visible label, and paints a 2px focus ring outside the layout on keyboard focus; `CheckboxGroup` gives independent options one group name without owning them; mouse hover/pressed wiring and colour transitions; Radio dots and Switch thumbs are centred during paint at fractional display scales; Radio / Switch keyboard and pointer-cancellation verification remains pending |
| `Link` / `Divider` | Foundation | Three link palettes, four divider appearances |
| `Badge` / `Avatar` | Foundation | Badge: filled / ghost / outline / tint appearances across eight colors, six sizes, three shapes, optional leading or trailing icon; `CounterBadge` clamps to `{n}+`, hides zero and supports dot. Avatar: fourteen sizes from 16 to 128px, circular or square, neutral / brand / colorful colours, initials with Fluent's first/last-word rules (the 16px size keeps one letter), bitmap images, and all eight presence badges; `AvatarActive::Active` / `Inactive` draw Fluent's ring or shadow. `AvatarGroup` lays them out spread or stacked and collapses the overflow into a `+N` trigger with a member-list panel (`pie` is not implemented: this GPUI snapshot has no path clipping) |
| `ProgressBar` | Partial | Determinate progress and an indeterminate sweep whose phase is read from the clock every frame (the `with_animation` wrapper never advanced, so the sweep used to stand still); reduced motion parks the segment, and a static baseline records that frame; the sweep period is still an approximation |
| `Tooltip` | Foundation | `Button::tooltip` uses a root-hosted anchored overlay with a configured 4px gap; hover and flip placement still need manual verification |
| `Popover` | Experimental | Anchored panel, controlled/uncontrolled open state, same-frame scroll positioning, outside-click dismissal, Escape, focus handover and a Tab focus trap when `track_focus` is supplied; the trap cycles between panel items and never reaches the page behind |
| `ContextMenu` | Experimental | Right-click opens the menu at the pointer; the panel flips or clamps at the window edge, closes on Escape or an outside press, and gives the keyboard back; rows are the same `Menu` items |
| `Menu` / `MenuItem` | Partial | Panel, leading icons, check and radio rows, separators, headers, `MenuDropdown` trigger integration through `Popover`, `MenuTrigger` with its own open state, `MenuGroup`, two-line rows, a viewport height cap with per-level row scrolling, arrow/Home/End navigation with disabled rows skipped, typeahead, closing on Tab, and submenus at any depth (right-open/left-flip, per-level Esc/Left, hover delay, first-frame placement, presses inside a submenu that do not dismiss the root) |
| `Spinner` | Foundation | Four sizes following Fluent's ramp (16/20/24/28), accessible label via `Spinner::label`; the arc turns from the clock at Fluent's measured 1.5s with its 30°–255° stretch, track `brandStroke2Contrast` over `brandStroke1`, and a static 240° arc under reduced motion |
| `Dialog` / `AlertDialog` | Foundation | Self-rendered deferred host with Fluent's scrim and card (background overlay, x-large radius, shadow64) on a fixed 24px padding / 8px row gap; header, scrollable content row and footer stay separate so the title and actions hold their place, and a footer-less card keeps Fluent's extra 24px bottom room. Three variants: modal (`Dialog`), non-modal (`non_modal()`, no scrim, no Tab trap, the page stays clickable and an outside press leaves it open) and alert (`AlertDialog` requires an explicit footer choice — no Escape or scrim dismissal). Controlled/uncontrolled open, focus enters on open and returns on close, `initial_focus` names the first stop, and the header close button (`close_button`, default on for non-modal, off for modal, never for alert) requests the same Cancel as Escape. The surface scales and fades on open and close in 250 ms, with a separate scrim fade and reduced-motion support. |
| `Sheet` / drawer | Foundation | Four edges (default right) with a slide transition that honours reduced motion; reuses the dialog's `colorBackgroundOverlay` scrim and focus trap, moves focus in on open and returns it after the exit finishes; controlled/uncontrolled open, Escape and a scrim press both request a close; fixed size with clipped content, no scrolling or drag-to-dismiss |
| `Tabs` / `TabList` / `Tab` | Foundation | Horizontal or vertical strip; selected/hover/disabled states, sliding indicator driven by the previous frame's painted tab bounds, arrow keys plus Home/End with disabled tabs skipped, `role=tablist`/`tab`; focus adds no outline |
| `Accordion` / `AccordionItem` | Foundation | One panel at a time, or several with `multiple`; `collapsible` opens the "close the last panel" case; 44px headers (32px `Small`, larger type for `Large`/`ExtraLarge`), 10/12px padding, 12px panel margins, the chevron turning 90 degrees over `ease-out` on the SVG transform; the panel expands over `motionTokens.durationNormal` (200 ms) on `curveEasyEaseMax`, measuring its own content and staying mounted until it has closed; each enabled header is its own Tab stop with arrow/Home/End movement and a keyboard-only 2px inset focus ring; see [Accordion](docs/subsystems/accordion.md) |
| `Breadcrumb` / `BreadcrumbItem` | Foundation | A trail of crumbs that ends on the current page: 24/32/40px rows on `Small`/`Medium`/`Large`, 6px side padding (8px at `Large`), 4px icon gap, brand-coloured icons on hover/press with neutral labels, optional regular-to-filled icons via `icon_named_bundled`, 12/16/20px dividers that are hidden from the a11y tree; each clickable crumb is its own Tab stop with a keyboard-only 2px inset focus ring, while the `current` crumb is semibold, unfocusable and inert; the trail publishes `Navigation` -> `List` -> one `ListItem` per crumb -> `Link`; see [Breadcrumb](docs/subsystems/breadcrumb.md) |
| `Card` | Foundation | A single-object container with optional preview, header, body, footer and floating action; filled / filled-alternative / outline / subtle appearances at 8/12/16px padding and 2/4/6px radius, `shadow4` to `shadow8` on hover, a 1px ring painted over the content and a 2px `colorStrokeFocus2` ring on keyboard focus only; `interactive` cards are one Tab stop and `selectable` ones publish `CheckBox` + `aria_toggled` while the caller owns `selected`; previews bleed past the padding and are clipped by the card; see [Card](docs/subsystems/card.md) |
| `Carousel` | Foundation | A single Tab stop for the navigation row, with steps (8px pills, 16px selected, 24px footprint) or thumbnails (40px, 48px selected). Multiple slides wrap by default. A single slide disables both chevrons. Supports `peek`, optional autoplay with a pause control, and controlled `index` with `on_index_change` requests. See [Carousel](docs/subsystems/carousel.md) |
| `TitleBar` | Foundation | Native Windows caption hit areas, maximize/restore glyphs and hover/pressed states; macOS traffic lights and client-decoration-aware Linux controls; window options and localized accessible names; a 16px leading slot for a Fluent glyph, bitmap logo or an empty reservation, with the OS window icon honoured on X11 only; see [window chrome](docs/subsystems/titlebar.md) |

## Quick start

```toml
[dependencies]
fluent-ui = "0.1"
```

```rust
use fluent_ui::{Button, FluentRoot, FluentTheme};
use fluent_ui::gpui::{App, AppContext, Context, IntoElement, Render, Window};
use fluent_ui::prelude::*;

struct HelloView;

impl Render for HelloView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        FluentRoot::new().child(Button::new("save").child("Save"))
    }
}

fn main() {
    fluent_ui::application().run(|cx: &mut App| {
        fluent_ui::init(cx);
        FluentTheme::web_light().install(cx);
        cx.open_window(Default::default(), |_, cx| cx.new(|_| HelloView))
            .expect("failed to open window");
    });
}
```

`FluentRoot` applies the theme's background, foreground and font, and hosts the tooltip overlay, so the outermost element of an application should be wrapped in it.

## Controlled and uncontrolled

The selection controls (`Checkbox`, `Radio`, `Switch`) support both modes, mirroring `checked` / `defaultChecked` in Fluent React:

```rust
// Controlled: the caller owns the state.
Switch::new("wifi")
    .checked(self.wifi_on)
    .on_change(cx.listener(|this, value, _, cx| {
        this.wifi_on = *value;
        cx.notify();
    }))

// Uncontrolled: the component keeps its own state.
Switch::new("wifi").default_checked(true)
```

`Checkbox` also takes a typed `CheckboxState` when a third state is needed:

```rust
// Controlled: the caller owns all three states.
Checkbox::new("select-all")
    .state(self.all_state) // CheckboxState::{Unchecked, Checked, Mixed}
    .label("Email and text notifications")
    .on_state_change(cx.listener(|this, next, _, cx| {
        // A select-all parent writes its children back here.
        this.email = *next == CheckboxState::Checked;
        this.sms = this.email;
        cx.notify();
    }))

// Uncontrolled, with an initial mixed state.
Checkbox::new("partial").default_state(CheckboxState::Mixed)
```

The existing `checked`, `default_checked` and `on_change` methods still support two-state use. Both callbacks report the requested state after a click or Space. Activating a mixed checkbox requests `Checked` via `on_state_change` and `true` via `on_change`. Set `Mixed` through `state` or `default_state` to show a transparent box with a brand-colored outline and solid square. Setting the value does not fire either callback.

The visible `label` supplies the accessible name. Use `accessibility_label` for a checkbox without visible text, such as a table's row-selection control.

Use `CheckboxGroup` for independent options that share one accessible name. It lays the options out in one column and publishes `role=Group` with the name; it owns no child state. A parent that selects or clears its children is composed by the caller: derive the parent's state from the children (all → `Checked`, none → `Unchecked`, otherwise `Mixed`) and write the children back in the parent's handler. The gallery's selection section shows the single option, the named independent set with its visible heading, and the indented select-all pair.

```rust
// Fluent labels a group with visible text; the heading is your element and the
// same words name the group for assistive tech.
div()
    .child(div().font_weight(t.font_weight.semibold).child("Notify me about"))
    .child(
        CheckboxGroup::new("notify")
            .accessibility_label("Notify me about")
            .checkbox(Checkbox::new("news").label("Product news"))
            .checkbox(Checkbox::new("offers").label("Offers")),
    )
```

Use `RadioGroup` for mutually exclusive options.

Add options with `RadioGroup::radio(Radio::new("a").label("Option A"))`. `default_value("a")` initializes uncontrolled selection, `value(Some("a".into()))` controls it, and `value(None)` clears it. Arrow keys wrap over enabled options; Tab visits one enabled item. `Radio::size` and group-level `size` configure geometry.

## Theming

The token data includes five official palettes. `FluentTheme` currently exposes these three built-in theme constructors, not `teams_light()` / `teams_dark()`:

```rust
FluentTheme::web_light().install(cx);
FluentTheme::web_dark().install(cx);
FluentTheme::high_contrast().install(cx);
```

To follow the operating system appearance instead: `FluentTheme::follow_system(window)`. A manually selected high-contrast palette survives OS light/dark changes; explicitly select a normal palette to resume following. Custom branding uses the fixed accessible palette in high contrast and is retained for later light/dark switches.

An explicit text-control `disabled(bool)` updates its text state; omitting the builder preserves the state's disabled flag. Disabled fields reject pointer focus, Tab stops and edits.

## Architecture

```
fluent-tokens     Fluent design tokens (5 themes × 459), generated from the official data
fluent-theme      FluentTheme: tokens + brand ramp + fonts, projected onto gpui_base::Theme
fluent-icons      Fluent System Icons as static SVG data (no GPUI dependency)
fluent-core       GPUI snapshot compatibility layer + pure-function style resolution (spec)
fluent-components Component implementations
fluent-ui         Public facade
```

**Style decisions are pure functions.** `spec::<component>::resolve(&FluentTheme, &Props) -> Spec` needs no window, so token mappings, dimensions, colours and state precedence are unit-testable. This does not prove event wiring or final rendering: GPUI behaviour tests and native-window/pixel checks are separate verification layers.

**Rendered output outranks CSS constants.** When the CSS values in Fluent UI React v9 disagree with what Fluent 2 actually renders, the rendering wins (ADR-0002). The switch thumb and the radio dot were both corrected against measured pixels.

GPUI is pinned to an exact snapshot (`gpui-pre = 0.3.10`); a caret requirement would drift onto an incompatible API.

## Known limitations

- `Avatar`: the presence glyphs are hand-drawn paths because the bundled icon set has no presence family, and Fluent's radial mask under a badge is approximated with a page-coloured ring as wide as the upstream badge gap (1px, 2px from 64px avatars) instead of cutting a hole through the image. An inactive avatar fades to 80% but does not apply upstream's 0.875 scale, because this GPUI snapshot has no element transform. Image failures cannot fall back to initials: GPUI exposes no image load callback. The active ring is concentric with the resolved shape, so a square avatar keeps `radius + ring width` instead of turning into a circle. See the [validation record](docs/validation/avatar-2026-11-17.md)
- `AvatarGroup`: `pie` is not implemented — upstream divides one circle with CSS `clip-path` and scales the right-hand avatars by 0.5, and this GPUI snapshot only clips rectangles. `Spread` and `Stack` follow upstream metrics: the gap and overlap breakpoints, a page-coloured separator ring (2–4px), a `+N` trigger with the avatar's diameter and a 1–4px border, and a fixed 220px panel. Overflow keeps the last `maxInlineItems - 1` members inline, lists the earlier ones in the panel, and the trigger takes the final slot. The panel is not focus-trapped (its rows are static text): Escape closes it while the trigger holds focus, and a press outside dismisses it. Rows draw members at half the group's diameter, matching the 64px reference; upstream items default to 32px, so a 128px group draws 64px rows here. See the [validation record](docs/validation/avatar-group-2026-11-17.md)
- Checkbox behaviour is verified against the real element tree: the visible label is the accessible name (the id never replaces it), `False` / `True` / `Mixed` are all published, a mixed box selects on pointer or Space, a controlled box reports the request and keeps its state, and a disabled box ignores both pointer and keyboard and advertises no click action. The keyboard focus ring is one outer `colorStrokeFocus2` shadow that paints nothing on pointer focus and leaves the box's layout untouched. A press dragged outside the control and released there clears the pressed colours, which Radio / Switch do not do yet. Radio / Switch still only have mouse hover/pressed wiring and colour transitions; their keyboard and pointer-cancellation behaviour is not yet verified. Because the checkbox ring is painted outside its bounds, an ancestor that clips overflow can cut it.
- `Popover` dismissal is covered by behaviour tests: an outside press reports `false`, presses on the panel body or its interactive children do not, a press on the trigger reports one change, and a controlled caller that ignores the request stays open. With `track_focus`, opening moves focus into the panel and closing returns it when focus is still inside; Escape only fires while focus is inside. Focus lands on the panel container, not the first control, and viewport edges clamp the panel rather than flipping it above/below. The container does not have to be a Tab stop; if the caller marks it as one it joins the item cycle
- `Badge` filled foregrounds are still picked by contrast: each color uses whichever of the theme's static light/dark label tokens contrasts more with the badge background, so text stays legible in light, dark and high contrast (older record: [fix record](docs/validation/badge-contrast-2026-11-03.md)). Ghost and outline do not copy upstream's fixed `palette*Foreground3`: that token reaches only 1.30 against the page in `web_light` on yellow, so the resolver takes whichever of the color's `Foreground1` and `Foreground3` contrasts more; all 96 appearance x color x theme pairs measure at least 4.5. Subtle's outline border uses `neutralStroke2`, because upstream leaves that slot unspecified and `currentColor` reads too heavy. `CounterBadge` shares the `Badge` renderer and paints a zero-sized element for a hidden count instead of using a display override. Default accessibility identities follow element-tree positions, so equal text publishes distinct nodes and redraws, text changes and cached siblings preserve identity without a `FluentRoot` reset. Supply `element_id` / `Avatar::id` when identity must follow data through insertion or reordering. A dot carries no text and publishes none. See the [validation record](docs/validation/badge-fluent2-2026-11-17.md) for the four deviations and the measured numbers.
- `Textarea` does not handle the mouse wheel in this GPUI snapshot; long bodies scroll with the caret/keyboard, and the scrollbar appears once the caret moves past the viewport
- `ContextMenu` anchors to the press position rather than to a trigger: the pointer is written on the press and read by the positioner in the same frame, so the panel never paints once at a stale anchor. The clickable region is not handed to `Popover` as its trigger, because then every press in the region would count as a trigger press and never dismiss. A panel that would overhang the window flips rather than sliding.
- `MenuDropdown` composes `Menu` into `Popover`, so a menu inherits anchored placement and dismissal. Arrow keys, Home/End, Enter/Space and disabled-row skipping work, and mouse movement writes the same current row as the keyboard; layout changes under a stationary pointer do not change selection. Submenus support any depth: each level has its own current row, only the deepest row is the keyboard target, and the row that opens a deeper level uses a separate path-hint fill. Right or Enter opens only when the row actually carries a submenu; Left/Escape step one level back; Tab closes the whole chain. A 300ms hover opens the submenu and any other row, a header/separator/disabled row, leaving the chain or keyboard takeover cancels it; a panel that would leave the window flips to the row's left on its first frame. A press inside a submenu counts as inside the chain (from the panel bounds actually published, with an occluding hitbox) so it neither dismisses the root menu nor falls through to the control behind it; a press outside the whole chain still requests a close. Typeahead prefixes belong to the full level path and session, so switching branches, leaving and returning, or reopening never inherits one. Activating an item does not close the menu; the caller's action must close it explicitly. Real-window submenu hit testing, DPI and long content are still unverified, and this GPUI version exposes no accesskit disabled state. `MenuTrigger` owns its open state when uncontrolled and gives the menu a `FocusHandle` of its own when the caller supplies none, so a trigger dropped on a page still answers the keyboard. A click toggles the state on screen, so a controlled trigger whose request the caller rejects asks again on the next click instead of flickering. Closing hands focus back through the popover: Tab and Shift+Tab move to the next and previous controls, Escape lands on the trigger, and a click on another control keeps that control focused. `MenuGroup` flattens to a heading plus rows, so a heading is never a keyboard stop. `MenuItem::secondary` makes a 48px two-line row, and `MenuItemCheckbox`/`MenuItemRadio` are typed wrappers over the same checked and selected rows. A menu caps its height to the viewport (`spec::menu::max_height`) and scrolls the rows of each level, following the current row when it changes and whenever the keyboard explicitly asks for it, so a row the wheel scrolled away comes back while plain repaints leave the scroll position alone; only the row region scrolls, because a scrolling panel would clip the submenu panels drawn beyond it. A menu inside a scrolling page, `aria-haspopup`/`aria-expanded` (absent from this accesskit version) and native-window scrolling are unverified
- The gallery uses `TitleBar::window_options` for custom window chrome. Caption buttons sit above ordinary modals and below Popover/menus; the component never quits the application. Applications guard native Windows/macOS closes with `on_window_should_close`, and Linux custom closes with `TitleBar::on_close`. See the [fix record](docs/validation/titlebar-2026-11-10.md) for native-platform and DPI coverage; macOS/Linux hardware, Snap, cross-display scaling and screen readers still need verification. Window materials are opt-in: `FluentRoot::backdrop(WindowBackdrop::Mica)` asks DWM and reads the answer back, so anything short of a confirmation (refused, unsupported, a different material, high contrast) falls back to the solid theme surface and also puts the window itself back to opaque, clearing `DWMWA_SYSTEMBACKDROP_TYPE` explicitly because GPUI's `Opaque` branch leaves the material behind; the material also follows the theme's light/dark mode, because DWM picks the tint from the window's immersive-dark flag, and the gallery's `backdrop` section switches all three values live, where Solid is an explicit request rather than the absence of one. Switching a confirmed material to Solid (including high contrast) paints an opaque root frame before removing the material on the next frame; returning to a material cancels a pending removal. Measured round trip and pixels are in the [material record](docs/validation/mica-2026-11-16.md); physical gestures, inactive and high-contrast appearance, and macOS/Linux remain unverified
- `Tabs` keeps focus on the strip and moves the selection with the arrows (Fluent's automatic activation) rather than giving each tab its own tab stop, so it is not a strict roving-tabindex implementation. Hover and pressed are instant styles, not transitions; the selected tab outranks both. The indicator reads tab bounds and samples its position/extent animation during the current frame’s prepaint, so first mount and label-size changes need no extra redraw
- Font modes only resolve fonts already installed on the machine: `SegoeCompat` tries `Segoe UI`, then `Selawik`, and falls back to `.SystemUIFont` when neither is present. The repository does not bundle those fonts, so toggling Font mode on macOS without Selawik installed may produce no pixel change; that fallback is expected, not a rendering defect
- Both default gallery `TabList`s each own a persistent `FocusHandle` and call `track_focus`, so they are real Tab stops. The pixel fixtures `fx-tabs` / `fx-tabs-vertical` use keyed focus handles so the stop survives redraws. Without `track_focus` a strip has no focus handle of its own, so it takes no part in Tab order or keyboard navigation
- `Sheet`'s extent is a component constant (320px by default, overridable with `Sheet::size`); content is clipped rather than scrolled, and there is no drag-to-dismiss. Escape and a scrim press both report `on_open_change(false)` because the base host does not distinguish them. Focus stays trapped during the exit and is returned only afterwards, and only if it is still inside — a caller that unmounts the element in the same frame as `open(false)` never gets the handover
- Accordion measures its panel
- `Breadcrumb` 的当前项只能靠字重和“不可聚焦”表达：本快照的 `gpui::Div` 没有 `aria_current`，读屏听到的是普通文本节点而不是“当前页”。条目也不复用 `Button`（它保留 64/96 DIP 最小宽度，会与上游 `min-width: unset` 冲突） instead of assuming a height: the body inside the collapsed panel is prepainted once, its natural height is written to keyed state, and the 200 ms motion runs from zero towards that value. A first frame can therefore never jump to a guessed height, and the content stays mounted until the closing motion ends
- `Spinner` and the indeterminate `ProgressBar` read their phase from the clock on every frame and request the next frame while moving; the GPUI `with_animation` wrapper never advanced its progress, which is why both used to render a single frozen frame. Their arc shape, 1.5s period and colours come from the upstream stylesheet, but the indeterminate bar's 2s period is still an approximation and no official recording has been measured. Baselines exist only for the reduced-motion frame: the gallery sets `FLUENT_GALLERY_REDUCE_MOTION=1` for captures because a loop never reaches the three identical frames the harness waits for
- `Button::tooltip` delegates flipping to the gpui-base overlay; hover/flip placement still needs manual verification. The generic `tooltip(text)` helper uses GPUI-native positioning without the same anchoring guarantee. Tests cover only that the root publishes the service, that its entity identity survives redraws, and that callers see `None` without a root
- A toggle button cannot publish its own on/off state: this snapshot has no `aria_pressed`, so `Button::checked` only picks the palette and the caller has to put the state in `accessibility_label`. In the light theme the `outline` selected palette is identical to the rest state (`neutral_foreground_1_selected` equals `neutral_foreground_1` and the fill stays transparent), which is upstream behaviour, not a missing style
- `Card` does not implement upstream's `focusMode`: the card is a single Tab stop, so Tab leaves it instead of trapping or cycling inside. There is no `aria_disabled` in this snapshot, so a disabled card is only unsupported by appearance and focus, and selection has no default indicator (upstream's default too) — use `floating_action` when the state needs to be more obvious. A `CardPreview` gets no intrinsic size, so the caller has to size its content.
- `Carousel` supports slide transitions, wraparound, and reduced motion. A window task drives autoplay. Touch dragging is currently unavailable.
- No RTL support, no letter-spacing control, no CSS `outline`
- No general live region: save/delete state changes are not announced. The menu's current row is exposed through an active descendant, but the actual announcement is untested
- `Dialog`/`AlertDialog`/`Sheet` take their modal host name from `title` text automatically; `accessibility_label` overrides it, and a custom `title_element` supplies no name. While a modal is open the accessibility tree keeps only its topmost subtree (background nodes are absent and return after close); deferred popovers/menus that belong to the modal are retained, while background popovers and menus disappear. This is covered by AX-tree tests, but VoiceOver/screen-reader behaviour in a native window is not yet verified
- `Dialog::title` now takes `SharedString`; use `title_element` for custom markup and `accessibility_label` when the announced name differs. `TextInput`/`Textarea` publish `TextInput`/`MultilineTextInput` roles by default, and `accessibility_label` only overrides the name. `Textarea` tab behavior defaults to indentation; opt into `TextareaTabBehavior::Navigate` to leave the field with Tab
- High contrast has to be selected manually; there is no system-level auto-detection
- Historical native IME, screen-reader and platform evidence is recorded in the [validation log](docs/validation/macos-app-workflows-2026-11-13.md); it does not establish a current-build pass

## Development

Before editing, read the [agent entry point](AGENTS.md) and [engineering standards, component checklist and verification matrix](docs/code-standards.md). Use the [PR verification record](.github/pull_request_template.md) for delivery. Documentation-only changes and code changes have different verification requirements.

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo deny check
cargo run -p xtask --locked -- gen-tokens --check
cargo run -p xtask --locked -- gen-icons --check
```

The compiler is pinned in `rust-toolchain.toml` (Rust 1.98.0) and CI installs the same version. The macOS-only `gpui-pre-macos` dependency calls `Option::map_or_default`, which became stable in 1.98.0, so older stable toolchains fail with E0658 before the workspace is compiled. Rustup installs the pinned toolchain and the `rustfmt`/`clippy` components automatically.

`cargo deny check` may need network access to refresh advisories; disclose data-freshness limits for offline audits. If the local task index exists, additionally run `cargo xtask tasks --check`; it depends on local-only notes that are not distributed with the repository and is not a current CI gate.

```text
cargo run -p fluent-gallery
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

The Gallery shows **Paint FPS** in its lower-right corner. It updates as the window repaints and shows the rate over the latest eight paint intervals. The display keeps its last reading between repaints, and the first repaint after an idle gap shows a dash. Fixture and screenshot runs omit the display.

Pixel comparisons need the `screenshot` feature and a usable GPU surface; they currently run locally, not in CI. The 24 baselines cover Windows / light only, including a selection geometry fixture with large Radio and small Switch controls, selected disabled examples, and an open Popover that records its trigger gap and panel surface. Dark/high-contrast and full hover/focus/pressed/disabled coverage remain pending. Directories currently distinguish OS only; DPI, fonts and rendering environment must also match. Set `FLUENT_BASELINE_UPDATE=1` only to accept an intentional visual change, review the image diff, then rerun with update mode unset. Do not re-record baselines instead of investigating a regression.

## License

Apache-2.0

