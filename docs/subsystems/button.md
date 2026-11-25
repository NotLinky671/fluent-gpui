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

## 图标染色

上游把"图标颜色"与"文字颜色"分开写了一个特例：只有 subtle 的图标在悬停/按下时换成品牌色，
其余外观（secondary、outline、primary、transparent）的图标始终跟随标签色。

`useButtonStyles.styles.js` 里 subtle 的三条规则：

```css
/* subtle 的根：悬停时文字变成中性前景 2 的悬停色 */
.root:hover                      { color: var(--colorNeutralForeground2Hover); }
/* 同一外观下的图标：悬停换成品牌悬停色，按下换成品牌按下色 */
.root:hover .fui-Button__icon             { color: var(--colorNeutralForeground2BrandHover); }
.root:hover:active .fui-Button__icon      { color: var(--colorNeutralForeground2BrandPressed); }
```

差值体现在 spec 上：`ButtonSpec` 除了 `rest`/`hover`/`pressed`/`disabled` 的前景，还带
`icon_hover` 与 `icon_pressed` 两个字段。subtle 取 `neutral_foreground_2_brand_hover` /
`…_brand_pressed`，其余外观直接等于 `hover.foreground` / `pressed.foreground`——所以
"是否需要单独染色"是 spec 的一个结论（两字段与文字色是否相同），不是组件里的外观分支。

组件只在需要时给图标显式 `.color()`，并用 `motion::state_color` 过渡，与标签色的淡入同拍；
禁用态优先取 `disabled.foreground`。不需要染色的外观完全不设色，图标继续从
`window.text_style().color` 继承。这与上游的 `!important` 优先级等价，代价是 subtle 按钮上
调用方对文字颜色的覆盖不会传到图标（上游同样忽略）。

回归：spec 侧 `only_a_subtle_button_brands_its_icon` 固定两种取值关系，窗口侧
`button::icon_brand_tests` 量出静止/悬停/按下三次绘制的精灵颜色，并用 secondary 作对照，
证明这不是"图标一律品牌色"。

## 两种半边的几何

`SplitButton` 的两个半边是同一个 `Button`，靠 `rounded_tl/tr/bl/br` 与
`border_l(px(0.))` 拼成一体：

```text
messages: primary (rounded_tl/bl) | arrow (rounded_tr/br, border-left 0)
          └── 两半同高，下限 control_height = padding_y*2 + line_height + border*2
              (small 24 / medium 32 / large 40)
```

两半都使用 `min_h(control_height)` 设定下限，因为它们高度的来源不同：

- 箭头没有文字，使用 12 px（小/中）或 16 px（大）的 chevron 和 24 px 最小宽度；
  `min_h` 提供与主半相同的控件高度下限。
- 主半相反：它的高度来自**标签字体的行盒**，不是 token 里的 `line_height`。
  实测（原生截图，1.5 倍缩放）medium 主半只有 30.67 px、箭头 32 px，
  接缝处上下各露一级 2 物理像素的台阶——就是用户截图里那条缝。

多行标签会把这一行撑高。`SplitButton` 让横向 flex 的交叉轴拉伸穿过
[Button 的测量包装层](../../crates/fluent-components/src/button.rs)和
[Popover 的菜单触发器包装层](overlays.md#坐标与时序约束)，直到真正绘制并响应点击的两个半边。
箭头宽度不随高度变；菜单面板不参与这行的布局，并在 prepaint 读取拉伸后的锚点。
这条接线只由 `SplitButton` 启用，不改变单独使用的 `Button`、`MenuTrigger` 或 `Popover` 的布局。

回归分别覆盖单行两半等于 `control_height`、标签从单行变多行时两半同帧贴齐且仍可分别点击、
以及菜单打开后随标签缩回单行重新定位。测试字体的行盒与真实字体并不相同；
Windows 像素基线分别检查单行关闭、单行打开和多行打开的实际绘制。

### 官方单行展开示例

[官方 SplitButton 示例](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/react-components/react-button/stories/src/SplitButton/SplitButtonDefault.stories.tsx)的 `Accept` 是单行。菜单默认落在按钮下方一个锚点间隙（4px，与库内其它菜单共用 `PopoverSpec::anchor_gap`）、右缘与箭头右缘对齐（`below-end`）；下方放不下且上方放得下时改到上方。
Primary 的分隔线使用 `neutral_stroke_on_brand`，展开态只给箭头半边换色；悬停、按下和禁用仍优先使用各自的色板。
纯文本动作菜单最小宽度 138 px，不留空白图标列；包含图标、选中标记、副文案或子菜单的内容仍用常规菜单布局。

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
| 单行展开态：分隔线、箭头色板、紧凑菜单与按钮留 4px 间隙并右对齐 | 同文件的 `open_primary_split_matches_the_painted_below_end_example`；[Windows 像素基线](../../crates/fluent-gallery/tests/baselines/windows/light-split-button-open.png) |
| 多行等高、扩出的区域可点击、菜单同帧重新锚定 | 同文件的 `the_arrow_stretches_and_stays_clickable_when_the_label_grows` |
| 真字体下多行接缝与打开的菜单 | [Windows 像素基线](../../crates/fluent-gallery/tests/baselines/windows/light-split-button-multiline.png)（fixture `split-button-multiline`） |

```text
cargo test -p fluent-core --lib spec::button --locked
cargo test -p fluent-components --lib button::variant_tests --locked
cargo test -p fluent-components --lib split_button --locked
```

## 已知限制

- 没有 `aria-pressed`（见上）。
- Compound 的图标是普通图标槽位放大到 40 px，不是上游的"应用磁贴"；上游允许任意图片，
  本版只接 `FluentIcon` 或目录名字。
- 没有实现 Fluent 页面的布局规则检查（"一个布局只放一个 primary"），那是使用约定。
