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
`.layout(CarouselLayout::Inline | Overlay)`、`.peek(px(..))`、`.circular()`、`.autoplay(Duration)`。

- 舞台（`stage`）裁掉溢出，行（`row`）用 `left` 偏移到当前索引，`peek` 让下一张露出一部分。
- 首帧用覆盖整个舞台的 `canvas` 量出宽度，写进 keyed 状态；宽度变化时 `cx.notify()`。
- 没有测到宽度时 `slide_width` 返回 0，此时不画幻灯片（避免用 0 宽算出错误的偏移）。

## 状态归属

| 状态 | 归属 | 说明 |
| --- | --- | --- |
| 当前索引 | 调用方（受控）或组件（非受控） | 传了 `.index(..)` 就只上报 `.on_index_change`，绝不自行移动 |
| 自动播放开关 | 组件 | keyed 状态，默认暂停；开启后仍保留暂停按钮 |
| 导航焦点 | 组件 | 整行一个 `FocusHandle`，左右方向键移动选择 |

## 无障碍

- 导航行是 `Role::Group`，每个 step / 缩略图是 `Role::Tab`，带 `aria_selected`、
  `aria_position_in_set`、`aria_size_of_set` 和 "Slide i of n" 标签。
- 整个导航行一个 Tab stop，左右方向键在组内移动（对应上游 `useArrowNavigationGroup`）。
- chevron 与自动播放开关都有 `accessibility_label`。

## 与上游的差异

1. **幻灯片直接换位，没有跟手/缓动动画**。上游用 CSS transform 过渡轨道；本快照的测试里渲染期读到的
   `cx.background_executor().now()` 在连续帧之间不前进（`advance_clock` 只在 `cx.update` 里生效），
   写出来的时间驱动动画无法被任何自动测试观察到。宁可不做，也不留一段没有证据的动效。
2. **没有触摸拖拽/滑动**。上游的 `drag` 行为依赖 pointer 捕获，本快照未提供等价的测试设施。
3. **自动播放的推进只由渲染时钟驱动**，自动测试覆盖的是"默认暂停 + 存在暂停开关 + 打开不会立刻跳"，
   真正的到点推进没有断言（原因同上）。

## 测试

| 入口 | 覆盖 |
| --- | --- |
| `cargo test -p fluent-core --lib spec::carousel` | 8 条：尺寸表、步进位宽、缩略图尺寸、偏移与 `peek`、品牌色、透明度阶 |
| `cargo test -p fluent-components --lib carousel` | 8 条：step 宽度、点击 step、受控只上报、chevron 一次一张、方向键、自动播放默认暂停、缩略图取代 steps、a11y 发布 |
| `cargo test -p fluent-gallery --features screenshot --test baselines` | `light-carousel-steps.png`、`light-carousel-gallery.png` |
