# 图标

阅读顺序：先看 `crates/fluent-icons/src/lib.rs` 的 crate 文档，再看下面的目录层与生成链，
最后看 `crates/fluent-components/src/icon.rs` 的绘制。

## 来源

`microsoft/fluentui-system-icons`（MIT）。仓库不手抄 SVG：`scripts/snapshot-icons.mjs` 是唯一
联网点，它把上游文件原样抓下来写进 `vendor/`（Checkbox 勾号例外地写进组件目录），其余环节都在
本地、可离线复现。

几种快照：

| 文件 | 内容 | 生成器 |
| --- | --- | --- |
| `vendor/icons.json` | 组件实际用到的图标，20px 的 regular / filled SVG 字节 | `cargo xtask gen-icons` |
| `vendor/icon-catalog.json` | 全部图标的名字与可用尺寸（只有元数据，没有字节） | `cargo xtask gen-icon-catalog` |
| `vendor/icon-svg-20.json` + `crates/fluent-icons/data/icons-20.bin` | 每个有 20px 版本图标的 20px 字节（索引 + 连续 blob） | `cargo xtask gen-icons-all` |
| `crates/fluent-components/src/selection/checkmark/*.svg` | Checkbox 勾号的两张分档原图（12px / 16px filled） | `node scripts/snapshot-icons.mjs --checkmark-marks` |

第四项是**组件私有资产**，不是共享图标表的一部分：Checkbox 按框尺寸换图（16px 框用
`Checkmark12Filled`，20px 框用 `Checkmark16Filled`），因此不能复用只有 20px 字节的 `Icon`
再缩放。脚本把上游文件原样写进组件目录，`checkmark.rs` 用 `include_bytes!` 编进去，MIT 归属
（`LICENSE`、`README.md`）就放在同一目录；20px 图标表、`Icon` 的默认行为与 ABI 都不受影响。

尺寸以位掩码存放：`CatalogEntry` 的 `regular` / `filled` / `color` 三个 `u8`，第 `i` 位对应
`SIZES[i]`（`10, 12, 16, 20, 24, 28, 32, 48`）。掩码比 `Vec<u16>` 更省，切换成 `u16` 掩码需要
先把 `SIZES` 扩到 16 档以上。

## 查询

```rust
let entry = fluent_icons::find("access_time").expect("a Fluent icon");
entry.name;                                  // "Access Time"
entry.has_size(IconStyle::Regular, 20);      // 这一档是否存在
entry.sizes(IconStyle::Regular).collect();   // 升序，只含存在的档位
entry.best_size(IconStyle::Regular, 13);     // 不小于 13 的最小档，没有则最大档
entry.has_color();                           // 是否有彩色版
```

`CATALOG` 按 `snake` 排序，`find` 用二分；名字是 snake_case 且大小写敏感，与
`FluentIcon::name()` 一致。这份数据只回答"有没有、几档"，不等于"字节已内嵌"——
目前内嵌的仍是 `scripts/snapshot-icons.mjs` 里列出的那批图标。

## 全量字节

`icons-20.bin` 是 2,889 个图标的 20px `regular` + `filled` SVG 首尾相接（7.29 MB），索引在
`vendor/icon-svg-20.json` 里记 `(offset, length)`，生成器把它编成 `all.rs` 的 `ALL` 表，
并用 `include_bytes!` 带上 blob。查一个名字的字节：

```rust
fluent_icons::svg("arrow_left", IconStyle::Regular) // Some(&'static [u8])
```

组件层因此可以按名字画任意图标，不需要为每个图标加一个枚举分支：

```rust
Icon::named("arrow_left").size(px(20.)).color(theme.tokens().color.neutral_foreground_1)
```

只有 20px 有字节：其余档位（10/12/16/24/28/32/48）上游是各自重绘的图形，本库按需缩放
20px，观感会与上游该档有差别——这是当前有意的取舍，逐档快照留待需要时再加。唯一的例外是
上面那两张 Checkbox 勾号资产：它们是组件私有的逐档原图，不进 `icons-20.bin`，也不改变按名字
查询的行为。

名字不在目录里、或没有 20px 版本的，`Icon::named` 什么都不画（不是占位方块），
`fluent_icons::svg` 返回 `None`，`find` 返回 `None`。

## 绘制

`Icon` 把 SVG 字节交给 `svg().data(..)`，GPUI 按 `paint_svg(bounds, path, data,
transformation, color, cx)` 画成单色精灵：文件自带的 `fill="#212121"` 会被 `Icon::color`
覆盖，所以悬停、禁用、当前项都能换色而不换资源。旋转走 `with_transformation`，因为 GPUI
的布局元素没有 `transform`。

## 已知限制

- 目录 2,994 个名字里，2,889 个有 20px 字节可画；其余 105 个上游只出了别的档位。
- 内嵌字节让库体积增加 7.29 MB，换来"按名字即画"；不接受这个体积时只能退回枚举那 20 个。
- 每个图标的上游尺寸档位不同（平均 3.35 档），把 20px 的图缩到 12px 或 32px 会失真，这正是
  面包屑在 12/16 上比上游模糊的原因；Checkbox 勾号是唯一已改成逐档原图的例外。
- 没有 weight / grade / optical size 轴：那是 Material Symbols 变量字体的概念，
  Fluent System Icons 是离散 SVG，只有 regular / filled / color 三种风格。
