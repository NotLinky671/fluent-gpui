# Badge：按 Fluent 2 上游补齐外观、颜色、形状、尺寸、图标与 CounterBadge

## 目标与范围

- 需求：按 <https://fluent2.microsoft.design/components/web/react/core/badge/usage> 改进 `Badge`。
- 上游取值来自 `@fluentui/react-badge@9.5.8`（`useBadgeStyles.styles.js`、`useCounterBadge.js`）与 `storybooks.fluentui.dev` 的 Badge / CounterBadge 文档；设计页正文本身在抓取时被截断（100k 字符上限，页面主体在导航 JSON 之后），用法约束改由 storybook 文档补齐：badge 不接收焦点、信息应由关联控件承载、自定义 icon 需要 `aria-label`、不得只靠颜色传达含义、文本要短。
- 差异范围：`crates/fluent-core/src/spec/feedback.rs`（badge 区重写 + `counter_text`）、`crates/fluent-components/src/feedback.rs`（`Badge` 扩展、新增 `CounterBadge`）、`crates/fluent-ui/src/lib.rs`、`crates/fluent-gallery`（`sections/controls.rs`、`fixtures.rs`）、`README.md`、`README.zh-CN.md`、`plan/specs/feedback.md`、本文件。
- 不在范围内：PresenceBadge（头像在线状态，属 Avatar 子系统）；设计页原文本的逐句对照。

## 改动

### spec（`spec::feedback`）

- 枚举：`BadgeColor`（brand/danger/important/informative/severe/subtle/success/warning，默认 brand，取代旧的 `BadgeAppearance`）、`BadgeAppearance`（filled/ghost/outline/tint，默认 filled）、`BadgeSize`（tiny/extra-small/small/medium/large/extra-large，默认 medium）、`BadgeShape`（circular/rounded/square，默认 circular）。
- `BadgeSpec` 增加 `width`（tiny/extra-small 是定宽方点）、`icon_size`、`icon_gap`、`radius`、`border`、`border_width`。
- `badge(theme, appearance, color, size, shape)` 取代旧的三参数签名。
- `counter_text(count, overflow_count, show_zero)` 是纯函数：0 且不显示零时返回 `None`，超过上限返回 `{overflow_count}+`。

### 组件

- `Badge`：`color()` 取代 `appearance()` 的旧含义；新增 `shape()`、`icon(FluentIcon)`、`icon_position()`、`label()`（辅助技术名称，`Badge` 本身不进入焦点序列）。`dot()` 改为 tiny 6×6。
- `CounterBadge`：`count` / `overflow_count`（默认 99）/ `show_zero` / `dot`，四种外观与 `Badge` 共用 `BadgeParts::render`（两者都只负责解析参数），避免两处漂移；文本为空时渲染零尺寸元素，不占位、不绘制。
- 两处共享渲染按上游补了 `fontWeightSemibold`、`lineHeight` = 徽标高度、`box-sizing: border-box` 语义（先定高再定边框），因此 `badge-danger` 的旧基线需要重写。

## 数值对照（上游 9.5.8 → 实现）

| 项 | 上游 | 实现 |
|---|---|---|
| 尺寸 | 6 / 10 / 16 / 20 / 24 / 32 | 同表；`dot()` = tiny |
| 字号 | 4 / 6 / 10 / 12 / 12 / 12 | 同表（small 走 `fontSmallToTiny`，即 base100） |
| 图标槽 | 6 / 10 / 12 / 12 / 16 / 20 | 同表 |
| 图标间距 | 4（extra-large 6） | 同表 |
| 圆角 | circular；rounded 4（≤small 用 2）；square 0 | 同表 |
| 边框 | 1px `colorTransparentStroke`（ghost 隐藏） | 同表 |
| filled 背景 | 8 色各自 token | 同表 |
| tint | 浅底 + 同色边框 | 同表 |
| outline | 1px 边框 + 同色前景 | 同表，subtle 的边框取 `neutralStroke2`（上游无该档，见下） |
| CounterBadge | `{n}+`、0 隐藏、dot 6px | 同表 |

## 偏差（ADR-0002：渲染可读性优先于 CSS 常量）

1. **ghost / outline 前景**：上游给 danger/success/severe/warning 固定 `palette*Foreground3`。实测这些 token 在部分主题对页面底色不足 4.5——`web_light` 的 `paletteYellowForeground3` 只有 1.30、`paletteYellowForeground2` 1.30，字会消失。实现改为在该色的 `palette*Foreground1` 与 `palette*Foreground3` 之间取对底色对比更高者（`legible_on`），再整体校验 4.5 下限；brand 用 `brandForeground1`，important 用 `neutralForeground1`，informative/subtle 用 `neutralForeground3`。上游 subtle 用 `neutralForegroundStaticInverted`，在浅色页面上是白字白底，故不采用。
2. **subtle 的 outline 边框**：上游没有为 subtle 指定边框色，`currentColor` 会取到 `neutralForeground3`，视觉上过重；实现改用 `neutralStroke2`。
3. **filled 前景**沿用 2026-11-03 的规则（两枚静态墨色取对比高者），本次未改动。

## 对比度实测（前景 vs 实际底色，WCAG）

四外观 × 八颜色 × 三主题的最小值（完整 96 格由探针输出，全部 ≥ 4.5）：

| 外观 | web_light | web_dark | high_contrast |
|---|---|---|---|
| Filled | 4.56（severe） | 4.56（severe） | 21.00 |
| Ghost | 4.74（warning） | 5.18（brand） | 21.00 |
| Outline | 4.74（warning） | 5.18（brand） | 21.00 |
| Tint | 4.68（warning） | 5.81（danger） | 21.00 |

## 命令与结果

| 命令 | 结果 |
|---|---|
| `cargo test -p fluent-core --locked badge` | 7 通过（spec 层 6 个 + 对比度探针；探针已删除） |
| `cargo test -p fluent-components --locked badge` | 3 通过（`badges_render_every_size`、`a_dot_badge_paints_a_six_pixel_square`、`a_zero_counter_paints_nothing`） |
| `cargo fmt --all --check` | 无 diff |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 无告警 |
| `cargo test --workspace --locked` | 全绿（components 315、core 139，其余按 crate） |
| `cargo doc --workspace --no-deps --locked` | 无告警 |
| `cargo xtask gen-tokens --check` / `gen-icons --check` / `tasks --check` | 三处均 up to date |
| 基线重生成（`FLUENT_BASELINE_UPDATE=1 cargo test -p fluent-gallery --features screenshot --test baselines`） | 3 通过，写出新基线 |
| 基线校验（不带 `FLUENT_BASELINE_UPDATE`） | 3 通过，`fixtures_match_baselines` 无 diff |

## 视觉复核

- 新增 fixture `counter-badge-overflow`（240×60，120 / Danger，渲染为 `99+`）。
- 新增 fixture `badges-matrix`（520×300）：Badge 的变体太多（外观 × 颜色 × 尺寸 × 形状、图标两侧、计数器），单个矩阵基线一次性守住它们；逐行依次为八色 filled、四外观 + ghost danger / tint success、两档圆点 + 四档文字尺寸、三种形状（含 small 的 2px 圆角）、图标在前/在后/仅图标、计数器隐藏/零/溢出/圆点/成功色。
- `badge-danger` 改为 `BadgeColor::Danger`，默认 filled/medium/circular 下与旧基线同形，字重改 semibold 后重写基线。
- 基线图肉眼复核（浅色主题）：`windows/light-badges-matrix.png`、`windows/light-badge-danger.png`、`windows/light-counter-badge-overflow.png`。矩阵图确认：八色背景与前景可读、ghost/outline 无填充、tint 浅底带同色边、tiny/extra-small 是 6/10px 圆点、small 圆角为 2px 而 medium 起为 4px、图标与文字间距 4px、零计数不占位、`120` 渲染为 `99+`、`dot(true)` 只画 6px 圆点。
- 深色与高对比主题未做像素基线（仓库基线只有 `light-*` 一套）；这两套主题的可见性由上面的对比度表覆盖，最小 4.56（深色 severe）/ 21.00（高对比全表）。
- 原生窗口截图在本机不可得：`FLUENT_GALLERY_SECTION=feedback FLUENT_GALLERY_SMOKE=1 FLUENT_GALLERY_SCREENSHOT=… cargo run -p fluent-gallery --features screenshot` 静默退出且不产出 PNG（无窗口/GPU 会话）。上面三张基线图是 gallery 里同一渲染路径的离屏输出，作为本次的视觉证据；真机手动复核仍需在有桌面的环境补一次。

