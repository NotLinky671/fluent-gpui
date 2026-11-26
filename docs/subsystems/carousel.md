# Carousel

让用户在当前页里横向翻看一组内容（推荐文章、产品、人物、卡片）。导航独立于页面其余部分，
整个导航行是一个 Tab stop，方向键在组内移动；自动播放必须始终有暂停开关。

## 取值来源

`@fluentui/react-carousel@9.9.16` 的样式表，逐条抄进 `crates/fluent-core/src/spec/carousel.rs`：

| 项 | 值 |
| --- | --- |
| step 高 / 宽 | 8 / 8（选中 16） |
| step 内边距 | 8（选中 4），所以每格占位恒为 24×24 |
| step 圆角 | 4 |
| step 不透明度 | 静止 0.6、hover 0.75、按下 1 |
| 导航行与舞台的间距 | 12（`inline`） |
| 叠加时距底 | 12（`overlay`） |
| 自动播放开关 | 32×32 圆形，`colorNeutralBackgroundAlpha` 底 |
| 缩略图 | 40，选中 48，圆角 2，左右外边距 4 |
| 幻灯片间距（`elevated`） | 20 |

`appearance="brand"` 时 step 用 `colorCompoundBrandBackground`（hover / pressed 各一档）。

## 结构

`Carousel::new(id)` 接收 `.slide(..)`、可选 `.thumbnail(..)`，以及 `.nav(CarouselNavType::Steps | Gallery)`、
`.layout(CarouselLayout::Inline | Overlay)`、`.peek(px(..))`、`.circular(bool)`、`.autoplay(Duration)`。
`circular` 默认为 `true`：多页时首尾相连。传 `false` 时走到端点即停用对应箭头，单页时两个箭头都停用。

- 根节点 `h_full()`：舞台的 `flex_1` 只有在调用方给出高度时才有高度，否则整块塌成内容高度。
- 舞台（`stage`）裁掉溢出，行（`row`）用 `left` 偏移到当前索引，`peek` 让下一张露出一部分。
  行的偏移与布局共用同一条间距规则：`peek > 0` 时行加 `gap(slide_gap)`，偏移也按「幻灯片宽度 + 间距」步进；
  没有 peek 时两者都不计间距，切到第二张时当前页仍贴齐舞台左缘。
- 首帧用覆盖整个舞台的 `canvas` 量出宽度，写进 keyed 状态；宽度变化时 `cx.notify()`。
- 没有测到宽度时 `slide_width` 返回 0，此时不画幻灯片（避免用 0 宽算出错误的偏移）。
- **只有当前页参与交互**。其余页面用 `Inert`（`crates/fluent-components/src/inert.rs`）包住：像素照画，
  但在 prepaint / paint 期间把 GPUI 窗口标记为 inert（`Window::with_inert`），于是 hit box、Tab stop
  与无障碍节点都不产生。延迟绘制沿用来源子树的 inert 状态，视图缓存也按该状态区分，避免复用上一帧的交互记录。
- 渲染时比较实际显示的前后索引。旧页隐藏时，页内焦点移交给导航行。受控调用方保持原索引时，切页请求
  保留当前焦点。轮播清空后释放仍在内部的焦点，轮播外的焦点始终保持原位。
- 索引变化时记录滑行的起点、终点、行的旋转量与起始时刻。位移参照
  [Fluent UI React v9 Default Story](https://storybooks.fluentui.dev/react/?path=/story/components-carousel-carousel--default)
  的 [Embla 8.6 轨迹](https://github.com/davidjerleke/embla-carousel/blob/v8.6.0/packages/embla-carousel/src/components/ScrollBody.ts)：
  把起点与终点归一化为 0 和 1，每个 60 Hz 步长更新速度 `v = (v + (1 - x) / 25) * 0.68`，再令 `x += v`。
  渲染按真实经过时间在相邻步长之间插值，先加速再缓慢贴合终点，不使用主题三次贝塞尔曲线。
  幻灯片数量变化或开启减少动效时，直接按当前页绘制。
- 多页循环时，箭头和自动播放按各自方向前进一张。只有两张时，若不同方向请求同一页，就用最近匹配请求的方向。
  分页标记和直接设置索引使用最短路线，距离相等时按索引顺序滑行。非循环时按索引顺序滑行。
- 跨越首尾时旋转行，让所经页面在同一段行内连续排列。幻灯片使用调用方提供的单个 `AnyElement`，
  每张只绘制一次。落位帧立即恢复静止页序，当前页对齐舞台左缘，存在后继页时同帧恢复 `peek`。
- 循环滑动时，如果行尾提前进入舞台，把首格内容显示在行尾的预览位置。首格完全裁掉时，
  原位保留同宽占位，内容移到预览位置并由 `Inert` 包住。首格仍在左侧可见时，GPUI
  在原位绘制一次，再把已绘制的图元平移并裁剪到右侧预览槽。两种预览均不注册指针、Tab 或无障碍节点。
- 窄窗口里标记区让出箭头与开关占用的宽度，自身变成横向滚动（`overflow_x_scroll` + `TrackScroll`），
  索引或滚动布局变化时调用 `scroll_to_item`，GPUI 在 prepaint 更新当前滚动视口后处理请求，初始选中的
  末尾缩略图也能在首次滚动布局中显示并点击。

## 状态归属

| 状态 | 归属 | 说明 |
| --- | --- | --- |
| 当前索引 | 调用方（受控）或组件（非受控） | 传了 `.index(..)` 就只上报 `.on_index_change`，绝不自行移动；`default_index` 只在首帧写一次，之后归组件 |
| 自动播放开关 | 组件 | keyed 状态，默认暂停；开启后仍保留暂停按钮 |
| 自动播放计时 | 组件 | `Window::spawn` 任务弱引用 keyed 状态，每次到点读取当前索引、页数、循环模式和回调。暂停、手动切页和间隔变化取消旧计时，清空或卸载时停止播放 |
| 导航焦点 | 组件 | 整行一个 `FocusHandle`（唯一 Tab stop），方向键移动行内游标。计时推进保留显式游标，Enter/Space 激活游标下的可用控件 |
| 舞台宽度 | 组件 | keyed 状态，由 canvas 在 prepaint 写入 |
| 滑行记录 | 组件 | keyed 状态记录起止位置、旋转量和开始时刻；落位、页数变化或减少动效时清空 |

受控自动播放通过 `.on_index_change(..)` 请求下一页。轨道、标记、箭头和无障碍选中状态始终反映 `.index(..)`，包括计时到点的那一帧。

## 无障碍

- 导航行是 `Role::Group`（"Carousel navigation"），每个 step / 缩略图是 `Role::Tab`，带 `aria_selected`、
  `aria_position_in_set`、`aria_size_of_set` 和 "Slide i of n" 标签；缩略图与 step 发布同一套名称与状态。
- 整个导航行一个 Tab stop，左右方向键在组内移动（对应上游 `useArrowNavigationGroup`）。
  chevron 与自动播放开关 `.focusable(false)`：它们由这一行激活，不额外占 Tab 位。
- 焦点环是导航行上后画的 `canvas`（2px `colorStrokeFocus2`），不参与布局，所以不会因为加环而抖动。
- chevron 与自动播放开关都是 subtle 的 `Button`，所以指针悬停时箭头变成品牌色、按下变成品牌按下色——
  那是 [Button 的图标染色](button.md#图标染色)规则，不是 Carousel 自己的绘制，Carousel 也不覆盖它。
- 屏幕外的幻灯片不发布任何节点，也不接受指针。

## 与上游的差异

1. **滑行收尾固定在 1200ms**。上游按绝对距离判断是否停止，GPUI 将前 72 步归一化到精确落位，
   归一化前剩余约 0.02% 的路程。跨三张和跨一张用同样的时长；连续改变目标时也不继承 Embla 的瞬时速度。
2. **没有触摸拖拽/滑动**。上游的 `drag` 行为依赖 pointer 捕获，本快照未提供等价的测试设施。
3. **隐藏页面用 inert 子树代替卸载**。上游用 tabster 的 `inert` 属性；本仓库在 vendored GPUI 里加了
   `Window::with_inert`，语义相同（不产生 hit box / Tab stop / 无障碍节点），代价是隐藏页仍在内存与绘制树里。
4. **`circular` 默认为 `true`，与上游不同**。上游 `useCarousel` 的 `circular` 默认 `false`，但 Fluent 站点的
   示例是首尾相连的，这里的组件也按示例的默认行为交付；需要端点停用箭头时传 `.circular(false)`。
5. **自动播放由 `Window::spawn` 的定时任务驱动**。上游在 React effect 里 setInterval；这里等待期间不重绘，
   测试用 `advance_clock` 推进可控时钟后检查到点的第一帧。

## 测试

| 入口 | 覆盖 |
| --- | --- |
| `cargo test -p fluent-core --lib spec::carousel` | 12 条：尺寸表、步进位宽、缩略图尺寸、偏移与 `peek`、品牌色、透明度阶、两档偏移之间的插值、Embla 参考位移、起步加速和精确落位 |
| `cargo test -p fluent-components --lib carousel::tests` | 8 条：step 宽度、点击 step、受控只上报、chevron 一次一张、方向键、自动播放默认暂停、缩略图取代 steps、a11y 发布 |
| `cargo test -p fluent-components --lib carousel::review_tests` | 隐藏页与延迟绘制、Tab 顺序和焦点交接、受控索引与计时生命周期、键盘暂停入口和禁用箭头、窄窗口初始缩略图、`peek` 定位和默认索引、预览槽不添 Tab 停靠点与无障碍节点。这一组开启减少动效：它们量的是静止布局，而推进到滑行结束的时钟跳跃会顺带触发自动播放的计时 |
| `cargo test -p fluent-components --lib carousel::motion_tests` | 受控请求、重绘时序、减少动效、Default Story 多个时刻的实际绘制位移、最短环路、落位帧 peek、动画中页数变化、两页箭头方向、单页箭头禁用，以及两处环绕预览的逐帧几何（反向首帧保住 `peek`、前向落位前一帧保住后继页、前向落位后露出前页预览） |
| `cargo test -p fluent-gallery --features screenshot --test baselines` | `light-carousel-steps.png`、`light-carousel-gallery.png` |

滑行的取舍、破坏矩阵与未验证项见 [Carousel 滑行验证](../validation/carousel-motion-2026-11-24.md)，
首尾循环那一轮见 [Carousel 首尾循环验证](../validation/carousel-wrap-2026-11-24.md)，
隐藏页与焦点那一轮见 [Carousel 审核修复](../validation/carousel-review-2026-11-24.md)。
本轮循环边界修复见 [Carousel 循环滑行修复验证](../validation/carousel-wrap-repair-2026-11-24.md)。
预览槽那一轮见 [Carousel 环绕预览验证](../validation/carousel-wrap-preview-2026-11-25.md)。
本次官方动效对照见 [Carousel Default Story 动效验证](../validation/carousel-default-motion-2026-11-26.md)。
