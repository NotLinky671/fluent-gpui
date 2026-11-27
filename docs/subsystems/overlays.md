# 浮层：实际路径、同帧定位与关闭语义

先从[子系统导航](README.md)确认问题类型；公共能力与限制见[中文说明](../../README.zh-CN.md#已知限制)和[英文说明](../../README.md#known-limitations)。
本页记录当前实现机制与验证边界，不是本次测试通过记录。旧的“Popover 是 gpui-base 薄包装”假设不再适用。

## 入口与职责

| 入口 | 实际路径 | 不应混同的能力 |
|---|---|---|
| `Button::tooltip` | Button 测量触发器并向根级 gpui-base `TooltipOverlay` 发送请求 | 不等于 GPUI 原生 `.tooltip()`，也不等于 Popover 定位器 |
| 通用 `tooltip(text)` 助手 | 构建 `TooltipView` 的闭包，供 GPUI 原生 `InteractiveElement::tooltip` 使用 | 内容采用 Fluent 外观，不代表具有 Button overlay 的锚定与间隙配置 |
| `Popover` | window keyed open state + 同帧测量 + 自研 deferred positioner + `on_mouse_down_out` 关闭；提供 `track_focus` 时做焦点交接与 Tab 陷阱 | 不依赖 TooltipService，也不是根级 PopoverHost；定位测试不证明关闭正确 |
| `Dialog` / `AlertDialog` | gpui-base `Dialog`/`AlertDialog` 宿主 + Fluent scrim/卡片 + window keyed 状态 + 焦点交接 | 自己 deferred 渲染，无 root host；不走 Popover 定位器 |
| `Sheet` | gpui-base `Sheet` 宿主（焦点陷阱 / Esc / overlay 关闭）+ window keyed 状态 + `Presence` 滑动；scrim 与 Dialog 共用 token | 不是 Popover 定位器；无拖拽关闭或滚动区；底层不区分 Esc 与 scrim |
| `MenuDropdown` | 把 `Menu` 组合进 `Popover`，继承定位与关闭；键盘与鼠标移动共用菜单的当前项，布局变化不触发改选 | 子菜单点击归属另由 `InteriorRegions` 接线，见 [menus.md](menus.md#内部点击归属) |
| `ContextMenu` | 区域层捕获右键 → 写入指针 → `Popover` 的点锚定定位器；菜单本体仍是 `Menu` | 不是触发器锚定：没有触发器矩形，区域层也不交给 `Popover` 当 trigger |
| `Menu` / `MenuItem` | Fluent 菜单面板、菜单项、前导图标、勾选/单选行、方向键/Home/End/Enter 导航、任意层子菜单 | 键盘只覆盖已声明的 `.item()` 行；每个面板 `role=menu`，但焦点范围只有根容器 |

**阅读顺序**：[公开导出](../../crates/fluent-ui/src/lib.rs) → 对应组件 → 状态/坐标读写者 → [现有测试](../../crates/fluent-components/src/popover/tests.rs)。

## Button 锚定 Tooltip 路径

源码：[Button](../../crates/fluent-components/src/button.rs)的 tooltip builder / hover 接线、[FluentRoot](../../crates/fluent-components/src/root.rs)、[TooltipService](../../crates/fluent-components/src/tooltip.rs)、[TooltipView / TooltipSurface](../../crates/fluent-components/src/feedback.rs)。

1. `FluentRoot::render` 用 window keyed state 创建/复用 `TooltipOverlay`，发布到 App global 的 `TooltipService`，并将 overlay 放在根级 children 后。
2. 带 tooltip 的 Button 为触发边界建立共享 slot，在子元素 prepaint 后更新；hover 回调读取 slot。没有 service 或尚无测量值时不请求显示。
3. hover 进入时用 `TooltipRequest::new(bounds.dilate(px(4.)), ...)` 提交内容，配置 Fluent 的 4px 间隙；定位/翻转交给 gpui-base overlay。hover 离开时请求隐藏。
4. tooltip 分支同时维护按钮颜色所需的 hover 状态；修改这一回调时不能只保留 Tooltip 而遗漏状态更新。
5. 「已请求显示」的标志存在 window keyed state 里，不能放在 render 局部变量中：show 之后的这次重绘会把局部标志重新初始化成 `false`，离开边沿于是看不到未完成的请求，不会发隐藏，Tooltip 就留在屏幕上。

**约束与边界**：

- overlay 依赖宿主渲染 `FluentRoot`，不是 `fluent_ui::init` 单独创建的。`TooltipSurface` 的静态预览不检查显示时机或定位。
- 通用 [tooltip 助手](../../crates/fluent-components/src/feedback.rs)只生成内容闭包，使用 GPUI 原生定位，不经过上述 service。不能从内容相同推定定位相同。
- service 在 App global 中按 window handle 保存各窗口 overlay；事件查找带当前 window。嵌套 root 的语义仍需要单独验证。
- 当前显示请求由 hover 驱动；键盘焦点触发、滚动时已显示 Tooltip 是否实时跟随、悬停/翻转位置都需要专门验证。不要把 Popover 的同帧保证套到这条路径。

## Popover：布局与绘制

源码：[Popover](../../crates/fluent-components/src/popover.rs)的 `TriggerBounds`、`PopoverPositioner`、`panel_origin` 与 `render`。

```text
render：为本次元素树创建共享 TriggerBounds，构建 trigger、backdrop 和 panel
  ↓
request_layout / 布局：计算面板尺寸；不在这里复制尚未测到的锚点
  ↓
普通树 prepaint：trigger 的 on_children_prepainted 写入首个包装子元素的窗口边界
  ↓
deferred positioner prepaint：读取同一共享值，结合面板尺寸和视口计算位置
  ↓
在绝对元素偏移下 prepaint 面板；完成定位后才 paint
```

### 坐标与时序约束

- `TriggerBounds` 为本次元素树共享的 `Rc<Cell<Option<Bounds<Pixels>>>>`，不是保存上一帧位置的长期 keyed state。测量与读取发生在同帧；缺少测量时不绘制面板。
- 不能在 render 或 request_layout 先复制 bounds 再期待下一帧纠正。连续重绘能让旧坐标追赶，但不能证明滚动事件后的第一帧正确。
- `SplitButton` 通过 `MenuDropdown` 选择性地把外层 flex 行高传到触发器及其测量包装层；绝对定位的面板不参与行高计算，仍在同帧读取拉伸后的触发器边界。其他调用方默认不启用此布局。
- `panel_origin` 默认对齐触发器左侧、底部 + 4px，接近窗口边缘时以 `8px + client inset` 限位，不翻转。`SplitButton` 选用右缘对齐，垂直方向同样留 4px；仅当下方放不下而上方能容纳面板时，才翻到触发器上方。
- [Combobox](combobox.md) 在同一帧读取触发器宽度，再以该宽度布局列表（受最小列表宽和视口约束），并在下方放不下且上方能容纳时翻转到上方。列表发布实际预绘制的命中区，供编辑器判断是否保留焦点；不复用上帧的命中区。
- 面板大于视口时对齐 inset，避免 clamp 上下界倒置；这不等于大内容总能完整容纳或自动滚动。
- 定位器基于 `layout_bounds`、当前元素偏移与 `pixel_snap_point` 抵消祖先偏移，再调用 `with_absolute_element_offset`。不要再次加滚动距离，或改为整逻辑像素取整而丢失物理像素对齐。
- deferred 只改变绘制顺序，**不**解除祖先容器的裁剪：实测把触发滚出滚动容器后，面板随触发一起消失，弹层状态仍是打开，反向滚动后重新出现（[原生验收](../validation/overlays-native-2026-11-16.md)）。面板使用 `gpui_base::POPUP_PRIORITY`（100），高于普通模态与[标题栏按钮层](titlebar.md)（50），所以菜单覆盖按钮时仍接管点击。这不要求先改成根级 Host。若未来引入 Host，应另行论证生命周期、事件与状态，而不是把它当作同帧定位的必要前提。

### 外观与覆盖

面板背景/前景及阴影来自[tooltip spec](../../crates/fluent-core/src/spec/feedback.rs)，最小宽度、圆角、padding、锚点间隙与视口边距由 [Popover spec](../../crates/fluent-core/src/spec/popover.rs)给出，组件在 prepaint 应用几何值和不换行。
当前 `Styled` 的 `refine_style` 应用于外层，而不是直接转发面板表面；不要把外层样式覆盖描述为完整的 panel 样式 API。

## Popover：开关与事件路径

| 状态来源 | 触发器包装层的内置点击 | 面板收到 `on_mouse_down_out` 后的处理 |
|---|---|---|
| 未提供 `open`（非受控） | 翻转 keyed store，通知重绘，并调用可选的 `on_open_change(next)` | 若按下点落在面板外且在触发器内则跳过（交给触发器自身的切换）；否则置 store 为 false，必要时通知重绘，调用可选的 `on_open_change(false)` |
| 提供 `open(value)`（受控） | 当前不安装内置 toggle 回调；调用方自行接线触发动作 | 仍写内部 store 并发出可选关闭回调，但显示状态继续取显式 `open`；需调用方更新值才能关闭 |

- `default_open` 仅初始化 window keyed store，控件身份要稳定。`on_open_change` 是可选通知，不应因名字推定所有状态变化和交互都已覆盖。
- 打开时构建全视口 `anchored` + `deferred` 背板，先加入背板，再加入 deferred 面板。背板只负责“面板外”的关闭请求。
- **绘制在上方不等于鼠标命中遮挡。** 面板容器调用 `InteractiveElement::occlude`（`HitboxBehavior::BlockMouse`）阻断其下命中，因此面板上的点击不会落到下方控件。行为测试用一块垫底元素验证了这一点：移除 `occlude` 后“面板内点击不穿透”的两条测试会失败。
- **面板外仍有属于同一表面的内容时，外部按下判据要扩展。** 外部按下原本只比较面板自身的 hitbox；`Menu` 的子面板会超出该矩形，所以 `Menu` 每帧发布子面板的窗口边界（`InteriorRegions`），`Popover` 在关闭前检查这些区域。落在任一已发布区域内视为内部，不请求关闭；未重新发布的旧区域不会保留。该机制只影响关闭判据，不改变定位或焦点。回归测试：`a_press_inside_a_published_content_region_keeps_the_panel_open`、`a_region_not_published_again_is_treated_as_outside`、`a_press_outside_panel_and_regions_still_requests_a_close`。这是 crate 内部接线（`interior_regions` 为 `pub(crate)`），不是通用公开 API。
- **有些外部按下应该被读成“移动”而不是“关闭”。** `ignore_outside_press(filter)` 是公开 builder：过滤器接收 `MouseDownEvent` 和当前 `Window`，返回真时面板既不上报关闭也不改变状态；窗口参数供调用方查询真实命中结果。目前只有 `ContextMenu` 使用它——区域内的右键要在原地重锚，如果先关闭再收到冒泡阶段的打开请求，回调会变成 `[true, false, true]`。默认不安装过滤器，其他调用方的关闭语义保持不变；过滤器只影响关闭判据，不影响定位、焦点或内部区域判据（内部区域先判，仍在面板内的按下根本走不到过滤器）。
- `Escape` 通过 `fluent_components::Dismiss` 关闭：`fluent_ui::init` 把它绑定到 `escape` 并限定在 `OVERLAY_KEY_CONTEXT`，Popover 在触发器包装层与面板上都设置该 context 并挂 `on_action`。**只有焦点位于浮层内时才会触发**，所以调用方必须通过 `track_focus` 提供面板焦点句柄；该句柄用于打开时的焦点移入、关闭归还与 Tab 陷阱，但**不**再挂到触发器包装层上（两者共用会让已关闭的陷阱继续匹配焦点）。菜单的 Tab/Shift+Tab 还通过 `DismissAndFocusNext` / `DismissAndFocusPrev` 携带方向，Popover 在关闭帧之后调用 `focus_next` / `focus_prev`，见[焦点专题](focus.md#浮层焦点交接)。
- 关闭行为已有测试覆盖：外部按下上报 `false`；面板本体、面板内交互子元素上的按下不上报且不穿透；按下触发器只上报一次变化（触发器自身的切换与“点击外部”不会重复上报）；受控调用方忽略请求时保持打开。
- **表面归属**：`Popover` 默认给面板画卡片（内边距 12、圆角、背景、阴影）。内容自带表面时必须用 `draw_panel_surface(false)` 关掉，否则会叠出第二张卡片并把内容内缩一层——`Menu` 就是自带表面的例子，`MenuDropdown` 已经这样接线。打开动画由 `Menu` 自己做：下拉打开时把「代号」加一，菜单按 `now - opened_at` 在 350ms 内把**不透明度**从 0 抬到 1（四分 ease-out），同时整体向下归位约 4px（帧间互相关测得，30fps 录屏，精度 ±1–2px），所以观感是从按钮底部往下落定；独立摆在页面里的菜单不播这个动画。
- 焦点进入/归还与 Tab 约束只在提供 `track_focus` 时成立，且均有行为测试；未提供时这些能力不成立。嵌套或同时打开的多个浮层仍没有协调机制。Menu 的键盘模型见[菜单实现](../../crates/fluent-components/src/menu.rs)。

## Dialog / AlertDialog：模态、非模态与警报卡片

源码：[dialog.rs](../../crates/fluent-components/src/dialog.rs)、[spec](../../crates/fluent-core/src/spec/dialog.rs)。

**渲染路径**。组件把 gpui-base `Dialog`/`AlertDialog` 宿主拼好后交给它自己渲染：宿主在 render 里产出 `deferred(anchored(...))`，priority 为 `MODAL_PRIORITY + layer`（模态，默认 10，与 Sheet 共用）或 `layer`（非模态，默认 0），因此 Fluent 非模态卡片排在已打开的模态之下，即使它更晚打开。仅非模态使用 `non_modal_layout(true)`：全视口 div 是**被动居中器**，角色、焦点句柄与 key context 属于卡片大小的 `panel`，所以卡片外的点击与焦点能落到页面控件。默认的 base 宿主仍将 popup 和其他子元素直接放入全视口布局，保留百分比尺寸与绝对定位的参照范围。GPUI 对相同 priority 保持调度顺序，因此嵌套子模态在父级之后绘制。不需要根级 overlay host——`FluentRoot` 只负责提供 trap 感知的 Tab 遍历 context。关闭状态下宿主渲染一个空 `div()`，所以对话框元素可以一直挂在树里。

**布局占位**。宿主打开时是绝对定位的 deferred 层，关闭时却是 in-flow 的空 `div()`；直接返回宿主会让父级 flex 在开关前后差一个 item 及其 gap，下方内容跳动。wrapper 用同一个零高度在流占位包住宿主（与 Sheet 相同的约定），两种状态的布局槽一致。

**三种形态**。Fluent 区分三种对话框，本组件对应三个入口：

| 形态 | 入口 | scrim | Tab 陷阱 | 页面可交互 | 外部按下 | Escape |
| --- | --- | --- | --- | --- | --- | --- |
| 模态 | `Dialog::new` | 有 | 有 | 否 | 关闭 | 关闭 |
| 非模态 | `Dialog::new(..).non_modal()` | 无 | 无 | 是 | 不关闭（落到页面） | 关闭 |
| 警报 | `AlertDialog::new` | 有 | 有 | 否 | 不关闭 | 不关闭 |

非模态的形态来自“为某个任务提供辅助”（Fluent 的典型例子是查找替换）：页面背后的交互必须继续可用，因此不能盖 scrim、不能把焦点锁进卡片，外部按下也不能被读成关闭。它依赖 gpui-base 宿主新增的 `trap_focus(bool)` 钩子（见 [vendor/VENDORED.md](../../vendor/VENDORED.md)）关掉 `FocusTrapContainer`；`aria_modal(false)` 只管 AX 语义，**不能**替代它，也不改变绘制层级。`AlertDialog` 不接受 `non_modal()`，永远模态。

**卡片布局**。卡片 `DialogPopup` 是三行：header（标题 + 可选关闭按钮）、body、footer，行距 8px（Fluent `DIALOG_GAP`），padding 24px。body 是唯一滚动区（`flex_1` + `min_h(0)` + `max_h(视口 − 2 × padding)` + `overflow_y_scroll` + `track_scroll`），header/footer 固定可见；滚动偏移存在 window keyed state，因为 wrapper 是 `RenderOnce`，每帧新建句柄会丢偏移。卡片本身 `max_h(视口)`，宽度上限也取视口；视口小于 280px 时不再强制 280px 的宽度下限。视口高度低于 360px 时改走 Fluent 的 `@media (max-height: 359px)` 回落：header 与 footer 跟着内容一起在卡片 padding 内滚动，body 取自然高度（不再被压成零高）。没有 footer 时底部留 24 + 24px（`padding_without_footer`），对应使用指南“无 footer 时额外加 24px 下内边距”。卡片外观：neutral background 1 底、`x_large` 圆角、`s64` 阴影、`colorNeutralForeground1` 文字，标题/正文用 `base_500`/`base_300` 字号与行高。已知限制：滚动区外的 body 子节点若被裁切，仍在 Tab 序列里（GPUI 不提供“滚动到可见”）；短视口下同理。

**关闭按钮**。`close_button(bool)` 默认模态 `false`、非模态 `true`；`AlertDialog` 永远没有。这两个默认值取自上游 `useDialogTitle` 的 `renderByDefault: modalType === 'non-modal'`。按钮是 `Button` + `FluentIcon::Dismiss`（`icon_only`、Subtle、`accessibility_label("Close")`），点击 dispatch `Cancel`，因此和 Escape 走同一条 `on_cancel` 可否决的路径，上报 `DialogChangeReason::Cancel`。使用指南在“footer 里没有能关闭对话框的动作”时建议头部放关闭按钮；组件不替调用方判断这一点，只给默认值和开关。关闭按钮所在 wrapper 拦截 `Confirm`，否则宿主的 Enter → `on_ok` 绑定会抢在按钮之前确认对话框。

**scrim 与卡片**。scrim 由调用方（本组件）以 `DialogBackdrop` 提供，仅模态时插入，铺满宿主并填 `colorBackgroundOverlay`（web_light 40% 黑，web_dark 50%）。卡片 `occlude()`，落在卡片上的按下不会到达 scrim；scrim 上的按下对普通 Dialog 走 `Cancel` 路径。

**进入动画**。取值来自上游：`DialogSurfaceMotion` 是 `Scale` 预设的变体（`outScale: 0.85`、`curveDecelerateMid`、`durationGentle`；退出用 `curveAccelerateMin`、同样时长），`DialogBackdropMotion` 是 `Fade` 的变体（`durationGentle`、`curveEasyEase`）。`durationGentle` 在 `motionTokens` 里是 250ms，换算到本仓库即 `spec::motion::DURATION_GENTLE`，曲线用 `curve.decelerate_mid` 与 `curve.easy_ease`（数值与上游一致）。所以卡片在 250ms 内从 0.85 缩放到 1，同时透明度 0→1（上游 `Scale` 的 `animateOpacity` 默认开启，缩放与淡入是同一段动画）；scrim 不用同一条曲线，它按 `easy_ease` 单独淡到 `colorBackgroundOverlay` 的 alpha。GPUI 的布局元素没有 transform（`Transformation` 只存在于 SVG 元素），缩放只能落到绘制期：`Scaled` 在 prepaint 走 `Window::prepaint_with_copy`（关掉 view 缓存）、paint 走 `Window::paint_with_scale(bounds.center(), scale, …)`，vendor 的 `Scene::replay_scaled` / `Primitive::scaled_and_clipped` 把 quadrilateral、阴影、路径、下划线、单色/彩色精灵与绘制表面的几何按锚点缩放后重放，圆角、边框宽度、模糊半径与字形变换一起缩，裁剪仍按原 clip 求交。透明度用子元素自己的 `.opacity()`：`Window::with_element_opacity` 是 crate-private，组件层拿不到。起始时刻存在 window keyed state（`dialog-enter-<id>`），所以重绘不会重启；关闭时清空，下次打开重新计时；`cx.reduce_motion()` 直接落位、不建记录。**退出没有动画**：gpui-base 宿主在 `open == false` 时立即返回空 `div()`，卸载就是结束；要保留 250ms 就得让宿主在关闭后继续存在，焦点陷阱、Escape、`Confirm` 与 AX 语义都会跟着多活一段，风险大于收益，因此本轮只做进入，作为已知缺口记录在[验证记录](../validation/dialog-motion-2026-11-27.md)。已知限制：文本与字形没有测试探针，文字是否跟随缩放只能靠像素基线与原生窗口确认。

**状态与关闭**。`.open(bool)` 为受控；`default_open` 仅初始化 window keyed store。Escape 和 scrim 按下分别以 `DialogChangeReason::Cancel` / `BackdropPress` 上报给 `on_open_change`，再（非受控时）写 keyed store 并 `cx.notify`。`DialogHandle::close` 与 `Imperative` 属于直接使用 gpui-base 宿主的接口，Fluent wrapper 不暴露这个句柄。`on_ok`/`on_cancel` 返回 `false` 可否决；Enter 绑定到宿主的 `Confirm` 走 `on_ok`。`AlertDialog` 由 gpui-base 特化：`Role::AlertDialog`、无 scrim 关闭；本组件再叠加 `close_on_escape(false)`，因此需激活 footer 动作来关闭，base 警报默认仍启用键盘关闭。Fluent 的两种部件不共用 key context：普通 Dialog 用 `Dialog`（`escape` → `Cancel`，`enter` → `Confirm`），警报用更内层的 `DialogAlert`——`escape` 由警报自己吞掉而不关闭（嵌在普通 Dialog 里也不会关掉外层），`enter` 绑到 `NoAction`，把外层的 `Confirm` 挡掉但不消费按键，因此 Enter 落到警报里聚焦的 footer 动作上，而不是确认外层对话框。

**焦点**。宿主自带 `focus_trap`（模态时），配合 `FluentRoot` 的 `advance_focus` 让 Tab 在卡片内循环。非模态卡片等当前帧的陷阱登记和焦点树更新后再接管焦点：若 `gpui_base::active_focus_trap` 返回陷阱，则保留上层模态的焦点，即便两者在同一帧打开；否则照常把焦点移进卡片。gpui-base 不记忆旧焦点，本组件在 wrapper 的 keyed state 里记录接管前的 `window.focused`；关闭首帧若焦点仍在对话框内（宿主子树或 `initial_focus` 指定的句柄），则归还旧焦点。使用指南要求打开时焦点落在对话框内第一个可交互元素上，GPUI 无法枚举卡片内的可聚焦子节点，所以由调用方用 `initial_focus(FocusHandle)` 指名；不指名时落在卡片宿主上。**调用方必须保证 `initial_focus` 指向卡片内的节点**：宿主本身不是可交互元素，指向卡片外会让焦点一开场就在陷阱之外，而组件无法校验。同理，“至少有一个可交互元素”是调用方的责任，组件不补默认按钮。**如果调用方在关闭的同一帧直接把对话框元素卸载，归还永远不会发生**——组件必须保持挂载并用受控 `open` 驱动。

**AX 与模态隔离**。`Role::Dialog`/`Role::AlertDialog`、`aria_modal` 与名称由模态宿主或非模态的卡片大小 `panel` 发布；`aria_modal` 取模态与否（非模态为 `false`，页面节点留在树里），名称默认取 `title`（`SharedString`；`accessibility_label` 覆盖，`title_element` 不提供名称），每个 `Dialog` 用调用方 id 生成独立 host id。打开期间 AX 树只保留真实绘制序最上层模态的子树：背景节点与被覆盖模态删除，关闭后恢复。属于模态的 deferred Popover/Menu 按 schedule 时的 owner reparent 到模态子树；owner 被裁掉时随 owner 删除。选择最上层按 `(deferred priority, push order)`，不是节点深度或 render 顺序。普通 Popover 不带 modal，不得据此隐藏背景。回归入口：`dialog::tests`。

**命令入口**：`cargo test -p fluent-components --lib dialog --locked`。

## Sheet：侧边抽屉

源码：[sheet.rs](../../crates/fluent-components/src/sheet.rs)、[spec](../../crates/fluent-core/src/spec/sheet.rs)。

**渲染路径**。组件把 gpui-base `Sheet` 宿主拼好后交给它自己渲染。宿主在 render 里产出 `anchored` 的全视口层，自带 `key_context("Sheet")`、`track_focus` 与 `focus_trap`，并把 overlay 按下和 Escape 统一走 `request_close` → `on_close`；它本身没有开关状态和动画。wrapper 再把宿主包进 `deferred`，显式使用与 Dialog/AlertDialog 默认层相同的 `gpui_base::MODAL_PRIORITY`。相同 priority 按调度顺序稳定排序，嵌套子层的 scrim 与内容在父层之后绘制；不能使用默认 priority 0，否则父 Dialog 的 priority 10 会把子 Sheet 盖住。模态层在帧末绘制、不被祖先的滚动/裁剪容器截断。

**布局占位**。`deferred` 宿主是绝对定位、不参与父级 flex 布局；如果打开时才把在流占位换成绝对宿主，父级会少一个 flex item（连同 gap），下方内容会跳动。组件在打开与关闭两种状态都保留同一个零高度在流占位：打开时由它包住 `deferred` 宿主，关闭后（含退出动画结束）返回同样的零高度占位，因此元素可以一直挂在树里且不改变周围布局。

**退出方向**。`side` 在打开时写入 keyed state，退出期间继续使用该值；调用方在请求关闭的同一帧把 `side` 清掉或回退到默认右侧，也不会让面板在退出动画中跳到另一侧。只有 `open` 为真时才会更新这个锁定值，因此打开期间改变 `side` 仍会立即生效。

**scrim 与面板**。scrim 复用 Dialog 的 `colorBackgroundOverlay`，随后台进度淡入淡出，并调用 `occlude()`：只画在上面不够，没有遮挡命中框时，下面的按钮仍会通过 scrim 收到 hover 边沿。面板是 `neutralBackground1`、`neutralForeground1`、`x_large` 圆角（只圆朝向页面的两角）、`s64` 阴影、24px padding、16px 内容间距、8px footer 间距；面板自身的 `occlude()` 让空白处不落到宿主的关闭层。尺寸是组件常量（默认 320px，`Sheet::size` 可覆盖），左/右为宽、上/下为高。

**动效**。`Presence` 以 `durationSlow`（300ms）与 `curveEasyEase` 驱动进/出；位移量等于 `size × (1 − progress)`，所以任一尺寸都从自身边缘外滑入。`reduce_motion` 时 `Presence` 直接返回稳定帧，不播放过渡。进场中途关闭时 `Presence` 会缩短反向时长而不是跳变。

**状态与关闭**。`.open(bool)` 为受控，`default_open` 只初始化 window keyed store；`on_open_change(false)` 在 Esc / scrim 请求时调用，底层不区分两者。受控调用方不更新 `open` 时抽屉保持打开。Sheet 消费 `Cancel`，不再向父级传播 Escape；即使受控调用方拒绝关闭，重复 Escape 也只请求当前抽屉关闭，不会关闭背后的 Dialog/Sheet。嵌套关闭与三层绘制顺序的回归入口为 `sheet::nested_tests`，修复与验证见 [M2 记录](../validation/m2-modal-tabs-2026-11-16.md)。

**焦点**。宿主自带焦点陷阱；wrapper 在进入首帧记录 `window.focused` 并把焦点交给宿主句柄，退出动画结束且焦点仍在抽屉内时才归还。**调用方若在 `open(false)` 同帧卸载元素，归还不会发生**——保持挂载并用受控 `open` 驱动。

**AX 与模态隔离**。面板发布 `Role::Dialog` + `aria_modal(true)`，名称默认取 `title`，`accessibility_label` 覆盖；打开期间 AX 树隐藏背景，关闭后恢复。与 Dialog 共用同一套最上层模态裁剪，但 Sheet 的宿主/面板布局不同，不能从 Dialog 的焦点测试推定 Sheet 的朗读顺序。真实 VoiceOver 未验证。回归入口：`sheet::tests`。

**尚未覆盖**：真实窗口中的滑入/滑出观感与系统 reduced-motion、固定尺寸下的长内容裁剪、拖拽关闭与滚动区都没有实现或验证；真实屏幕阅读器对面板模态语义的朗读与焦点顺序未验证。

**命令入口**：`cargo test -p fluent-components --lib sheet --locked
cargo test -p fluent-components --lib context_menu --locked`。

## ContextMenu：指针锚定的浮层

右键菜单没有触发器矩形：锚点是按下那一刻的指针位置。实现分三段：

- 区域层（`context-menu-region-{id}`）捕获右键，`stop_propagation()` 让嵌套区域不会连父级一起打开，把位置写进 window keyed 的 `PointAnchor`（`Rc<Cell<Option<Point<Pixels>>>>`），未打开时打开并把请求交给 `on_open_change`。
- `Popover` 的定位器在 `prepaint` 里先读指针锚点、再读触发器边界：有指针时用
  `fluent_core::spec::menu::context_menu_origin(pointer, panel, viewport, margin)`，只有触发器时仍走原来的 `panel_origin`，两者都没有就不绘制。两轴各自判断：放得下就落在指针处，放不下就翻转，再钳制到窗口边距内。
- 整个挂载层（区域层 + 定位好的面板）用 `.absolute().top_0().left_0().right_0().bottom_0()` **覆盖**宿主，不占宿主的布局槽位，因此宿主必须是定位容器（`.relative()`）才能把区域限制在宿主内。
  两处塌陷都是实测出来的，不是理论推断：
  1. 区域层自己用 `size_full()` 时，在 flex 列里百分比高度对着仍在协商的高度解析，塌成 0 高，右键完全没反应；
  2. 挂载层用 `relative().size_full()` 时，它和宿主里同样 `size_full()` 的兄弟（比如卡片上的居中提示）平分高度——卡片下半张能右键、上半张不能。图库的卡片正是这种结构，`a_right_click_inside_a_fixed_card_still_opens_the_menu` 压在卡片上半部，改回 `size_full()` 立刻失败。

区域层**不**作为 `Popover` 的触发器。`Popover` 的关闭逻辑里，落在触发器内的按下会跳过关闭以免和触发器的 toggle 重复；区域层就是整片可点击区域，交给它当触发器会让每次外部按下都被当成“按在触发器上”，菜单永远关不掉。

**按键协议**。每次右键都要按屏幕上的状态判断要不要请求打开：受控时读 `open` 属性，未受控时读内部状态。只读内部状态会把"上一次请求"当成"当前是否打开"，于是页面拒绝首次请求后再右键不再上报，页面主动关闭后也无法重新打开（`a_rejected_request_is_asked_again_on_the_next_press`、`a_menu_the_page_closed_can_be_asked_for_again`；改回只读内部状态两条都失败，第一条的请求序列变成 `[true]`）。

在附着区域内、面板外再次右键是**移动**，不是关闭再打开。`Popover` 的外部按下判据在捕获阶段先跑，区域处理在冒泡阶段后跑，所以只靠区域层会得到 `[true, false, true]`。`Popover::ignore_outside_press(filter)` 只在“右键且实际命中附着区域”时跳过关闭，随后由区域处理器更新锚点。`ContextRegion` 委托原区域 `Div` 的布局、预绘制和绘制，在 `prepaint` 发布该 `Div` 自己的 `Hitbox`；过滤器和区域鼠标处理器都用 `hitbox.is_hovered(window)` 判断，不额外创建命中区域。这样祖先裁剪、滚动和上层 `occlude` 兄弟元素都由 GPUI 同一套命中结果处理。仅用布局矩形与 `content_mask` 的交集仍会把被兄弟元素挡住的位置误当成可接收右键，导致既不关闭也不移动。每次渲染使用新的 hitbox 槽，因此移除遮挡或滚动后不会沿用旧帧范围。区域内、面板外的左键仍然关闭；右键落在被裁剪或遮挡的区域时也按外部按下关闭。

焦点沿用 Popover 的交接：打开时面板拿走键盘，Escape 关闭且焦点仍在面板内时还给打开前的控件，点击别的控件关闭则不夺走它的焦点。

`ContextRegion` 保留区域层的元素 ID 和鼠标事件顺序，只暴露其现有命中框；它不增加布局层、绘制层或独立的遮挡矩形。

未验证：原生窗口里的右键事件到 `MouseDown` 的映射、系统级菜单键（Shift+F10 / Apps）唤起（尚未接线）、以及高 DPI 多显示器下的翻转观感。

## 验证入口与尚未覆盖的场景

在工作区根目录可运行下列定向检查；共享逻辑变化还需遵守[验证矩阵](../code-standards.md#验证矩阵)。这些命令不是本页记录的通过结果。

```text
cargo test -p fluent-components --lib popover --locked
cargo test -p fluent-components --lib sheet --locked
cargo test -p fluent-components --lib tooltip --locked
cargo test -p fluent-core --lib spec::sheet --locked
cargo test -p fluent-core --lib spec::feedback --locked
cargo test -p fluent-core --lib spec::menu --locked
cargo run -p fluent-gallery
```

[Popover 测试](../../crates/fluent-components/src/popover/tests.rs)与[关闭行为测试](../../crates/fluent-components/src/popover/dismissal_tests.rs)中的证据范围：

| 测试入口 | 检查的承诺 |
|---|---|
| `panel_keeps_the_trigger_gap_inside_the_viewport` / `panel_clamps_continuously_at_both_window_edges` / `oversized_panel_aligns_to_the_inset_without_panicking` | 默认间隙、边缘连续限位和小窗口/大面板退化 |
| `panel_tracks_each_scroll_event_in_the_same_frame` | 首次 draw 和滚动事件后的首个 draw 对齐；断言 trigger 确实移动，不靠补帧通过 |
| `panel_tracks_nested_fractional_scroll_and_escapes_clipping` | 嵌套/分数滚动、不同 scale factor、面板内容坐标与裁剪范围 |
| `reopened_panel_uses_the_current_trigger_position` | 测试直接切换受控 `open` 后的位置，不是点击/关闭回调测试 |
| `outside_click_requests_a_close` | 面板外的按下上报 `false` |
| `click_on_panel_surface_keeps_it_open` / `click_on_interactive_child_inside_panel_keeps_it_open` | 面板本体与面板内交互子元素上的按下既不上报关闭，也不穿透到下方元素；移除 `occlude` 后这两条会失败 |
| `clicking_the_trigger_again_toggles_instead_of_double_reporting` | 一次按下触发器只产生一次状态变化；移除“落在触发器内则跳过”的判断后该测试失败 |
| `controlled_caller_that_ignores_the_request_stays_open` | 受控调用方收到关闭请求但未更新值时，面板保持打开 |
| `a_press_inside_a_published_content_region_keeps_the_panel_open` / `a_region_not_published_again_is_treated_as_outside` / `a_press_outside_panel_and_regions_still_requests_a_close` | 内容在面板外发布的区域算内部（子菜单点击不关根菜单）；停止发布后同一位置恢复为外部；面板与区域之外仍上报关闭 |
| `escape_requests_a_close_while_focus_is_inside` | 焦点在浮层内时 Esc 上报关闭；测试自行绑定 `Dismiss` 并聚焦 |
| 夹具 `popover-open`（非行为测试） | 打开态的表面与 4px 间隙被绘制成基线；只覆盖静态外观 |
| `a_right_click_opens_the_menu_at_the_pointer` | 面板原点就是按下位置（±2 px），并只上报一次打开 |
| `a_right_click_near_the_window_edge_keeps_the_menu_on_screen` | 右下角按下时面板右/下边贴住指针并留在窗口内，不越界 |
| `escape_closes_the_menu` / `escape_returns_the_keyboard_to_the_control_that_had_it` | Esc 关闭并上报一次；焦点回到打开前的控件 |
| `a_press_outside_the_panel_closes_the_menu` | 区域内、面板外的左键按下关闭菜单；把区域层当触发器后该测试失败 |
| `a_controlled_right_click_still_opens_the_menu` / `a_right_click_inside_a_fixed_card_still_opens_the_menu` | 受控（页面决定开合）也能打开；挂在固定卡片上时整张卡片都能右键，改回 `relative().size_full()` 后压在上半部的那条失败 |
| `a_second_right_click_moves_the_menu` | 第二次右键把面板移到新指针处，而不是再叠一层 |
| `a_rejected_request_is_asked_again_on_the_next_press` | 页面拒绝打开后，第二次右键仍上报 `[true, true]` 且菜单保持关闭；改回读内部状态后只剩 `[true]` |
| `a_menu_the_page_closed_can_be_asked_for_again` | 页面把受控 `open` 改回 `false` 后，右键能重新请求并真正打开，回调为 `[true, true]` |
| `a_second_press_moves_the_menu_without_reporting_a_close` | 区域内、面板外再次右键只上报 `[true]`，面板原点跟着移动；去掉 `ignore_outside_press` 后变成 `[true, false, true]` |
| `a_controlled_move_reports_only_the_opening` | 受控模式下的重定位同样不产生多余的 `false`/`true`，面板跟着第二个按下点走 |
| `a_left_press_outside_the_attached_area_still_closes` | 附着区域之外的左键仍然关闭并只上报一次 `false` |
| `a_press_in_the_clipped_away_part_of_the_region_closes_the_menu` | 宿主被 80px 高的 `overflow_hidden` 祖先裁到只剩上半部时，落在布局矩形内、可见范围外的右键关闭菜单并上报 `[true, false]`；第三轮修复曾验证仅用完整布局矩形时此测试失败 |
| `a_press_in_the_visible_part_of_a_clipped_region_moves_the_menu` | 同一裁剪容器内、可见部分里的右键仍然只移动面板，受控模式回调保持 `[true]` |
| `a_scrolled_clip_drops_the_part_of_the_region_that_scrolled_away` | 滚动 120px 后，落到滚动后区域之外的右键关闭菜单；第三轮修复曾验证几何边界只记录一次时此测试失败 |
| `a_visible_press_after_a_scroll_still_moves_the_menu` | 滚动后仍落在区域上的右键只移动面板，不产生关闭回调 |
| `a_right_press_on_an_occluding_sibling_closes_the_menu` / `a_right_press_on_an_occluding_sibling_closes_a_controlled_menu` | 未受控和受控模式下，上层 `occlude` 兄弟挡住区域时，右键关闭并仅上报 `[true, false]`；重开并移除遮挡后，同一点恢复重定位，累计回调为 `[true, false, true]`。旧几何过滤器在关闭断言失败 |

[Tooltip 测试](../../crates/fluent-components/src/tooltip/tests.rs)只覆盖 service 归属：无 `FluentRoot` 时调用方拿到 `None`、根渲染后 service 可用、实体身份跨重绘稳定。定位、翻转、悬停时机与多窗口隔离不在其中。

**行为验证清单**（每项要么有测试，要么有原生记录；没做的留在这里）：

- 已覆盖（自动测试）：受控调用方接受关闭请求后的实际关闭、非受控重绘后保持状态、不同 ID 与窗口的隔离。
- 已覆盖（自动测试）：Escape 在焦点位于触发器内、面板内和两者之外时的分发结果。
- 已覆盖（原生，150% 缩放）：面板在真实窗口中的命中归属——点在面板自己的按钮上会到它手里，且不会关闭面板。
- 已覆盖（原生）：Tooltip 的 hover 出现（0.58–0.64s）、离开消失（0.46s）、贴近右边缘时不越出窗口。
- 已覆盖（原生）：滚动容器里的触发器被滚轮移动后面板跟随（一格滚轮 −108.7 逻辑像素）。
- 已覆盖（原生）：子菜单 120ms 掠过不打开、停留 450ms 后打开、Escape 退一层再关整链。
- 未覆盖：Sheet 在真实窗口中的滑入/滑出观感、系统 reduced-motion、固定 320px 下的长内容裁剪，以及关闭动画结束后焦点归还的时序。
- 未覆盖：键盘触发的 Tooltip、滚动时 Tooltip 跟随、三层及以上子菜单链与右边缘翻折。
- 未覆盖：面板打开期间改变窗口大小、超长内容；100%/200% 缩放与多显示器。
- 未覆盖：真实窗口中的 GPU 字体渲染与完整原生事件顺序（现有测试直接 draw）。

原生部分的入口是 `crates/fluent-gallery/examples/overlays_probe.rs` + `scripts/verify-overlays-windows.py`，
结果与判据记在[浮层的原生验收](../validation/overlays-native-2026-11-16.md)。

[现有像素夹具](../../crates/fluent-gallery/src/fixtures.rs)已包含 `dialog-open`、`menu-panel`、`sheet-right-open` 与 `popover-open` 等静态帧。`popover-open`（320×220）画的是触发按钮、默认 4px 间隙与面板表面（圆角、内边距、阴影），它证明的是**外观**，不是锚定行为——位置由 `panel_keeps_the_trigger_gap_inside_the_viewport` 一类行为测试断言。动画中间帧、真实指针/键盘路径与系统主题仍不在其中。
发现风险时保留复现、被测版本和归属，按[工程规范](../code-standards.md#结果与交付)追踪；本轮文档整理不宣称补齐上述行为。

## 修改后要同步什么

变更坐标来源、布局/绘制阶段、状态归属、事件/焦点语义或验证方法时，同步本页、[总导航](README.md)、公开限制和对应测试。
PR 要描述用户/调用方看到的“之前 → 之后”，并区分实现存在、自动测试证据和原生实测；不将旧记录或别的层次通过当作完成依据。

## 受控 Popover 的触发器语义（T-052 定稿）

受控模式（`.open(bool)`）**不安装内置 toggle**，触发器只负责渲染与自身的焦点/键盘行为；
开关由调用方在 `on_open_change` 里驱动。理由：

- 受控调用方可能希望同一个 Popover 由多个入口打开（按钮、菜单项、快捷键），内置 toggle 会与它们重复切换；
- 内置 toggle 在受控模式下会先写内部状态、再被 `.open(...)` 覆盖，形成同帧两次写入，调试时难以判断谁生效。

非受控模式（`.default_open`）保留内置 toggle。两种模式都有行为测试：受控调用方忽略请求则保持打开、
接受请求后不会自行重新打开；非受控在重绘后保持状态。

## 浮层协调矩阵（T-052）

| 场景 | 期望 | 证据 |
|---|---|---|
| Escape，焦点在面板内 | 关闭该浮层 | `escape_closes_while_focus_is_inside_the_panel` |
| Escape，焦点在触发器上 | 关闭该浮层（触发器在锚点子树内） | `escape_while_focus_is_on_the_trigger_closes_the_popover` |
| Escape，焦点在浮层外 | 不关闭 | `escape_outside_the_overlay_does_not_close_it` |
| 子菜单打开时按 Escape | 只退一层，浮层仍开着 | `escape_unwinds_the_chain_one_level_at_a_time` |
| 子菜单关闭后再按 Escape | 关闭整条链 | 同上 |
| 两个浮层同时打开，Escape | 只关焦点所在的那个 | `closing_one_popover_leaves_its_sibling_alone` |
| 受控调用方接受关闭请求 | 不再自行重新打开 | `a_controlled_caller_that_accepts_the_request_stays_closed` |
| 右键菜单，面板外按下 | 关闭并归还键盘 | `a_press_outside_the_panel_closes_the_menu` / `escape_returns_the_keyboard_to_the_control_that_had_it` |
| 非受控浮层重绘 | 保持打开 | `an_uncontrolled_popover_stays_open_across_redraws` |

仍未覆盖：Sheet 的原生滑入/滑出与焦点时序、键盘触发的 Tooltip、滚动时 Tooltip 跟随、三层及以上子菜单、
面板打开期间改变窗口大小、100%/200% 缩放与多显示器。这些需要人工在真窗口里操作，
不能由上述测试替代；已覆盖的原生项见[浮层的原生验收](../validation/overlays-native-2026-11-16.md)。
