# HyperlinkButton

WinUI 的 `HyperlinkButton` 是一个"长得像文字、行为像按钮"的控件：它继承 `Button`，用 `ContentPresenter` 画内容，靠前景色和一层几乎看不见的背景表达四个状态。本库的实现遵循同一套取值，行为交给 NSH 原生的 `Link`，外观由本库提供。逐项像素证据见[Windows 验证记录](../validation-windows.md)，源码在 [`src/controls.rs`](../../src/controls.rs)，回归在 [`scripts/windows/smoke_hyperlink.py`](../../scripts/windows/smoke_hyperlink.py)。

## 上游出处

| 文件 | 用途 |
| --- | --- |
| `controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml` | 三个主题字典与 `DefaultHyperlinkButtonStyle` |
| `dxaml/xcp/dxaml/lib/HyperLinkButton_Partial.cpp` | 视觉状态、点击顺序、下划线、手型光标 |
| `dxaml/xcp/dxaml/lib/HyperlinkButtonAutomationPeer_Partial.cpp` | 自动化类型 `Hyperlink` 与 Invoke |
| `controls/dev/CommonStyles/Common_themeresources_any.xaml` | `AccentTextFillColor*`、`SubtleFillColor*` 的具体色值 |

版本为 `winui3/release/1.5-stable`。`HyperlinkButton` 是 dxaml 遗留控件，`controls/dev` 下没有独立目录，样式资源在 `CommonStyles` 里。

## 视觉规格

| 项 | 取值 | 来源 |
| --- | --- | --- |
| 盒高 | 32 DIP（`ButtonPadding` 上下 5 / 6 + 14 DIP 行盒） | `ButtonPadding` |
| 内边距 | 11 / 5 / 11 / 6 | `ButtonPadding` |
| 圆角 | 4 | `ControlCornerRadius` |
| 边框 | 1 DIP，四态全透明 | `HyperlinkButtonBorderThemeThickness` |
| 字号 | 14，Regular | `ControlContentThemeFontSize`、`ContentControlThemeFontFamily` |
| 下划线 | 无（见"已知偏差"） | `UpdateContentPresenterTextUnderline` |

`ButtonPadding` 与 `ControlCornerRadius` 的字面值没有在这几个文件里重复定义，是按 WinUI Gallery 的实测盒高与圆角对齐的。

## 状态矩阵

官方把 `AccentTextFillColorPrimary` / `…Secondary` / `…Tertiary` 映射到浅色主题的 `SystemAccentColorDark2` / `Dark3` / `Dark1`、深色主题的 `Light3` / `Light3` / `Light2`，背景是 `SubtleFillColorTransparent` / `Secondary` / `Tertiary`。本库浅色直接取官方的静止档 `Dark2` `#003E92`，悬停压到 `#001464`，按下停在中间的 `#0063BE`；深色静止 `#93E1F4`、悬停不变、按下 `#4CC3FF`。三态都不跟随系统强调色，理由与代价见"已知偏差"。

| 状态 | 文字（浅） | 文字（深） | 背景 | 动效 |
| --- | --- | --- | --- | --- |
| 静止 | `#003E92` | `#93E1F4` | 透明 | — |
| 悬停 | `#001464`（变深） | `#93E1F4`（**不变**） | 黑 3.5 % / 白 5.9 % | 背景 83 ms 线性 |
| 按下 | `#0063BE`（回到中间档） | `#4CC3FF`（变深） | 黑 2.4 % / 白 3.9 % | 背景 83 ms 线性 |
| 禁用 | 黑 36 % | 白 36 % | 透明 | — |

三处反直觉的地方，都来自上游而不是本库的选择：

1. 浅色悬停把文字压得更深（`#001464`，比官方的 `Dark3` 还深）、按下又回到中间档；深色悬停前景完全不变、按下才变深。官方浅色走 `Dark2`→`Dark3`→`Dark1`，本库是 `Dark2`→更深→`#0063BE`，见"已知偏差"。
2. 按下背景比悬停更淡（`Tertiary` < `Secondary`）。
3. 边框四态都是透明画刷，1 DIP 只占位不绘制。

只有背景走过渡：模板给 `ContentPresenter.BackgroundTransition` 设了 `BrushTransition Duration="0:0:0.083"`，前景和边框用 `DiscreteObjectKeyFrame KeyTime="0"` 瞬切。所以本库把填充放在独立的子层里做 83 ms 过渡，文字颜色不参与过渡。

## 交互与无障碍

- 角色是 `Hyperlink`（UIA `ControlType.Hyperlink`，类名 `Hyperlink`），不是 `Button`。
- 指针悬停时光标是手型；`HyperLinkButton::Initialize` 里唯一一处 `SetCursor(MouseCursorHand)`。
- Return 与 Space 都激活。
- 激活顺序与上游一致：先抛 `Click`，再交给 shell 打开 `NavigateUri`；打开失败静默，不抛错。
- 禁用时 `Invoke` 返回 `UIA_E_ELEMENTNOTENABLED`，本库由 `Link` 的 `disabled` 承担。
- 焦点环用系统焦点视觉（`UseSystemFocusVisuals`，`FocusVisualMargin` 为 -3）。

## 本库实现

### 入口与参数

```rust
fluent_hyperlink(
    label: impl Into<Prop<SharedString>>,
    href: impl Into<Prop<Option<SharedString>>>,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_base::LinkElement

fluent_hyperlink_with(
    accessibility_label: Prop<Option<SharedString>>,
    href: impl Into<Prop<Option<SharedString>>>,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
    content: impl IntoElement,
) -> nsh_base::LinkElement
```

| 参数 | 类型 | 说明 |
| --- | --- | --- |
| `label` | `impl Into<Prop<SharedString>>` | 显示文字，同时作为可访问名称。 |
| `href` | `impl Into<Prop<Option<SharedString>>>` | 目标地址；`None` 时只回调不跳转，可用于"计数器"这类没有目的地的链接。 |
| `disabled` | `impl Into<Prop<bool>>` | 禁用后不再激活，文字换成禁用色。 |
| `press` | `impl Fn() + 'static` | 指针、键盘和辅助技术共用的激活回调，在打开地址之前执行。 |
| `accessibility_label` | `Prop<Option<SharedString>>` | 图标加文字时给完整名称。 |
| `content` | `impl IntoElement` | 调用方控制内容，外壳提供 32 DIP 盒与状态样式。 |

### 落地方式

- 外壳是 `nsh_base::link()`：链接角色、手型光标、Return/Space、禁用态和焦点停靠点都由它承担，与 `button_shell` 包 `button()` 同构。
- **不传 `href`**：`Link` 在指针停留时会把地址显示成提示气泡，WinUI 的 `HyperlinkButton` 没有这个气泡。因此外壳只保留 `on_press`，由回调自己调 `nsh_core::open_url`，顺序是先 `press()` 再打开，与上游先 `Click` 再 `Launcher::TryInvokeLauncher` 一致。
- 填充是外壳的绝对定位子层，`pointer_events(None)`，用 `group_hover_named` / `group_active_named` 取 `subtle_fill_hover` / `subtle_fill_pressed`，`transition_colors().duration(83)`，`reduced_motion` 时为 0。实测把这个分支改成恒定的 83 ms 后，减少动效下仍然看不到渐变（见验证记录），所以压制来自组件之外；分支保留是为了让"减少动效不淡入"在本地可读，不是唯一保证。
- 文字颜色挂在外壳上：`text_color(link)`、`hover` 换 `link_hover`、`active` 换 `link_pressed`、`disabled_style` 换 `link_disabled`；都不过渡，因为上游前景是离散帧。
- `src/theme.rs` 的 `Palette` 新增 `link`、`link_hover`、`link_pressed`、`link_disabled` 四个 token，高对比度下前三个取 `highlight`、禁用取 `gray`，对应 `SystemControlHyperlinkTextBrush` 一族。

### 已知偏差

1. **没有下划线，高对比度也没有。** 上游在 `HyperlinkUnderlineVisible=True` 或高对比度时给内容 `TextDecorations.Underline`；本库按项目决定一律不加。
2. **没有平台超链接语义。** 不给 `Link` 传 `href` 换掉了提示气泡，代价是终端模拟器和网页视图不会把这段文字当成可点击链接。
3. **焦点环是库内 2 DIP 外描边**，不是系统焦点视觉；外观见 `focus()`，与 Button 一致。
4. **禁用色是 36 % 中性色**（`AccentTextFillColorDisabled`），不是库内其它控件用的 `disabled_text`（`#616161`）；这是为了对齐上游而不是复用。
5. **没有 `UnderlineVisibleResourceDirective` 的运行时开关**，因为下划线本身没有实现。
6. **三态色阶与官方不同。** 官方浅色 `Dark2`→`Dark3`→`Dark1`（悬停变深、按下回浅），深色 `Light3`→`Light3`→`Light2`；本库浅色 `#003E92`→`#001464`→`#0063BE`，深色 `#93E1F4`→`#93E1F4`→`#4CC3FF`。代价是与 WinUI 的色阶不同；按下时文字对填充的对比度约 5.0:1（浅色 `#0063BE` 在 (237, 237, 237) 上）、7.3:1（深色 `#4CC3FF` 在 (41, 41, 41) 上），都读得清。
7. **不跟随系统强调色。** 本库用固定的强调蓝（`#003E92` / `#4CC2FF`），不读 `AccentPalette`；系统换成橙色强调色时，WinUI 的链接会变橙，本库不会。

## 验证

`scripts/windows/smoke_hyperlink.py` 起一个独立样本窗口，跑四轮：浅色、深色、高对比度预览、浅色 + `--reduced-motion`。断言包括：

| 检查 | 断言 |
| --- | --- |
| `check_roles` | 四个链接的 UIA 角色都是 `Hyperlink`；禁用项 `enabled` 为假 |
| `check_box` | 盒高 32 DIP（±1） |
| `check_rest` | 静止时填充等于页面色，文字取 `link` |
| `check_disabled_colour` | 禁用文字落在 155（黑 36 % 叠页面）附近 |
| `check_hover` | 填充等于 `SubtleFillColorSecondary` 合成值，文字换成 `link_hover`；深色下文字不变 |
| `check_pressed` | 按住时填充更淡、文字换成 `link_pressed`；在链接外松开，不打开浏览器 |
| `check_click` | 点"Count clicks"后出现 `Clicks: 1`、`Clicks: 2` |
| `check_keyboard` | 焦点在链接上按 Enter 得到 `Clicks: 3` |
| `check_disabled` | 勾选开关后 UIA 报禁用、点击不计数、取消后恢复 |
| `check_no_hint` | 悬停带地址的链接 0.9 秒，UIA 树里不出现含 `microsoft.com` 的节点 |
| `check_instant_fade` | `--reduced-motion` 下指针落下后的第一帧就是悬停填充 |

每一条都做过定向破坏：去掉悬停/按下文字色、把深色悬停改成会变色、去掉悬停填充、去掉禁用样式、去掉禁用态的填充覆盖，探针都会在对应断言上失败。"让 `duration` 忽略 reduced motion"这条无法构造——减少动效下动画由平台压制，删掉本库那条分支不改变可观察行为，见验证记录。

未验证：真实 Windows 高对比度主题（只用 `--high-contrast-preview`）、macOS 行为、`open_url` 实际拉起浏览器的端到端结果（样本里的计数链接故意没有地址）。

## 相关

- [Button](button.md)：共用 `ButtonPadding`、32 DIP 盒与 83 ms 填充过渡。
- [WinUI 样式规范](../winui-style-guide.md)：状态与取值总表。
- [Windows 验证记录](../validation-windows.md)：命令、截图与破坏证据。
