# Breadcrumb：规格、行为与验证（2026-11-17）

## 需求

用户要求按 <https://fluent2.microsoft.design/components/web/react/core/breadcrumb/usage> 实现 Breadcrumb，完成后提交。设计页是客户端渲染，`web_fetch` 只拿到导航壳，因此规格以 Fluent UI React 源码为准：`@fluentui/react-breadcrumb` 9.4.8 的 `Breadcrumb/useBreadcrumbStyles.styles.js`、`BreadcrumbItem/useBreadcrumbItemStyles.styles.js`、`BreadcrumbDivider/useBreadcrumbDividerStyles.styles.js`、`BreadcrumbButton/useBreadcrumbButtonStyles.styles.js` 与 `useBreadcrumbButton.js`。

## 改了什么

| 层 | 文件 | 内容 |
|---|---|---|
| 规格 | `crates/fluent-core/src/spec/breadcrumb.rs` | `BreadcrumbSize = ControlSize`、尺寸/字重/颜色规格、`spec(theme, size)` + 9 条单测 |
| 组件 | `crates/fluent-components/src/breadcrumb.rs` | `Breadcrumb` / `BreadcrumbItem`：`Navigation` → `List` → 每条 `ListItem` → 可点条目 `Link`，当前项与禁用项惰性，`focus_visible` 焦点环 |
| 导出 | `crates/fluent-components/src/lib.rs`、`crates/fluent-ui/src/lib.rs` | 两个类型与 `BreadcrumbSize` |
| 图库 | `crates/fluent-gallery/src/sections/controls.rs`、`src/main.rs` | `breadcrumb_section`：三个尺寸 + 一条含禁用项；`FLUENT_GALLERY_SECTION=breadcrumb` 可单开 |
| 夹具 | `crates/fluent-gallery/src/fixtures.rs` | `breadcrumb-medium`（420×96）两条 trail，生成 `tests/baselines/windows/light-breadcrumb-medium.png` |
| 文档 | `docs/subsystems/breadcrumb.md`、`docs/subsystems/README.md`、两个 README、`docs/a11y-checklist.md` | 规格来源、状态归属、键盘与无障碍、差异、缺口 12 |

## 与上游的对照

| 项目 | 上游（9.4.8） | 本实现 |
|---|---|---|
| 行高 | small 24 / medium 32 / large 40 | 同 |
| 内边距 | small、medium `spacingHorizontalSNudge`(6)；large `spacingHorizontalS`(8) | 同（`s_nudge` / `s`） |
| 字号 | `fontSizeBase200/300/400` 配 `lineHeightBase200/300/400` | 同 |
| 分隔符 | 12 / 16 / 20，无外边距 | 同（`divider_size`），图标与文字间距取 `spacingHorizontalXS`=4 |
| 当前项 | `fontWeightSemibold`、hover/pressed 不上色、`aria-current="page"`、`aria-disabled="true"` | 字重与惰性一致；**没有 `aria_current`**（见缺口 12） |
| 圆角 | `shape: 'rounded'`，取主题 `borderRadiusMedium` | `radius.medium` = 4 |
| 最小宽度 | `min-width: unset` | 未设最小宽度（因此**没有**复用 `Button`，它保留 64/96 DIP） |

## 行为测试（`crates/fluent-components/src/breadcrumb/tests.rs`，7 条）

| 测试 | 断言 |
|---|---|
| `a_hovered_crumb_paints_a_fill_as_tall_as_its_size` | 三种尺寸悬停填充高度 24 / 32 / 40（±0.6） |
| `a_hover_fill_follows_the_crumb_and_does_not_run_the_width_of_the_trail` | 填充只在悬停条目上，宽度远小于整条 trail |
| `clicking_a_crumb_runs_its_handler` | 点击 Home 后日志为 `["Home"]` |
| `the_current_crumb_ignores_clicks_and_never_lifts` | 当前项带 handler 也不运行；不出现 hover/pressed 颜色 |
| `a_disabled_crumb_ignores_clicks` | 禁用条目点击无日志 |
| `a_trail_publishes_a_navigation_list_with_one_item_per_crumb` | AX 树里 `Navigation` 2 / `List` 2 / `ListItem` 5 / `Link` 3，名称取文字 |
| `the_divider_is_hidden_from_the_tree` | 分隔符容器 `aria_hidden`，树里没有额外节点 |

## 定向破坏（每条先改代码、只跑目标测试、再还原）

| 破坏 | 结果 | 失败位置 |
|---|---|---|
| 当前项改成可点击（`if current \|\| disabled` → `if disabled`） | FAILED (0 passed, 1 failed) | `breadcrumb/tests.rs:280` |
| `.on_click(...)` 换成空闭包 | FAILED (0 passed, 1 failed) | `breadcrumb/tests.rs:263` |
| `Role::List` 换成 `Role::Group` | FAILED (0 passed, 1 failed) | `breadcrumb/tests.rs:333` |
| `Small` 高度 24 → 32 | FAILED (0 passed, 1 failed) | `breadcrumb/tests.rs:216` |

脚本：`target/breakage_breadcrumb.py`（`patch → cargo test --exact → finally 还原 + os.utime`），四条都确认真的跑到了测试（解析 `test result: … N passed; M failed`，`N + M > 0`）。复原后 `spec::breadcrumb` 9 passed、`breadcrumb::` 7 passed。

## 基线

`crates/fluent-gallery/tests/baselines/windows/light-breadcrumb-medium.png`（630×144，150% 缩放）：中号 `Home › 🏠 Projects › Fluent design`（当前项加粗）、小号 `Home › Archive`（灰，禁用）`› Report`（加粗）。用 `FLUENT_BASELINE_UPDATE=1` 生成时，harness 无差别重写了 `light-field-with-hint.png` 与 `light-input-outline.png`，已 `git checkout --` 还原；随后 31 张全等。

## 检查结果

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0（仅 3 条既有 unused workspace dependency 警告） |
| `cargo test --workspace --locked` | **535 passed / 0 failed / 1 ignored**（15 个测试二进制求和） |
| `cargo doc --workspace --no-deps --locked` | 0 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 passed（31 张） |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok`（沙箱内 advisory 锁必失败，需 `danger-full-access`） |

## 仍未验证

- 没有在原生窗口里跑过键盘：面包屑的 Tab 顺序与焦点环只有 GPUI 测试证据，图库窗口启动时没有初始焦点（见 `docs/subsystems/breadcrumb.md`）。
- 真实屏幕阅读器：导航/列表/链接角色来自 accesskit，未用 VoiceOver 或 NVDA 朗读验证。
- 当前页语义：`gpui::Div` 没有 `aria_current`，读屏会把当前项当普通文本（缺口 12）。
- 高对比度模式与 200% 缩放下的分隔符字号、条目高度没有实测。
- macOS 与 Linux：组件本身与平台无关，但没有任何真机截图或断言。

## 图标没有跟着悬停变色（2026-11-17 补）

**现象**：用户截图指出悬停带图标的条目时，上游的图标会和文字一起变色，我们的图标保持静止。

**根因**：`Icon` 默认继承 `window.text_style().color`，但面包屑在构建时给图标写死了
`.color(colors.foreground)`；而 `.hover()` / `.active()` 是绘制期补丁，只改这一层
`Style`，不会重建已经生成好的 SVG 精灵。于是文字（绘制期着色）变了、图标（构建期
着色）没变。

**修法**（`crates/fluent-components/src/breadcrumb.rs`）：每个可点条目用
`crate::interaction::flag` 建两个 keyed 标志（`{id}-hover-{i}`、`{id}-press-{i}`），
`on_hover` / `on_mouse_down` / `on_mouse_up` / `on_mouse_down_out` 写入并触发重绘；
渲染期按 `pressed > hovered > rest` 算出前景色，同时用于 `.text_color(...)` 与
`Icon::color(...)`。不可点条目（当前项、禁用项、无回调）仍用各自的固定颜色。

**回归**：`breadcrumb::tests::hovering_a_crumb_tints_its_icon` 读
`painted_monochrome_sprites()` 的颜色与逻辑坐标，断言第一枚图标在静息时是
`foreground`、悬停后是 `hover_foreground`、按下时是 `pressed_foreground`。

**旧实现证据**：把图标那行的 `colour` 改回 `colors.foreground` 后重跑，测试失败
`hovering must tint the icon with the hover foreground: [(…l: 0.2588…, 30.0, 32.0), …]`；
复原后通过。
