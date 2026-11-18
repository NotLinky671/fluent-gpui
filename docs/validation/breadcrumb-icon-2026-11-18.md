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
