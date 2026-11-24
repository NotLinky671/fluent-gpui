# Carousel 滑行（2026-11-24 补）

## 现象

v1 的 Carousel 切页是瞬移：按下一步，轨道直接出现在新偏移上，中间没有任何帧。
代码里就是一句 `let offset = target;`，注释写着"渲染期读到的时钟在连续帧之间不前进"。

## 根因

1. 那条注释的结论是错的。`cx.background_executor().now()` 在 render 里读没有问题，错的是测试：
   v1 从来没有在两次 `draw` 之间推进时钟（`advance_clock`），所以每次渲染读到同一个时刻，
   看起来时间"没有前进"。`the_row_travels_partway_then_lands_flush` 证明只要推进时钟再画，
   渲染期就能看到时间前进。
2. 记录滑行的时机必须只在"索引真的变了"时。第一版在每次渲染都写 `track.motion`，
   同一帧的第二遍绘制就把它清掉了，动画一帧落到终点——`a_repaint_mid_trip_keeps_the_clock`
   就是为这个写的。

## 上游依据

- Fluent 的 Carousel 建在 Embla 上：`useCarousel` 传入 `motion = 'slide'`，
  `CarouselSlider` 的样式表只有 `display:flex`、`overflow-anchor:none`，以及 elevated 外观下的
  `gap: 20px`——**没有 CSS transition**。位移由 Embla 逐帧写 `transform` 完成。
- 所以没有可抄的时长与曲线。这里取 Fluent 的 slow 档 300ms（`DURATION_SLOW`）与
  `curve.decelerate_mid`，且不按距离缩放：跨一张与跨三张都是 300ms。这是本实现的取舍，不是上游数值。

## 改法

| 层 | 位置 | 内容 |
| --- | --- | --- |
| spec | `crates/fluent-core/src/spec/carousel.rs` | `DURATION_SLIDE`、`slide_progress(progress, ease)`、`CarouselSpec::slide_offset_between(from, to, slide_width, peek, progress)` |
| 组件 | `crates/fluent-components/src/carousel.rs` | `Track.motion: Option<SlideMotion { from, started }>`；只有 `shown` 变化时写入；渲染时算进度，`progress < 1.0` 时 `window.request_animation_frame()`；减少动效时不记录、直接落位 |
| 测试设施 | `carousel/tests.rs` | `settle` 末尾追加 `animate`（8 帧 × 60ms），让既有断言仍在落位后取值 |
| 测试设施 | `carousel/review_tests.rs` | `open` 里开启减少动效：这组量静止布局，而推进到滑行结束的时钟跳跃会顺带触发自动播放计时 |

## 回归

| 测试 | 断言的可见行为 |
| --- | --- |
| `the_first_frame_leaves_the_old_slide_in_place` | 请求帧仍在旧布局，新页还未进场 |
| `the_row_travels_partway_then_lands_flush` | 半程在途且已过半（减速曲线），终态贴齐舞台左缘，误差 < 1px |
| `a_jump_across_several_slides_is_one_trip` | 点第 4 个 step：一次滑行跨三张，半程在 (1, 3×舞台) 之间 |
| `the_trip_is_over_at_the_slow_duration` | 300ms + 16ms 后落位，再推进 200ms 不漂移 |
| `a_repaint_mid_trip_keeps_the_clock` | 同刻重绘两次位置不变，且此刻确实在途中（不是已落位） |
| `reduce_motion_moves_the_row_at_once` | 减少动效时第一帧就落位，仍发出一次切页请求 |
| `a_controlled_carousel_that_refuses_does_not_move` | 受控拒绝时轨道不动 |

## 定向破坏

`target/breakage_motion.py` 逐条把实现改成旧版或错版，只跑该发现的测试，跑完还原文件并重置时间戳。

| 破坏 | 期望失败的测试 | 结果 |
| --- | --- | --- |
| 偏移段换回 `let offset = spec.slide_offset(current, …)`（v1 的瞬移） | 首帧、半程、跨三张、同刻重绘 | 4 条全红 |
| 滑行记录改成每次渲染都重设（第一版的错误） | `a_repaint_mid_trip_keeps_the_clock` | 红 |
| `if cx.reduce_motion()` → `if false` | `reduce_motion_moves_the_row_at_once` | 红 |

三条破坏共 6 个测试运行，全部按预期失败（`1 failed`）。

## 检查

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（仅既有 3 条 unused workspace dependency 提示） |
| `cargo test -p fluent-components --lib carousel --locked` | 31 passed |
| `cargo test -p fluent-core --lib carousel --locked` | 12 passed |
| `cargo test --workspace --locked` | 全绿（`fluent-core` 186、`fluent-components` 408 等各包 0 failed） |
| `cargo doc --workspace --no-deps --locked` | 通过（两条既有的「文档链接指向私有项」提示，与本次无关） |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 passed，41 张基线全等（截图取静止帧，动画不改首帧） |
| `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery` | 见交付说明 |
| `cargo deny check` | 未运行：沙箱对 `~/.cargo` 只读，advisory 数据库无法加锁 |

## 未验证

- **原生窗口里的目视滑行**：本轮没有取到。窗口被其它前台应用遮挡，`SetForegroundWindow` 被系统
  前台锁拒绝，`AttachThreadInput`、`SetWindowPos(HWND_TOPMOST)`、`PostMessage(WM_LBUTTONDOWN)`
  都未能把点击送达应用，`ImageGrab` 截到的是覆盖窗口。`request_animation_frame()` 驱动的逐帧重绘
  只有真实窗口走这条路，自动化测试是手动推进时钟——这一条仍待在有干净前台的机器上目视确认。
- 时长 300ms 没有上游数值可对照，是取舍；同样没有测 40ms 帧预算下的实际帧率。
- 跟手拖拽（Embla 的 drag）没有实现，滑行只由切页请求触发。
