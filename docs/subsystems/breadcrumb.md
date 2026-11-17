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

## 状态归属

组件**无内部状态**：trail 是纯展示，面包屑没有"当前选中"这种受控/非受控模型，
当前页由调用方用 [`BreadcrumbItem::current`] 标出来。`Breadcrumb::new` 要求的
`id` 只用于派生元素 id（`{id}-trail`、`{id}-slot-{i}`、`{id}-divider-{i}`、
`{id}-crumb-{i}`、`{id}-focus-{i}`），因此同一页可以放两条 trail 而不撞无障碍节点。

## 指针与焦点

- 可点的条目是一个带 `Role::Link` 的 div：`tab_stop(true)` + `track_focus`，
  所以每个可点条目是独立的 Tab 停点（上游是 `<a>`/`<button>`，一致）。
- 悬停/按下用 `subtleBackgroundHover` / `subtleBackgroundPressed`，前景同时从
  `neutralForeground2` 走到 `neutralForeground1`（上游 subtle 按钮的行为）。
- **图标与文字一起变色**：上游图标继承 `color`，所以整条跟着前景走。GPUI 的
  `.hover()`/`.active()` 是绘制期补丁，图标（SVG）在构建时就已经定了颜色，
  光靠继承只会让文字变色。因此每个可点条目用两个 keyed 标志记录 hover/pressed
  （`{id}-hover-{i}`、`{id}-press-{i}`），渲染期按状态算出前景色，再同时给
  `.text_color(...)` 和 `Icon::color(...)`；状态变化时 `cx.notify()` 重绘。
  回归：`breadcrumb::tests::hovering_a_crumb_tints_its_icon`（读
  `painted_monochrome_sprites` 的颜色，悬停要到 `hover_foreground`、按下要到
  `pressed_foreground`）。
- 焦点环只在键盘焦点上出现：`focus_visible` + 内阴影 2px `strokeFocus2`，
  与 `Button`、`Accordion` 的写法一致。
- 当前项与禁用项都不是 Tab 停点，不响应点击，也不上 hover 色；禁用项用
  `neutralForegroundDisabled`。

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
| `breadcrumb::tests::hovering_a_crumb_tints_its_icon` | 悬停/按下时图标与文字同时换前景色 |
| `breadcrumb::tests::clicking_a_crumb_runs_its_handler` | 点击真的触发回调 |
| `breadcrumb::tests::the_current_crumb_ignores_clicks_and_never_lifts` | 当前项不可点、无 hover/pressed |
| `breadcrumb::tests::a_disabled_crumb_ignores_clicks` | 禁用项不响应 |
| `breadcrumb::tests::a_trail_publishes_a_navigation_list_with_one_item_per_crumb` | 无障碍结构：2 个 Navigation、2 个 List、5 个 ListItem、3 个 Link |
| `breadcrumb::tests::the_divider_is_hidden_from_the_tree` | 箭头不进无障碍树 |

基线：`crates/fluent-gallery/tests/baselines/windows/light-breadcrumb-medium.png`
（夹具 `breadcrumb-medium`，420×96 逻辑像素）。
