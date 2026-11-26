# Dialog 对齐 Fluent 2 使用指南：非模态、关闭按钮、三段布局

日期：2026-11-26。基线：`main` 的 `4a9a47b feat: add Fluent 2 Combobox` + 未提交修改。

## 依据

[Fluent 2 Dialog usage](https://fluent2.microsoft.design/components/web/react/core/dialog/usage) 与
`@fluentui/react-dialog` 9.18.7 的实际样式（`DialogSurface` / `DialogBody` / `DialogTitle` /
`DialogContent` / `DialogActions`）。指南里此前**没有实现**的部分：

| 指南条目 | 原实现 | 本次 |
|---|---|---|
| 三种形态：模态 / 非模态 / 警报 | 只有模态与警报 | 新增 `Dialog::non_modal()` |
| 非模态：无 scrim、不锁焦点、页面可交互、外部按下不关闭 | — | 同上，靠新的 `trap_focus(false)` 钩子 |
| 头部关闭按钮（footer 里没有关闭动作时指南建议提供） | 无 | `close_button(bool)`，默认值照上游 `useDialogTitle`：非模态显示、模态不显示 |
| header / body / footer 三段，body 溢出滚动、header 与 footer 固定 | 整张卡片一起溢出 | 三段布局，body 是唯一滚动区 |
| 视口低于 360px 时整张卡片滚动（`@media (max-height: 359px)`） | 无 | 卡片 padding 内整体滚动，body 取自然高度 |
| header/body/footer 间距 = `DIALOG_GAP` 8px | 16px | 8px（`content_gap`） |
| 无 footer 时容器底部额外 24px | 无 | `padding_without_footer` = 24 + 24 |
| 打开时焦点进入对话框内第一个可交互元素 | 只聚焦卡片宿主 | `initial_focus(FocusHandle)` 指名 |
| 模态语义与焦点陷阱是两个开关 | 陷阱无条件开启 | `aria_modal` / `trap_focus` 分离 |

## 修改

| 位置 | 改动 |
|---|---|
| `crates/fluent-components/src/dialog.rs` | 三段布局；`non_modal()`、`close_button()`、`initial_focus()`；body / 短视口卡片滚动都用 keyed `ScrollHandle`；关闭按钮拦截 `Confirm` 并从宿主句柄发 `Cancel`；非模态在焦点树更新后才尝试接管焦点；卡片最小宽度不超过视口 |
| `crates/fluent-core/src/spec/dialog.rs` | `content_gap` 16 → 8（Fluent `DIALOG_GAP`）；新增 `padding_without_footer` |
| `vendor/gpui-base/src/dialog.rs` | `trap_focus(bool)`（默认 `true`）；始终渲染 `FocusTrapContainer`，用 `enabled` 开关；`close_on_escape(false)` 时拦截 `Cancel`；`non_modal_layout(true)` 降低 deferred priority 并把焦点放到卡片上，不改变默认模态宿主的子元素布局 |
| `vendor/gpui-base/src/focus_trap.rs` | 陷阱按窗口与元素路径登记；同一焦点句柄换路径时更新登记，`enabled(false)` 不再参与 `find_active_trap` |
| `crates/fluent-gallery/src/main.rs`、`sections/overlays.rs` | 新增非模态示例（无 footer，用默认关闭按钮） |
| `docs/subsystems/overlays.md`、`README*.md` | 三种形态表、三段布局、短视口回落、关闭按钮与焦点规则 |
| `vendor/VENDORED.md`、`vendor/patches/*.patch` | 记录并重新生成钩子补丁 |

`content_gap` 变化会改变卡片高度，`crates/fluent-gallery/tests/baselines/windows/light-dialog-open.png`
与 `light-dialog-sheet-open.png` 已用 `FLUENT_BASELINE_UPDATE=1` 重新生成（见下）；CI 不做像素比对。

## 证据

`cargo test -p fluent-components --lib dialog --locked`：47 个测试通过（含 `sheet::nested_tests` 的模态叠放用例），其中本次新增：

| 测试 | 观察到的行为 |
|---|---|
| `non_modal_dialog_leaves_the_page_interactive` | 卡片外按下落到页面（`behind_clicks` +1），不上报关闭 |
| `non_modal_dialog_does_not_trap_tab` | 卡片内 Tab 走到卡片外的页面控件 |
| `non_modal_dialog_still_closes_on_escape` | `Cancel` 关闭，`on_cancel`/`on_close` 都触发 |
| `the_header_close_button_follows_the_variant` | 模态默认无、`close_button(true)` 有、非模态默认有、警报永远无；按钮仍是 `Button` 角色、名称 `Close` |
| `the_header_close_button_requests_cancel_when_pressed` | 按下按钮走 `Cancel` 路径 |
| `enter_on_the_header_close_button_requests_cancel` | 关闭按钮获得焦点时 Enter 走 `Cancel`，不是 `on_ok` |
| `a_non_modal_dialog_keeps_the_page_in_the_accessibility_tree` | 页面节点留在 AX 树里 |
| `initial_focus_lands_on_the_named_handle_and_returns_it` | 打开落在指名句柄，关闭回到打开前的焦点 |
| `a_tall_body_scrolls_inside_the_card_and_keeps_its_offset` | 40 行内容滚轮滚动，重新绘制后偏移保留 |
| `a_short_window_scrolls_the_whole_card` | 800×320 下滚轮让 header 一起上移（整卡滚动） |
| `a_tall_window_keeps_the_header_off_the_scroll_path` | 800×600 下滚轮只动 body，header 不动 |
| `switching_to_non_modal_releases_the_focus_trap` | 同一 id 由模态切到非模态后，Tab 能离开卡片 |
| `a_non_modal_dialog_paints_below_an_open_modal` | 非模态卡片的绘制顺序在模态 scrim 之前 |
| `escape_in_a_nested_alert_does_not_close_the_dialog_behind_it` | 嵌套警报里按 Esc 既不关警报也不关外层对话框 |
| `enter_in_a_nested_alert_activates_its_own_action` | 嵌套警报里按 Enter 只激活警报自身聚焦的 footer 动作，不跑外层 `on_ok` |
| `an_alert_starts_focus_on_the_named_action` | `AlertDialog::initial_focus` 把焦点放在指名的 footer 动作上 |
| `opening_a_non_modal_card_under_a_modal_keeps_the_modal_in_charge` | 已有模态时打开非模态卡片，焦点不动、Tab 仍在模态内、Esc 只关模态 |
| `opening_modal_and_non_modal_together_gives_focus_to_the_modal` | 同一帧打开两个卡片，焦点落在模态的指定句柄上 |
| `a_card_never_widens_past_a_narrow_window` | 比较实际绘制的圆角卡片边界：模态 360px/240px、非模态 240px，卡片宽与窗口宽一致且横坐标为 0 |
| `the_base_modal_dialog_keeps_its_full_window_popup_layout` | 直接用 base Dialog，80px 宽的绝对定位 popup 贴窗口右上角，`h_full()` 仍取整个窗口高度 |

此前有记录的五项反向验证：把 `enabled(self.trap)` 写成 `enabled(true)`、把 priority 改回
`MODAL_PRIORITY`、去掉 `Cancel` 拦截、去掉非模态的焦点守卫、去掉警报的 `enter` → `NoAction`
绑定，对应测试分别失败，改回后通过。

本轮再用修复前的代码运行上表最后三个回归：同步焦点守卫让焦点落到非模态句柄；未截断的
`min_w(280px)` 让 240px 窗口中的卡片左缘落在 −20px（2× 缩放下为 −40px）；原来的内层 panel
让 base popup 左上角落在 `(240, 240)` 而非 `(560, 0)`。修复后均通过。恢复模态的全视口布局后，
切换形态的测试也曾失败（旧路径的有效 trap 未释放），按焦点句柄替换登记后通过。

非模态的“页面控件可聚焦”一条由 `non_modal_dialog_leaves_the_page_interactive` 直接断言：按下卡片外
的页面控件后 `window.focused` 必须是该控件；这依赖宿主全视口层不再 `track_focus`（trap 与 key
context 移到卡片大小的 `panel` 上）。

其他：`cargo fmt --all`、`cargo fmt --all --check`、
`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、
`cargo doc --workspace --no-deps --locked`、`python scripts/vendor-patches.py` 和
`python scripts/vendor-patches.py --check` 均通过。rustdoc 仍报告 `AllEntry` 与 `carousel` 各一条已有的私有链接警告。

本轮以比较模式运行 `cargo test -p fluent-gallery --features screenshot --test baselines --locked`，3 个测试通过。
`light-dialog-open.png` / `light-dialog-sheet-open.png` 先前因 8px 行距重新生成；本轮修复后，两张实测图
与当前基线的 RGBA 像素完全一致，没有再次更新基线。

环境差异记录：早先一次本机截图运行中，`card-selectable` 和 `breadcrumb-medium` 分别漂移了
12344 / 3576 px；同轮在 HEAD 上复跑也报告了相同的像素计数，并非这次 Dialog 改动引入。
本轮实测未复现，两张实测图与基线的 RGBA 像素也完全一致；对应基线没有改动。

## 未验证 / 已知限制

- 真实屏幕阅读器对非模态对话框（`aria_modal(false)`）的朗读未验证。
- 非模态对话框与页面滚动的交互（卡片随页面滚动还是固定）未验证；当前卡片仍在窗口内居中固定。
- 卡片高度受视口约束后，超长标题与超长 footer 的换行组合未验证；窄窗口测试只覆盖卡片表面边界。
- body 滚动区的子节点若被裁切，仍在 Tab 序列里且不会自动滚动到可见；`initial_focus` 也必须由调用方
  保证指向卡片内的节点（宿主本身不是可交互元素）。
- 截屏 fixture 未覆盖头部关闭按钮与无 footer 两种形态，这两项只有行为测试与 gallery 示例覆盖。
- `settle` 会连画两帧，所以“首帧”断言（如焦点交接）实际观察的是稳定后的状态。
