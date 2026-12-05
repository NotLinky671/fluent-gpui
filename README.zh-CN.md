# Fluent on Native Shell

[English](README.md) | **简体中文**

Fluent NSH 是以 Microsoft Fluent 2 为设计参考的 Rust 原生组件库，使用 crates.io 上的 Native Shell（NSH）0.7.2。[独立 Gallery 应用](gallery/Cargo.toml)通过库的公开 API 展示及验证组件。Gallery 提供 Windows 和 macOS 启动入口。Windows 已完成原生验证，macOS 已通过 Apple Silicon 交叉检查，桌面交互仍待验证。

颜色、字体、间距和控件默认值的设计基准见 [WinUI 样式规范](docs/winui-style-guide.md)。窗口内容在 Windows 上使用 Segoe UI——WinUI 的 `XamlAutoFontFamily` 解析到的字体；macOS 与 Linux 跟随系统 UI 字体；在元素上设 `font_family` 可覆盖。旧 GPUI 版本、组件规格和视觉基线见[迁移档案](docs/migration-from-gpui.md)。

## 运行

在 Windows 或 macOS 的仓库根目录运行。rustup 会使用仓库固定的工具链。

```powershell
cargo run -p fluent-nsh-gallery --locked
```

[Fluent NSH Gallery](gallery/src/component_gallery.rs) 展示默认（Medium）尺寸的 [Button、Checkbox、RadioGroup 和 Switch](src/controls.rs)。按钮提供 WinUI 的三套外观（Default、Accent、Subtle）和禁用样例；复选框展示受控混合态，单选组展示单一 Tab 停点和方向键换项，两个开关可独立切换。Fluent 层负责样式及受控值接口，NSH 负责基础事件与无障碍语义。交互结果直接显示在样例下方。

[Gallery 导航](gallery/src/gallery_navigation.rs)集成在自定义标题栏中，保留原生窗口按钮。侧栏按组件分组，每个页面入口在名称左侧显示随主题着色的 20 DIP Fluent SVG。展开 **Controls → Basic input** 可进入 **Button**，页面按 WinUI Gallery 展示四组示例：带禁用选项的文字按钮、图形按钮、内置样式与长文本换行，每组的 **Source code** 展开后可复制完整 Rust 用法。有上一页时，返回箭头出现在标题栏导航开关左侧；返回历史用尽时，箭头和占位一同消失。搜索按名称和关键词筛选，Ctrl+K 聚焦搜索框，Enter 打开首个结果，Escape 清除筛选或关闭窄窗侧栏。客户区宽度达到 1008 DIP 时，320 DIP 侧栏停靠，收起后保留 48 DIP 图标栏。宽度在 641 到不足 1008 DIP 时，保留图标栏，展开的侧栏覆盖页面。低于 641 DIP 时，侧栏收起后完全隐藏。点击侧栏外侧也可关闭浮层。切换页面保留当前进程中的示例状态。

标题栏的返回、导航开关和 **Apps** 使用随应用打包、随主题着色的 16 DIP Fluent SVG，不依赖 Segoe 字体。Apps 位于导航开关后，窄窗中与标题一起隐藏；系统窗口按钮与 Windows 任务栏图标不变。侧栏 **Content → Icons** 可浏览 [Fluent System Icons](https://github.com/microsoft/fluentui-system-icons)：按名称、原生尺寸和 Regular / Filled / Light / Color 筛选。点击变体复制 Rust 查找表达式。网格仅挂载可见区域附近的图块；[图标 API](src/icons.rs)只返回精确匹配的变体，不替换尺寸、样式或方向。

侧栏底部的 **Settings** 固定在组件列表下方，窄窗展开侧栏时也可以访问。在 [Settings → App theme](gallery/src/gallery_settings.rs) 可切换整个 Gallery 的 Light / Dark 配色，已输入的内容和导航历史会保留。普通模式每次启动默认 Light，所选主题仅在当前进程生效。Windows 对比度主题启用时优先使用系统颜色，App theme 选择器会禁用。

在同一页的 **Window backdrop** 更换标题栏和停靠侧栏下方的材质。Windows 11 22H2（22621）及以上提供 **Mica**（默认）、**Mica Alt**、**Acrylic**（Desktop Acrylic）和 **Solid**。较早版本和高对比度模式使用实色并禁用选择器。macOS 提供 **System material**（AppKit Window Background，默认）和 **Solid**。开启系统的「降低透明度」会立即切换为实色，关掉后恢复此前选择。内容区用 WinUI 的 `LayerFillColorDefault` 层透出同一材质（浅色 50% 白、深色 30% 的 `#3A3A3A`），左上角 8 DIP 圆角、外沿 1 DIP 的 `CardStrokeColorDefault` 描边；高对比度模式改为实色并去掉描边。材质在当前窗口内更新，并只在本次运行期间保留。

图标来自 Microsoft 的 MIT 许可快照 [a3de6324](https://github.com/microsoft/fluentui-system-icons/tree/a3de63245b4fa49c30e20d9838593a105affe774)，收录 3,004 个名称、20,957 个 SVG 变体。许可随资源附带，使用 [生成器](scripts/generate_icons.py) 和 [固定版本归档](https://codeload.github.com/microsoft/fluentui-system-icons/tar.gz/a3de63245b4fa49c30e20d9838593a105affe774) 重建，或用 `python scripts/generate_icons.py <archive.tar.gz> --check` 核对生成物。

Dialog、TextInput 和 Carousel 可通过侧栏访问。两个入口共用这三组示例的组件和状态接线。F2 只在编辑框持有焦点时切换遮罩。轮播获得焦点时可用方向键换页。

侧栏的 **Feedback form** 将 [Field、Label、Textarea](src/form.rs) 与已有的 TextInput、Button 组合起来。点击标签可聚焦编辑器；提交空表单会显示错误并聚焦第一个无效字段。Textarea 在 Windows 中用 Enter 换行、Tab 移至下一控件，横向 Reference 字段为只读。提交仅更新本窗口的确认信息，不写磁盘、不联网。可选的 **Feedback category** 是[可搜索单选 Combobox](src/combobox.rs)：方向键跳过禁用项，Enter 确认，Escape 收起下拉框并保留编辑焦点。当前不支持多选或自由输入。

Windows 上也可单独启动包含 Dialog、TextInput 和 Carousel 的示例窗口。

```powershell
cargo run -p fluent-nsh-gallery --bin fluent-nsh --locked
```

三个组件也可独立复用。

- [Dialog](src/dialog.rs) 使用 NSH 原生模态容器、Fluent 的 250 ms 缩放/淡入淡出和应用内按键处理。关闭后恢复触发器焦点，Windows 关闭动画效果时直接完成进出场。
- [TextInput](src/text_input.rs) 使用 Windows RichEdit，公开受控值、UTF-16 选区、提交、只读、禁用和遮罩。焦点位于文本框时用 F2 来回切换遮罩。
- [Carousel](src/carousel.rs) 提供两侧预览、按钮和方向键、循环、反向重定向以及 reduced motion。UI Automation 通过分组名称获取当前页内容。

## 运行案例程序

[showcase](showcase/Cargo.toml) 把一个组件单独渲染出来：没有侧栏、没有页标题、没有示例外壳，便于逐项对照 WinUI 对应页面的案例。目前从 Button 开始，内容取自 WinUI Gallery 的 `ButtonPage.xaml`：带禁用开关的文字按钮、50 DIP 图形按钮、WinUI 的三套内置样式（Default、Accent、Subtle），以及两种换行布局。

```sh
cargo run -p fluent-nsh-showcase --bin button --locked
```

`--light`、`--dark`、`--high-contrast-preview`、`--reduced-motion` 可固定主题，便于评审或截图。`scripts/windows/smoke_button_specimen.py` 会驱动窗口走完所有案例，并保存浅色、深色与高对比度三张截图。

## 公开 API

[NavigationView](src/navigation_view.rs)接收分组、可嵌套的导航项、图标和由调用方控制的选中值。组件负责响应式侧栏、展开收起、搜索、返回按钮和无障碍语义。需要透出窗口材质时，可以将 `Palette::content_layer()` 传给 `navigation_view_with_content_background`。停靠和紧凑图标栏布局的内容底色从左上圆角描边的内沿开始，高对比度下使用实色和透明描边。浮动侧栏使用窗口内 Acrylic 外观，对背后的页面内容做模糊，再叠加主题着色、细颗粒和柔和阴影。高对比度或系统关闭透明效果时，浮层使用实色。[Gallery 的导航接线](gallery/src/gallery_navigation.rs)提供路由和页面内容，并管理历史与页面切换后的焦点。

[FluentTheme](src/theme.rs)绑定应用配色并提供支持高对比度的颜色。[窗口 API](src/window.rs)封装原生应用启动、窗口创建、标题栏布局和系统背景材质。[Gallery 设置页](gallery/src/gallery_settings.rs)通过这些接口切换配色和当前窗口材质。

[控件](src/controls.rs)提供 Fluent 按钮、复选框、单选组和开关。`fluent_button` 支持常量和响应式文字，最小高度 32 DIP，内边距为 WinUI 的 11/5/11/6。纯图标操作用 `fluent_icon_button` 并提供可访问名称，其他内容用 `fluent_button_with`。三个入口共享外观、状态样式和原生激活行为。详见 [Button 参数与状态](docs/controls/button.md)。`fluent_drop_down_button` 与 `fluent_drop_down_icon_button` 在同一外壳上加 WinUI 的下拉菜单按钮，菜单默认锚定触发器下方 4 DIP，行样式取自 `MenuFlyout`，菜单使用窗口内 Acrylic（透明效果关闭或高对比度时实色回退），使用 250 ms 裁剪滑入和 83 ms 淡出（减少动效时即时开合），见 [DropDownButton 参数与状态](docs/controls/drop-down-button.md)。`fluent_hyperlink` 与 `fluent_hyperlink_with` 渲染 WinUI 的超链接按钮：32 DIP 盒高，强调色文字及其悬停、按下色阶，只有背景参与过渡，且不显示目标地址气泡——见 [HyperlinkButton 参数与状态](docs/controls/hyperlink-button.md)。

## 验证

工程规则和 CI 覆盖范围见[工程规范](docs/code-standards.md)。[Fluent token 快照](design/fluent-tokens.json)保留作设计参考。

Python 探针需要 Pillow 和 Windows PowerShell 的 UI Automation 程序集。它启动自己的 Gallery 进程，核对客户区信息，对启动的窗口发消息并保存截图及 UIA 树。

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo build --workspace --bins --locked
python scripts/windows/smoke_windows.py
python scripts/windows/smoke_windows.py --mode reduced-motion --out target/windows-smoke-reduced-motion
python scripts/windows/smoke_windows.py --mode high-contrast --out target/windows-smoke-high-contrast
python scripts/windows/smoke_button_windows.py
python scripts/windows/smoke_button_windows.py --contrast-preview --out target/windows-button-contrast
python scripts/windows/smoke_controls_windows.py
python scripts/windows/smoke_controls_windows.py --contrast-preview --out target/windows-controls-contrast
python scripts/windows/smoke_unified_windows.py
python scripts/windows/smoke_form_windows.py
python scripts/windows/smoke_form_windows.py --contrast-preview --out target/windows-form-contrast
python scripts/windows/smoke_navigation_windows.py
python scripts/windows/smoke_navigation_windows.py --contrast-preview --out target/windows-navigation-contrast
```

原型、基础控件、统一图库、表单和导航探针分别写入 `target/windows-smoke`、`target/windows-controls-smoke`、`target/windows-unified-smoke`、`target/windows-form-smoke` 和 `target/windows-navigation-smoke`。可通过 `--exe` 和 `--out` 指定构建产物与输出目录。详细结果及平台限制见[验证记录](docs/validation-windows.md)。

两个辅助功能模式默认通过 Gallery 启动参数预览，不写入 Windows 设置。Gallery 启动时读取所选 Windows 对比度主题的系统色，更换对比度主题后需重新启动 Gallery。

在 Windows「辅助功能」中关闭「视觉效果 → 动画效果」或启用「对比度主题」，可向相应命令加上 `--system-settings`，要求探针核对系统状态并按系统配色或动画偏好运行。复核减少动效时保持对比度主题关闭，便于探针使用普通配色的像素断言。

普通模式还会检查遮罩编辑器的 UIA 值保护，并将窗口内轮播换页的 UIA 名称变更事件写到 `uia-carousel-name-events.json`。

### 讲述人复验

在交互式 Windows 桌面开启讲述人（`Win+Ctrl+Enter`），启动 Gallery 后按 Tab 导航。轮播接收方向键时可关闭讲述人的扫描模式（讲述人键 + Space）。用讲述人键 + Tab 读取当前项。完成操作后，用讲述人键 + Alt+X 打开「语音回顾」，核对播报的内容和顺序。

- 聚焦 Open dialog 后用 Enter 打开。确认播报对话框与 Cancel，Tab 只在 Cancel 和 Publish 间移动。按 Escape 后不再移动焦点，也不调用「读取当前项」；确认触发器重新聚焦，并在语音回顾里看到对话框播报之后新增一行 `Open dialog`。
- 聚焦 Display name，输入测试字符串，再按 F2。确认输入框被识别为密码字段，使用讲述人读取当前字段时不会听到测试字符串。再按 F2，确认焦点仍在输入框且可读取原值。
- 聚焦轮播，按左右方向键，经首尾接缝换页。确认焦点停在轮播上，检查讲述人是否播报新页的位置和标题。
- 在反馈表单聚焦 Feedback category，确认讲述人播报组合框及展开状态。按 Escape 收起，再输入 `Bug`，按 ↓、Enter；不主动重读，确认语音回顾包含 `Selected: Bug report`。

参见 [Microsoft 的讲述人测试指南](https://learn.microsoft.com/windows/apps/design/accessibility/accessibility-testing#accessibility-testing-procedures)。

### 中文 IME 复验

复核中文 IME 时，在前台 Gallery 聚焦 Display name，切换到已启用中文模式的微软拼音，键入 `hanzi`。确认原生候选窗和组字光标出现，按空格选择「汉字」，再按 Enter 提交并检查下方的提交文本。自动探针覆盖直接 Unicode 编辑路径。

复核反馈类别时，清空 Feedback category 后用微软拼音键入 `zhongwen`。先确认显示组字和候选，按空格提交「中文」；此时下拉框仍展开、焦点仍在输入框，且尚未选中类别。再按 ↓、Enter 选中「中文支持」。
