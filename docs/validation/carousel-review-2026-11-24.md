# Carousel 审核修复（2026-11-24）

针对 `fcb238d` 的六项问题：不可见幻灯片的交互、窄窗口导航、`default_index`、受控自动播放、`peek` 偏移、导航键盘与无障碍语义。

## 一、屏幕外的幻灯片不再接收交互

**根因**：全部幻灯片都挂在轨道上，`overflow_hidden` 只裁绘制。`Div::prepaint` 先于 `paint` 执行，hit box、Tab 停靠点和 a11y 节点都在那一阶段写入，所以"看不见"与"不可交互"没有任何关系；`visibility: hidden` 也不够，因为 `Div::paint` 的提前返回发生在 prepaint 之后。

**修法**：

- `vendor/gpui-pre` 增加一次性作用域：`Window::with_inert` / `Window::is_inert`，并在三处入口检查——`Div::prepaint` 的 hit box（`elements/div.rs`）、tab stop 插入（同文件）、a11y 节点 push（`element.rs`）。
- 新增 `crates/fluent-components/src/inert.rs`：`Inert` 元素只转发 layout、prepaint 与 paint，并在 prepaint/paint 外套 `window.with_inert(..)`。当前幻灯片正常挂载，其余幻灯片包在 `Inert::new(cell)` 里——像素保留，指针、Tab、a11y 全部消失。
- 切页时若焦点仍在即将隐藏的幻灯片内部（`slides[current].contains_focused`），焦点移到导航行；焦点在轮播外则原样保留（导航行没有 `on_mouse_down` 抢焦点）。

## 二、窄窗口里的导航

**根因**：导航行是 `justify_center` 且不可收缩，8 张缩略图（每张 40–48 加 8 的外边距）把整行推到 320 逻辑像素之外，播放键与下一张按钮的中心各越界 74 px。

**修法**：本帧量出的舞台宽度（`canvas` 上报到 `carousel-width-*`）与标记区所需宽度比较，`marker_width * count + chrome > viewport` 时标记区变 `flex_1().min_w(px(0.)).overflow_x_scroll().track_scroll(..)`，宽窗口仍是 `flex_none()`，外观不变。当前标记变化时 `scroll_to_item`，所以键盘走到第 8 张时它一定在视野内。舞台随宽度收缩（`slide_width` 由规格按可用宽度算），媒体宽度交给调用方。

## 三、`default_index` 只初始化一次

**根因**：组件在渲染期读 `selected` 时把 `default_index` 当作回退值，于是每次重绘都可能再次落到默认页，索引 0 与"未初始化"无法区分。

**修法**：`Track { started, index, .. }` 里加一次性标记。第一帧 `if !started { started = true; index = default_index.min(count - 1) }`，之后只由交互改变；幻灯片数量变化时把索引夹到新范围。

## 四、自动播放遵守受控状态

**根因**：计时靠渲染期的 `request_animation_frame` 驱动，既让等待期间逐帧重绘，也在受控场景下把内部索引写脏；暂停时没有取消机制，旧的唤醒会和新的一起触发。

**修法**：计时搬到窗口执行器（`window.spawn` + `executor.timer`），每次唤醒先校验 `Autoplay.generation` 与 `playing`；暂停、重启、手动切页都经 `reset()` 递增 `generation` 并丢弃 `Task`（丢弃即取消）。受控时只调用 `on_index_change(next)`，`Track.index` 不动，所以轨道、标记、箭头禁用态与 a11y 选中在到点那一帧仍然反映 `.index(0)`。渲染期不再请求动画帧。

## 五、`peek` 与轨道偏移

**根因**：`spec::carousel::slide_offset` 把 20 px 的幻灯片间距算进目标位置，而实际轨道没有对应的 `gap`，第二张激活时整体左移 20 px。

**修法**：`peek > 0` 时轨道 `row.gap(spec.slide_gap)`，与公式同源；无 `peek` 时不加间距，切页行为不变。

## 六、导航的键盘与无障碍

**修法**：

- 导航行是唯一 Tab 停靠点（`track_focus` 一个 handle），播放键与两个 chevron 都 `.focusable(false)`（`Button` 新增 `focusable(bool)`），由导航行用 ←/→ 移动游标、Enter/Space 激活。可见焦点环用 `canvas` 画（`fill(transparent)` + 2 px `stroke_focus_2` 边框），不参与布局，也不改变行宽。
- 缩略图发布与分页点相同的 `aria_label("Slide i of n")`、`aria_selected`、`aria_position_in_set`、`aria_size_of_set`；导航行是 `Role::Group` + `"Carousel navigation"`。

## 代码清单

| 文件 | 改动 |
|---|---|
| `vendor/gpui-pre/src/window.rs` | `inert_depth`、`with_inert`/`is_inert` |
| `vendor/gpui-pre/src/elements/div.rs` | hit box 与 tab stop 在 inert 作用域内跳过 |
| `vendor/gpui-pre/src/element.rs` | a11y 节点在 inert 作用域内跳过 |
| `crates/fluent-components/src/inert.rs` | 新增 `Inert` 元素 |
| `crates/fluent-components/src/button.rs` | `focusable(bool)` |
| `crates/fluent-components/src/carousel.rs` | 重写状态、计时、布局、焦点与导航 |
| `crates/fluent-components/src/carousel/review_tests.rs` | 新增 7 条窗口级回归 |
| `docs/subsystems/carousel.md` | 结构、状态归属、无障碍、差异、测试表 |

## 回归

`cargo test -p fluent-components --lib carousel --locked` → **15 passed**（原有 8 条 + 新增 7 条）。

| 测试 | 断言的可观察行为 |
|---|---|
| `a_slide_off_screen_leaves_the_interaction_order` | a11y 树里只有当前页的按钮；点击屏幕外位置不触发任何请求 |
| `the_tab_order_skips_the_slides_off_screen` | Tab 恰好经过可见幻灯片、导航行、外部按钮三个停靠点；行内 ←/→ 切页，Enter 激活 |
| `the_keyboard_follows_the_visible_slide` | 自动播放在焦点位于幻灯片内时切页，焦点被移到导航行，之后键盘仍能切页 |
| `the_navigation_fits_a_narrow_window` | 320 px + 8 张缩略图：所有控件中心与缩略图都落在轮播边界内，8 个名称齐全，连按 → 到最后一张完整可见 |
| `peek_aligns_the_active_slide_with_the_stage` | `.peek(24.)` 切到第二张时第二张贴齐舞台左缘，第三张露出 |
| `default_index_seeds_the_carousel_once` | `.default_index(1)` 首屏第二张，之后能用键盘与按钮回到第一张；`.default_index(0)` 是有效值 |
| `autoplay_asks_without_moving_a_controlled_carousel` | 受控 `.index(0)` 到点只发请求、画面不动；暂停后静默；恢复后每个间隔一次；恢复前把焦点放出去则不被抢回 |

`cargo test -p fluent-core --lib carousel --locked` → 8 passed（规格未改）。

## 旧实现 / 定向破坏证据

每例改一处实现、只跑对应测试、`finally` 还原并刷新 mtime：

| 破坏 | 结果 |
|---|---|
| `Inert::new(cell)` 换回裸 `cell` | a11y 与 Tab 顺序两条 FAILED |
| 计时唤醒不再检查 `contains_focused` | `the_keyboard_follows_the_visible_slide` FAILED |
| `let scrollable = ...` 改成 `false` | `the_navigation_fits_a_narrow_window` FAILED |
| 缩略图名称 `index + 1` 改成 `index + 2` | 同上 FAILED |
| `row.gap(spec.slide_gap)` 改成 `row.gap(px(0.))` | `peek_aligns_the_active_slide_with_the_stage` FAILED |
| `if !track.started` 改成 `if true` | `default_index_seeds_the_carousel_once` FAILED |

**造不出旧实现的一条**：去掉计时任务的 `generation` 判据后测试仍然通过。暂停时 `Autoplay.task = None` 已经丢弃 `Task`（即取消），旧唤醒不存在；`generation` 只是纵深防御（例如未来改成不取消的计时）。这一点不写成"已由测试保护"。

## 检查结果

| 命令 | 结果 |
|---|---|
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0（仅 3 条既有的 unused workspace dependency 提示） |
| `cargo test -p fluent-components -p fluent-core --lib carousel --locked` | 15 + 8 passed |
| `cargo test --workspace --locked` | 613 passed / 1 ignored |
| `cargo doc --workspace --no-deps --locked` | 0 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 passed（41 张全等） |
| `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery --locked` | 0 |
| `cargo deny check` | 未运行：沙箱下 `C:\Users\nothh\.cargo` 只读，`failed to obtain lock file … advisory-dbs\db.lock` |

**像素基线没有变化**：宽窗口布局按要求保持原样。重写过程中导航行一度多出 `.gap(px(4.))`，两条 carousel 基线各差 272 px（0.137%，只有左右 chevron 各外移 4 逻辑像素）；去掉该 `gap` 后基线回到全等，说明修复没有顺手改动宽窗口的视觉。

## 未验证

- 真实原生窗口里的鼠标与触摸拖动：本版没有触摸手势，指针只用于点击。
- 屏幕阅读器的实际播报（`Group` 导航行、`Tab` 标记、`toggled`/`selected` 只在 a11y 树 JSON 层验证）。
- 高对比度与深色主题下的导航外观（测试与基线只用 `web_light`）。
- `Inert` 对其它组件的复用：目前只有 Carousel 使用，尚未在别的浮层/虚拟列表上验证。
