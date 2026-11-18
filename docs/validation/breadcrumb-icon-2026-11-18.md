# 面包屑条目图标（2026-11-18）

用户要求把 Figma 里 "Item 2" 那一枚图标用在图库面包屑的 "Projects" 条目上。字形是
"圆角外框 + 内部两行小方块"，Fluent System Icons 里的名字是 `calendar_month`。

## 改动

| 文件 | 改了什么 |
| --- | --- |
| `crates/fluent-components/src/breadcrumb.rs` | `BreadcrumbItem` 的 `icon` 字段从 `Option<FluentIcon>` 变成私有的 `Option<CrumbMark>`（`Glyph(FluentIcon)` / `Named(&'static str)`），新增 `icon_named`；渲染时两者共用同一槽位、尺寸、间距与染色 |
| `crates/fluent-components/src/breadcrumb/tests.rs` | 新增 `a_catalog_name_paints_the_icon_slot_like_a_builtin_glyph` |
| `crates/fluent-gallery/src/sections/controls.rs` | `trail` 闭包的 Projects 条目改用 `icon_named("calendar_month")` |
| `docs/subsystems/breadcrumb.md` | 新增“条目图标”一节，测试表补一行 |

`icon_named` 的名字不在 `fluent-icons` 目录里时画空（槽位留空），不回退到内置字形：
打错名字应该看见缺图，而不是悄悄变成另一个图标。

## 回归怎么证明

`a_catalog_name_paints_the_icon_slot_like_a_builtin_glyph` 开两个 300×120 的窗口，
一个用 `icon(FluentIcon::Home)`、一个用 `icon_named(...)`，从
`window.painted_monochrome_sprites()` 读出唯一那个精灵的 `[x, y, w, h]`（换算到逻辑
像素），要求两者逐项相差 < 0.5px；第三种情形换成目录里不存在的名字，要求一个精灵都
没有。目录名字和内置枚举在测试平台上画的是同一张 20px artwork，所以这条能证明"槽位
一致"，字形本身要靠看图。

**定向破坏**（逐条改坏、只跑目标测试、`finally` 还原）：

| 破坏 | 结果 |
| --- | --- |
| `icon_named` 忽略参数、原样返回 `self` | FAILED（0 passed; 1 failed） |
| `Icon::named` 对未知名字回退成 `FluentIcon::Home` | FAILED（0 passed; 1 failed） |
| 复原 | 11 passed（`cargo test -p fluent-components --lib breadcrumb --locked`） |

## 看图

```powershell
$env:FLUENT_GALLERY_SECTION='breadcrumb'
$env:FLUENT_GALLERY_APPEARANCE='light'
$env:FLUENT_GALLERY_SCREENSHOT='target\breadcrumb-icon.png'
cargo run -p fluent-gallery --features screenshot --locked
```

`screenshot written … after 3 frames`，1350×960 物理像素（150% 缩放）。三档面包屑都是
`Home > [日历图标] Projects > Fluent`，large 那行放大到 6 倍后与用户给的参考图同构：
圆角外框、顶行三个点、第二行两个点。medium/small 是同一字形在 16 / 12px 上的重新绘制。

## 检查结果

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0（仅三条既有 unused workspace dependency 警告：`anyhow` / `gpui_macros` / `tracing`） |
| `cargo test --workspace --locked` | 551 passed / 0 failed / 1 ignored（15 个测试二进制求和） |
| `cargo doc --workspace --no-deps --locked` | 0 |
| `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery --locked` | 0 |

## 未验证

- 只看了 light 主题的截图；dark / high-contrast 下的染色由既有
  `hovering_a_crumb_tints_its_icon` 覆盖，没有单独截图。
- 真实读屏软件没有跑，无障碍结构未变，仍是 `Navigation → List → ListItem → Link`。
- 12px 那一档的字形细节靠 1350px 宽截图无法逐像素判断，只能确认"有图标且位置正确"。

## 截图对比复修：悬停或按下时切换实心字形

本轮基准是 `9ad36ba`，保留工作区中已做的目录图标接线。用户提供的两张悬停图里，
两枚日历都已是品牌蓝色；官方的底板是实心的，图库还是线框。因此问题是字形状态，不是再次调整颜色。
[官方 Breadcrumb 尺寸示例](https://storybooks.fluentui.dev/react//llms/components-breadcrumb.txt)
的 `Item 2` 使用 `bundleIcon(CalendarMonth20Filled, CalendarMonth20Regular)`；
[上游 subtle 按钮样式](https://unpkg.com/@fluentui/react-button@9.7.1/lib/components/Button/useButtonStyles.styles.js.map)
按状态显示相应 SVG。截图来自不同条目，不用文字长度或裁剪高度推断组件规格变化。

- `BreadcrumbItem::icon_named_bundled` 是显式选择：可点时 Regular → Filled → Regular，
  按下继续用 Filled；两个状态使用同一槽位，继续取各自的品牌色。只有一种内嵌字形时沿用该字形；
  两种都不存在时不画图标。静态 `icon` / `icon_named`、当前项、禁用项和无回调项不获得这个交互。
- 图库三档 `Projects` 都使用配对日历；未改原有布局、分隔符、焦点、链接语义或静态基线夹具。
  `Button` 仍接收单个图标；本轮不改变通用图标选择，不升级依赖、不改生成物。
- 红灯：配对 API 暂时仍画 Regular 时，`a_bundled_calendar_uses_filled_artwork_only_during_interaction`
  在 Small 的第一次 hover 就失败，实际 SVG atlas tile 与 Filled 参照不同。绿灯：恢复字形切换后，
  12 个组件用例和 9 个 spec 用例通过。新用例用两张独立目录参照 SVG 比对实际绘制，检查三档尺寸的
  悬停/按下/释放/移出、品牌色、几何不动，以及单字形和禁用条目不切换。此前的跨主题染色用例仍保留。

### 本轮验证结果

Windows x64，Rust / Cargo 1.98.0；最终未提交工作区，基准 `9ad36ba`。

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo test --workspace --locked` | 552 通过，0 失败，1 忽略（既有 Tooltip doctest） |
| `cargo doc --workspace --no-deps --locked` | 通过；既有目录文档警告未处理 |
| `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check` | 通过 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 通过，覆盖 34 个 Windows/light 静态夹具；无重录 |
| `cargo deny check` | 未通过：沙箱内 advisory 数据库锁是只读路径，未进入审计；发布前在可写环境重跑 |

Windows 原生绘制另外以临时窗口检查：Light、150% DPI、Medium、reduced motion，真实
Windows GPU surface 经 `render_to_image` 捕获 390×180 物理像素。正常 GPUI 路径注入
鼠标移动、按下、释放和移出事件；图中分别是灰色线框、品牌蓝实心、深一档品牌蓝实心、
恢复灰色线框，静息和移出截图 SHA-256 一致。临时探针源码已从 Gallery 示例目录清理。
完整日志与截图留在本地 `target/breadcrumb-bundle-*.log` / `target/breadcrumb-bundle-*.png`。
未验证实体鼠标输入、其他 DPI、原生深色/高对比度、macOS/Linux 或真实读屏；交互字形和主题色
分别由 GPUI 用例覆盖。
