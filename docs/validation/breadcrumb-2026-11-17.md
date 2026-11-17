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

> 历史修复：本节只让图标跟随中性文字色，未覆盖上游 subtle 按钮的独立品牌图标色。下文“独立品牌图标色修复”取代这里的配色结论。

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

## 审核后的按下态与焦点布局修复（2026-11-17）

被测基准为 `7e780810c432d26b8a46b10a70f4adb447e2cfd6` 加本次未提交差异。
已有的 Avatar 源码、测试、presence 基线及其验证记录保留；本节只记录 Breadcrumb 修复。
环境：Windows AMD64，rustc 1.98.0 (88d9e12ae 2026-08-18)，cargo 1.98.0。

### 问题与结果

- 左键按下 Home，拖到条目外再释放：原先只有命中条目的 MouseUp 才清除 pressed，图标会停在按下色。现在同时监听外部左键释放，清除 pressed；取消点击不执行回调，下次正常点击只执行一次。
- 点击 Home 后按 Enter 切换到键盘焦点：原先 focus_visible 新增 1px 边框，使图标与后续分隔符移动。现在只绘制原有 2px inset shadow，不改变布局尺寸、内边距或公开 API。
- 增加仅 test-support 可用的 Window::painted_shadows()，读取真实阴影原语；不能用 painted_quads() 断言内阴影，因为内阴影不是 Quad。

### 回归证据

两条新增 GPUI 测试都遍历 Small / Medium / Large，使用 GPUI 模拟的鼠标或键盘事件：

| 测试 | 旧实现 | 修复后 |
|---|---|---|
| releasing_outside_a_crumb_clears_its_pressed_foreground | 失败：Small 图标亮度仍为 0.14117648，静息应为 0.25882354 | 通过；外部释放首帧恢复静息色，回调取消，下次点击一次 |
| keyboard_focus_paints_a_ring_without_moving_the_trail | 失败：Small 图标 x=30→31，分隔符 x=81→83、163→165 | 通过；首帧坐标保持不变，Enter 回调一次，保留 2px inset shadow |

旧实现运行结果为 8 passed / 2 failed；修复后 Breadcrumb 为 10 passed / 0 failed。
这两条使用 light、reduced motion；不据此声称其他平台、物理键鼠或读屏已通过。

### 同类检查与范围

- Button 在静息时已经保留 border_1，focus_visible 只改颜色与内阴影，不存在此次“新增边框导致布局改变”的路径。
- AvatarGroup 的焦点只改既有边框颜色，本次不受影响。
- Accordion 仍在 focus_visible 新增 border_1，存在同类布局风险；共享 interaction::press（Button、Checkbox、Radio、Switch 使用）仍只有命中时的 MouseUp，外部释放取消也需独立验证。两项列为后续组件交互专项，责任范围为 components 维护者；本次不改这些组件的状态和样式，不把它们视为已修复或已验证。
- README 中英文已有 Breadcrumb 的 2px 内焦点环说明，公开 API 与规格未变，无需改表格；专题同步了交互状态归属和释放取消路径。未发现本地 Breadcrumb task。

### 最终检查

| 命令 | 本次结果 |
|---|---|
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo test --workspace --locked` | 537 passed / 0 failed / 1 ignored；其中 components 347、core 165 |
| `cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo run -p xtask --locked -- gen-tokens --check` | 通过，生成物为最新 |
| `cargo run -p xtask --locked -- gen-icons --check` | 通过，生成物为最新 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 passed，34 个 Windows / light 夹具通过对比；未重录基线 |
| `rustfmt --edition 2024 --check vendor/gpui-pre/src/window.rs`、`git diff --check` | 通过 |
| `cargo deny check` | 未完成：沙箱内公告缓存锁被拒绝；原命令权限重试等待 180 秒后超时，没有产生后台任务，不计为通过 |

完整工作区日志：`target/breadcrumb-fix-workspace.log`；基线日志：`target/breadcrumb-fix-baselines.log`。检查了本次 `breadcrumb-medium.actual.png`，静息状态与既有基线一致。

审计原始错误：`failed to acquire advisory database lock: failed to obtain lock file 'C:\Users\nothh\.cargo\advisory-dbs\db.lock': attempted to take an exclusive lock on a read-only path`。该项仍是审计验证缺口，须由能访问 Cargo 公告缓存的维护者在发布前补跑；不改依赖、不绕过锁，也不将之前版本的审计结果记为本次通过。

原生键盘焦点、物理拖出释放、NVDA、macOS / Linux 以及其他 DPI 的状态验证仍未执行。

提交状态：未提交。

## 独立品牌图标色修复（2026-11-17）

用户提供的官方悬停截图中，图标显示品牌蓝色，而不是仅从中灰变深灰。
核对 [react-breadcrumb 9.4.8](https://unpkg.com/@fluentui/react-breadcrumb@9.4.8/lib/components/BreadcrumbButton/useBreadcrumbButtonStyles.styles.js)
调用的 [react-button 9.7.1 subtle 样式](https://unpkg.com/@fluentui/react-button@9.7.1/lib/components/Button/useButtonStyles.styles.js)：
文字使用 colorNeutralForeground2Hover / Pressed，图标独立使用
colorNeutralForeground2BrandHover / BrandPressed。此前测试只要求图标等于文字颜色，漏掉了这一差异。

修复范围：

- BreadcrumbColors 增加 hover_icon_foreground / pressed_icon_foreground，直接使用已有主题品牌 token；文字继续使用中性 token。
- 渲染按 pressed > hovered > rest 分别选择图标和文字色。当前项、禁用项、无回调项保留原有不可交互语义；外部释放取消和不改变布局的焦点环修复保留。
- Gallery 和 breadcrumb-medium 夹具的 Projects 图标项补示例点击回调，原先没有回调，因此会走静态项分支。静息基线不变。
- hovering_a_crumb_tints_its_icon 遍历 Light / Dark / HighContrast × Small / Medium / Large，直接对照主题 token 检查真实 SVG 的静息、悬停、按下、释放和移出颜色，并检查分隔符保持中性。

### 回归与检查

新回归在旧实现上失败：Small 悬停图标为 Hsla { h: 0, s: 0, l: 0.14117648, a: 1 }，应为品牌色 Hsla { h: 0.57758623, s: 0.8529412, l: 0.4, a: 1 }。
修复后 Breadcrumb 组件 10 项、规格 9 项全部通过；原有取消释放和焦点几何回归也通过。

| 检查 | 本次结果 |
|---|---|
| cargo fmt --all --check | 通过 |
| cargo clippy --workspace --all-targets --locked -- -D warnings | 通过 |
| cargo test --workspace --locked | 537 passed / 0 failed / 1 ignored；components 347、core 165 |
| cargo doc --workspace --no-deps --locked | 通过 |
| xtask gen-tokens / gen-icons --check | 均通过 |
| Gallery 构建 | 通过 |
| Windows / light 基线 | 3 项测试通过，34 个夹具对比通过；未重录 |
| cargo deny check | 未通过：公告缓存 db.lock 需要沙箱外写权限，仍是审计验证缺口 |

日志：target/breadcrumb-hover-workspace.log、target/breadcrumb-hover-baselines.log、target/breadcrumb-hover-deny.log。
基线首次重编译因本次原生探针进程占用可执行文件而失败；探针退出后串行重跑通过。

### 原生证据与限制

Windows 144 DPI 的旧版 Gallery 探针采样中，Projects 图标的品牌色像素在静息、悬停、按下均为 0。
修复后的真实窗口可以绘制，但仅发送鼠标消息的悬停采样超时；GPUI 每帧重新读取系统光标位置，消息坐标不足以维持悬停。
改用系统光标定位时，SetCursorPos 返回失败，探针退出并回收自己启动的 Gallery 进程。
因此本次没有取得修复后的原生 hover / pressed 成功截图，不能把静息截图或 GPUI 测试算成物理鼠标验证。
macOS / Linux、其他 DPI、读屏仍未验证。

同类跟进：Button subtle 的图标也需独立核对品牌交互色（components 维护者）；本次仅修复用户指出的 Breadcrumb，不将 Button 视为已修复。

本次保留已有 Avatar 改动与此前 Breadcrumb 取消/焦点修复，未提交。
