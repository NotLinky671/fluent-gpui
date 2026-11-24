# Carousel 首尾循环验证（2026-11-24）

## 现象

`Carousel` 默认在端点停住：第 1 张按「上一张」不动，最后一张按「下一张」不动，箭头同时置灰。
Fluent 站点的轮播示例是首尾相连的——最后一张再往后回到第一张，第一张再往前回到最后一张。

## 根因

两处都写在组件里，与动画无关：

- `crates/fluent-components/src/carousel.rs` 的 `Carousel::new` 里 `circular: false`，
  所以 `prev_disabled = !circular && current == 0`、`next_disabled = !circular && current + 1 == count`
  在端点成真，箭头与方向键都被挡住。
- 循环分支本身是存在的（`advanced` / `previous` / `step_cursor` / 自动播放都传 `circular`），
  只是默认不打开，等于功能被默认值关掉。

上游对照：`@fluentui/react-carousel@9.9.16` 的 `useCarousel` 里 `circular` 默认 `false`，
但站点示例传了循环；本库按站点示例的默认行为交付，端点停用交给 `.circular(false)`。

## 改法

1. `Carousel::new` 默认 `circular: true`；`.circular(bool)` 的文档写明默认值与 `false` 的效果。
2. 跨首尾的切换仍然只走**一步**。`slide_motion` 把循环边界识别为环序上的相邻：
   - 末张 → 首张：行按 `[1, 2, …, 末张, 首张]` 这个旋转顺序绘制，偏移从 `count - 2` 位置走到
     `count - 1` 位置（一步）；
   - 首张 → 末张：行按 `[末张, 首张, 1, 2, …]` 绘制，偏移从位置 1 走到位置 0（一步）；
   - 其余情况旋转量为 0，偏移仍从旧索引走到新索引。
   旋转前后的像素完全相同（只有整步平移），所以这次重排不可见；滑行走完的那一帧清掉记录，
   下一帧回到未旋转的顺序，落位帧与静止帧也逐像素一致。
3. 上游用 Embla 复制幻灯片来做到同一件事；这里没有可复制的元素（幻灯片是调用方给的一次性
   `AnyElement`），旋转绘制顺序是等价替代，代价是本帧的行里多一次 `rotate_left`，不复制元素。
4. 循环时点标记走较近的方向：4 张里从第 1 张点第 4 张是一步后退，非循环时是三步前进。

## 回归

`crates/fluent-components/src/carousel/motion_tests.rs` 新增 4 条（该文件合计 11 条）：

| 测试 | 断言的可观察行为 |
| --- | --- |
| `the_last_slide_wraps_forward_as_a_single_step` | 末张按「下一张」请求 `0`；请求帧仍停在末张；半程末张与首张**并排且无缝**，首张只前进了一步；300ms 后首张落在原末张的位置 |
| `the_first_slide_wraps_backwards_as_a_single_step` | 首张按「上一张」请求 `count - 1`；半程末张从左侧进入并与首张并排；落位后末张在舞台左缘 |
| `a_new_carousel_wraps` | 不调用 `.circular(..)`、只用 `Carousel::new(..)` 的实例就循环：上一张请求末张并滑过去 |
| `a_clamped_carousel_stops_at_the_ends` | `.circular(false)` 时端点的箭头不发出请求，行也不动 |

另外 `crates/fluent-components/src/carousel/review_tests.rs` 的 `Look` 增加 `circular` 字段
（默认 `true`），`disabled_chevrons_cannot_emit_requests_from_the_keyboard` 显式构造
`circular: false`——它测的正是端点停用这条路径。

`a_jump_across_several_slides_is_one_trip` 由「0 → 3 三张一次滑行」改为「0 → 2 两张一次滑行」：
循环模式下 0 → 3 是一步后退（见上），不能再用它代表多张跳转。

## 破坏证据

`target/breakage_wrap.py` 逐条改坏实现、只跑受影响的测试、`finally` 还原并刷新 mtime：

| 破坏 | 结果 |
| --- | --- |
| `wraps_forward` / `wraps_backward` 恒为 `false`（退回"跨端点也当普通跳转"） | 正向、反向、默认三条循环测试全红 |
| `Carousel::new` 的默认值改回 `circular: false` | `a_new_carousel_wraps` 红 |
| 保留旋转顺序，但偏移仍以 `current` 为终点 | 正向循环测试红（会扫过整行） |

## 检查

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 退出 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 退出 0（只有既有 3 条 unused workspace dependency 提示） |
| `cargo test -p fluent-components --lib carousel --locked` | 35 passed |
| `cargo test --workspace --locked` | 全绿（`fluent-components` 412、`fluent-core` 186，其余包 0 failed） |
| `cargo doc --workspace --no-deps --locked` | 退出 0（两条既有私有项链接告警） |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 passed（41 张全等） |
| `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery` | 退出 0 |

基线没有漂移：端点的箭头只在命中测试与请求路径上停用，绘制出的像素与可用时相同。
`cargo deny check` 未运行：沙箱对 `~/.cargo` 只读，advisory 数据库无法加锁。

## 未验证

- **原生窗口里的跨端点滑行**：`request_animation_frame()` 只在真实窗口推进帧；测试是手动推进时钟后
  读 `painted_quads()`，证明的是"每帧画在哪"，不证明真实窗口的帧节奏。上一轮（`357d284`）也卡在
  这条路上：前台锁拒绝 `SetForegroundWindow`，`PostMessage` 的鼠标消息被 GPUI 忽略，
  `ImageGrab` 在窗口被遮挡时截到的是覆盖窗口。
- **读屏软件对循环后索引的播报**：只验证了发布出的 `aria_selected` / `aria_position_in_set` 节点，
  没有接真实读屏。
- **触摸/拖拽跨端点**：本组件没有拖拽（与上游差异第 2 条），不适用。
- 依赖 `.circular(false)` 的用户会看到端点箭头"看得见但不可用"：禁用态的配色与可用态相同（基线未漂移
  即是证据），这是 `Button` 禁用配色的既有缺口，不在本次范围。
