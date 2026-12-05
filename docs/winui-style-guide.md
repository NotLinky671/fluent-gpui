# WinUI 样式规范

这份文档是 Fluent NSH 的 Windows 样式对照基准，供组件库、Gallery 和样式审核共同使用。尺寸以 DIP（WinUI 文档中的 epx）为单位。设计指南给出通用层级，控件默认值和交互状态以对应 WinUI 模板为准，WinUI Gallery 展示具体页面的编排。调整已公开的默认值时，按工程规范核对调用方和兼容性。[工程规范](code-standards.md)

## 上游依据

- **Fundamentals** 的 Resources、Styles、Binding 和 Templates 展示了 WinUI 如何组织设计参数。主题相关的值通过语义资源随主题解析，同一控件的默认外观由共享样式和模板提供。[Gallery 导航目录](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/MainWindow.xaml#L187-L318) · [Resources 示例](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/XamlResources/XamlResourcesPage.xaml#L105-L159)
- **Design** 涵盖 Color、Geometry、Iconography、Spacing、Typography。**Accessibility** 涵盖屏幕阅读器、键盘和颜色对比度。示例页自己指定的值用于对应场景。[Gallery 导航目录](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/MainWindow.xaml#L235-L318)
- 文档的引用分别固定到 WinUI Gallery `6da9e3a` 和 WinUI 框架 `144a053`。两者是独立的源码参照。复查时记录实际使用的模板、资源名、主题和状态，便于定位上游变化。[Gallery 页面模板](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Pages/ItemPage.xaml) · [WinUI 通用资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/Common_themeresources_any.xaml)

可复用的主题和控件默认样式由库提供，Gallery 负责页面标题、示例布局和内容。复核颜色先找对应语义角色，复核尺寸先确认其属于控件、页面还是示例内容。[主题 API](../src/theme.rs) · [子系统导航](subsystems/README.md) · [Fluent 2 token 快照](../design/fluent-tokens.json)

## 字体与排版

WinUI 的 XAML 通用控件通过 `XamlAutoFontFamily` 在支持的语言下选择 Segoe UI Variable，并随字号应用光学尺寸。多数正文用 Regular（400），强调和标题用 Semibold（600）。下表的行高是设计指南的参考值。实现时还要核对模板的字体、实际行间距、字形回退和文字缩放，特别是中文与拉丁文字混排。[排版指南](https://learn.microsoft.com/windows/apps/design/signature-experiences/typography#type-ramp) · [Gallery Typography](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/Typography/TypographyPage.xaml#L195-L263) · [TextBlock 资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/TextBlock_themeresources.xaml#L3-L50)

| 文本角色 | 字号／参考行高 | 字重 |
| --- | --- | --- |
| Caption | 12／16 | Regular 400 |
| Body | 14／20 | Regular 400 |
| Body Strong | 14／20 | Semibold 600 |
| Body Large | 18／24 | Regular 400 |
| Body Large Strong | 18／24 | Semibold 600 |
| Subtitle | 20／28 | Semibold 600 |
| Title | 28／36 | Semibold 600 |
| Title Large | 40／52 | Semibold 600 |
| Display | 68／92 | Semibold 600 |

## 颜色、状态与材质

WinUI 以中性的窗口底色、内容层、控件填充和描边建立层级，强调色用于主要操作和选中标记等少数位置。下表使用 XAML 的 `#AARRGGBB`，六位值为不透明的 `#RRGGBB`。写入 Rust 前按目标颜色 API 的通道顺序转换。透明色要在实际背景上合成后核验。[Gallery Color](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/Color/ColorPage.xaml#L27-L54) · [WinUI 主题资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/Common_themeresources_any.xaml) · [XAML 主题资源指南](https://learn.microsoft.com/windows/apps/develop/platform/xaml/xaml-theme-resources)

| 语义资源 | 浅色主题 | 深色主题 |
| --- | --- | --- |
| `SolidBackgroundFillColorBase` | `#F3F3F3` | `#202020` |
| `LayerFillColorDefault` | `#80FFFFFF` | `#4C3A3A3A` |
| `CardStrokeColorDefault` | `#0F000000` | `#19000000` |
| `SurfaceStrokeColorFlyout` | `#0F000000` | `#33000000` |
| `TextFillColorPrimary` | `#E4000000` | `#FFFFFF` |
| `TextFillColorSecondary` | `#9E000000` | `#C5FFFFFF` |
| `SubtleFillColorSecondary` | `#09000000` | `#0FFFFFFF` |
| `SubtleFillColorTertiary` | `#06000000` | `#0AFFFFFF` |
| `ControlFillColorDefault` | `#B3FFFFFF` | `#0FFFFFFF` |
| `ControlFillColorSecondary` | `#80F9F9F9` | `#15FFFFFF` |
| `ControlFillColorTertiary` | `#4DF9F9F9` | `#08FFFFFF` |
| `ControlFillColorDisabled` | `#4DF9F9F9` | `#0BFFFFFF` |
| `AccentFillColorDefaultBrush` | `SystemAccentColorDark1` | `SystemAccentColorLight2` |
| `AccentFillColorSecondaryBrush` | 同色的 90% | 同色的 90% |
| `AccentFillColorTertiaryBrush` | 同色的 80% | 同色的 80% |
| `AccentFillColorDisabled` | `#37000000` | `#28FFFFFF` |
| `TextOnAccentFillColorPrimary` | `#FFFFFF` | `#000000` |
| `TextOnAccentFillColorSecondary` | `#B3FFFFFF` | `#80000000` |

控件填充只给不透明度，颜色本身来自按钮背后，因此悬停不是换一个色号，而是把同一层更深的半透明色叠上去。浅色页面上，标准按钮因此从 251 走到 246，强调按钮把 `#0067C0` 降到 90% 不透明度后变浅到 `(25, 117, 197)`。用不透明色模拟时，必须按按钮实际背后的底色预先合成，否则换到底材、卡片或深色页面上就会偏。[Button 状态资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/Button_themeresources.xaml#L152-L318)

按控件模板核对默认、悬停、按压、禁用和键盘焦点。有选中或混合态时同时覆盖状态组合。强调底色和前景一起验证。以左侧 NavigationView 为例，普通悬停和选中静止用 Secondary 填充，选中悬停和未选中按压用 Tertiary，选中按压用 Secondary，按压文字用次级文本资源，选中竖条用系统强调色。高对比度使用模板对应的系统色对。[NavigationView 状态资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/NavigationView/NavigationView_themeresources.xaml#L5-L49)

主窗口的 Mica、Mica Alt、Desktop Acrylic 由系统处理。NavigationView 停靠时透出窗口底材，浮动时使用窗口内 Acrylic，模糊背后的应用内容。官方浮层画刷的浅色参数为着色 `#FCFCFC`、TintOpacity 0、TintLuminosityOpacity 0.85，实色回退 `#F9F9F9`。深色为 `#2C2C2C`、0.15、0.96，实色回退 `#2C2C2C`。两种透明度各自参与不同的混合。复核 NSH 的近似效果时，用相同背景比较文字边缘、控件色相和实色回退。[Acrylic 资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/Materials/Acrylic/AcrylicBrush_themeresources.xaml) · [Acrylic 混合实现](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/Materials/Acrylic/AcrylicBrush.cpp#L500-L548) · [Windows 系统材质](https://learn.microsoft.com/windows/apps/develop/ui/system-backdrops)

## 动效

按钮的动效只有一处：内容呈现器的 `<BrushTransition Duration="0:0:0.083" />`，填充色在 83 ms 内淡到新值。Normal、PointerOver、Pressed、Disabled 四个视觉状态本身用 `DiscreteObjectKeyFrame KeyTime="0"` 赋值，没有时长；文字在 PointerOver 不变、按下才换次级文本色。强调、弱化、重复、超链接按钮共四种模板都用同一个 83 ms，ToggleButton 的状态更多（Checked、Indeterminate 及各自的指针态）但规则相同。`BrushTransition` 只对 `SolidColorBrush` 生效，且必须是新的笔刷实例，改同一个笔刷的颜色不会触发；系统关闭动画时按瞬切处理。[按钮过渡](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/Button_themeresources.xaml#L152-L318) · [隐式过渡](https://learn.microsoft.com/windows/apps/develop/motion/implicit-transitions)

按钮里的 `AnimatedIcon` 由同一组视觉状态驱动（Normal、PointerOver、Pressed），模板已接好 `AnimatedIcon.State`，禁用时回到 Normal，交给控件自己表达。系统关闭动画时显示该状态转换的最后一帧。[AnimatedIcon](https://learn.microsoft.com/windows/apps/develop/ui/controls/animated-icon)

文字在按下时从 `TextFillColorPrimary` 换成 `TextFillColorSecondary`（强调按钮从 `TextOnAccentFillColorPrimary` 换成 `…Secondary`，即 70% 白）。这是 `Foreground` 的离散赋值，不在过渡范围内：按住时文字会**一下子**变淡，松手再一下子回来，中间没有渐变。标签在 Fluent NSH 里不设自己的颜色、继承外壳的文字色，所以它跟着状态瞬切，而外壳那 83 ms 的过渡只作用于填充。

Fluent NSH 在独立背景层上做 83 ms 线性过渡。边框、文字和焦点环随状态即时更新。Subtle 的 1 DIP 边框在悬停和按下时取对应填充色。应用或系统要求减少动效时，背景也即时更新。[Button 状态说明](controls/button.md) · [WinUI 线性插值](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/dxaml/xcp/components/comptree/SharedTransitionAnimations.cpp#L100-L139)

MenuFlyout 使用 250 ms、`cubic-bezier(0,0,0,1)` 的入场揭示和 83 ms 线性退场淡出。Fluent NSH 保持弹层定位不变，内部面板以实际高度的 50% 为初始偏移，连同文字滑入固定裁剪边界；退场使用 NSH Menu 的透明度过渡。未单独复现 WinUI 的独立边框缩放。详见 [DropDownButton 菜单动效](controls/drop-down-button.md#菜单动效)。

WinUI MenuFlyout 默认使用 Desktop Acrylic 系统背景；本库的同窗口弹层与浮动导航共用 [In-app Acrylic](../src/material.rs)，以背景滤镜、着色和噪点近似，关闭透明效果时回退到实色。

## 几何、间距与图标

- 页面布局优先使用 4 DIP 网格。Gallery 的常用间距示例为 4、8、12、16、24、36、48。具体控件沿用对应模板的内边距与描边。[Gallery Spacing](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/Spacing/SpacingPage.xaml#L136-L179)
- 普通控件和行的底板使用 4 DIP 圆角，窗口、卡片和弹层通常使用 8 DIP，连续拼接的边使用 0 DIP。具体边与半径看模板，例如 NavigationView 的内容层只对左上角使用 8 DIP。[Gallery Geometry](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/Geometry/GeometryPage.xaml#L141-L237) · [NavigationView 几何资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/NavigationView/NavigationView_themeresources.xaml#L215-L269)
- 官方图标页展示 Segoe Fluent Icons 字体，Fluent NSH 使用微软 Fluent System Icons SVG。选择符合语义的图标和对应的原生尺寸、方向与样式。图形绘制尺寸和控件可点击区域分别按模板核对。[Gallery Iconography](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/Iconography/IconographyPage.xaml) · [本地图标 API](../src/icons.rs)

## 常用控件基准

| 控件 | WinUI 默认值 | 官方模板 |
| --- | --- | --- |
| Button | 14 Regular，内边距左／上／右／下为 11／5／11／6，圆角 4。默认样式未设统一的 96 DIP 最小宽度。Default、Accent、Subtle 三套外观各自用上表的填充与状态资源；Accent 的填充是不透明的 `SystemAccentColorDark1`（深色 `Light2`），悬停与按压只降不透明度。参数、状态矩阵与边框规则见 [Button](controls/button.md)。 | [Button](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/Button_themeresources.xaml#L152-L318) |
| DropDownButton | 与 Button 同一套填充、边框、圆角和 83 ms 填充过渡，右侧多一个 12×12 的 chevron（左间距 8），内容与 chevron 都标 `AccessibilityView="Raw"`。chevron 静止取 `TextFillColorSecondary`、悬停与按下取 `Tertiary`、禁用取 `Disabled`，悬停不位移；按下约 151 ms 下移 1.875 DIP，松开在 300 ms 内先回弹至静止位上方 0.75 DIP，再归位。展开期间没有独立视觉状态。`fluent_drop_down_button`／`fluent_drop_down_icon_button` 使用官方关键帧与轮廓；菜单规格与验证见 [DropDownButton](controls/drop-down-button.md)。 | [DropDownButton](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/DropDownButton/DropDownButton.xaml) |
| CheckBox | 标记框 20，默认最小宽 120、最小高 32。核对未选中、选中、混合态及其交互状态。 | [CheckBox](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/CheckBox_themeresources.xaml#L270-L324) |
| RadioButton | 外圈 20，默认最小宽 120。外圈尺寸独立于整行可交互区域。 | [RadioButton](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/RadioButton_themeresources.xaml#L194) · [标记模板](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/RadioButton_themeresources.xaml#L367-L376) |
| HyperlinkButton | 盒高 32、内边距 11／5／11／6、圆角 4、1 DIP 透明边框，14 Regular，默认无下划线。文字取 `AccentTextFillColorPrimary`／`Secondary`／`Tertiary`：浅色是 `SystemAccentColorDark2`／`Dark3`／`Dark1`，深色是 `Light3`／`Light3`／`Light2`；禁用是 36 % 中性色。背景取 `SubtleFillColor` 的透明／`Secondary`／`Tertiary`，只有背景有 83 ms 过渡，文字瞬切。`fluent_hyperlink`／`fluent_hyperlink_with` 不给原生 Link 传地址，因此没有 WinUI 之外的目标提示气泡；规格与验证见 [HyperlinkButton](controls/hyperlink-button.md)。 | [HyperlinkButton](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml) |
| ToggleSwitch | 轨道 40×20，静止滑块直径 12。 | [ToggleSwitch](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml#L507-L515) |
| ContentDialog | 标题 20 Semibold，正文 14，分区内边距 24。模板的宽度范围 320–548，高度范围 184–756。 | [尺寸资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/ContentDialog_themeresources.xaml#L12-L18) · [内容模板](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/ContentDialog_themeresources.xaml#L223-L249) |
| TextBox | 正文 14，默认 Header 字重 Normal。表单自定义标签按实际语义选择排版角色。 | [字体默认值](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/TextBox_themeresources.xaml#L181-L188) · [Header 模板](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/CommonStyles/TextBox_themeresources.xaml#L335) |

## Gallery 页面约定

控件示例页使用 Title（28 Semibold）。窗口宽度达到 641 DIP 时，页标题左右边距为 36、上边距为 24。窄版分别为 16 和 12。示例标题及 Settings 分组标题使用 Body Strong（14 Semibold）。官方 `ControlExample` 的预览区内边距为 12，选项区为 16，窗口窄于 740 DIP 时选项移到预览下方。[ItemPage](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Pages/ItemPage.xaml#L45-L99) · [641 DIP 资源](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/App.xaml#L58-L61) · [PageHeader](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Controls/PageHeader.xaml#L32-L40) · [Settings](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Pages/SettingsPage.xaml#L12-L19) · [ControlExample](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Controls/ControlExample.xaml)

左侧 NavigationView 的默认展开宽度为 320 DIP、紧凑栏为 48 DIP。Auto 模式在 641 和 1008 DIP 切换，分别对应最小、紧凑和展开三档。侧栏模式和 Gallery 示例布局各自使用对应的窗口宽度断点。[NavigationView 默认尺寸](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/NavigationView/NavigationView.idl#L174-L200)

## 无障碍与样式验收

- 用渲染后的前景和背景核对对比度。普通文字至少 4.5∶1，大字至少 3∶1，需要辨识的控件或图形至少 3∶1。高对比度下使用系统窗口、窗口文字、高亮和高亮文字等配对资源。跑过真实系统对比度主题时记录具体配色。[Gallery 对比度工具](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/AccessibilityColorContrast/AccessibilityColorContrastPage.xaml#L138-L221) · [Windows 对比度主题](https://learn.microsoft.com/windows/apps/design/accessibility/high-contrast-themes)
- 核对键盘焦点的可见性、顺序和按组件约定的方向键行为。UI Automation 检查角色、名称、选中或展开状态。依赖动态播报或焦点恢复的场景按影响范围用讲述人复验。[Gallery 键盘示例](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/AccessibilityKeyboard/AccessibilityKeyboardPage.xaml) · [Gallery 屏幕阅读器示例](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/AccessibilityScreenReader/AccessibilityScreenReaderPage.xaml)
- 显示 DPI 与 Windows **文字大小 100%–225%** 独立核验。检查窄窗口中长文本、正文换行、控件高度和可滚动范围。涉及动画或材质时按范围检查减少动效和关闭透明效果的回退。[Windows 文字缩放](https://learn.microsoft.com/windows/apps/develop/input/text-scaling) · [本地验证矩阵](code-standards.md#验证矩阵) · [Windows 验证记录](validation-windows.md)
