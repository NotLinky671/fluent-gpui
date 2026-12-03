# Button

三套内置外观对应 WinUI 的 `DefaultButtonStyle`、`AccentButtonStyle`、`SubtleButtonStyle`。外观、状态、边框和动效的取值依据见[WinUI 样式规范](../winui-style-guide.md)，逐项像素证据见[Windows 验证记录](../validation-windows.md)。源码在 [`src/controls.rs`](../../src/controls.rs)，回归在 [`scripts/windows/smoke_button_specimen.py`](../../scripts/windows/smoke_button_specimen.py)。

## 入口与参数

### `fluent_button`

```rust
fluent_button(
    label: impl Into<Prop<SharedString>>,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
) -> nsh_base::ButtonElement
```

| 参数 | 类型 | 说明 |
| --- | --- | --- |
| `label` | `impl Into<Prop<SharedString>>` | 可传字面量、`String` 或响应式 `SharedString`。显示文字和可访问名称共用同一个值。 |
| `appearance` | `ButtonAppearance` | 三种外观，`ButtonAppearance::default()` 为 `Default`。 |
| `disabled` | `impl Into<Prop<bool>>` | 可传 `bool` 或响应式值。禁用时原生按钮停止激活并应用禁用样式。 |
| `press` | `impl Fn() + 'static` | 指针、键盘和辅助技术共用的激活回调，无事件载荷。需要指针坐标或修饰键时，由 NSH 底层 `View` 的 `PressEvent` 提供。 |

### `fluent_button_with`

```rust
fluent_button_with(
    accessibility_label: Prop<Option<SharedString>>,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
    content: impl IntoElement,
) -> nsh_base::ButtonElement
```

| 参数 | 类型 | 说明 |
| --- | --- | --- |
| `accessibility_label` | `Prop<Option<SharedString>>` | 显式可访问名称，支持常量和响应式值。传 `None` 时，Windows 可从可访问的子文本取名。 |
| `appearance` | `ButtonAppearance` | 同文字入口。 |
| `disabled` | `impl Into<Prop<bool>>` | 同文字入口。 |
| `press` | `impl Fn() + 'static` | 同文字入口。 |
| `content` | `impl IntoElement` | 调用方控制内容尺寸与内边距。外壳提供 32 DIP 最小高度和状态样式。 |

### `fluent_icon_button`

```rust
fluent_icon_button(
    accessibility_label: impl Into<Prop<SharedString>>,
    appearance: ButtonAppearance,
    disabled: impl Into<Prop<bool>>,
    press: impl Fn() + 'static,
    icon: impl IntoElement,
) -> nsh_base::ButtonElement
```

为纯图标操作传入描述操作的非空名称，例如「关闭」。按钮暴露该名称，图标作为装饰内容处理。图标尺寸和按钮点击区域由调用方指定。

### `ButtonAppearance`

| 变体 | 对应 WinUI 样式 | 用途 |
| --- | --- | --- |
| `Default`（默认） | `DefaultButtonStyle` | 页面上的普通操作。 |
| `Accent` | `AccentButtonStyle` | 页面的主操作；一屏通常只有一个。 |
| `Subtle` | `SubtleButtonStyle` | 工具栏、列表行内等低强调位置。 |

## 样式默认值

尺寸可在返回的原生按钮元素上用 `.size()`、`.max_w()` 等方法调整。内置状态填充绘制在外壳内部，给原生元素追加 `.bg()` 会给填充层增加底色。半透明填充会与这个底色合成。

| 项 | 值 | 依据 |
| --- | --- | --- |
| 最小高度 | 32 DIP | `Button` 模板的 `MinHeight`。 |
| 内边距 | 左 11 / 上 5 / 右 11 / 下 6 DIP | 模板 `Padding`，仅 `fluent_button`。 |
| 圆角 | 4 DIP（`ControlCornerRadius`） | 模板 `CornerRadius`。 |
| 边框 | 1 DIP | 模板 `BorderThickness`。 |
| 字号字重 | 14 DIP / Regular | 模板内容呈现器继承的正文样式。 |
| 最小宽度 | 无 | 默认样式不设统一最小宽度，宽度随内容与内边距。 |
| 填充过渡 | 83 ms 线性 | 只过渡背景。应用启用减少动效或系统关闭动画时，直接切换。 |
| 焦点环 | 外描边 2 DIP，偏移 2 DIP，颜色 `ink`（高对比度用 `focus`） | 系统焦点视觉的本地等价实现。 |

## 状态矩阵

填充是半透明层，最终颜色取决于背后底色。下表同时给令牌与合成值：浅色按页面 `#F3F3F3`、深色按 `#202020`。

| 外观 | 静止 | 悬停 | 按下 | 禁用 |
| --- | --- | --- | --- | --- |
| `Default` | `ControlFillColorDefault`<br>浅 `#B3FFFFFF` → 251<br>深 `#0FFFFFFF` → 45 | `ControlFillColorSecondary`<br>浅 `#80F9F9F9` → 246<br>深 `#15FFFFFF` → 50 | `ControlFillColorTertiary`<br>浅 `#4DF9F9F9` → 245<br>深 `#08FFFFFF` → 39 | `ControlFillColorDisabled`<br>浅 `#4DF9F9F9` → 245<br>深 `#0BFFFFFF` → 42 |
| `Accent` | `AccentFillColorDefault`<br>浅 `#0067C0` → (0, 103, 192)<br>深 `#4CC2FF` → (76, 194, 255) | `AccentFillColorSecondary`<br>90% 不透明度 → (24, 117, 197)<br>深 → (72, 178, 233) | `AccentFillColorTertiary`<br>80% 不透明度 → (49, 131, 202)<br>深 → (67, 162, 210) | `AccentFillColorDisabled`<br>浅 `#37000000` → 191<br>深 `#28FFFFFF` → 67 |
| `Subtle` | 透明 → 露出页面 | `SubtleFillColorSecondary`<br>浅 `#09000000` → 234<br>深 `#0FFFFFFF` → 45 | `SubtleFillColorTertiary`<br>浅 `#06000000` → 237<br>深 `#0AFFFFFF` → 41 | 透明 → 露出页面 |

文字颜色随外观与状态变化：

| 外观 | 静止 / 悬停 | 按下 | 禁用 |
| --- | --- | --- | --- |
| `Default` | `TextFillColorPrimary`<br>浅 `#E4000000` → 26<br>深 `#FFFFFF` | `TextFillColorSecondary`<br>浅 `#9E000000` → 93<br>深 `#C5FFFFFF` | `#616161` / `#999999` |
| `Accent` | `TextOnAccentFillColorPrimary`<br>浅白、深黑 | `TextOnAccentFillColorSecondary`<br>浅 `#B3FFFFFF` → (193, 218, 239)<br>深 `#80000000` | `TextOnAccentFillColorDisabled`<br>`#FFFFFF` / `#87FFFFFF` |
| `Subtle` | 同 `Default` | 同 `Default` | 同 `Default` |

常规主题下，文字悬停时保持原色，按下时即时切换到次级色。填充单独过渡，边框与焦点环即时切换。

表中的合成值来源不同：浅色静止、悬停（251/246、`(0, 103, 192)`/`(24, 117, 197)`、243/234）与按下文字（26/93）是真实窗口读数；深色只有静止与悬停（45/50）取过样；其余（按下、禁用、深色强调按下）按同一合成公式算出，未逐项取样。

## 边框

默认与强调外观用"上软下强"的描边表示抬升，浅色与深色的强边方向相反。边框在按下、禁用与高对比度下另有规则。

| 状态 | `Default` | `Accent` | `Subtle` | 高对比度 |
| --- | --- | --- | --- | --- |
| 静止 | 浅色上 `#DEDEDE`、下 `#B6B6B6`。深色上 `#353535`、下 `#303030` | 两个主题都强边在下 | 透明 | Accent 用 Highlight，Default 与 Subtle 透明 |
| 悬停 | 同静止 | 同静止 | 与悬停填充同色 | Highlight |
| 按下 | 四边收成 `#DEDEDE` 或 `#303030` | 透明 | 与按下填充同色 | Accent 透明，Default 与 Subtle 用 HighlightText |
| 禁用 | `#DEDEDE` 或 `#303030` | 透明 | 透明 | 透明 |

高对比度的 Default 与 Subtle 静止时用 ButtonFace 与 ButtonText，悬停和按下用 HighlightText 与 Highlight。Accent 静止时用 Highlight 与 HighlightText，悬停用 ButtonText 与 ButtonFace，按下用 ButtonFace 与 Highlight。禁用文字用 GrayText。

## 已知偏差

- Accent 使用 Windows 默认强调色 `#0067C0` 和 `#4CC2FF`。系统强调色的动态读取待实现。
- Default 抬升描边使用预合成颜色。在带色背景上的合成仍有差异。
- 两态操作属于 ToggleButton。

## 验证

[独立 Button 探针](../../scripts/windows/smoke_button_specimen.py)覆盖文字与图标的键盘和指针激活、禁用、换行、动态标签与 UI Automation 名称同步、Subtle 边框和背景、减少动效，以及高对比度预览中的三种外观。环境和结果见[Windows 验证记录](../validation-windows.md)。

## 用法

```rust
// 普通操作
fluent_button("Save", ButtonAppearance::Default, false, move || save());

// 页面主操作
fluent_button("Publish", ButtonAppearance::Accent, offline.clone(), move || publish());

// 工具栏里的低强调按钮
fluent_button("More", ButtonAppearance::Subtle, false, move || open_menu());

// 纯图标按钮：名称描述动作，尺寸由调用方设置
fluent_icon_button(
    "Show slides",
    ButtonAppearance::Default,
    false,
    move || show_slides(),
    svg(ImageSrc::svg_markup(GRAPHIC_ICON)).size(px(24.0)),
)
.size(px(50.0));

// 动态标签：显示文字和可访问名称同步更新
let label = Prop::bind(move || SharedString::from(if saving.get() { "Saving…" } else { "Save" }));
fluent_button(label, ButtonAppearance::Default, saving, move || save());
```
