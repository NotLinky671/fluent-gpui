# 子系统导航

这是一份按职责组织的代码地图，不是目录清单或完成率看板。先按问题选入口，再沿源码核对实际路径；文档与源码不符时先查明原因，不沿用历史假设。
通用要求见[工程规范](../code-standards.md)，公开能力与限制见[项目说明](../../README.zh-CN.md)。

## 按问题选择入口

| 问题 | 阅读入口 |
|---|---|
| 应用初始化、类型不兼容、依赖升级 | [应用初始化与依赖边界](#应用初始化与依赖边界) |
| 标题栏拖拽、窗口按钮、关闭流程与模态遮挡 | [标题栏专题](titlebar.md) |
| 颜色、字体、主题切换、图标或生成物不对 | [设计数据与主题](#设计数据与主题) |
| 按钮的外观/尺寸/选中态、两行 compound、split 的两半等高、展开态与菜单锚定 | [Button 专题](button.md) |
| 折叠面板开合、标题行高或焦点环不对 | [Accordion 专题](accordion.md) |
| 面包屑的尺寸、当前项、图标字形/颜色、分隔符或无障碍结构不对 | [Breadcrumb 专题](breadcrumb.md) |
| 卡片的外观/尺寸、preview 出血、选中态、焦点环或禁用态不对 | [Card 专题](card.md) |
| 轮播的步进导航、缩略图导航、自动播放开关或键盘移动不对 | [Carousel 专题](carousel.md) |
| 图标名字、尺寸档位或目录查询 | [图标专题](icons.md) |
| 头像尺寸、首字母、presence 徽标、active 外环或头像组的排布 / `+N` 溢出不对 | [Avatar 专题](avatar.md) |
| 尺寸、外观、状态样式不对 | [样式解析与组件渲染](#样式解析与组件渲染) |
| 点击不更新、重绘后状态丢失、动画异常、输入焦点 | [状态与动效](#状态与动效) |
| 浮层漂移、被裁剪、遮挡或关闭异常 | [浮层专题](overlays.md) |
| 截图、像素差异、基线失败或 CI 覆盖疑问 | [Gallery 与视觉验证](#gallery-与视觉验证) |

下面的“验证入口”是可执行的检查建议，不是本次运行结果。测试通过仍只证明其覆盖的场景；最终交付范围按[验证矩阵](../code-standards.md#验证矩阵)决定。

## 应用初始化与依赖边界

- **阅读顺序**：[依赖定义](../../Cargo.toml) → [对外门面](../../crates/fluent-ui/src/lib.rs)的 `application` / `init` → [兼容层](../../crates/fluent-core/src/gpui_compat.rs)的 `init_base` → [主题安装](../../crates/fluent-theme/src/lib.rs) → [根容器](../../crates/fluent-components/src/root.rs)。
- **实际路径**：`application()` 创建平台应用；`init(cx)` 先初始化 gpui-base，再安装默认 Fluent light 主题。需要自定义主题时在 `init` 后安装，随后创建窗口和视图。`FluentRoot` 应用根级视觉并托管 Tooltip overlay，不负责创建平台应用。
- **边界与约束**：应用使用 `fluent_ui::gpui` 导出的同一套类型，不能另加不兼容的官方 GPUI 版本。兼容层集中常用导出，但现有实现也直接使用同一 workspace 的 `gpui`；升级不能只改兼容层而忽略实际调用者。
- **验证入口**：[依赖图测试](../../crates/fluent-core/src/lib.rs)的 `dependency_graph_stays_independent` 检查禁用依赖和预期包名；再检查公开示例与原生 Gallery 启动。该测试不逐项验证精确版本或平台运行能力，版本仍需核对 manifest / lockfile。

```text
cargo test -p fluent-core --lib dependency_graph_stays_independent --locked
cargo run -p fluent-gallery
```

## 设计数据与主题

- **阅读顺序**：[token 快照脚本](../../scripts/snapshot-tokens.mjs)、[icon 快照脚本](../../scripts/snapshot-icons.mjs) → [token 输入](../../vendor/tokens.json)、[icon 输入](../../vendor/icons.json) → [xtask 生成器](../../xtask/src/main.rs) → [token API](../../crates/fluent-tokens/src/lib.rs)、[icon API](../../crates/fluent-icons/src/lib.rs) → [主题引擎](../../crates/fluent-theme/src/lib.rs)和[图标渲染](../../crates/fluent-components/src/icon.rs)。
- **实际路径**：生成器从仓库内的 JSON 产生 Rust 数据；主题保存 token、品牌与字体模式。`FluentTheme::install` 解析可用字体、安装 Fluent global，再单向投影部分颜色到 gpui-base。图标以内嵌 SVG 字节交给 `svg().data(..)`，不注册宿主的 `AssetSource`。
- **边界与约束**：Fluent 数据是主题来源，不能从 gpui-base 的投影反推完整主题。直接修改 global 的字段不等于重新执行 `install`。`follow_system` 的订阅须保存，只映射系统 light/dark，不自动检测高对比度；手动高对比度会被保留，显式切回普通主题后恢复跟随。`custom(brand, HighContrast)` 使用固定高对比度 token，并保留品牌供以后切回。
- **来源边界**：token 快照脚本读取所提供包的版本；icon 抓取脚本当前使用上游 `main`，不是固定 commit。已提交输入可供本地再生成，但重新抓取可能变化，升级时必须审查来源及差异，不能称其为不可变的上游版本。不要手改[生成 token](../../crates/fluent-tokens/src/generated.rs)或[生成 icon](../../crates/fluent-icons/src/generated.rs)。
- **验证入口**：在工作区根目录执行两个生成物检查及 token/theme/icon 单测；检查字体和最终颜色还需真实窗口。token 数据包含五套主题，不等于 `FluentTheme` 暴露五个内置构造器，应核对实际 API。

```text
cargo xtask gen-tokens --check
cargo xtask gen-icons --check
cargo test -p fluent-tokens -p fluent-theme -p fluent-icons --locked
```

生成器使用本地输入，不代表 Cargo 首次构建也不需要下载依赖；上游快照抓取与普通回归测试是不同活动。

## 样式解析与组件渲染

- **阅读顺序**：[spec 模块](../../crates/fluent-core/src/spec/mod.rs) → 对应样式函数，例如[Button spec](../../crates/fluent-core/src/spec/button.rs) → [Button 渲染](../../crates/fluent-components/src/button.rs) → [公开导出](../../crates/fluent-ui/src/lib.rs)。其他组件按同一路径检查。
- **实际路径**：主题与 props 输入纯函数，产生尺寸、颜色及各状态的样式决策；组件将其映射成 GPUI 元素，并按实时交互/焦点状态选取目标样式。更改 spec 时也要检查渲染是否真的使用了该值。
- **边界与约束**：spec 不负责发送事件、保存用户状态或证明最终像素正确。显式样式覆盖、状态优先级和组件内部绘制仍可能影响结果；不要用一个数值断言替代行为或截图。上游 CSS 数值与核实的 Fluent 2 渲染冲突时，记录视觉证据与偏离理由，而不是静默更改真值来源。
- **圆形指示器**：[Radio](../../crates/fluent-components/src/selection.rs)与[Switch](../../crates/fluent-components/src/switch.rs)在 canvas 的 paint 阶段，使用最终轨道/外环边界计算圆心；[圆形路径](../../crates/fluent-components/src/circle.rs)保留半个物理像素的对称边缘，避免内圆和外框各自取整。Switch 动画仍使用原 channel 的 offset，按端帽圆心之间的进度映射，不再向 border 内部添加同一份 padding。spec 继续决定尺寸、颜色与名义 offset；Checkbox 方形勾选框（含 `Mixed` 的实心方块——`mixed_mark_size` / `mixed_mark_radius` 对应上游 Square12/Square16 Filled，在 16px 框内是 8px、2px 圆角、距框 4px）及 Spinner 弧线不走此内圆布局路径。
- **Checkbox 勾号**：16px 框绘制 `Checkmark12Filled`，20px 框绘制 `Checkmark16Filled`。组件以规格的 `mark_size` 绘制，并沿用选中态和禁用态前景色。资产管理见[图标专题](icons.md)。
- **头像**：[头像规格](../../crates/fluent-core/src/spec/avatar.rs)把尺寸、字号、圆角、颜色、外环、阴影与徽标档位收进一个纯函数，`initials` 与 `avatar_palette_for` 也是纯函数；[Avatar 渲染](../../crates/fluent-components/src/avatar.rs)负责画圆盘、外环与徽标。圆盘几何走 canvas 的 `paint_quad`，徽标里的 presence 图形是 `PathBuilder` 手绘。首字母为空时回退 `Person` 图标是渲染层的决定，规格只给出 `icon_size`，改动回退行为时不要只改 spec。**头像组**另有一份规格：[avatar_group.rs](../../crates/fluent-core/src/spec/avatar_group.rs)给出 spread / stack 的步进、分隔环、`+N` 触发器与面板几何，`partition()` 决定哪几位进面板；[AvatarGroup 渲染](../../crates/fluent-components/src/avatar_group.rs)只负责摆放与弹层。`pie` 布局依赖 CSS `clip-path`，本版 GPUI 没有路径裁剪，不实现。
- **验证入口**：对应 spec 单测、受影响组件的 GPUI 行为测试及原生/像素检查；[圆形几何测试](../../crates/fluent-components/src/selection/geometry_tests.rs)检查 100%/125%/150%/200% 的实际绘制坐标、三种主题、各尺寸和禁用态，`selection-geometry` 原生夹具核对默认/大号 Radio 和默认/小号 Switch。Checkbox 的三态、受控拒绝、禁用与焦点环回归在 [checkbox_tests.rs](../../crates/fluent-components/src/selection/checkbox_tests.rs)，用真实 AX 树断言 role/名称/`toggled`，另用 `painted_shadows` / `painted_quads` 区分键盘与指针聚焦。当前行为测试入口之一是 [Popover 测试](../../crates/fluent-components/src/popover/tests.rs)，不能据此声称所有组件已有完整行为测试。

```text
cargo test -p fluent-core --lib --locked
```

## 状态与动效

- **阅读顺序**：[Checkbox / Radio](../../crates/fluent-components/src/selection.rs)、[CheckboxGroup](../../crates/fluent-components/src/selection/checkbox_group.rs)、[Switch](../../crates/fluent-components/src/switch.rs)的 builder 和 `render` → [motion spec](../../crates/fluent-core/src/spec/motion.rs) → [动效适配](../../crates/fluent-components/src/motion.rs)。输入问题另看 [TextInput](../../crates/fluent-components/src/input.rs)和[Textarea](../../crates/fluent-components/src/textarea.rs)。
- **实际路径**：共享[指针状态接线](../../crates/fluent-components/src/interaction.rs)负责 hover flag 更新和控件内部按下/释放；Button 保留 deferred 场景下的边界校验，不改变释放到外部时的取消行为，Checkbox 则另外监听元素外释放来清除自己的 pressed flag（Radio/Switch 仍保持原样）。Checkbox 用 `state` / `default_state` 选择受控或非受控（`checked` / `default_checked` 是只覆盖两态的简写），Radio/Switch 仍用 `checked` / `default_checked`；非受控值保存在 window keyed state 中。Checkbox 的 `Mixed` 是显式输入：受控时由调用方给出，非受控时可作为初始值，组件不会从子项自动推导；激活时 `Mixed` 与 `Unchecked` 都变成 `Checked`，`on_change` 把 `Mixed` 视为未选中。`CheckboxGroup` 只发布组名与列布局，不持有任何子项状态；全选父项由调用方组合。标签颜色默认由状态解析（unchecked 的 foreground3→2→1、checked/mixed 的 foreground1、禁用态 disabled 前景），调用方显式 `text_color` 优先。事件更新允许内部持有的状态、通知重绘，并向调用方发回调。hover/pressed 状态选出 spec 的目标颜色后，由动效适配调用 gpui-base `transition`。
- **边界与约束**：保持控件身份和动效 channel ID 稳定；不同 channel 不共用同一个 transition key。受控值由调用方更新，非受控默认值只用于 keyed state 初始化；不要把重绘当作重新初始化，也不要混用两种 builder 模式来猜测优先级。
- **输入边界**：文本、选择、光标等状态来自调用方持有的 `InputState` / `TextareaState`；本库绘制外壳并转发部分交互。需要跨重绘保留 state entity，不能每次 render 创建新文本状态；IME 正确性需真实输入验证。AX 侧，`TextInput`/`Textarea` 无 builder 也分别默认发布 `TextInput`/`MultilineTextInput`，已有 `InputAccessibility` 的 role/label/placeholder/value_exposed 保留，`accessibility_label` 只在显式提供时合并名称。`Textarea` 的 Tab 默认缩进，可显式 `TextareaTabBehavior::Navigate` 移出字段。
- **Combobox**：见 [Combobox 专题](combobox.md)，覆盖可编辑过滤、选中值与展开状态的归属、弹层定位、键盘和 AX 边界。
- **动效边界**：transition 路径依赖 gpui-base 的 reduced-motion 策略，不等于所有动画都走该路径。[ProgressBar 不定态与 Spinner](../../crates/fluent-components/src/feedback.rs)曾经用循环 `Animation` + `with_animation`，但在本 GPUI 快照里该包装的进度永不前进，两个组件实际上静止不动；现在改为每帧从 `cx.background_executor().now()` 读相位，并在仍要动时调用 `window.request_animation_frame()`，与菜单淡入用同一套时间驱动（`menu::render::reveal`）。`RenderOnce` 组件没有自己的重绘循环，漏掉那一行就等于只画一帧。reduced-motion 由组件显式检查 `cx.reduce_motion()` 改为静态帧，决策仍在 `spinner_animation_allowed` / `indeterminate_animation_allowed` 纯函数里。鼠标 pressed 接线存在，不证明键盘 pressed 或按住移出后释放等取消路径完整。
- **Spinner 形状**：弧不是固定 270°，而是上游关键帧合成的 **30°–255°** 往复（`135deg` 楔形被 `105deg` 遮罩挡住，容器 `-135→0→225`，两个楔形 `0→最大→0`，全部走 `curveEasyEase`），周期 1.5s，环色 `brandStroke2Contrast`、弧色 `brandStroke1`，描边 `strokeWidthThick`；reduced-motion 为静态 240° 弧。这些数值来自 `useSpinnerStyles.styles.js` 与 `curves.js`，不在本仓库的 token 快照内，改上游版本时必须重核。
- **透明色混色**：`spec::motion::mix` 按**预乘 alpha** 插值，透明端的颜色不参与。Fluent 的 `subtle` / `transparent` 按钮静止色是 `transparent_black()`；若按原始通道插值，淡入会经过半透明近黑（浅色主题实测 lightness 0.23，深色 0.05），表现为悬停时"深灰闪一下"。不透明两端的行为不变。
- **Tabs**：`TabList` 让整条 strip 持焦点、方向键改选中（自动激活），聚焦时不加外框；选中指示条在当前帧的 `on_children_prepainted` 读取 tab 边界并走 `motion::length`，由同帧 canvas 绘制，首次挂载与尺寸变化无需额外重绘，所以切换是滑动而不是跳变。每个 tab 不是独立 tab stop，与严格 roving tabindex 有差异。
- **验证入口**：motion 纯函数与插值测试只检查数值；状态保持、回调次数、禁用/取消、焦点及 reduced motion 需要相应行为测试和原生操作。透明淡入另有控件级绘制断言见 `button/hover_tests.rs`。

```text
cargo test -p fluent-core --lib spec::motion --locked
cargo test -p fluent-components --lib motion --locked
cargo test -p fluent-components --lib hover_tests --locked
```

`RadioGroup` 的互斥选择、受控/非受控值、方向键跳过禁用项及 roving focus 见[实现](../../crates/fluent-components/src/selection/group.rs)与[行为测试](../../crates/fluent-components/src/selection/group_tests.rs)。子项 checked/default_checked 由组值覆盖；组外 Radio 仍各自持有状态。`Radio::size` 默认 medium，large 使用 20px 环和 12px 圆点。

输入组件显式 `disabled(bool)` 只在变化时同步文本引擎；未显式给值则保留 state 设置。包装层在 capture 阶段阻止禁用字段默认聚焦，底层 disabled 标志拒绝编辑并移除 Tab stop。

无障碍与键盘的逐组件状态见 [无障碍清单](../a11y-checklist.md)。

## 浮层

先读[浮层专题](overlays.md)，区分 Button 的根级 Tooltip overlay、通用原生 tooltip 助手及自研 Popover。不要因为名称相似就假设它们共用定位、事件或焦点机制。
Dialog 与 Sheet 都复用 gpui-base 的模态宿主与焦点陷阱，但前者在自己的 deferred 卡片里渲染，后者由宿主做边缘锚定并用 `Presence` 驱动滑动；两者的关闭与焦点归还时机不同。
菜单面板的视觉与点击实现见 [Menu](../../crates/fluent-components/src/menu.rs)；嵌套菜单的数据、状态与事件协议见 [menus.md](menus.md)。
AX 契约：`Dialog`/`AlertDialog` 宿主与 `Sheet` 面板发布 `role=Dialog`/`AlertDialog` + `aria_modal`，名称默认取 `title`（`SharedString`），`accessibility_label` 覆盖，`title_element` 不提供名称；`Dialog::title` 不再接受 `IntoElement`。模态打开期间发布树只保留按真实绘制序（deferred priority + push order）选出的最上层模态子树，背景节点、背景 popup 与被覆盖模态删除，关闭后恢复；属于模态的 deferred Popover/Menu 按 owner reparent 到模态子树。普通 Popover 不是模态，不得触发背景隐藏。`aria_hidden` 只对带 role/id 的容器抑制子树。真实 VoiceOver/NVDA 在无 AX 权限时仍未验证。

```text
cargo test -p fluent-components --lib input::accessibility_tests --locked
cargo test -p fluent-components --lib textarea::ax_tests --locked
cargo test -p fluent-components --lib menu::ax_tests --locked
cargo test -p fluent-components --lib dialog::tests --locked
cargo test -p fluent-components --lib sheet::tests --locked
```

## 焦点

先读[焦点专题](focus.md)，区分“组件自己清焦点”与“Tab 遍历”，两者都不是 GPUI 自动提供的。
点击别处失焦由 `TextInput` / `Textarea` 各自接线；Tab 顺序由 `FluentRoot` 的 key context 加 `FocusNext` / `FocusPrev` 承担，不复用 gpui-base 私有的 `Root` context。

## Gallery 与视觉验证

- **阅读顺序**：[页面模块](../../crates/fluent-gallery/src/sections/mod.rs)、[稳定帧截图](../../crates/fluent-gallery/src/screenshot.rs) → [Gallery 启动与环境开关](../../crates/fluent-gallery/src/main.rs) → [组件夹具](../../crates/fluent-gallery/src/fixtures.rs) → [screenshot feature](../../crates/fluent-gallery/Cargo.toml) → [像素测试](../../crates/fluent-gallery/tests/baselines.rs) → [CI 配置](../../.github/workflows/ci.yml)。
- **分区与绘制**：`FLUENT_GALLERY_SECTION` 只构建指定分区，适合单独验证组件。完整 Gallery 会构建所有分区，比较 Paint FPS 时应注明使用的模式。[Paint FPS](../../crates/fluent-gallery/src/frame_rate.rs) 在原生窗口实际绘制时采样，不主动调度重绘。有效夹具和截图模式隐藏读数。
- **实际路径**：像素测试先用 `FLUENT_GALLERY_LIST_FIXTURES` 获取名称，再为每个夹具启动 Gallery，设置 fixture / appearance / screenshot 输出，读取实际图与基线比较。基线位于[按 OS 分组的目录](../../crates/fluent-gallery/tests/baselines/)，actual/diff 输出位于 gallery crate 自己的 `target/baselines/`，不是工作区根目录的 target。
- **边界与约束**：普通 workspace 测试不会自动开启 `screenshot`。现有像素测试固定使用 light，不因手工设置 appearance 就变为 dark 全套比对；DPI、字体和渲染器也须匹配，当前目录未按这些维度分组。
- **覆盖边界**：当前有 33 张 Windows / light 静态基线，包括选择控件多尺寸几何及部分禁用选中态、头像的十四档尺寸 / 八种 presence / active 与配色组合、头像组的 spread / stack / 溢出面板、菜单、Dialog、Sheet、打开状态的 Popover，以及 Spinner 与不定态 ProgressBar 的 reduced-motion 静态帧；其他主题与完整交互态尚未覆盖。动画夹具必须先静态化：基线渲染统一带 `FLUENT_GALLERY_REDUCE_MOTION=1`，否则截图等待的三帧一致永远不会到来。CI 配置三平台普通检查和启动 smoke（Linux 用 Xvfb/Mesa），不运行像素比较。截图等待三帧图像一致，最多 120 帧或 20 秒；子进程 30 秒超时回收，启动前清除旧 actual，stdout/stderr 分别留日志。图像一致或限时启动都不证明交互正确。
- **验证入口**：具备 GPU surface 和对应环境时运行下列命令。只有有意接受视觉变化才开启 `FLUENT_BASELINE_UPDATE=1`，审查差异后取消更新模式重跑；容差通过也可能漏掉小范围变化。

```text
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

## 修改与审查时如何维护

按[工程规范的子系统设计与审查规则](../code-standards.md#子系统设计与审查)维护。导航记录稳定机制与入口，运行证据填写[PR 模板](../../.github/pull_request_template.md)，本页不重复维护交付规则。

