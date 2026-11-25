# Carousel 环绕预览验证（2026-11-25）

## 问题与结果

| 操作 | 修复前 | 修复后 |
| --- | --- | --- |
| 两页、`.peek(px(24.))`、受控索引 0，点「上一张」并由调用方接受 1 | 零位移首帧只剩第一张，右侧 24 逻辑像素的第二张预览消失，直到落位才回来 | 首帧与切页前逐像素一致：第一张仍在 x=4，第二张预览仍在 x=340 |
| 六页、`.peek(px(24.))`、受控索引 5 改为 1（向前两步的最短路径） | 299ms 的运动帧缺少第 3 张预览，落位帧恢复静止页序时它才在 x=340 出现 | 第 3 张随轨道一起进入，299ms 与落位帧都在 x=340 |
| 两页、受控索引 1，点「下一张」 | 落位前预览消失，落位帧才恢复 | 预览在落位前 20ms 已可见，落位帧仍在 x=340 |

改动位于 [Carousel 组件](../../crates/fluent-components/src/carousel.rs) 的轨道绘制，公开 API 未变：
`.slide(impl IntoElement)`、`.slides(..)`、`.peek(..)`、`.circular(..)` 全部保持原样。样式规格、共享动效 token 与
无障碍发布路径无改动。已同步 [Carousel 说明](../subsystems/carousel.md)。

## 根因

两处跳变是同一个原因：`peek` 布局下行宽是「幻灯片宽度 + 间距」的整数倍，行可能比舞台短。

- 两页、`peek 24` 时幻灯片宽 316、间距 20，行宽 672，舞台 360。两页向后环绕时页序是 `[1, 0]`、偏移 -336，
  行尾在 336，舞台右侧还空着 24 像素——这 24 像素本该是第二张（页序首格）的预览，而它整块被裁在左侧
  （-332 到 -16），于是没有任何元素画在那里。
- 六页向前环绕时页序把目标页排在末尾（`to + 1`），目标页之后没有页，行尾同样落在 336。

`330817e` 里的旋转量只决定「哪一页排在行尾」，没有决定「行尾之后有没有格子」，所以两处都在行程中露出空槽，
落位帧换回静止页序后才补上。

## 改法

行构建时先算 `row_edge = offset + (slide_width + gap) * count`。当循环、`peek > 0`、`row_edge < 舞台宽`
且页序首格完全被裁在左侧（`offset + slide_width <= 0`）时，把页序首格从行首取出：

- 原位置留一个同宽空 div 作占位，保持后续页面的几何位置与 `gap` 节奏不变；
- 取出的那一页画在行末的预览槽里，仍是调用方的同一个 `AnyElement`，一帧只绘制一次——没有第二份拷贝；
- 预览格沿用该页原有的可达性：它是当前页就仍是当前页，否则包在 `Inert` 里。`track_focus` 只在它有焦点句柄时
  照常挂上，不产生第二个 Tab 停靠点、不新增指针目标，也不新增无障碍节点。

`slide_motion` 的旋转规则**没有改**。先前的分析认为六页前向环绕应把旋转量从 `to + 1` 改成 `from`，实测在加上
预览槽之后两种旋转在每一帧的绘制几何上不可区分（破坏该改动后逐帧测试仍然通过），因此回滚——不可验证的行为
变更不进仓库，真正的共同根因是上面那条「行尾之后没有格子」。

## 回归

[滑行与几何用例](../../crates/fluent-components/src/carousel/motion_tests.rs)新增三条，全部按逐帧绘制断言：

| 用例 | 断言 |
| --- | --- |
| `a_two_slide_wrap_backwards_keeps_the_peek_on_the_first_frame` | 静止时 0 在 4、1 在 340；点击只请求一次 1；接受后零位移首帧仍是 0 在 4、1 在 340；半程 1 从左侧进入且与 0 边对边（间距 336）；满时长后 1 在 4 |
| `a_forward_wrap_keeps_the_successor_preview_before_the_landing_frame` | 首帧 5 在 4、0 在 340；280ms 时后继页 2 在 (340.5, 360) 随轨道进入；299ms 时 1 在 4、2 在 340；落位帧相同 |
| `a_two_slide_wrap_forward_brings_the_preview_back_before_the_landing_frame` | 静止时 1 在 4、0 在 340；点击只请求一次 0；首帧不变；半程边对边；落位前 20ms 预览可见；落位帧 1 在 340 |

[审核用例](../../crates/fluent-components/src/carousel/review_tests.rs)新增
`the_wrapped_preview_adds_no_stop_and_no_node`：同样的两页受控 1，分别以 `peek 0` 与 `peek 24` 开窗，比较 Tab 环
停靠点数量与排序后的无障碍标签，两者必须相同。

既有 44 条组件用例与 12 条规格用例全部通过，`wrap` 系列（`peek 0`）与
`wrapping_to_the_first_slide_restores_the_peek_on_the_landing_frame`（落位 index 0 时行比舞台长，不触发预览槽）
未受影响。

## 旧实现上的失败

把 `git show HEAD:crates/fluent-components/src/carousel.rs` 换回去逐条运行，再还原并 touch：

| 用例 | 结果 | 断言原文 |
| --- | --- | --- |
| 反向两页 | `FAILED. 0 passed; 1 failed` | `the peek is still there on the first frame: inf against 340` |
| 六页前向 | `FAILED` | `the successor travels in with the row: inf in [(1, 5.0)]` |
| 前向两页 | `FAILED` | `the wrapped page shows through at rest: inf` |

`inf` 是 `left_of` 在整页都不在舞台上时返回的哨兵值。

## 破坏矩阵

| 破坏 | 结果 |
| --- | --- |
| 去掉预览槽（回到 `330817e` 的绘制） | 反向两页与前向两页两条 RED |
| 预览格不包 `Inert` | `the_wrapped_preview_adds_no_stop_and_no_node` RED |
| 把 `slide_motion` 的旋转量改成 `from` | 全部 GREEN，因此该改动已回滚（见「改法」） |

## 检查

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all --check` | 通过 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过（仅既有 3 条未使用 workspace 依赖提示） |
| `cargo test -p fluent-components -p fluent-core --lib carousel --locked` | 通过，组件 44 条、规格 12 条 |
| `cargo test --workspace --locked` | 通过，`fluent-components` 423 条、`fluent-core` 187 条，其余包 0 失败 |
| `cargo doc --workspace --no-deps --locked` | 通过，保留 `AllEntry → BLOB` 与 `carousel → inert` 两条既有私有项链接告警 |
| `cargo deny --offline --locked --config <合并配置> check` | 通过：advisories ok、bans ok、licenses ok、sources ok；使用本地快照 `2026-11-22` |
| `cargo run -p xtask --locked -- gen-tokens --check` | 通过 |
| `cargo run -p xtask --locked -- gen-icons --check` | 通过 |
| `cargo run -p xtask --locked -- gen-icon-catalog --check` | 通过 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 通过，41 张基线全等（滑行只在运动帧发生，静止基线不变） |
| `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery` | 通过 |

## 未验证

- 真实窗口里的动态滑行：合成输入到不了 GPUI 窗口（`SetForegroundWindow` 被前台锁拒绝，`PostMessage` 被忽略），
  逐帧证据全部来自测试窗口的可控时钟。预览槽在真实帧节奏下的观感未目视确认。
- 其他平台、深浅主题、不同 DPI 缩放下的预览槽宽度。
- 读屏软件对预览槽的实际播报（只断言了节点集合与 Tab 停靠点数量不变）。
