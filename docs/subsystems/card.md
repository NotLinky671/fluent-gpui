# Card 专题

Card 是承载"单一对象"的容器：一个 preview、一个 header、一段正文、一个 footer，外观分 filled / filled-alternative / outline / subtle，可交互、可选中、可禁用。
样式计算在 [`crates/fluent-core/src/spec/card.rs`](../../crates/fluent-core/src/spec/card.rs)，布局、指针/键盘模型与焦点环在 [`crates/fluent-components/src/card.rs`](../../crates/fluent-components/src/card.rs)。

## 取值来源

数值取自 `@fluentui/react-card@9.7.4` 的 `useCardStyles.styles.js`，并在 Fluent 2 文档页上用真实渲染复核（medium 卡片实测 `padding: 12px; gap: 12px; border-radius: 4px`、`box-shadow: rgba(0,0,0,0.12) 0 0 2px, rgba(0,0,0,0.14) 0 2px 4px`、`::after` 为 `1px solid rgba(0,0,0,0)`，即 filled 卡没有可见描边）。

| 尺寸 | padding / gap | 圆角 |
|---|---|---|
| `Small` | 8 | 2（`radius.small`） |
| `Medium` | 12 | 4（`radius.medium`） |
| `Large` | 16 | 6（`radius.large`） |

| 外观 | 静止 | hover | pressed | selected |
|---|---|---|---|---|
| `Filled` | `neutral_background_1` + `shadow4` | `…1Hover` + `shadow8` | `…1Pressed` | `…1Selected`（hover 也保持） |
| `FilledAlternative` | `neutral_background_2` + `shadow4` | `…2Hover` + `shadow8` | `…2Pressed` | `…2Selected` |
| `Outline` | 透明底 + `neutral_stroke_1` 描边 | `transparent_background_hover` + `…stroke_1_hover` | `…_pressed` | 透明底 + `…stroke_1_selected` |
| `Subtle` | `subtle_background`、无阴影 | `…Hover` | `…Pressed` | `…Selected` |

禁用压过一切状态：`neutral_background_disabled` 底、`neutral_foreground_disabled` 字、`shadow2`、`neutral_stroke_disabled` 描边；`Outline` 例外地保留透明底。

## 结构

- `Card::new(id)` 后按需要挂 `header(CardHeader)`、`preview(CardPreview)`、`child(..)`（正文）、`footer(CardFooter)`、`floating_action(..)`。槽位顺序即插入顺序，所有槽位都可选。
- `CardHeader` 是 `image + (title / description) + action` 的一行；`CardFooter` 是 `children + action`，`action` 用 `margin-left:auto` 推到尾部。
- **preview 出血**：`spec::card::preview_bleed(padding, orientation, first, last)` 给出负 margin。vertical 卡左右各 `-padding`、第一个再 `-top`、最后一个再 `-bottom`；horizontal 卡上下各 `-padding`、第一个 `-left`、最后一个 `-right`。卡片自身 `overflow: hidden` 负责裁掉越界部分，所以 preview 要贴边就得先出血。
- horizontal 卡的根是 `flex_row` + `items_stretch`，非 preview 槽收进一个 `flex_col` + `justify_center` 的列；这样 preview 能长到整卡高度，文字仍然垂直居中。

## 状态归属

| 状态 | 归属 | 说明 |
|---|---|---|
| `selected` | 调用方 | 受控；点击/键盘只通过 `on_select(next)` 请求，卡片从不自己翻转 |
| `interactive` / `selectable` | 调用方 | 决定卡片是否可点、是否发布 `CheckBox` 与 `aria_toggled` |
| `disabled` | 调用方 | 可点性、hover/press 跟踪与色板一起关掉 |
| hover / press | 组件 | 每个实例一个 keyed flag，重绘不丢 |
| 焦点 | 组件 | `use_keyed_state` 里的 `FocusHandle`；只有 `interactive`/`selectable` 且未禁用的卡片才注册 Tab stop |

## 焦点环

上游用 `::after` 画 1px 描边，focus-visible 时换成 2px `colorStrokeFocus2`、内缩 2px。本快照的 GPUI 把 border 画在子元素**之前**，preview 一旦出血就会盖住它，所以：

- 1px ring 是**最后一个子元素**（`absolute` + `size_full` + 同圆角 + 透明或中性描边），画在内容之上；
- 焦点环由 `canvas` 在最上层画：`focus.is_focused(window) && window.last_input_was_keyboard()` 时用 `paint_quad` 画 2px `colorStrokeFocus2`、圆角与卡片一致。
- 焦点环**不能**做成 `track_focus` 的 `absolute` 子元素：`vendor/gpui-pre/src/elements/div.rs` 的 `paint_mouse_listeners` 会给每个 track 了 handle 的元素注册"鼠标按下移焦"，而这个子元素铺满整张卡，于是在 header/footer 的按钮收到按下之前就把焦点抢到卡片上。`canvas` 不进入 hitbox 链，既保留层级（画在出血的 preview 之上），又不干扰子控件。
- Tab 注册：只有 `live`（`interactive` 或 `selectable`，且未禁用）的卡片才 `track_focus` + `tab_stop(true)`；焦点 handle 同时 `tab_stop(live)`，纯展示与禁用卡因此既不进 Tab 序，也不会抢走调用方已有的焦点。

## 子控件与激活

- header/footer 的 `action` 与 `floating_action` 都经 `action_zone(..)` 包裹：在指针按下的冒泡阶段 `stop_propagation`，因此点这些按钮不会点亮卡片的 pressed、也不会触发卡片的 `on_click`/`on_select`。键盘激活走焦点路径，不经过这层。
- 键盘激活不手写 `on_key_down`：GPUI 自己的 click 监听在元素聚焦时把一次完整的 Enter/Space 转成 `ClickEvent::Keyboard`，并且已经拒绝带修饰键的组合与按键重复（`pending_keyboard_down` 按 `focus_generation` 去重）。再写一份就会每次按两下。
- `on_click` 收到的是 GPUI 原始 `ClickEvent`：鼠标保留下按/抬起的坐标与修饰键，键盘保留键位与元素边界。
- 卡内按下、拖到卡外释放：`on_mouse_up` 要求指针仍在 hitbox 内，所以额外挂 `on_mouse_up_out` 清 pressed；下次移回是 hover 面，再点仍然命中。

## 无障碍

- 根发布 `role: Group`；`selectable` 时发布 `role: CheckBox` + `aria_toggled(true/false)`。
- `Card::accessibility_label` 用于给卡片一个名字（可选卡片应当给，否则读屏只听到"复选框"）。
- 上游在卡内藏一个真实 `<input type=checkbox>`；我们**不嵌套**可聚焦控件——卡片自身就是那个控件，否则一张卡会出现两个 Tab stop、两个复选框角色。
- 本快照没有 `aria_disabled`，禁用只体现在外观与不可聚焦上。

## 与上游的差异

1. 选择指示器：上游默认不画，需要更强提示时用 `floatingAction`；我们的示例同样不画，选中态只靠底面色（这是文档里写明的默认行为）。
2. 焦点环由 canvas 画在最上层而非 `::after` 伪元素，视觉一致、实现不同（用 canvas 是为了不进入 hitbox 链）。
3. `focusMode` 的焦点陷阱（`no-tab` / `tab-exit`）尚未实现：卡片是单个 Tab stop，Tab 直接离开。
4. 没有 `CardPreview` 的图片裁切策略（`object-fit` 等价物），由调用方给尺寸。

## 测试入口

```text
cargo test -p fluent-core --lib spec::card --locked
cargo test -p fluent-components --lib card::tests --locked
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

- spec 六条：尺寸表、medium 与实测一致、四种外观各自成对、选中在 hover 下保持、禁用压过一切、horizontal 出血在块轴。
- 组件十五条：表面圆角、preview 出血、可选中卡请求下一个值且不自己翻转、禁用不响应指针、hover 换面、焦点环只对键盘出现、`Outline` 有可见描边而 `Filled` 没有、可选卡发布 `CheckBox` + `toggled`，以及交互审核补充的七条：子控件激活隔离、纯展示卡不进 Tab 序、禁用卡保留原有焦点、拖出卡外取消按下、`ClickEvent` 原样送达、一次完整按键只激活一次、子按钮聚焦时按空格只激活按钮。
- 像素基线：`light-card-medium.png`、`light-card-selectable.png`（320×220 画布）。
