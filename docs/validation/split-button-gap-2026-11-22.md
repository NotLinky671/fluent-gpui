# Split button 与菜单之间的间隙（2026-11-22）

## 现象

用户发来图库截图并指出："这个之间间隔这么没了" —— `SplitButton` 展开后菜单位于按钮正下方，两者紧贴，和其它菜单展开时能看到的那条间隙不一致。

## 根因

`7ffbf7d fix(button): match the Fluent SplitButton expanded layout` 为 `SplitButton` 新增了 `below_end_flush` 定位：把"右缘与箭头右缘对齐"和"垂直方向不留间隙"绑在同一个变体里。

```rust
TriggerPlacement::BelowEndFlush => {
    let below = trigger.bottom();
    let above = trigger.top() - panel_size.height;
    ...
}
```

库内其它菜单走 `TriggerPlacement::BelowStart`，用的是 `PopoverSpec::anchor_gap`（4px）：

```rust
TriggerPlacement::BelowStart => (trigger.left(), trigger.bottom() + gap),
```

于是同一份 `Menu` 在 `MenuTrigger` 下留 4px、在 `SplitButton` 下贴住，差异来源是定位分支而不是菜单本身。

## 修法

把"右缘对齐"与"留间隙"拆开：`BelowEnd`（原 `BelowEndFlush`）在下方展开时用 `trigger.bottom() + gap`，翻到上方时用 `trigger.top() - gap - panel_height`，水平仍对齐触发器的右缘。

- `crates/fluent-components/src/popover.rs`：枚举变体改名 `BelowEndFlush` → `BelowEnd`，`panel_origin` 两个分支都算上 `gap`，`below_end_flush()` → `below_end()`。
- `crates/fluent-components/src/menu.rs`：`MenuDropdown` 的字段与方法同步改名，文档改成"对齐尾缘，位于其下一个锚点间隙处"。
- `crates/fluent-components/src/split_button.rs`：调用点改为 `.below_end()`。
- `crates/fluent-components/src/popover/tests.rs`：`split_panel_flips_above_before_overlapping_the_trigger_at_the_bottom` 的期望 y 从 36 改成 32（`110 - 4 - 74`），即翻到上方时同样让出 4px。

## 回归

`cargo test -p fluent-components --lib split_button --locked` → 5 passed。

- `open_primary_split_matches_the_painted_below_end_example`：`menu.top() == arrow.bottom() + anchor_gap()`，并断言 `menu.right() == arrow.right()`。
- `the_arrow_stretches_and_stays_clickable_when_the_label_grows`：箭头随标签变高后，面板仍悬挂在 `arrow.bottom() + anchor_gap()`。
- 同一测试末段：标签改回单行后面板跟着上移，仍保持一个间隙。
- `crates/fluent-components/src/popover/tests.rs` 的翻转用例同时覆盖"上方也要让出间隙"。

## 定向破坏

把 `popover.rs` 的 `let below = trigger.bottom() + gap;` 改回 `let below = trigger.bottom();`，只跑目标测试：

```
panicked at crates/fluent-components/src/split_button/tests.rs:260:5:
assertion `left == right` failed: the panel hangs one anchor gap below the split button
test result: FAILED. 0 passed; 1 failed
```

还原后 5 passed。

## 像素证据

`crates/fluent-gallery/tests/baselines/windows/light-split-button-open.png` 重录（546×360，1.5 倍缩放）。逐列量测：

| 区域 | 行号（物理像素） |
|---|---|
| 按钮最后一行品牌色 | 203 |
| 间隙（版面底色 + 面板阴影） | 204 – 209 |
| 面板白色表面首行 | 210 |

6 物理像素 ÷ 1.5 = **4 逻辑像素**，与 `PopoverSpec::anchor_gap` 一致。同一轮 `light-split-button-multiline.png` 也重录（箭头/面板随多行标签下移）。

## 与 Fluent 官方插图的对照

`@fluentui/react-menu@9.20.2` 的 `MenuPopover` 样式表里没有 margin，`useMenuPopover.js` 也不设置 offset，定位来自 `usePositioning` 的默认值；Fluent 2 button/usage 页面上的 `Accept` 插图逐像素量测，按钮最后一行与面板首行相差 0–1 CSS px，即官方示例是贴住的，且面板向左伸出的部分更多。

本库统一取 4px，理由是库内所有菜单（`MenuTrigger`、子菜单、`Popover`）共用同一个 `anchor_gap`，让同一个 `Menu` 在不同触发器下间距一致。若要对齐官方插图的贴底观感，把 `SplitButton` 的 `.below_end()` 换回贴底变体即可，其余菜单不受影响。

## 检查结果

- `cargo fmt --all --check` → 0
- `cargo clippy --workspace --all-targets --locked -- -D warnings` → 0（仅 3 条既有的 unused workspace dependency 警告）
- `cargo test --workspace --locked` → 590 passed / 1 ignored
- `cargo doc --workspace --no-deps --locked` → 0
- 像素基线 → 3 passed（39 张；`light-field-with-hint.png`、`light-input-outline.png` 是 `FLUENT_BASELINE_UPDATE` 造成的"字节不同、像素相同"，已还原）
- `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery --locked` → 0

## 未验证

- 原生窗口里用鼠标真实打开时的观感（本轮只做了 GPUI 窗口测试与像素基线）。
- 面板贴近窗口底边时的翻转路径在真实窗口中的表现（单测覆盖了计算，未做原生截图）。
