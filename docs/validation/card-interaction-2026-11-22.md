# Card 交互审核修复（2026-11-22）

审核对象：`d7c71b4 feat(card): a Fluent card with preview bleed, selection and a focus ring`。五个问题都先在 `vendor/gpui-pre` 里找到对应的机制，再改组件；七个窗口级回归都在旧实现（或定向破坏）下变红。

## 1. 子控件激活被卡片接收

**根因**：上游 `Button` 的 click 处理会 `stopPropagation`，GPUI 的 `gpui_base::Button`（`vendor/gpui-base/src/button.rs:256`）不会。所以 header/footer 的 action 按钮、右上角的 `floating_action` 被点击后，`MouseUp` 继续冒泡到卡片，卡片的 `on_click` 跟着跑、`on_select` 也跟着请求翻转。卡片根上的 `on_mouse_down` 还会把 pressed 点亮。

**修法**：三种 action 槽都经 `action_zone(..)` 包裹——一个 prime 掉 `on_mouse_down` / `on_mouse_up` 并 `stop_propagation` 的容器。按钮在更深处先处理自己的事件，冒泡到这一层被截住；卡片既收不到按下（pressed 不亮）也收不到 click。键盘激活走焦点，不经过指针路径，所以不受影响。

**测试**：`a_child_action_button_does_not_activate_the_card` —— 依次点三个 action 按钮，断言每个按钮各执行一次、卡片 `clicks == 0`、`requests` 为空。

## 2. 焦点注册

**根因**：卡片根无条件 `track_focus` + `tab_stop(true)`，于是纯展示卡与禁用卡也进 Tab 序，点击它们还会把焦点从调用方手里抢走。焦点环本身也 `track_focus` 了同一个 handle，进一步扩大了这个范围。

**修法**：`live = (interactive || selectable) && !disabled`；只有 `live` 时才走 `tab_stop(true).track_focus(..)`，并且 `let focus = focus.tab_stop(live);` 把共享的 `FocusRef.tab_stop` 也关掉。非 `live` 直接 `return root`，连 hover/press/click 监听都不挂。

**测试**：`a_presentation_card_takes_no_tab_stop`（从容器按 Tab 直接落到卡后外部按钮）、`a_disabled_card_keeps_the_focus_it_found`（先聚焦外部控件，再点禁用卡，焦点不动）。

## 3. 按下态没有清理

**根因**：`div.rs:210` 的 `on_mouse_up` 只在 `phase == Bubble && hitbox.is_hovered(window)` 时回调。在卡内按下、拖到卡外释放，`on_mouse_up` 根本不跑，pressed 永远亮着，表面停在按下色。

**修法**：额外挂 `on_mouse_up_out(MouseButton::Left, ..)`——它在 `DispatchPhase::Capture && !hitbox.is_hovered(window)` 时回调，正好覆盖"抬起指针已经离开"的情形，清掉 pressed。

**测试**：`dragging_off_the_card_cancels_the_press`（卡内按下 → 移出 → 卡外抬起：`clicks == 0`、表面回到静止色；移回是 hover 色；再点命中一次）。

## 4. `on_click` 收到合成事件

**根因**：激活闭包签名是 `Fn(&mut Window, &mut App)`，`on_click` 里只能传 `ClickEvent::default()`，调用方拿不到坐标、修饰键、键位与元素边界。

**修法**：`ActivateHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>`，`on_click` 的 `event` 原样交给调用方。

**测试**：`the_click_handler_receives_the_real_event`（带 Shift 点击 → 记录到 `execute` 位置与 `shift == true`；键盘激活 → 记录到 `Keyboard` 且 bounds 非零）。

## 5. 键盘激活两次

**根因**：组件手写 `on_key_down` 处理 Enter/Space，而 GPUI 自己的 click 监听（`div.rs:3129` 起）在元素聚焦时也把一次完整按下转成 `ClickEvent::Keyboard`。两条路径同时生效，一次按键激活两次；手写那份还不带"拒绝修饰键、拒绝按键重复"的规则，Ctrl+Space 与长按都会误触发。

**修法**：删掉整个 `on_key_down`，完全交给 GPUI：它已经检查 `!stroke.modifiers.modified()`，并用 `pending_keyboard_down = (enter|space).then_some(window.focus_generation)` 保证一次按下只发一次、重复 KeyDown 不累加。

**测试**：`keyboard_activation_fires_once`（Enter 一次 → 1；Space 一次 → 1；Ctrl+Space 不变；按住产生三次 KeyDown 再抬起只加 1）、`a_child_button_takes_the_keyboard_activation`（点击聚焦 footer 按钮后按 Space：按钮 +1、卡片 +0）。

## 焦点环的连带修复

焦点环原来是 `absolute + size_full + track_focus(&卡片 handle)` 的 div。它铺满整张卡，而 `paint_mouse_listeners` 会给每个 track 了 handle 的元素注册"按下移焦"，于是**任何**在卡内的按下都会先聚焦卡片，header/footer 的按钮永远拿不到焦点（实测：点 footer 按钮后焦点是卡片的 `5v1`，不是按钮的 `3v1`）。

改成 `canvas` 画：`focus.is_focused(window) && window.last_input_was_keyboard()` 时 `paint_quad` 一圈 2px `colorStrokeFocus2`。`canvas` 不进入 hitbox 链，层级仍在出血的 preview 之上，也不再干扰子控件。

## 定向破坏

每例只改一处、跑对应测试、`finally` 还原并刷新 mtime：

| 破坏 | 结果 |
|---|---|
| 去掉 `action_zone` 里的两个 `stop_propagation` | `a_child_action_button_does_not_activate_the_card` FAILED |
| 删掉 `if !live { return root; }` 且 `tab_stop(live)` → `tab_stop(true)` | `a_presentation_card_takes_no_tab_stop`、`a_disabled_card_keeps_the_focus_it_found` FAILED |
| 删掉 `on_mouse_up_out` | `dragging_off_the_card_cancels_the_press` FAILED |
| 把 `on_key_down` 那份手写激活加回来 | `keyboard_activation_fires_once` FAILED（激活两次） |
| `activate` 改传 `ClickEvent::default()` | `the_click_handler_receives_the_real_event` FAILED |
| 焦点环换回铺满卡片的 `track_focus` div | `a_child_button_takes_the_keyboard_activation` FAILED（焦点被卡片抢走） |

## 检查结果

- `cargo test -p fluent-components -p fluent-core --lib card --locked` → **18 passed**（fluent-components，含 `card::tests` 十五条）/ **6 passed**（fluent-core spec）。
- `cargo fmt --all --check` → 0。
- `cargo clippy --workspace --all-targets --locked -- -D warnings` → 0（仅既有 3 条 unused workspace dependency 警告）。
- `cargo test --workspace --locked` → **587 passed / 1 ignored**（375+174+2+13+8+9+5+1）。
- `cargo doc --workspace --no-deps --locked` → 0（既有 1 条 `fluent-icons` 生成代码的 intra-doc 链接警告，与本次无关）。
- `cargo test -p fluent-gallery --features screenshot --test baselines --locked` → 3 passed（33 张全等；卡片基线未变，因为夹具没有焦点）。
- `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery --locked` → 0。
- `cargo deny check` → 未运行成功：沙箱把 `C:\Users\nothh\.cargo` 设为只读，报 `failed to obtain lock file ... advisory-dbs\db.lock`。

## 未验证

- 真实原生窗口里的鼠标拖动与读屏播报（全部证据来自 GPUI 测试平台）。
- `focusMode` 的焦点陷阱仍未实现：卡片是单个 Tab stop，Tab 直接离开。
- 子控件隔离只对指针路径做了断言；键盘路径靠"焦点在子按钮时按 Space 只激活按钮"这一条测试覆盖。
