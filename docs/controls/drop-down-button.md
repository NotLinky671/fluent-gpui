# DropDownButton

WinUI 的 DropDownButton 继承 Button，复用附带 Flyout 的 Button 激活行为。默认模板在内容尾部增加 chevron，自动化 peer 额外提供展开和收起操作。本库的 `fluent_drop_down_button` 与 `fluent_drop_down_icon_button` 采用同样的外观和开合模型，菜单由 NSH `Menu` 承载。

## 上游出处

框架按 WinUI 3 1.5 稳定分支的提交 `4c6485c` 核对，Gallery 示例按仓库固定的 `6da9e3a` 核对。实测来自已安装的 WinUI Gallery 3.0.4.0，单独记录于下文。

| 来源 | 核对结果 |
| --- | --- |
| [DropDownButton IDL](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.idl) | 公共运行时类继承 Button，只新增构造函数。 |
| [Button 激活实现](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/lib/Button_Partial.cpp#L67-L86) · [打开关联 Flyout](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/lib/Button_Partial.cpp#L135-L151) | 基类触发 Click 并调用关联 Flyout 的 `ShowAt`。 |
| [DropDownButton 实现](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.cpp#L20-L79) · [自动化 peer](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButtonAutomationPeer.cpp) | 控件跟踪 Flyout 开关，通知 UIA 展开状态变化。自动化 peer 的 Expand／Collapse 分别调用 `ShowAt`／`Hide`。 |
| [默认模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.xaml) · [Chevron 资源](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton_themeresources.xaml) | 模板定义布局、背景过渡和图标状态。主题资源分别定义浅色、深色和高对比度的图标前景。 |
| [Microsoft Learn 使用说明](https://learn.microsoft.com/windows/apps/design/controls/buttons#create-a-drop-down-button) · [WinUI Gallery 示例](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/DropDownButton/DropDownButtonPage.xaml#L11-L50) | 动作通常由 Flyout 内的选项承载。Gallery 提供文字和图标触发器，两者都使用 MenuFlyout。 |

## 视觉规格

模板使用两列 Grid，内容列为 `*`，chevron 列为 `Auto`。

| 项 | 源码规格 |
| --- | --- |
| 填充 | `ButtonBackground`，与 DefaultButtonStyle 共用状态资源 |
| 边框与圆角 | `ButtonBorderThemeThickness` 为 1 DIP，`ControlCornerRadius` 为 4 DIP |
| 填充对齐 | `BackgroundSizing="InnerBorderEdge"` |
| 内边距 | `{StaticResource ButtonPadding}`。本库采用现代字典的左／上／右／下 11／5／11／6 DIP |
| 字体 | `ControlContentThemeFontSize` 为 14 DIP，字重 Normal |
| 高度 | 模板没有显式 `MinHeight`。官方 Gallery 的文字示例实测为 32 DIP 高 |
| 背景过渡 | `Grid.BackgroundTransition` 使用 83 ms `BrushTransition` |
| 键盘焦点 | `UseSystemFocusVisuals="True"`、`FocusVisualMargin="-3"` |

旧通用字典也定义了同名的 8／4／8／5 DIP。11／5／11／6 是现代 Button 字典支持的实现基准。实测覆盖控件整体尺寸，四边内边距仍待单独测量。[现代 Button 资源](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/Button_themeresources.xaml#L116-L125) · [旧通用字典](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/themes/generic.xaml#L5918-L5927)

Chevron 是 12 × 12 DIP 的 `AnimatedIcon`，距内容列 8 DIP，动画源为 `AnimatedChevronDownSmallVisualSource`。回退用 `SymbolThemeFontFamily` 的 `U+E96E`，字号 8 DIP，关闭文字缩放。内容呈现器和 chevron 都标为 `AccessibilityView="Raw"`。[模板布局](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.xaml#L88-L98)

## 状态矩阵

背景使用 83 ms 的笔刷过渡。边框与前景的状态赋值即时生效，chevron 另外由 `AnimatedIcon.State` 驱动图形动画。模板没有独立的 `FlyoutOpen` 状态。[状态定义](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.xaml#L21-L87)

| 状态 | 填充 | 边框 | 内容前景 | Chevron 前景 | AnimatedIcon.State |
| --- | --- | --- | --- | --- | --- |
| 静止 | `ControlFillColorDefault` | `ControlElevationBorderBrush` | `TextFillColorPrimary` | `TextFillColorSecondary` | `Normal` |
| 悬停 | `ControlFillColorSecondary` | `ButtonBorderBrushPointerOver` | `TextFillColorPrimary` | `TextFillColorTertiary` | `PointerOver` |
| 按下 | `ControlFillColorTertiary` | `ButtonBorderBrushPressed` | `TextFillColorSecondary` | `TextFillColorTertiary` | `Pressed` |
| 禁用 | `ControlFillColorDisabled` | `ButtonBorderBrushDisabled` | `TextFillColorDisabled` | `TextFillColorDisabled` | `Normal` |

常规主题下，先将按钮填充与页面底色合成，再叠加 chevron 前景。下表是浅色 `#F3F3F3` 和深色 `#202020` 页面上的满覆盖灰度推导，取最近整数。字形抗锯齿与动画会改变实际像素覆盖率。[WinUI 文本颜色](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/Common_themeresources_any.xaml) · [WinUI 按钮填充](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/Button_themeresources.xaml)

| 状态 | Chevron 令牌 | 浅色灰度 | 深色灰度 |
| --- | --- | --- | --- |
| 静止 | Secondary，`#9E000000`／`#C5FFFFFF` | 96 | 207 |
| 悬停 | Tertiary，`#72000000`／`#87FFFFFF` | 136 | 159 |
| 按下 | Tertiary，`#72000000`／`#87FFFFFF` | 135 | 153 |
| 禁用 | Disabled，`#5C000000`／`#5DFFFFFF` | 156 | 119 |

高对比度下，chevron 静止用系统 `ButtonText`，悬停和按下用 `Highlight`，禁用沿用按钮的 `ButtonForegroundDisabled`。这些映射已从源码核对，尚未在系统对比度主题下取样。[Chevron 高对比度资源](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton_themeresources.xaml#L14-L18) · [禁用前景绑定](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.xaml#L66-L84)

## 菜单宽度

WinUI 的菜单由内容测量决定宽度，不绑定触发器宽度。`FlyoutThemeMinWidth` 为 96 DIP；桌面鼠标、键盘使用该最小内容宽度，触屏、手柄或遥控器以 240 DIP 为最小内容宽度，并由可见区域限位。面板边框另占两侧各 1 DIP（高对比度各 2 DIP）。行的左右内边距各 11 DIP，左右外边距各 4 DIP。[宽度令牌](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/themes/generic.xaml#L50-L54) · [模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml#L252-L288) · [输入方式与可见区域](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/lib/MenuFlyoutPresenter_Partial.cpp#L894-L918)

本库按桌面鼠标、键盘规格设置最小宽度，未实现按触屏或手柄打开切换为 240 DIP 的规则。长内容仍可撑宽菜单。

## 菜单动效

WinUI 的 MenuFlyout 使用 `MenuPopupThemeTransition`：入场从已展开高度的 50% 开始，通过反向裁剪与纵向位移、边框 Y 轴缩放在 250 ms 内揭示菜单，缓动为 `cubic-bezier(0,0,0,1)`；收起时菜单以 83 ms 线性淡出，不反向滑动。朝上打开时入场方向反转。见 [MenuFlyout::PreparePopupTheme](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/lib/MenuFlyout_Partial.cpp)、[主题动画实现](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/lib/LayoutTransition_partial.cpp#L413-L560) 与 [时长常量](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/dxaml/lib/MenuPopupThemeTransition_Partial.h)。

## 交互与无障碍

- Button 基类处理指针与键盘激活，激活后打开关联的 Flyout。WinUI Gallery 的两个样例都显式使用 `BottomEdgeAlignedLeft`。Flyout 提供 Escape、外部点击和系统返回键等轻关闭机制。WinUI 默认轻关闭可消耗外部点击，也支持配置指定的点击穿透目标。[官方示例](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/DropDownButton/DropDownButtonPage.xaml#L11-L50) · [Flyout 轻关闭说明](https://learn.microsoft.com/windows/apps/design/controls/dialogs-and-flyouts/flyouts#light-dismiss-behavior)
- WinUI 在 Button 上额外发布 UIA ExpandCollapse 模式。`Collapsed`／`Expanded` 随 Flyout 的开关更新，Expand／Collapse 可直接操作 Flyout。可访问名称描述按钮动作。文字触发器提供文字，Gallery 的图标触发器显式设置 `AutomationProperties.Name="Email"`。Chevron 在常用 UIA 视图里无需额外朗读。[自动化 peer](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButtonAutomationPeer.cpp) · [图标触发器](https://github.com/microsoft/WinUI-Gallery/blob/6da9e3ab57e4bdfd00082d47b151ac96b5d7ce9a/WinUIGallery/Samples/DropDownButton/DropDownButtonPage.xaml#L25-L32)

## 官方 Windows 实测

WinUI Gallery 3.0.4.0 浅色，Windows 150% 缩放。文字示例 `Email` 的 UIA 边界为 117 × 48 物理像素，即 78 × 32 DIP。菜单左沿与按钮对齐，顶部距按钮底部 6 物理像素，即 4 DIP。

指针点击、Space 和 Enter 都展开菜单并聚焦 `Send`。Escape 收起并恢复到 `Email`，点击空白也能收起。UIA 的状态查询以及 Expand／Collapse 操作均通过。浅色背景静止采到 251，按下稳定后为 245。指针移开时，展开态中的按钮截图和静止截图一致。悬停状态未稳定取到，因此尚不确定指针留在触发器上时的展开态颜色。系统返回键、贴边翻转及真实高对比度尚未实测。后续逐帧采集实际屏幕合成画面，确认官方入场期间菜单下沿及文字一起向下移动，顶部被锚点裁剪；退场没有反向位移，仅淡出。

## 本库实现

### 入口与参数

| 入口 | 参数 | 说明 |
| --- | --- | --- |
| `fluent_drop_down_button` | `label: impl Into<Prop<SharedString>>` | 触发器文字，同时作为可访问名称。响应式。 |
| | `disabled: impl Into<Prop<bool>>` | 使用原生 Button 的禁用状态，停止触发器激活。已展开的菜单仍可请求关闭。 |
| | `open: impl Into<Prop<Option<bool>>>` | 受控开合。`None` 表示交给组件自己维护。 |
| | `default_open: bool` | 非受控时的初始状态，只在首次渲染使用。 |
| | `on_open_change: impl Fn(bool) + 'static` | 每次开合请求都回调；受控时调用方以属性为准，拒绝后指针再按会重新请求。 |
| | `items: impl IntoElement` | 菜单内容，可组合 `fluent_menu_item` 或 `fluent_menu_item_with_icon`。 |
| `fluent_drop_down_icon_button` | `accessibility_label: impl Into<Prop<SharedString>>` | 图标触发器没有可见文字，名称必须显式给。 |
| | `icon: impl Fn() -> AnyElement + 'static` | 提供装饰图标的工厂。示例使用 20 DIP 图标。 |
| | 其余参数 | 与文字入口相同。 |
| `fluent_menu_item` | `label: impl Into<Prop<SharedString>>` | 行文字，同时作为可访问名称。 |
| | `disabled: impl Into<Prop<bool>>` | 禁用的行不响应指针，也不进入键盘导航。 |
| | `select: impl Fn() + 'static` | 选择回调；菜单随后请求关闭。关闭后键盘回到可用的触发器，菜单命令仍可将焦点移到其他控件。 |
| `fluent_menu_item_with_icon` | `icon: impl IntoElement` | 在相同菜单项上增加 16 DIP 前置图标槽。使用 `currentColor` 的 SVG 继承文字颜色；图标不单独参与命中和无障碍。其余参数同文字菜单项。 |

### 落地方式

触发器复用 [Default Button](button.md) 的原生外壳、激活、填充、抬升描边、文字状态、焦点环和禁用样式。UI Automation 暴露一个有名称的 Button，支持 Expand 和 Collapse。展开状态、`has_popup` 和关闭后的回焦由 Fluent 接入。文字内容、装饰图标和 chevron 不单独暴露。

鼠标、Enter、Space、方向键或 UI Automation 展开时，NSH 负责聚焦第一个可用菜单项。↑ 从关闭态展开时也选择首项。展开后箭头在菜单项之间移动。点击菜单外部只请求收起，关闭后可再次点击背景控件以激活它。受控调用方拒绝关闭时，菜单继续展开，并可再次请求关闭。

菜单表面画在 NSH 弹层的子视图上。面板使用 WinUI 的独立 Flyout 描边、8 DIP 外圆角和独立材质层。ThemeShadow 画在轻关闭的透明覆盖层内，与菜单共用定位和入场位移，退场时同步淡出。阴影在触发器一侧裁剪，其余三侧保留模糊空间。高对比度关闭投影。描边以 `SurfaceStrokeColorFlyout` 为准：浅色 `#0F000000`、深色 `#33000000`，各 1 DIP；高对比度用系统 WindowText 色、2 DIP。WinUI 的独立系统背板位于描边下方。窗口内实现将材质延伸到外圆角，使半透明描边和小数 DPI 下的过渡像素都在材质上合成。[描边资源](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/Common_themeresources_any.xaml) · [MenuFlyout 模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml)

Chevron 的填充轮廓取自 WinUI `AnimatedChevronDownSmallVisualSource`，置于固定的 12 DIP 盒内。按下约 151 ms 向下移 1.875 DIP，松开在 300 ms 内先回弹至静止位上方 0.75 DIP，再归位；快速点击排队播放两段。悬停只变色，不移动；菜单开合不控制箭头，也不旋转。减少动效时直接切换按下和静止位置。Windows 的 NSH 在 Enter／Space 按下时直接激活按钮，因此这两个键触发同一组按下／松开动效，不改变菜单的激活时机；方向键打开不触发箭头位移。颜色随触发器状态切换，高对比度使用系统色。仅装饰图形平移，触发器尺寸、命中区与辅助功能节点不变。[DropDownButton 模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/DropDownButton/DropDownButton.xaml#L25-L98) · [箭头轮廓、缓动和标记](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/AnimatedIcon/AnimatedVisuals/AnimatedChevronDownSmallVisualSource.cpp)

独立案例仅为图标触发器的菜单添加 Fluent System Icons：Send 用纸飞机，Reply 用回复箭头，Reply all 用双回复箭头。图标槽 16 DIP，加 12 DIP 间距，标签共后移 28 DIP，行高不变。文字触发器保留纯文字菜单。[WinUI 图标槽和文本偏移](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml#L336-L386)

WinUI 的菜单背景是 `DesktopAcrylicBackdrop`（`AcrylicBackgroundFillColorDefaultBackdrop`），而 NSH 的锚定弹层在现有窗口内部绘制。本库使用 [共享 In-app Acrylic](../../src/material.rs)：30 DIP 背景模糊、主题着色、2% 噪点，与侧栏共用材质参数。材质覆盖菜单外圆角，在描边下方平滑页面文字的彩色字缘。开启菜单时核对系统透明效果；关闭透明效果时回退浅色 #F9F9F9／深色 #2C2C2C，高对比度使用系统 Window 色且不模糊。未创建独立系统窗口，不能模糊窗外桌面或其他应用。[官方菜单模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml#L259-L288) · [官方材质字典](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/Materials/Acrylic/AcrylicBrush_themeresources.xaml)

| 项 | 本库取值 | 与上游 |
| --- | --- | --- |
| 触发器高度 | 32 DIP | 与官方单行示例实测一致 |
| 内边距 | 11／5／11／6 DIP | 一致 |
| chevron | 12 DIP 布局盒，距内容 8 DIP | 采用官方轮廓与按下／松开关键帧 |
| 菜单圆角 | 8 DIP | 一致 |
| 菜单背景 | In-app Acrylic，透明效果关闭及高对比度时实色 | 近似 Desktop Acrylic。模糊和投影在应用窗口内绘制 |
| 菜单边框 | 1 DIP `SurfaceStrokeColorFlyout`；高对比度 2 DIP WindowText | 官方令牌与厚度，背景从内缘填充 |
| 菜单阴影 | `Translation.Z = 32 DIP`，NSH 向下偏移 9 DIP、模糊半径 12 DIP、扩展 −2 DIP，浅色 14% 黑、深色 26% 黑 | 保留 WinUI ThemeShadow 的深浅色不透明度，依据 Windows 实测调整 NSH 模糊衰减。高对比度关闭投影。[官方阴影计算](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/dxaml/xcp/components/graphics/inc/DropShadowRecipe.h#L109-L162) |
| 菜单最小宽 | 96 DIP 内容 + 两侧各 1 DIP 描边 = 98 DIP（高对比度 100 DIP） | 对齐鼠标、键盘默认规格 |
| 菜单内边距 | 左右 0 DIP、上下 2 DIP | 一致（`0,2,0,2`） |
| 单行高度 | 18 DIP 正文行盒 + 4／5 DIP 上下内边距，合计 27 DIP | 对齐官方桌面示例实测 |
| 行内边距 | 11／4／11／5 DIP | WinUI 桌面窄版。[官方模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml#L292-L307) |
| 行外边距 | 左右各 4 DIP，上下各 2 DIP | 相邻两行相隔 4 DIP |
| 菜单间距 | 触发器下方 4 DIP，左对齐 | 一致 |
| 填充过渡 | 83 ms 线性，减少动效时即时切换 | 边框和前景随状态即时更新 |
| 菜单入场 | 内部面板按实际弹层高度的 50% 从触发器方向滑入，弹层固定边界裁剪；250 ms，cubic-bezier(0,0,0,1) | 文字、描边及阴影随面板平移；未单独复现 WinUI 边框 Y 轴缩放 |
| 菜单退场 | 面板和阴影 83 ms 线性淡出 | 时长和缓动一致 |

Fluent 负责逻辑开合和窗口内轻关闭。NSH 负责锚定定位、菜单项导航、选择和动画退场。首次定位后使用实际弹层高度和朝向计算内部面板的起始偏移，绑定 NSH 原生动画值；首次定位前隐藏面板，固定的弹层边界裁剪滑动内容，布局不随动画改变。退场由 popup 状态样式执行线性淡出，完全卸载后重置入场状态。应用减少动效时不安装退场样式并跳过位移；系统减少动效由 NSH presence 和 Fluent 的动画值共同处理。

## 验证

独立案例（`cargo run -p fluent-nsh-showcase --bin drop_down_button -- --light`；追加 `--material-preview` 可查看彩色背景）提供 `Dark theme` 开关，原地切换浅色和深色，不重置组件状态；高对比度优先，开关禁用。

[Windows 探针](../../scripts/windows/smoke_drop_down_button.py)启动独立案例，覆盖浅色、深色、高对比度预览、应用减少动效及同窗口主题切换，断言以下行为。

1. 关闭态：触发器报告 `Collapsed`、可用、32 DIP 高；屏幕上没有菜单；输出行存在。
2. 指针打开：菜单在触发器正下方 4 DIP、左沿对齐、短内容案例外宽约 98 DIP；核对三行名称、27 DIP 行高、4 DIP 行间距与稳定展开后的面板高度（允许 DPI 舍入）；触发器报告 `Expanded`，首个菜单项获得焦点，案例程序看到开合请求。
3. 选择一条命令：菜单关闭、输出改为所选项、报告 `Collapsed`、键盘回到触发器。
4. Escape：关闭并回焦，且 `Collapsed`。
5. 键盘和 UI Automation：打开时聚焦首项，方向键可移到下一项。Escape 或 Collapse 收起，重复 Expand／Collapse 保持状态。
6. 图标触发器：打开同一组命令，同样报告 `Expanded`。检查浅色、深色和高对比度预览的三个不同图标、文字列的 28 DIP 偏移、未改变的菜单高度及无障碍名称。点击图标区域可选择该行，Escape 可关菜单并恢复焦点。
7. 禁用：开关按下后两个触发器都 `enabled == false`；点它不开菜单、仍是 `Collapsed`；恢复后能正常打开。
8. 轻关闭与受控拒绝：背景复选框在轻关闭点击后保持原状态。受控菜单在触发器禁用时，Escape、选择命令、点击外部均各报告一次关闭请求。调用方拒绝时仍然展开，接受后更新为 `Collapsed`。
9. 像素：浅色触发器静止 251、悬停 246；深色静止 45、悬停 50；菜单表面随背景着色，关闭透明效果时为相应实色。三种主题均检查菜单四边的合成描边、高对比度厚度，并沿左边缘检查页面文字的彩色字缘是否透出。独立案例 `--material-preview` 在蓝／紫色背景上核对颜色透入、平滑模糊、浅深色着色和高对比度实色回退。浅色和深色验证抬升描边、按压文字及 chevron，另检查高对比度状态色和减少动效下的即时填充切换。

定向破坏：删掉 4 DIP 间距、触发器上的 `disabled`、或菜单项的 `on_select`，探针都必须失败，报错分别是“the flyout sits 0.0 DIP below its trigger, not 4.0”“the switch did not disable the trigger”“choosing a command did not report it”。三条都已实测。

浅色菜单取样覆盖从锚点一侧滑入、末项字形实际位移、阴影贴随移动的底边、静止后的阴影衰减，以及面板和阴影在关闭时的中间帧。应用减少动效时验证即时开合。深色及高对比度另核对静止时的阴影。旧纯裁剪实现必须被字形位移断言检出。官方实际窗口的入场方向及内容位移已逐帧核对；贴边翻转（含首帧方向）、快速反向、系统返回键、展开态中的指针悬停、真实系统动效及高对比度设置和 macOS 原生效果仍待复验。

## 相关

- [Button](button.md)：同一套填充、边框、焦点环与 83 ms 过渡。
- [样式基准](../winui-style-guide.md)：令牌表与动效约定。
- [Windows 验证记录](../validation-windows.md)：探针方法与前几轮的先例。
