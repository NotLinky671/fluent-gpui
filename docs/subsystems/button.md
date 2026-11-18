# Button 族专题

Fluent 2 的 Button 页把按钮分成四类：单一动作的 `Button`、带两行文字的
`Compound button`、只是打开菜单的 `Menu button`、主操作加菜单的 `Split button`；
`Toggle button` 不是第五类，而是给前两者加一态行为。
本仓库对应三处实现：`crates/fluent-components/src/button.rs`（Button + Compound + Toggle）、
`crates/fluent-components/src/split_button.rs`（Split）、
`crates/fluent-components/src/menu.rs` 的 `MenuTrigger`（Menu button）。
样式全部在 `crates/fluent-core/src/spec/button.rs`，组件只负责绘制与事件。

## 状态归属

| 能力 | 谁持有状态 | 组件做什么 |
|---|---|---|
| `checked` | 调用方 | 只按传入值选色板；点击**不**翻转，回调里由调用方改自己的值 |
| Compound | 调用方 | `description` 只是第二行文字，同时把 `props.compound` 置真 |
| Split 的展开 | 非受控时组件（keyed `split-button-open-<id>`）；传 `open` 时调用方 | 箭头点击取反**屏幕上的值**再回调，不取反内部副本 |
| Menu 的展开 | 同上，`MenuTrigger` 一直由按钮自己翻 store | |

`checked` 不自己翻转，是 React `ToggleButton` 的契约：受控组件不能在被拒绝后
悄悄换状态。`Button::checked` 的文档里要求调用方在受控场景自己翻转。

## 上游取值

`@fluentui/react-button@9.11.3`：

- Compound 的 padding 是 `top x bottom x`：small 8/8/**10**/8、medium **14**/12/**16**/12、
  large **18**/16/**20**/16。标题 small+medium 用 `base300`、large 用 `base400`；
  副行 small+medium `base200`、large `base300`，`line-height: 100%`、regular 字重。
  副行颜色：secondary/outline/subtle 用 `colorNeutralForeground2`（hover/pressed 走
  `…2Hover`/`…2Pressed`），primary 全程 `colorNeutralForegroundOnBrand`，
  transparent 的 hover/pressed 用 `…2BrandHover`/`…2BrandPressed`，disabled 用
  `colorNeutralForegroundDisabled`。图标 40 px 见方、间距 `spacingHorizontalM` = 12。
- Split 的 root 是 `inline-flex` + `justify-content: stretch`；主半右两个角半径为 0，
  菜单半左边框宽 0、左两个角半径为 0、`min-width: 24px`；分隔线就是主按钮的右边框
  （primary 用 `colorNeutralStrokeOnBrand`）。聚焦时被聚焦那一侧的两个角归零。
- Toggle 的选中态来自 `useRootCheckedStyles` 的 `*Selected` 色板：secondary 底
  `neutral_background_1_selected`、字 `neutral_foreground_1_selected`；primary
  `brand_background_selected` + onBrand；subtle `subtle_background_selected` +
  `neutral_foreground_2_selected`；transparent `transparent_background_selected` +
  `neutral_foreground_2_brand_selected`；outline 透明底 + `neutral_foreground_1_selected`
  加粗边框。

本主题里 `neutral_foreground_1_selected` 与 `neutral_foreground_1` 取值相同、
`transparent_background_selected` 也仍是全透明，所以 **outline 的选中态在浅色主题下
与未选中完全相同**。这是上游行为，spec 测试用显式断言把它记下来，而不是假装有差别。

## 两种半边的几何

`SplitButton` 的两个半边是同一个 `Button`，靠 `rounded_tl/tr/bl/br` 与
`border_l(px(0.))` 拼成一体：

```text
messages: primary (rounded_tl/bl) | arrow (rounded_tr/br, border-left 0)
          └── 同一个高度 control_height = padding_y*2 + line_height + border*2
              (small 24 / medium 32 / large 40)
```

两半都必须用 `min_h(control_height)` 钉住，缺一不可，因为它们高度的来源不同：

- 箭头没有文字，高度只由图标决定（20 px 图标 + 上下 5 px + 边框 = 32 px），
  `min_h` 在小/大档上是把它固定到控件高度。
- 主半相反：它的高度来自**标签字体的行盒**，不是 token 里的 `line_height`。
  实测（原生截图，1.5 倍缩放）medium 主半只有 30.67 px、箭头 32 px，
  接缝处上下各露一级 2 物理像素的台阶——就是用户截图里那条缝。

回归分两层：绘制四元组断言 `arrow.x == primary.x + primary.w`、两半 `y`/`h` 相等且都等于
`control_height`（`the_two_halves_are_flush`、`both_halves_keep_the_control_height`，测试字体实测 96×32 + 32×32）；
但测试字体的行盒恰好等于 token，所以“主半偏矮”只有真字体能看见——像素基线
`crates/fluent-gallery/tests/baselines/windows/light-split-button.png`（fixture `split-button`）
才是兜住这条缝的那一层：去掉主半的 `min_h` 会让它差 820 px（2.531%），
差异集中在 y=67/68 那条底边。

## 无障碍

- 本快照的 `gpui::Div` 没有 `aria-pressed`，toggle 的"开/关"无法作为状态发布；
  只能由调用方把它写进 `accessibility_label`（画廊示例用 "Bold, on"/"Bold, off"）。
- Split 的两个半边都是可聚焦按钮，箭头默认标签是 "More options"（`menu_accessibility_label`
  可改），主半用调用方给的 `accessibility_label`。
- 页面要求"禁用按钮用 tooltip 说明原因"，这一点由调用方组合 `disabled(true)` 与
  `tooltip(..)` 完成，组件不代劳。
- 页面要求 split 菜单项省略主操作动词时用 `aria-describedby` 补全；本版没有这个接口，
  所以菜单项要写全（"Accept in person" 而不是 "In person"）。

## 测试入口

| 断言 | 测试 |
|---|---|
| 选中态换成 `*Selected` 色板，outline 无差异 | `crates/fluent-core/src/spec/button.rs` 的 `a_checked_toggle_moves_to_the_selected_palette` |
| Compound 的上下 padding 与两行高度 | 同文件的 `a_compound_button_pads_two_lines_like_the_stylesheet` |
| primary 的副行用 onBrand | 同文件的 `a_compound_primary_writes_its_second_line_on_brand` |
| 选中态真的换了底色（绘制层） | `crates/fluent-components/src/button/variant_tests.rs` 的 `a_checked_toggle_paints_the_selected_surface` |
| 点击不自己翻转 | 同文件的 `clicking_a_toggle_leaves_the_state_to_its_caller` |
| Compound 比单行高 | 同文件的 `a_compound_button_stands_two_lines_tall` |
| 两半紧贴、高度一致 | `crates/fluent-components/src/split_button/tests.rs` 的 `the_two_halves_are_flush` |
| 两半都等于控件高度（小/中/大） | 同文件的 `both_halves_keep_the_control_height` |
| 接缝在真字体下不跳 | 像素基线 `crates/fluent-gallery/tests/baselines/windows/light-split-button.png`（fixture `split-button`） |
| 只有箭头开菜单 | 同文件的 `only_the_menu_half_opens_the_menu` |

```text
cargo test -p fluent-core --lib spec::button --locked
cargo test -p fluent-components --lib button::variant_tests --locked
cargo test -p fluent-components --lib split_button --locked
```

## 已知限制

- 没有 `aria-pressed`（见上）。
- Compound 的图标是普通图标槽位放大到 40 px，不是上游的"应用磁贴"；上游允许任意图片，
  本版只接 `FluentIcon` 或目录名字。
- Split 的箭头宽度由 `icon_only` 的最小宽度决定（32 px），不是上游的 `min-width:24px`
  加上内容；窄到 24 px 会小于我们的最小点击区，故保留 32。
- 没有实现 Fluent 页面的布局规则检查（"一个布局只放一个 primary"），那是使用约定。
