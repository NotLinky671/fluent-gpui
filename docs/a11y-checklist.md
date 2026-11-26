# 无障碍与键盘清单（T-049 产出，2026-11-13 更新）

日期：2026-11-13。基线：`aa1cf6c` + 本次 AX/键盘整合改动（未提交）。

> 任务文件里写的是 `plan/a11y-checklist.md`，但 `plan/` 是被 git 忽略的本地笔记。
> 按项目规范，长期有效的规则必须进版本控制，因此清单放在这里。
> 本页记录当前契约与验证入口，不是本轮测试通过记录；实际运行结果见 PR/验证记录。

## 怎么核对

- **role / aria**：来源分两类——gpui-base 提供的组件（Button、CheckBox、Switch、Dialog、Tooltip）与自研组件（Menu、MenuItem、TabList、Tab、ProgressIndicator、Link、TextInput/Textarea 默认角色、Sheet 面板）。核对命令：

  ```bash
  grep -n 'Role::\|aria_' crates/fluent-components/src/*.rs
  grep -rn 'Role::' vendor/gpui-base/src/
  ```

- **AX 树**：行为测试通过 `window.debug_a11y_tree_json()` 读取发布树，不查 getter 回显。入口：
  `input::accessibility_tests`、`textarea::ax_tests`、`menu::ax_tests`、`menu::cjk_consumer_tests`、`dialog::tests`、`sheet::tests`。
- **键盘**：`cargo test -p fluent-components --lib menu --locked
cargo test -p fluent-components --lib menu::family_tests --locked
cargo test -p fluent-components --lib menu::trigger_tests --locked
cargo test -p fluent-components --lib menu::scroll_tests --locked`、`--lib tabs`、`--lib sheet`、`--lib popover`、`--lib dialog`。
- **焦点归还**：`popover/focus_probe_tests.rs`、`popover/focus_trap_tests.rs`、`dialog/tests.rs`。

## 逐组件

| 组件 | role | aria | 键盘 | 焦点可见 | 状态 |
|---|---|---|---|---|---|
| `Button` | 基类 `Button` | `accessibility_label` 必须显式提供；可见文字不会被自动推导为名称 | 基类 click/Enter | `focus_visible` 内描边 | 已实现；真实屏幕阅读器未验证 |
| `Checkbox` | 基类 `CheckBox` | 名称优先取 `accessibility_label`（不绘制文字时由调用方提供），否则取可见 `label`；id 不参与命名。`aria_toggled` 发布 `False` / `True` / `Mixed` 三态；禁用时不发布 Click/Focus 动作 | 基类：Enter / Space 各激活一次；混合态激活后为选中；禁用时指针与键盘都不响应 | `focus_visible` + 外绘 2px `strokeFocus2` 环，仅在键盘聚焦时绘制，不改变布局 | 三态、受控拒绝、禁用（含 `on_action` 无 Click/Focus）、标签点击、外释取消与焦点环均有元素树/绘制断言；真实屏幕阅读器未验证 |
| `CheckboxGroup` | `Role::Group` | 组名来自 `accessibility_label`（可见标题由调用方绘制，同名文字）；不给子项命名，不持有子项状态，自身无 click 动作 | — | — | 组 role/名称、组不可点击、子项各自名称/状态有 AX 测试；真实屏幕阅读器未验证 |
| `Radio` | 基类 `RadioButton` | Radio label、selected/toggled；组内有 position/size | 基类 | 基类 | 继承 |
| `RadioGroup` | `RadioGroup` | 名称与 orientation | 方向键/Home/End 跳过禁用项并移动焦点，roving Tab stop | 基类 Radio | 互斥、受控与状态保持有行为/AX 测试；真实屏幕阅读器未验证 |
| `Switch` | 基类 `Switch` | 基类 | 基类 | 基类 | 继承 |
| `TextInput` | 无 builder 也默认 `Role::TextInput`；已有 `InputAccessibility` 的 role/label/placeholder/value_exposed 保留，builder 只改名称 | `accessibility_label` 仅在显式提供时合并名称 | 原生 IME/光标 | 聚焦下划线动画 | 已实现；真机 IME 修复后复测待做 |
| `Textarea` | 无 builder 也默认 `Role::MultilineTextInput`；已有 accessibility 状态保留 | `accessibility_label` 只改名称 | 原生 IME/光标；Tab 默认 Indent，可显式 `Navigate` | 聚焦下划线动画 | 已实现；真机 IME 修复后复测待做 |
| `Combobox` | `ComboBox`、`EditableComboBox`、`ListBox`、`ListBoxOption` | 可见 `label` 或 `accessibility_label` 命名；展开、选中、禁用和复选语义 | 仅输入框参加 Tab；方向键移动当前项、Enter 提交、Esc 关闭；Space 默认编辑，仅显式键盘导航后选项 | 输入焦点下划线、键盘当前项描边 | 有行为和 AX 树测试；焦点节点的 active-descendant 播报及真实屏幕阅读器未验证。见 [Combobox](subsystems/combobox.md) |
| `Field` / `Label` | 无 | 不自动关联；调用方给输入控件 `accessibility_label` | — | — | 调用方负责命名 |
| `Menu` / `MenuItem` | 每个面板 `Role::Menu`，行 `Role::MenuItem` | 面板名默认 `Menu`，可用 `accessibility_label` 覆盖；行有 `aria_label`、`aria_selected`；当前行作为 focused 容器的 active descendant | 方向键/Home/End/Enter/Space/typeahead/→ 子菜单/Esc 逐层/Tab 关闭 | 最深当前项填充 + 父行 path hint | 已实现（单焦点范围，见 [menus.md](subsystems/menus.md)） |
| `MenuDropdown` | 继承 `Menu` | 继承，真实 Popover 面板 | 同上 + Esc/Tab | — | 已实现；模态内打开时按 owner 挂到模态子树 |
| `ContextMenu` | 同 `Menu`（面板 `Role::Menu`，行 `Role::MenuItem`），区域层无 role | 面板名默认 `Menu`，可用 `accessibility_label`；**没有“右键菜单”语义，也没有键盘唤起** | 面板内方向键/Enter/Esc 同 `Menu`；唤起只支持指针 | 同 `Menu` | 打开时面板拿走键盘、关闭归还；真实屏幕阅读器未验证 |
| `Accordion` / `AccordionItem` | 标题 `Role::Button` + `aria_expanded`，面板 `Role::Group` | 标题文字即名称；没有 `aria-controls` | 每个可用标题独立 Tab stop；`Enter`/`Space` 走 GPUI 点击激活；`↑`/`↓`/`Home`/`End` 移动焦点、不切换、跳过禁用 | `focus_visible` + 2px `strokeFocus2` 内描边，鼠标不出环 | 打开集合受控/非受控；真实屏幕阅读器未验证 |
| `Breadcrumb` / `BreadcrumbItem` | 外层 `Role::Navigation`、列表 `Role::List`、每条一个 `Role::ListItem`、可点条目 `Role::Link`；分隔符容器 `aria_hidden(true)` | 导航的 `aria_label` 默认 `Breadcrumb`（可用 `accessibility_label` 覆盖），条目名称取文字；**没有 `aria_current`**，当前项对读屏是普通文本 | 每个可点条目独立 Tab stop；当前项与禁用项不聚焦、不响应点击 | `focus_visible` + 2px `strokeFocus2` 内描边 | 无内部状态；真实屏幕阅读器未验证 |
| `TabList` / `Tab` | `TabList` / `Tab` + `aria_selected` | 无 label | 方向键/Home/End | 选中指示条；聚焦不加外框 | 已实现（模型差异见缺口 2） |
| `Popover` | 无 role（容器） | — | Esc/外部点击 | — | 非模态；不隐藏背景，也不得当作模态处理 |
| `Dialog` | 宿主 `Role::Dialog`（`AlertDialog` 为 `Role::AlertDialog`） | 宿主 `aria_modal(true)`；名称默认取 `title` 文本，`accessibility_label` 覆盖，`title_element` 不提供名称；不同 Dialog 使用不同 host id | 主机焦点陷阱 + Enter/Esc | 卡片内 | 已实现；打开时 AX 树只保留最上层模态子树，背景节点消失，关闭恢复；模态内 deferred popup 按 owner reparent |
| `AlertDialog` | 宿主 `Role::AlertDialog` | 同上 | 无 Esc/无 backdrop 关闭 | — | 已实现 |
| `Sheet` | 面板 `Role::Dialog` + `aria_modal(true)` | 名称默认取 `title`，`accessibility_label` 覆盖 | Esc / scrim 关闭，Tab 陷阱 | 宿主 | 已实现；背景 AX 隔离与关闭恢复有树测试 |
| `Tooltip` | 基类 `Tooltip` | 文本内容 | — | — | 继承 |
| `TitleBar` 自绘按钮 | `Button` | `TitleBarLabels`（可本地化） | 不加入内容 Tab 顺序，原生系统快捷键另测 | — | 部分实现；真实屏幕阅读器/辅助技术激活未验证，见[标题栏专题](subsystems/titlebar.md) |
| `ProgressBar` / `Spinner` | `ProgressIndicator` + `aria_label` | — | — | — | 已实现 |
| `Link` | `Link` | — | — | 下划线 | 已实现 |
| `Avatar` | `Image` | 名称默认是显示名（没有则首字母）+ presence 文案 + active/inactive，例如 `Ada Lovelace available active`；默认 id 跟随元素树位置（同名各自成节点，重绘、改名与兄弟缓存不变），`Avatar::id` 可跨重排固定；图片、首字母、Person 图标与徽标都不单独发布 | 无（纯展示，不可聚焦） | — | 已实现；AX 树断言一个 `role=Image` 节点，以及同名两个头像各发布一个不同 id 的节点；真实屏幕阅读器未验证 |
| `AvatarGroup` | 组 `Group`；触发器 `Button` + `aria_expanded`；面板 `List` / `ListItem` | 组名默认 `"{n} people"`（1 人时 `"1 person"`），`.label()` 覆盖；触发器名称 `"+N more"`；行内每位头像仍各自发布 `role=Image` | 触发器 `Enter` / `Space` 切换、`Esc` 关闭；点击面板外关闭；Tab 会离开面板而不关闭它（面板行是静态文本，未加焦点陷阱） | 触发器 `focus_visible` 边框转 `strokeFocus2` | 已实现；AX 树断言唯一 `Button` 与 `Group` 的两个名称、打开后 1 个 `List` + 3 个 `ListItem`、外部按下后 `List` 消失；真实屏幕阅读器未验证 |
| `Badge` / `CounterBadge` | `Image` | 名称默认是文本（`CounterBadge` 是计数，超过上限写作 `{n}+`），`.label()` 覆盖；圆点不带文本，因此**不发布节点**（装饰性） | 无 | — | 已实现；AX 树断言同文案两个徽标各一个节点、圆点零节点，以及无 Root 重绘、文案变化、缓存兄弟与显式 ID 重排的身份稳定；数字不可视的像素证据靠 `light-badges-matrix` 基线 |

### 模态与 deferred 浮层的 AX 契约

- `aria_modal(true)` 是显式门槛；只有它触发背景裁剪，普通 Popover 不带 modal。
- 同时存在多个模态时，按真实绘制序选择最上层：deferred priority + push order；不是按节点深度或 render 顺序。
- 模态打开期间，AX 树只发布最上层模态子树及其真正 owned 的 deferred Popover/Menu；背景菜单、背景 popup、被覆盖模态一律删除。
- 属于模态的 deferred popup 在发布树中 reparent 到 owner 节点下，不再是 ROOT 的兄弟；owner 被裁掉时随 owner 删除。
- 关闭/切换模态后，背景节点与关闭模态的节点按树恢复；`aria_hidden` 子树在隐藏期间不发布。

## 缺口（如实记录，未修）

1. **真实屏幕阅读器未验证**。AX 树测试证明发布结构，不等于 VoiceOver/NVDA 的朗读、导航顺序或激活行为；本机 `AXIsProcessTrusted()` 为 false 时不得写通过。
2. **Tabs 不是 roving tabindex**。整条 strip 持焦点、方向键改选中；严格来说 `role=tab` 要求 tab 自身可聚焦。行为可用，但屏幕阅读器语义不完整。
3. **禁用态没有暴露给 accesskit**。本版 GPUI 没有对应 API（`MenuItem` 源码里已注明）；禁用项在无障碍树里与普通项相同。
4. **没有通用 live region**。保存/删除等状态变化不会主动播报；菜单当前项通过 active descendant 发布 AX 焦点更新，但实际朗读未测。GPUI 当前无通用 live-region API。
5. **焦点环覆盖不全**。Button 有焦点环，Menu 当前项有填充，Input 有下划线；Tabs 按设计仅保留选中指示条，无独立焦点外框。Checkbox 已有外绘的 2px `strokeFocus2` 环（`painted_shadows` 断言键盘聚焦 1 层、指针聚焦 0 层）；Radio/Switch 仍依赖基类绘制，未逐项核对。
6. **`aria_hidden` 当前 API 限制**。抑制子树依赖带 role/id 的容器产生发布节点；没有 role/id 的包裹层不会抑制后代。使用方应把 `aria_hidden` 放在带 `role` 与 `id` 的容器上；本轮不扩大 API 去修这个限制。
7. **`title_element` 不提供名称**。自定义标题必须另给 `accessibility_label`，否则宿主无名。
8. **`Dialog::title` 已改为 `SharedString`**。需要自定义元素时用 `title_element`；旧 `IntoElement` 调用方必须 clean cutover。
9. **触发按钮没有“弹出菜单”语义**。本版 `accesskit 0.24.1` 的 `Role` 没有 `MenuButton`，`div` 也没有 `aria_haspopup`／`aria_expanded` 的调用点，因此 `MenuTrigger` 只能发布普通按钮角色与标签：屏幕阅读器不会知道它开菜单，也不知道菜单是否展开。可用 `accessibility_label` 让名称至少说明用途。
10. **右键菜单没有键盘唤起**。`ContextMenu` 只在区域层监听右键；Shift+F10 与 Apps 键尚未接线，键盘用户无法打开它。本版 `accesskit` 也没有表达“这是上下文菜单”的角色。
11. **头像组的溢出面板没有焦点陷阱**。面板里只有静态文本行，没有可聚焦控件；`Popover` 的陷阱在没有可聚焦子项时会把焦点困在面板容器（容器不加入 Tab 序列），因此没有启用。键盘用户可以在触发器上按 `Esc` 关闭，但 `Tab` 会离开面板且不关闭它。
12. **当前页没有 `aria_current`**。`Breadcrumb` 的当前项只能靠字重与“不可聚焦”表达；`gpui::Div` 在本快照没有 `aria_current`/`aria_disabled` 构装方法，读屏会把当前页当普通文本念。等 GPUI 提供对应 API 后在 `BreadcrumbItem::current` 里接上

## 键盘与焦点归还（已回归入口）

| 项 | 证据 |
|---|---|
| 弹层打开移入焦点、关闭归还 | `popover::focus_probe_tests`、`dialog::tests`、`sheet::tests` |
| Tab 在面板内循环、不逃逸 | `popover::focus_trap_tests`、`sheet::tests::tab_stays_inside_the_sheet`（移除陷阱后失败） |
| 菜单方向键/Home/End/Enter/Space/跳过禁用 | `menu::keyboard_tests`、`menu::input_mode_tests` |
| 菜单 typeahead、Tab 关闭 | `menu::typeahead_tests` |
| 子菜单逐层导航、点击归属、首帧定位、typeahead 路径 | `menu::submenu_tests`、`menu::submenu_regression_tests`、`popover::dismissal_tests` |
| Tabs 方向键/Home/End/跳过禁用 | `tabs::tests` |
| 菜单触发器开合、键盘归属与关闭归还 | `menu::family_tests`（其中“没有调用方焦点句柄”的用例在移除 `MenuDropdown::track_focus` 后失败） |
| 菜单高度上限与当前行滚动可见 | `menu::scroll_tests`（移除 `max_h` 或 `scroll_to_item` 后失败） |
| 受控触发器的开合请求与关闭后焦点去向 | `menu::trigger_tests`（点击改回取反内部状态、或在关闭回调里抢先聚焦触发器、或去掉 `restore_focus` 时失败） |
| 右键菜单的指针定位、贴边翻转、关闭与焦点归还 | `context_menu::tests`（不改翻转、忽略指针锚点、把区域层当触发器、打开时不抢焦点都会失败） |
| 中文输入 committed text 只进 typeahead、不激活行 | `menu::cjk_consumer_tests`（真实平台输入句柄） |

## 复跑

```bash
cargo test -p fluent-components --lib input::accessibility_tests --locked
cargo test -p fluent-components --lib textarea::ax_tests --locked
cargo test -p fluent-components --lib menu::ax_tests --locked
cargo test -p fluent-components --lib menu::cjk_consumer_tests --locked
cargo test -p fluent-components --lib menu --locked
cargo test -p fluent-components --lib tabs --locked
cargo test -p fluent-components --lib sheet --locked
cargo test -p fluent-components --lib popover --locked
cargo test -p fluent-components --lib dialog --locked
cargo test -p fluent-components --lib context_menu --locked
```

## 未验证

- 任何真实屏幕阅读器（NVDA / VoiceOver）的实际朗读与导航；本机 AX 权限未授予
- 键盘完整路径下的 pressed/长按/取消（按住移出后释放）
- dark / high-contrast 下的对比度
- 修复后的中文 IME 真机复测（`aa1cf6c` 的用户通过记录属于修复前/源输入基线）
