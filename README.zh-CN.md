# fluent-ui

以 **Microsoft Fluent 2** 为视觉规范、用 **GPUI** 渲染的 Rust UI 组件库。目标是在 Windows、macOS、Linux 上提供一致的组件外观、交互行为和开发体验。

[English](README.md) | **简体中文**

> 状态：**M1 组件基础已建立，M2 动效与浮层进行中**。API 尚未稳定；当前能力与未完成项见下文。

## 组件

下表描述实现范围，不代表所有平台、交互与视觉状态均已验证；验证层次见[工程规范](docs/code-standards.md)。

| 组件 | 实现范围 | 说明 |
|---|---|---|
| `Button` | 基础实现 | Primary / Secondary / Outline / Subtle / Transparent；支持尺寸、形状和图标配置；`Compound`（两行）、`Toggle`（`checked`）、菜单贴底右对齐、两半等高的 `SplitButton`，以及作为 menu button 的 `MenuTrigger`；subtle 的图标在指针悬停时转品牌色（上游样式表如此）。见[按钮专题](docs/subsystems/button.md) |
| `TextInput` | 基础实现 | 单行，含前置/后置内容、错误态、禁用态；点击别处会清除焦点，Tab 可在字段间切换 |
| `Combobox` | 基础实现 | 可输入过滤、单选、多选及可选自由输入；选中值与展开状态均可受控。见 [Combobox 专题](docs/subsystems/combobox.md) |
| `Textarea` | 基础实现 | 多行，三种外观；点击别处会清除焦点；Tab 默认缩进，`Textarea::tab_behavior(TextareaTabBehavior::Navigate)` 让 Tab/Shift+Tab 移出字段 |
| `Field` / `Label` | 基础实现 | 垂直/水平布局、hint、Error/Warning/Success 验证消息 |
| `Checkbox` / `Radio` / `Switch` | 基础实现 | 受控与非受控模式；Checkbox 发布带类型的 `CheckboxState`（含显式 `Mixed`），无障碍名取自可见标签，键盘聚焦时在不占布局的位置画 2px 焦点环；`CheckboxGroup` 为一组相互独立的选项提供统一组名但不持有子项状态；鼠标 hover / pressed 接线及颜色过渡；Radio 圆点与 Switch 滑块在绘制阶段按实际边界居中，适配非整数缩放；Radio / Switch 的键盘与指针取消验证仍待补 |
| `Link` / `Divider` | 基础实现 | 三种 Link 配色、四种 Divider 外观 |
| `Badge` / `Avatar` | 基础实现 | Badge：filled / ghost / outline / tint 四种外观 × 八种颜色、六档尺寸、三种形状、可选前/后图标，`CounterBadge` 支持上限合并（`{n}+`）、隐藏零与 dot；Avatar：16–128px 十四档尺寸、圆形或方形、neutral / brand / colorful 配色、按 Fluent 首/末词规则取首字母（16px 只取一个字母）、位图图片与八种 presence 徽标；`AvatarActive::Active` / `Inactive` 按上游绘制外环或阴影；`AvatarGroup` 以 spread / stack 排布并在溢出时收成 `+N` 触发器加成员列表面板（不实现 `pie`：本版 GPUI 没有路径裁剪） |
| `ProgressBar` | 部分实现 | 确定进度与不定态滑动动画，相位每帧取自时钟（`with_animation` 的进度从不前进，之前实际是静止的）；reduced motion 下停在固定分段并有静态基线；滑动周期仍是近似值 |
| `Tooltip` | 基础实现 | `Button::tooltip` 接入根级锚定 overlay，配置 4px 间隙；悬停与翻转位置尚待人工验证 |
| `Popover` | 实验性 | 已有锚定浮层、受控/非受控开关、同帧滚动定位、外部点击关闭、Esc 关闭，以及提供 `track_focus` 时的焦点交接与 Tab 焦点陷阱；陷阱在面板项之间循环且不会逃到背后页面 |
| `ContextMenu` | 实验性 | 右键在指针处打开；面板越出窗口时翻转或限位，Esc 或面板外按下关闭并归还键盘；行与 `Menu` 共用同一套渲染 |
| `Menu` / `MenuItem` | 部分实现 | 面板、前导图标、勾选与单选行、分隔线、标题、经 `Popover` 的 `MenuDropdown` 触发器接线，`MenuTrigger` 自有开合状态、`MenuGroup`、两行行高、视口高度上限与逐层行滚动，方向键/Home/End 导航并跳过禁用行、typeahead，以及 Tab 离开即关闭；任意层子菜单（右开/左翻、逐层 Esc 与 ←、悬停延时、首帧定位、子面板点击不误关根菜单）|
| `Spinner` | 基础实现 | 四档尺寸按上游梯度（16/20/24/28），`Spinner::label` 提供无障碍名称；弧线按上游实测的 1.5s 周期转动并做 30°–255° 伸缩，环色 `brandStroke2Contrast`、弧色 `brandStroke1`，reduced motion 下为静态 240° 弧 |
| `Dialog` / `AlertDialog` | 基础实现 | 自渲染 deferred host，配 Fluent scrim 与卡片（background overlay、x-large 圆角、shadow64），固定 24px 内边距与 8px 行距；header / 可滚动内容行 / footer 三段分离，标题与操作按钮各守其位，无 footer 时保留 Fluent 额外的 24px 底部留白。三种形态：模态（`Dialog`）、非模态（`non_modal()`，无 scrim、无 Tab 陷阱、背后页面可点击且外部按下不关闭）与警报（`AlertDialog` 必须显式选择——无 Esc 与 scrim 关闭）。受控/非受控开关，打开移入焦点、关闭归还，`initial_focus` 指定首个焦点，header 关闭按钮（`close_button`，非模态默认开、模态默认关、警报从无）发出与 Esc 相同的 Cancel。卡片开合时缩放并淡入淡出，时长各 250 ms。遮罩独立渐变，支持 reduced motion。 |
| `Sheet` / 侧边抽屉 | 基础实现 | 四向抽屉（默认右侧），滑入/滑出过渡遵循 reduced motion；复用 Dialog 的 `colorBackgroundOverlay` scrim 与焦点陷阱，打开移入焦点、退出动画结束后归还；受控/非受控开关，Esc 与 scrim 按下都请求关闭；固定尺寸、内容裁剪，无滚动与拖拽关闭 |
| `Tabs` / `TabList` / `Tab` | 基础实现 | 横向/纵向标签条；选中/hover/禁用三态，指示条按上一帧记录的标签绘制边界滑动；方向键与 Home/End 移动并跳过禁用项，`role=tablist`/`tab`；聚焦时不加外框 |
| `Accordion` / `AccordionItem` | 基础实现 | 默认一次只展开一块，`multiple` 可各自展开，`collapsible` 控制最后一块能否收起；标题 44px（`Small` 32px，`Large`/`ExtraLarge` 只放大字号），内边距 10/12，面板左右各留 12；面板按 `motionTokens.durationNormal`（200 ms）+ `curveEasyEaseMax` 展开，高度取自自身内容，收起动画结束才卸载；图标在 SVG 变换上按 `ease-out` 转 90°（不是换图形）；每个可用标题是独立 Tab stop，方向键与 Home/End 移动焦点，焦点环只对键盘出现（2px 内描边）；见 [Accordion 专题](docs/subsystems/accordion.md) |
| `Breadcrumb` / `BreadcrumbItem` | 基础实现 | 以当前页结尾的路径：`Small`/`Medium`/`Large` 行高 24/32/40，左右内边距 6（`Large` 为 8），图标间距 4，悬停/按下时图标用品牌色、文字保持中性，可用 `icon_named_bundled` 在交互时切换实心字形，分隔符 12/16/20 且不进无障碍树；每个可点条目独立 Tab stop，焦点环只对键盘出现（2px 内描边），`current` 条目加粗、不可聚焦也不可点；结构发布为 `Navigation` -> `List` -> 每条一个 `ListItem` -> `Link`；见 [Breadcrumb 专题](docs/subsystems/breadcrumb.md) |
| `Card` | 基础实现 | 承载单一对象的容器，preview / header / 正文 / footer / floating action 全部可选；filled / filled-alternative / outline / subtle 四种外观，内边距 8/12/16、圆角 2/4/6，hover 时 `shadow4` 升到 `shadow8`；1px 描边画在内容之上，键盘焦点时换成 2px `colorStrokeFocus2` 环；`interactive` 卡是一个 Tab stop，`selectable` 卡发布 `CheckBox` + `aria_toggled`，而 `selected` 由调用方持有；preview 出血到卡片边缘并由卡片裁切；见 [Card 专题](docs/subsystems/card.md) |
| `Carousel` | 基础实现 | 一次一张地翻看内容，导航行整体是一个 Tab stop；步进导航（8px 圆点、选中 16px、每格占位 24px）或缩略图导航（40px、选中 48px），多页默认首尾循环，单页禁用两个箭头，`peek` 让下一张露出边缘；自动播放始终带一个暂停开关紧邻导航；受控 `index` 只上报 `on_index_change`；见 [Carousel 专题](docs/subsystems/carousel.md) |
| `TitleBar` | 基础实现 | Windows 原生命中、最大化/还原图形与 hover/pressed；macOS 原生红绿灯、Linux 按实际装饰绘制按钮；配套窗口配置与可本地化无障碍名称；标题前有 16px 图标槽（Fluent 字形、位图 logo 或空槽预留），系统窗口图标仅在 X11 生效；见[标题栏专题](docs/subsystems/titlebar.md) |

## 快速开始

```toml
[dependencies]
fluent-ui = "0.1"
```

```rust
use fluent_ui::{Button, FluentRoot, FluentTheme};
use fluent_ui::gpui::{App, AppContext, Context, IntoElement, Render, Window};
use fluent_ui::prelude::*;

struct HelloView;

impl Render for HelloView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        FluentRoot::new().child(Button::new("save").child("Save"))
    }
}

fn main() {
    fluent_ui::application().run(|cx: &mut App| {
        fluent_ui::init(cx);
        FluentTheme::web_light().install(cx);
        cx.open_window(Default::default(), |_, cx| cx.new(|_| HelloView))
            .expect("failed to open window");
    });
}
```

`FluentRoot` 负责应用主题的背景色、前景色、字体，并托管 Tooltip 浮层——应用的最外层应当用它包裹。

## 受控与非受控

选择类控件（`Checkbox` / `Radio` / `Switch`）支持两种模式，对应 Fluent React 的 `checked` / `defaultChecked`：

```rust
// 受控：状态由调用方持有
Switch::new("wifi")
    .checked(self.wifi_on)
    .on_change(cx.listener(|this, value, _, cx| {
        this.wifi_on = *value;
        cx.notify();
    }))

// 非受控：组件自持状态，无需外部变量
Switch::new("wifi").default_checked(true)
```

需要第三种状态时，`Checkbox` 还可以使用带类型的 `CheckboxState`：

```rust
// 受控：三态都由调用方持有
Checkbox::new("select-all")
    .state(self.all_state) // CheckboxState::{Unchecked, Checked, Mixed}
    .label("邮件与短信通知")
    .on_state_change(cx.listener(|this, next, _, cx| {
        // 全选父项在这里回写子项
        this.email = *next == CheckboxState::Checked;
        this.sms = this.email;
        cx.notify();
    }))

// 非受控，并指定初始混合态
Checkbox::new("partial").default_state(CheckboxState::Mixed)
```

原有的 `checked`、`default_checked` 和 `on_change` 仍可用于两态。点击或按空格后，两个回调上报请求的新状态。激活半选项时，`on_state_change` 收到 `Checked`，`on_change` 收到 `true`。通过 `state` 或 `default_state` 设置 `Mixed` 会绘制透明底色、品牌色描边和实心方块。设置值本身不触发回调。

可见的 `label` 同时用作无障碍名称。表格行选择框等无可见文字的 Checkbox 可用 `accessibility_label` 指定名称。

一组相互独立、共享同一个无障碍名的选项用 `CheckboxGroup`。它把选项排成一列并发布带名称的 `role=Group`，不持有任何子项状态。需要「全选/清空子项」的父项由调用方组合：父项状态从子项推导（全选中 → `Checked`，全未选 → `Unchecked`，其余 → `Mixed`），并在父项回调里回写子项。Fluent 要求组有描述性的可见标签：标题由调用方绘制，同一段文字交给组名，Gallery 的选择控件区就是这么演示单项、带标题的独立多选和缩进的全选父子组的。

```rust
// 可见标题是调用方的元素；同一段文字同时作为组名。
div()
    .child(div().font_weight(t.font_weight.semibold).child("通知我关于"))
    .child(
        CheckboxGroup::new("notify")
            .accessibility_label("通知我关于")
            .checkbox(Checkbox::new("news").label("产品动态"))
            .checkbox(Checkbox::new("offers").label("优惠活动")),
    )
```

组内互斥使用 `RadioGroup`。

`RadioGroup::radio(Radio::new("a").label("选项 A"))` 添加选项；`default_value("a")` 初始化非受控选择，`value(Some("a".into()))` 受控，`value(None)` 清空。组内方向键循环并跳过禁用项；Tab 只停靠当前可用项。`Radio::size` 和组级 `size` 支持大小配置。

## 主题

token 数据包含 5 套官方主题；当前 `FluentTheme` 提供以下 3 个内置主题构造器，不提供 `teams_light()` / `teams_dark()`：

```rust
FluentTheme::web_light().install(cx);
FluentTheme::web_dark().install(cx);
FluentTheme::high_contrast().install(cx);
```

也可以跟随系统外观：`FluentTheme::follow_system(window)`。手动选中的高对比度不会被系统 light/dark 变化覆盖；显式切回普通主题后恢复跟随。自定义品牌在高对比度下使用固定可访问调色板，品牌保留给后续 light/dark。

文本控件的显式 `disabled(bool)` 同步到文本状态；省略该 builder 时保留状态自身的禁用设置。禁用字段不能通过点击或 Tab 聚焦，也拒绝文本编辑。

## 架构

```
fluent-tokens     Fluent 设计 token（5 套主题 × 459 个），由脚本从官方数据生成
fluent-theme      FluentTheme：token + 品牌色 + 字体，投影到 gpui_base::Theme
fluent-icons      Fluent System Icons 的静态 SVG 数据（零 GPUI 依赖）
fluent-core       与 GPUI 的快照兼容层 + 纯函数样式解析（spec）
fluent-components 组件实现
fluent-ui         对外门面
```

**样式决策是纯函数**：`spec::<component>::resolve(&FluentTheme, &Props) -> Spec`，不依赖渲染即可单测。它能锁定 token 映射、尺寸、颜色和状态优先级，不能证明事件接线或最终绘制正确；还需要 GPUI 行为测试与真实窗口/像素检查。

**渲染效果优先于 CSS 常量**：当 Fluent UI React v9 的 CSS 常量与 Fluent 2 的实际渲染效果冲突时，以**渲染效果**为准（ADR-0002）。Switch 滑块、Radio 圆点都是按截图量像素校正的。

GPUI 精确锁定在快照版本（`gpui-pre = 0.3.10`）；用 caret 版本会漂移到不兼容的 API。

## 已知限制

- 图库以 `TitleBar::window_options` 接入自绘标题栏。窗口按钮独立于内容层，位于普通模态之上、Popover/菜单之下；组件不退出应用。Windows/macOS 关闭检查由应用的 `on_window_should_close` 处理，Linux 自绘按钮另用 `TitleBar::on_close` 否决。原生平台与 DPI 验证范围见[修复记录](docs/validation/titlebar-2026-11-10.md)；macOS/Linux 真机、Snap、跨显示器缩放与屏幕阅读器仍需验证。窗口材质为显式 opt-in：`FluentRoot::backdrop(WindowBackdrop::Mica)` 向 DWM 请求并读回确认，被拒、不支持、回了别的材质或高对比度时退回主题实色，并同时把窗口外观真的设回不透明、显式清除 `DWMWA_SYSTEMBACKDROP_TYPE`（GPUI 的 `Opaque` 分支不会替我们清除）；材质同时跟随主题的明暗（DWM 从窗口的 immersive-dark 标记取色调），图库的 `backdrop` 一节可现场切换三种取值，其中 Solid 是显式请求而不是没有请求。从已确认的材质切到 Solid（含高对比度）时，先绘制一帧完整实色根背景，再于下一帧撤销材质；中途切回材质会取消待执行的撤销。实测往返与像素结果见[材质记录](docs/validation/mica-2026-11-16.md)；物理手势、失活与高对比度观感、macOS/Linux 仍未验证
- `Tabs` 让整条标签条持焦点、方向键改选中（Fluent 的自动激活），不是严格 roving tabindex；hover/pressed 是瞬时样式而非过渡，选中态优先于两者；指示条在当前帧预绘制阶段读取标签边界并采样位置/长度动画，首帧与标签尺寸变化无需额外重绘
- 字体模式只做本机字体可用性解析：`SegoeCompat` 依次查找 `Segoe UI` / `Selawik`，都没有时回退到 `.SystemUIFont`；仓库未内置这两款字体。因此 macOS 等未安装 Selawik 的环境切换 Font mode 可能没有任何像素变化，这是预期的回退结果，不是渲染缺陷
- Gallery 的两条默认 `TabList` 各自持有一个持久 `FocusHandle` 并 `track_focus`，是实际的 Tab 停靠点；像素 fixture 里的 `fx-tabs` / `fx-tabs-vertical` 用 keyed 焦点句柄保证跨重绘稳定。未接 `track_focus` 时标签条没有属于自己的焦点句柄，不参与 Tab 顺序与键盘导航
- `Sheet` 的抽屉尺寸是组件常量（默认 320px，可用 `Sheet::size` 覆盖），内容超出时被裁剪，没有滚动区或拖拽关闭；Esc 与 scrim 按下都只上报 `on_open_change(false)`，底层不区分两者；退出动画结束前焦点仍被约束在抽屉内，之后只在焦点仍在抽屉内时归还——调用方若在 `open(false)` 的同一帧卸载元素，就不会发生归还
- `Avatar`：presence 图形是手绘路径，因为内置图标集没有 presence 图标族；徽标下方上游用径向遮罩在图片上挖孔，这里改为徽标背后一圈与上游 `badgeGap` 同宽的页面色环（64px 以下 1px、64px 起 2px），因此可见间隔一致。inactive 头像降到 80% 不透明度，但不施加上游的 0.875 缩放——本版 GPUI 快照没有元素变换。图片加载失败无法回退到首字母：GPUI 不提供图片加载回调。active 外环与解析出来的形状同心，方形头像因此是 `圆角 + 环宽`，不会画成圆形。详见[验证记录](docs/validation/avatar-2026-11-17.md)
- `AvatarGroup`：不实现 `pie` 布局——上游用 CSS `clip-path` 切同一个圆并把右侧头像缩到 0.5，本版 GPUI 只能裁剪矩形。`Spread` 与 `Stack` 跟随上游数值：间隔与重叠断点、2–4px 的页面色分隔环、与头像同直径且 1–4px 边框的 `+N` 触发器、固定 220px 面板；溢出时保留最后 `maxInlineItems - 1` 位在内联行，较早的成员进面板，最后一个名额给触发器。面板行是静态文本，因此没有焦点陷阱：焦点在触发器上时 Esc 关闭，点击面板外关闭。行内头像按组直径的一半绘制，与 64px 参考图一致；上游条目默认 32px，所以 128px 组在这里画 64px 行。详见[验证记录](docs/validation/avatar-group-2026-11-17.md)
- Checkbox 的行为已用真实元素树验证：无障碍名取自可见标签（id 不会取代它），`False` / `True` / `Mixed` 三态都会发布，混合态可由指针或空格选中，受控框只上报请求并保持原状态，禁用框同时忽略指针与键盘、也不发布 click 动作。键盘焦点环是一层外绘的 `colorStrokeFocus2` 阴影，指针聚焦时不再绘制，且不改变方框布局。按下后拖到控件外松开时，Checkbox 会自行清除按下配色；Radio / Switch 目前还没有这一处理。Radio / Switch 仍只有鼠标 hover / pressed 状态及颜色过渡，键盘与指针取消行为尚未验证。由于 Checkbox 焦点环画在自身边界之外，祖先若裁剪溢出会被切掉。
- `Popover` 的关闭路径已有行为测试：外部按下上报 `false`，面板本体与面板内交互子元素上的按下不上报，按下触发器只上报一次变化，受控调用方忽略请求时保持打开。提供 `track_focus` 时，打开会把焦点移入面板，关闭且焦点仍在面板内时归还；Esc 仅在焦点位于浮层内时生效。焦点进入的是面板容器，不自动进入第一个控件；窗口边缘采用限位而非上下自动翻转。面板容器不必标记为 Tab 停靠点；若调用方标记，它会加入控件循环
- `Badge` 的 filled 前景仍按对比度选取：每种颜色取主题的一对静态深/浅标签 token 中与徽标背景对比更高的一个，light、dark 与 high-contrast 下文字都可辨（旧记录见[修复记录](docs/validation/badge-contrast-2026-11-03.md)）。ghost / outline 不照抄上游固定的 `palette*Foreground3`：该 token 在 `web_light` 的黄色上对页面底色只有 1.30，改用该色 `Foreground1` 与 `Foreground3` 中对比更高者，四外观 × 八颜色 × 三主题实测全部 ≥ 4.5；subtle 的 outline 边框改用 `neutralStroke2`，因为上游没有为该档指定边框，`currentColor` 过重。CounterBadge 复用 `Badge` 的渲染函数，零计数渲染零尺寸元素而非隐藏样式。默认无障碍身份跟随元素树位置，两个都写 `7` 的徽标各有节点；重绘、文案变化与兄弟视图缓存命中都不改变身份，也不依赖 `FluentRoot` 重置。插入或重排时需要身份跟随业务数据的项目应显式传 `element_id` / `Avatar::id`。圆点没有文本，也就不发布节点。四项偏差与实测数字见[验证记录](docs/validation/badge-fluent2-2026-11-17.md)
- `Textarea` 在本版 GPUI 快照中不处理鼠标滚轮；长正文可用光标/键盘滚动，滚动条会随光标出现
- `ContextMenu` 锚定的是按下位置而不是触发器：按下时写入指针，定位器在同一帧读取，因此面板不会先用旧锚点画一帧。可点击区域不交给 `Popover` 当触发器——那样整个区域都会被算成“按在触发器上”，外部按下永远关不掉。面板越出窗口时翻转而不是滑动。
- `MenuDropdown` 把 `Menu` 组合进 `Popover`，因此菜单继承锚定定位与关闭语义。方向键、Home/End、Enter/Space 与跳过禁用行均已可用；鼠标移动时写入的当前行与键盘一致，静止指针下的布局变化不会改选。子菜单支持任意层：每层各有当前行，最深层的当前行才是键盘激活目标，打开更深层的那一行用独立的 path hint 样式；→ 或 Enter 只在行确实带子菜单时打开，←/Esc 退一层，Tab 关闭整条链；悬停 300ms 自动打开，移到别的行、标题/分隔线/禁用行、离开整条链或键盘接管都会取消；右侧放不下时首帧即翻到行左侧。点击子面板属于菜单链内部（由实际发布的面板边界判断并遮挡命中），不会误关根菜单或穿透到背后控件；点击整条链外仍请求关闭。typeahead 前缀按完整层路径与会话归属，换分支、离开再返回或重新打开都不会继承。item 激活后菜单不会自动关闭，调用方必须在动作中显式关闭。真实原生窗口中的子面板命中、DPI 与长内容仍未人工验证，且本版 GPUI 未提供 accesskit 的禁用状态。`MenuTrigger` 在非受控时自己拥有开合状态，调用方没给焦点句柄时会为菜单建一个自有的 `FocusHandle`，所以把触发器直接放到页面上也能用键盘操作；点击取反的是屏幕上的开合状态，受控调用方拒绝请求后再次点击仍会重新请求，不会与画面分叉。关闭时由 Popover 交接焦点：Tab/Shift+Tab 前进或后退到相邻控件，Esc 回到触发器，点击其他控件则保留该控件的焦点。`MenuGroup` 在构建期展开成标题 + 行，标题永远不是键盘停点。`MenuItem::secondary` 生成 48px 的两行行高，`MenuItemCheckbox`/`MenuItemRadio` 是同一套勾选/单选行的类型包装。菜单把高度限制在视口内（`spec::menu::max_height`），逐层滚动行区域，在当前行变化时以及键盘显式请求时跟随（滚轮把当前行滚走后，再按一次同一方向键会把它找回来），普通重绘不会拉回滚动位置；**只有行区域滚动**，因为整块面板滚动会把绘制在面板之外的子菜单面板裁掉。放在页面滚动容器里的菜单、`aria-haspopup`/`aria-expanded`（本版 accesskit 没有）与原生窗口中的滚动仍未验证
- Accordion 不假定面板高度
- Breadcrumb 的当前项只能靠字重和“不可聚焦”表达：本快照的 `gpui::Div` 没有 `aria_current`，读屏听到的是普通文本节点而不是“当前页”。条目也不复用 `Button`（它保留 64/96 DIP 最小宽度，会与上游 `min-width: unset` 冲突）：收起状态的容器里先让内容预排一次，把自然高度写进 keyed state，再让 200 ms 的动效从 0 走到这个值。所以首帧不会闪到某个猜出来的高度，内容也会一直留到收起动画结束
- `Spinner` 与不定态 `ProgressBar` 每帧从时钟读相位，并在仍需运动时请求下一帧；GPUI 的 `with_animation` 包装进度从不前进，这正是两者此前只画一帧、实际静止的原因。弧线形状、1.5s 周期与颜色来自上游样式表，但不定态进度条的 2s 周期仍是近似值，也没有实测官方录屏。基线只记录 reduced-motion 帧：图库截图统一带 `FLUENT_GALLERY_REDUCE_MOTION=1`，因为循环动画永远等不到截图要求的三帧一致
- `Button::tooltip` 的翻转由 gpui-base overlay 提供，悬停与翻转位置尚待人工验证；通用 `tooltip(text)` 助手使用 GPUI 原生定位，不提供相同锚定保证。测试只覆盖：根是否发布 service、实体身份是否跨重绘稳定、无根时调用方拿到 `None`
- 切换按钮无法自己发布开关状态：本快照没有 `aria_pressed`，`Button::checked` 只负责选色板，调用方要把状态写进 `accessibility_label`。浅色主题下 `outline` 的选中态与静止态完全相同（`neutral_foreground_1_selected` 与 `neutral_foreground_1` 同值、底色仍是透明），这是上游行为，不是缺样式
- `Card` 未实现上游的 `focusMode`：卡片是单个 Tab stop，Tab 直接离开，不做陷阱或循环。本快照没有 `aria_disabled`，禁用只体现在外观与不可聚焦上；选中态默认不画指示器（上游默认也如此），需要更明显时用 `floating_action`。`CardPreview` 没有固有尺寸，内容尺寸要由调用方给。
- `Carousel` 支持轨道滑行、首尾环绕和减少动效。自动播放由窗口计时任务驱动。当前未提供触摸拖拽。
- 不支持 RTL 布局、`letter_spacing`、CSS `outline`
- 无通用 live region：保存/删除等状态变化不会主动播报。菜单当前项通过 active descendant 发布，但实际朗读未测
- `Dialog`/`AlertDialog`/`Sheet` 的模态宿主名称默认取自 `title` 文本；`accessibility_label` 可覆盖，`title_element` 自定义内容不提供名称。模态打开期间 AX 树只保留最上层模态子树（背景节点消失，关闭后恢复）；属于模态的 deferred Popover/Menu 保留，背景中的 Popover/Menu 随背景消失。该行为已有 AX 树测试，但真实窗口中的 VoiceOver/屏幕阅读器表现尚未验证
- `Dialog::title` 现接收 `SharedString`；自定义元素用 `title_element`，需要不同播报名时用 `accessibility_label`。`TextInput`/`Textarea` 默认发布 `TextInput`/`MultilineTextInput` 角色，`accessibility_label` 只覆盖名称。`Textarea` 的 Tab 默认缩进；需要 Tab/Shift+Tab 移出字段时使用 `TextareaTabBehavior::Navigate`
- 高对比度需要手动切主题，未做系统级自动检测
- 真机 IME、屏幕阅读器和平台覆盖的历史验证与未验证项见[验证记录](docs/validation/macos-app-workflows-2026-11-13.md)，不能据历史结果宣称当前构建通过

## 开发

修改前阅读 [agent 工作入口](AGENTS.md)与[工程规范、组件交付清单和验证矩阵](docs/code-standards.md)，交付时填写 [PR 验证记录](.github/pull_request_template.md)。纯文档改动和代码改动的验证范围不同。

```text
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo deny check
cargo run -p xtask --locked -- gen-tokens --check
cargo run -p xtask --locked -- gen-icons --check
```

编译器版本固定在 `rust-toolchain.toml`（Rust 1.98.0），CI 安装同一版本。macOS 专属依赖 `gpui-pre-macos` 调用 `Option::map_or_default`，该 API 到 1.98.0 才稳定，因此更旧的 stable 工具链会在编译本工作区之前就报 E0658。rustup 会自动安装固定版本及 `rustfmt`/`clippy` 组件。

`cargo deny check` 可能需要联网更新公告；离线审计须注明数据新鲜度限制。本地任务索引若存在，可额外运行 `cargo xtask tasks --check`；它依赖不随仓库分发的本地笔记，不属于当前 CI 门槛。

```text
cargo run -p fluent-gallery
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

图库右下角显示 **Paint FPS**，按最近 8 个绘制间隔在重绘时更新。两次重绘之间保留上一次读数，长时间无重绘后第一帧显示短横线。夹具和截图运行时隐藏读数。

像素比对需要 `screenshot` feature 和可用 GPU surface，目前仅在本地运行，未接入 CI。已有 24 张 Windows / light 基线，包含大号 Radio、小号 Switch 与部分禁用选中态的选择控件几何夹具，以及一张记录触发器间隙与面板表面的打开态 Popover；dark/high-contrast 和完整 hover/focus/pressed/disabled 覆盖仍待补。当前目录只按 OS 区分，DPI、字体及渲染环境也需一致。只有有意接受视觉变化时才设置 `FLUENT_BASELINE_UPDATE=1`，审查图片差异后取消更新模式重跑；不要以重录基线代替排查回归。

## 许可

Apache-2.0

