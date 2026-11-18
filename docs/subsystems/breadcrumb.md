# Breadcrumb 专题

Trail of crumbs that ends on the current page: `Home > Projects > Fluent`. This
page answers "why does my crumb look or behave wrong" without re-reading the
component.

## 阅读顺序

1. `crates/fluent-core/src/spec/breadcrumb.rs` —— 尺寸、内边距、颜色、字重。
2. `crates/fluent-components/src/breadcrumb.rs` —— 结构、指针、无障碍发布。
3. `crates/fluent-components/src/breadcrumb/tests.rs` —— 行为回归。
4. `docs/validation/breadcrumb-2026-11-17.md` —— 本次交付的实测数字。

## 规格来源

`@fluentui/react-breadcrumb@9.4.8`，四个样式文件：

| 来源 | 取到的值 |
| --- | --- |
| `BreadcrumbButton/useBreadcrumbButtonStyles.styles.js` | 高度 24 / 32 / 40；内边距 `spacingHorizontalSNudge`（6px），`large` 起 `spacingHorizontalS`（8px）；`borderRadiusMedium`；`min-width: unset`；当前项 `fontWeightSemibold` 且 hover/pressed 都不上色；图标与文字间距 `spacingHorizontalXS`（4px），图标 12 / 16 / 20 |
| `BreadcrumbItem/useBreadcrumbItemStyles.styles.js` | `display:flex; align-items:center; colorNeutralForeground2; text-wrap:nowrap` |
| `BreadcrumbDivider/useBreadcrumbDividerStyles.styles.js` | 分隔符 12 / 16 / 20，自身没有外边距 |
| `Breadcrumb/useBreadcrumbStyles.styles.js` | 列表 `display:flex; align-items:center`，无列表符号、无内外边距 |

`useBreadcrumbButton.js` 还把按钮定为 `appearance: 'subtle'`、`shape: 'rounded'`，
当前项写 `aria-current="page"` 与 `aria-disabled="true"`。
图标的交互色还来自它调用的 [`@fluentui/react-button@9.7.1` subtle 样式](https://unpkg.com/@fluentui/react-button@9.7.1/lib/components/Button/useButtonStyles.styles.js)：
文字用 `colorNeutralForeground2Hover` / `colorNeutralForeground2Pressed`，图标分别用
`colorNeutralForeground2BrandHover` / `colorNeutralForeground2BrandPressed`，不能只看图标的基础继承规则。

## 状态归属

组件没有“当前选中”的受控/非受控模型；仅保留 hover、pressed 和焦点句柄等交互状态，
当前页由调用方用 [`BreadcrumbItem::current`] 标出来。`Breadcrumb::new` 要求的
`id` 只用于派生元素 id（`{id}-trail`、`{id}-slot-{i}`、`{id}-divider-{i}`、
`{id}-crumb-{i}`、`{id}-focus-{i}`），因此同一页可以放两条 trail 而不撞无障碍节点。

## 指针与焦点

- 可点的条目是一个带 `Role::Link` 的 div：`tab_stop(true)` + `track_focus`，
  所以每个可点条目是独立的 Tab 停点（上游是 `<a>`/`<button>`，一致）。
- 悬停/按下用 `subtleBackgroundHover` / `subtleBackgroundPressed`；文字保持中性色，
  分别取 `neutralForeground2Hover` / `neutralForeground2Pressed`。
- 图标独立取 `neutralForeground2BrandHover` / `neutralForeground2BrandPressed`，
  light/dark 下呈品牌蓝色，high-contrast 下遵循主题自己的品牌前景 token。
  GPUI SVG 要显式传色，所以两个 keyed 标志记录 hover/pressed
  （`{id}-hover-{i}`、`{id}-press-{i}`），按 `pressed > hovered > rest` 分别算出
  文字与图标前景，给 `.text_color(...)` 和 `Icon::color(...)`；状态变化时重绘。
  `BreadcrumbColors::hover_icon_foreground` / `pressed_icon_foreground` 独立于文字色。
  回归 `breadcrumb::tests::hovering_a_crumb_tints_its_icon` 遍历三主题和三尺寸，
  直接对照主题品牌 token 检查实际 SVG 的静息、悬停、按下、释放及移出颜色；分隔符保持中性。
  Gallery 的 Projects 图标项也绑定了示例回调，避免被当作无交互的静态项。
- 焦点环只在键盘焦点上出现：`focus_visible` + 内阴影 2px `strokeFocus2`，
  只绘制内阴影，不在获得焦点时新增边框，因此条目内容与相邻分隔符不会移动。
- 左键在条目外释放也会清除 pressed 标志；拖出后的释放取消回调，下一次点击仍可正常激活。
- 当前项与禁用项都不是 Tab 停点，不响应点击，也不上 hover 色；禁用项用
  `neutralForegroundDisabled`。

## 条目图标

上游的 `icon` 属性接收任意 React 节点；这里给两条路，二选一：

| 写法 | 取到的字形 | 用途 |
| --- | --- | --- |
| `BreadcrumbItem::icon(FluentIcon)` | 组件内置的二十个枚举字形 | 组件自己常用的图标 |
| `BreadcrumbItem::icon_named("calendar_month")` | `fluent-icons` 目录里的任意名字（2,994 个，见 [图标专题](icons.md)） | 产品要一个不在枚举里的字形 |

两者画进同一个槽位：同样的 `metrics.icon_size`（12 / 16 / 20）、同样的
`metrics.icon_gap`（4px）间距、同样的 hover/press 染色。`icon_named` 收到目录里
不存在的名字时**画空、槽位留空**，而不是回退到某个内置字形——打错字时应该看见
缺图，而不是误以为自己用的是另一张图。回归
`breadcrumb::tests::a_catalog_name_paints_the_icon_slot_like_a_builtin_glyph`
比对两种写法画出的精灵位置与尺寸，并要求未知名字一个都不画。

图库的三个尺寸（`crates/fluent-gallery/src/sections/controls.rs` 的 `trail`）用的是
`icon_named("calendar_month")`，所以同一张图会随尺寸重新绘制，而不是缩放。

## 无障碍

结构是 `Navigation`（`aria_label` 默认 `Breadcrumb`，可用
`accessibility_label` 改）→ `List` → 每条一个 `ListItem` → 可点条目 `Link`
带 `aria_label`。分隔符包在 `aria_hidden(true)` 的容器里，读屏不会念出箭头。

**已知缺口**：本快照的 `gpui::Div` 没有 `aria_current`，当前项因此只能靠字重与
"不可聚焦、不可点"来表达，读屏听到的是一个普通文本节点而不是"当前页"。这一条
记在 `docs/a11y-checklist.md` 的缺口表里，等 GPUI 提供 `aria-current` 再补。

## 与上游的差异

1. **不复用 `Button`**：`crate::Button` 保留 Fluent 的 64 / 96 DIP 最小宽度，
   而上游面包屑是 `min-width: unset`。用 Button 会让"Home > …"比设计宽出一截，
   所以条目是自绘的可聚焦 div。
2. **没有 `aria-current`**：见上。
3. **没有 RTL 镜像**：上游靠 `expandIconPosition` 与逻辑属性处理方向，这里
   分隔符固定是 `ChevronRight`，横排也不会反向；`Breadcrumb::divider` 可以换成
   别的图标，但不会自动翻转。

## 验证入口

```powershell
cargo test -p fluent-core --lib spec::breadcrumb --locked
cargo test -p fluent-components --lib breadcrumb --locked
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

| 测试 | 证明什么 |
| --- | --- |
| `spec::breadcrumb::the_three_sizes_match_the_upstream_button_scale` | 24/32/40 与字号、行高 |
| `spec::breadcrumb::the_padding_grows_only_at_the_large_size` | 6/6/8 内边距 |
| `spec::breadcrumb::the_current_crumb_is_the_only_semibold_one` | 当前项字重 |
| `breadcrumb::tests::a_hovered_crumb_paints_a_fill_as_tall_as_its_size` | 三种尺寸的悬停块真的按尺寸绘制 |
| `breadcrumb::tests::hovering_a_crumb_tints_its_icon` | 三主题 × 三尺寸下图标独立使用品牌交互色，释放/移出恢复，分隔符不被染色 |
| `breadcrumb::tests::a_catalog_name_paints_the_icon_slot_like_a_builtin_glyph` | 目录名字与内置枚举画在同一槽位（位置/尺寸差 < 0.5px），未知名字不画 |
| `breadcrumb::tests::clicking_a_crumb_runs_its_handler` | 点击真的触发回调 |
| `breadcrumb::tests::releasing_outside_a_crumb_clears_its_pressed_foreground` | 拖出释放恢复图标颜色，取消回调且下次点击正常 |
| `breadcrumb::tests::keyboard_focus_paints_a_ring_without_moving_the_trail` | 三种尺寸首帧坐标不变，键盘激活一次，仍绘制 2px 内焦点环 |
| `breadcrumb::tests::the_current_crumb_ignores_clicks_and_never_lifts` | 当前项不可点、无 hover/pressed |
| `breadcrumb::tests::a_disabled_crumb_ignores_clicks` | 禁用项不响应 |
| `breadcrumb::tests::a_trail_publishes_a_navigation_list_with_one_item_per_crumb` | 无障碍结构：2 个 Navigation、2 个 List、5 个 ListItem、3 个 Link |
| `breadcrumb::tests::the_divider_is_hidden_from_the_tree` | 箭头不进无障碍树 |

基线：`crates/fluent-gallery/tests/baselines/windows/light-breadcrumb-medium.png`
（夹具 `breadcrumb-medium`，420×96 逻辑像素）。
