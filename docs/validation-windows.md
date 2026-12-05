# NSH 原型 Windows 验证

> 本文件引用的 `target/…` 均为本机验证证据目录（被 `.gitignore` 忽略）。2026-11-30 清理仓库时已删除；如需复查，按文中命令与探针重新生成。

## 问题与结果

在独立 Cargo workspace 中验证 Dialog、TextInput 和 Carousel 能否使用 crates.io 发布的 NSH 0.7.2 实现。Gallery 将三个组件放在同一原生窗口，代码入口和运行方法见[原型说明](../README.zh-CN.md)。现有的 GPUI 组件和 Gallery 不参与这次构建。

- Dialog 通过原生模态容器维持键盘循环，用动画呈现退出，并在卸载后显式归还触发器焦点。
- TextInput 保留两个 RichEdit 编辑器，按遮罩状态启用其中一个。切换时向新的编辑器恢复焦点和 UTF-16 选区，旧编辑器清空值并退出指针、焦点及 UIA 路径。
- Carousel 用 NSH 原生动画保持连续位移，循环接缝两侧显示被动预览。其 UIA 分组名称描述当前页面，视觉轨道从 UIA 隐藏。

## 验证记录

下表初始验证对象为原型提交 `c5b7aea9e3be6b5f94dbc6c733a6db2df3bec265`，父提交为 `73558072659ee4f14f374e6b11738cdf6890e32c`。依赖来自锁文件中的 NSH 0.7.2 发布包，本机使用离线 registry 缓存。对照的 NSH 上游工作树为 `0c29b5e3351128f489fe53bfb167160801707191`，Git 工作树干净。

环境为 Windows x64 10.0.26200，rustc 1.98.0，Python 3.14.7，Pillow 13.0.0。原生窗口使用 NSH 的 Windows 渲染器和默认系统字体，浅色原型，150% DPI，客户区 1440 × 1230 px。

| 命令或原生操作 | 结果 | 证据 |
| --- | --- | --- |
| `cargo fmt --all --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo build --locked` | 通过 | 在独立 Cargo workspace 运行 |
| `cargo test --workspace --locked`、`cargo doc --workspace --no-deps --locked` | 通过 | 原型暂无 Rust 单测或文档测试，交互由 Windows 探针断言 |
| Dialog，Escape、主按钮、点击遮罩 | 通过 | 验证 Cancel 初始焦点、Tab 循环、模态期间背景退出 UIA、退出期间隐藏 Dialog 角色和焦点、动画后焦点回到触发器 |
| TextInput，直接 Unicode 编辑、F2 切换遮罩、Enter 提交 | 通过 | 自动探针验证原生光标、遮罩像素、单个可见的 `Edit`、`IsPassword`、焦点、UTF-16 光标位置和精确提交值；另在前台用 Ctrl+A 选中 `Fluent 文字`，确认遮罩开关往返都保留 `0–9` 的选区和焦点 |
| TextInput，微软拼音预编辑、候选及提交 | 通过 | 在同一桌面会话中显式激活微软拼音配置后，Windows Forms 原生文本框对照和原型均将 `hanzi` 加空格提交为「汉字」。原型显示带下划线的 `han'zi` 预编辑，候选窗出现在光标旁。再按 Enter，UIA 树中出现 `Submitted: 汉字`。复核步骤见[原型说明](../README.zh-CN.md) |
| Carousel，UIA 调用 Previous、Next 按钮、方向键及半程反向 | 通过 | 验证循环后居中项、反向后落点、UIA 当前页名称和预览隔离 |

[Windows 探针](../scripts/windows/smoke_windows.py)在指定输出目录生成 `native.log`、各阶段 PNG 和 UIA JSON。本机运行的输出目录为仓库根的 `target/nsh-prototype-validation/`。

同一 `c5b7aea9e3be6b5f94dbc6c733a6db2df3bec265` 原型二进制上复验了中文 IME。首次仅确认 zh-CN 键盘布局，两种文本框都输入拉丁字母。复验先在原生对照窗口激活微软拼音配置并确认组字成功，再在原型窗口检查候选和提交。证据保留在本机验证目录的 `ime-candidate-desktop.png`、`ime-committed-uia.json` 和 `ime-submitted-uia.json`。

## Windows 辅助功能复验

复验对象为以 `38f3828ce721e43f923a82809d287382c8912473` 为基准、随本节一起提交的辅助功能改动。继续使用已发布的 NSH 0.7.2，原型通过现有 Windows 绑定只读查询对比度主题和系统色。首次构建 Gallery 时选定调色板，更换对比度主题后重新启动 Gallery。Dialog 和 Carousel 通过 NSH 环境读取动画偏好。测试环境与上表一致，原生窗口输出位于仓库根的 `target/nsh-accessibility-validation/`。

| 命令或原生操作 | 结果 | 证据 |
| --- | --- | --- |
| 原型的 Cargo fmt、Clippy、test、doc、build 与 Git diff 检查 | 通过 | 独立 Cargo workspace 使用锁文件及离线缓存 |
| `cargo deny` Windows x64 依赖图 | 通过，有警告 | 使用项目依赖策略和 2026-11-22 的 RustSec `d1fe6ac` 快照。镜像离线缓存无法核实 crates.io 撤回状态，完整输出见 `target/nsh-accessibility-validation/cargo-deny.log` |
| 普通 Windows Gallery | 通过 | 复验 Dialog 模态与焦点、TextInput UTF-16 和遮罩，以及 Carousel 按键、循环和动画反向 |
| Windows 原生窗口，Gallery 减少动效预览 | 通过 | 首个捕获的可见变化已达到 Dialog 完全打开或关闭状态，Cancel 和触发器分别取得焦点。Carousel 的向左循环、向右返回和前进三个操作首个捕获的轨道画面与最终画面一致 |
| Windows 原生窗口，Gallery 高对比度预览 | 通过 | 探针核对三个组件的文字、边框和键盘焦点像素。Dialog 的实色遮罩盖住背景，输入框收到原生文本，Carousel 报告当前页和焦点。PNG 与 UIA JSON 保存在对应的模式目录 |
| Windows 关闭动画效果和启用真实对比度主题 | 未完成 | 此桌面会话临时设置系统偏好时，`SPI_SETCLIENTAREAANIMATION` 和 `SPI_SETHIGHCONTRAST` 均返回 Win32 错误 5。动画设置的扩大权限请求超时。回读动画仍开启、对比度主题仍关闭。复跑时可按[原型说明](../README.zh-CN.md)使用 `--system-settings` |

负向对照使用同一原型二进制，去掉两个预览启动参数。减少动效探针检出 Dialog 的中间透明度，高对比度探针检出标题未使用指定前景色。

## Windows UI Automation 复验

以 `d50a4cb01791a5ed561c31ef87783224e7aca070` 构建 Gallery，使用随本节提交的自动化探针。Windows x64 10.0.26200，150% DPI，NSH 0.7.2。证据目录为仓库根的 `target/nsh-system-followup/`。

| 操作 | 结果 | 证据 |
| --- | --- | --- |
| Dialog 的打开、Tab 循环和退出 | 通过 | UIA 快照确认初始焦点落在 Cancel，焦点在 Cancel 与 Publish 间循环，Escape、主按钮和遮罩三条退出路径均将焦点归还触发器 |
| TextInput 的密码模式 | 通过 | 明文模式下 `ValuePattern` 读到测试字符串。遮罩模式下只有一个可见的 `Edit`，`IsPassword` 为真，`ValuePattern` 返回空串，`TextPattern` 不可用。`normal/input-masked-uia.json` 中的遮罩检查仅保存布尔结果 |
| Carousel 从第 1 页回绕到第 3 页，再返回第 1 页并用方向键前进到第 2 页 | 通过 | 在 Gallery 窗口的 UIA 子树内订阅 `NameProperty`，收到包含新页码、标题和描述的事件。记录见 `normal/uia-carousel-name-events.json` |
| Gallery 减少动效与高对比度预览 | 通过 | 沿用前一节的像素和交互断言，在 `reduced-motion/` 与 `high-contrast/` 复跑 |
| 系统动画与对比度主题 | 未运行 | 此桌面环境打开辅助功能设置时返回访问拒绝。以 `--system-settings` 复跑的两个模式均在启动 Gallery 前报告前置条件未满足。系统回读为动画开启、对比度主题关闭 |
| Windows 讲述人播报 | 未运行 | 直接启动返回 Win32 错误 740（需要提升权限），键盘快捷键也未启动讲述人。UIA 快照和属性事件已单独核对。交互式桌面的讲述人实测见下节 |

## 真实 Windows 辅助功能复验

以 `fd75385105193951d199ba7b822e921d2b4259d8` 的 Gallery 和探针复验。Windows x64 10.0.26200，150% DPI，NSH 0.7.2。交互式桌面可以更改系统偏好后，在两个模式分别通过 `--system-settings` 启动 Gallery。证据在仓库根的 `target/nsh-live-system-settings/`。

| 系统设置 | 结果 | 原生证据 |
| --- | --- | --- |
| 关闭 Windows 动画效果 | 通过 | Dialog 首次捕获的可见进出场画面已经到达最终位置、不透明度和缩放，焦点从 Cancel 归还触发器。Carousel 三次键盘换页的首个变化帧与最终帧一致。参见 `reduced-motion/` |
| 启用 Windows 高对比黑色方案 | 通过 | Gallery 使用 Windows 的窗口、文本、高亮和高亮文本颜色。核对 Dialog 实色遮罩、TextInput 原生编辑，以及三个组件的边框、文字和键盘焦点。参见 `high-contrast/` |

测试后动画恢复开启，对比度主题恢复关闭，Win32 高对比度标志恢复为 `126`。Windows 把原来返回空串的默认对比方案记为「高对比黑色」。关闭主题后用 Win32 API 传回空方案值，Windows 仍保留该名称。

### Windows 讲述人

在同一桌面运行 Windows 讲述人，以真实按键完成 Dialog 的打开、Tab 循环与 Escape 关闭，切换 TextInput 的遮罩，再用左方向键将 Carousel 从第 1 页回绕到第 3 页。用讲述人键 + Alt+X 打开「语音回顾」，保存只包含测试窗口播报的截图 `narrator/gallery-recap.png`。

- **Dialog**：回顾中有触发器按钮、对话框标题和正文，以及 Publish 和 Cancel 的按钮播报。走查通过 UIA 同时核对 Cancel 初始焦点、Tab 循环和闭合后触发器焦点。早期独立走查确认 Escape 后焦点回到触发器，但未听到触发器被再次播报。关闭播报的单项回归见下节。
- **TextInput**：要求讲述人读取当前项时，遮罩阶段读出字段名和「编辑」，未播报测试字符串。再次按 F2 取消遮罩后，读出同一字段及测试字符串 `VerifyQuartz42`。密码角色的 UIA `IsPassword` 在自动探针中单独确认。
- **Carousel**：从 `Carousel, slide 1 of 3. Design` 左移后，在焦点仍处于轮播时，讲述人主动播报 `Carousel, slide 3 of 3. Validate` 及描述，无需再读当前项。

### Dialog 关闭后的播报回归

Windows x64 10.0.26200，150% DPI，系统动画开启，NSH 0.7.2。以 `9d98eaa` 为基准，使用真实键盘在同一 Gallery 连续执行两轮 Enter 打开、Tab 至 Publish、Escape 关闭。每轮都用 UIA 核对焦点回到 `Open dialog`。不用讲述人命令重读当前项，不在关闭后用 Tab 或鼠标重新聚焦，最后一次性打开语音回顾。

- **基准未通过播报验收**：两轮均归还焦点，转录均只读出对话框内容，关闭后未再读 `Open dialog`。单独同步无障碍焦点或发应用级播报也未通过。
- **修复后通过**：Gallery 将返回状态发布到主窗口内非交互的 `Polite` 实时区域。模态卸载并归还焦点后才更新区域，触发器角色和键盘焦点行为不变。两次 Escape 后转录均新增一行 `Open dialog`，没有要求重读。公开 `fluent_dialog` API 和上游 NSH 均未改动。

语音回顾对照保留在仓库根目录的 `target/nsh-dialog-return-final/before/recap.png` 和 `target/nsh-dialog-return-final/live-region/recap.png`。测试结束后确认讲述人开关恢复关闭。

## 新图库：首批基础控件

以原型分支 `9d98eaa` 及本工作树的 Dialog 播报修复为基准，新增独立 `fluent-nsh-gallery`。Windows x64 10.0.26200、Rust 1.98.0、NSH 0.7.2，客户区 1560 × 1035、150% DPI。普通浅色和图库高对比度预览分别运行 [原生控件探针](../scripts/windows/smoke_controls_windows.py)。本轮不改系统主题。

| 控件 | 已核对的原生行为 |
| --- | --- |
| Button | 鼠标、Space、Enter 各激活一次，焦点仍在按钮；移出释放取消；禁用按钮不可激活 |
| Checkbox | 子项独立控制，汇总项在不选、混合与全选之间更新；UI Automation 的 TogglePattern 值与状态一致，禁用项不改变 |
| RadioGroup | 全组只占一个 Tab 停点，方向键跳过禁用项并循环，UI Automation 的 SelectionItemPattern 与选择一致 |
| Switch | 开关独立切换，TogglePattern 与显示状态一致，禁用项不改变 |
| Gallery | 窗口缩至约 560 DIP 宽后首行卡片改为纵向排列；新入口独立，旧原型正常冒烟通过 |

格式、Clippy、Rust 测试、文档和两个入口的锁定构建通过；探针与截图存于仓库根 `target/nsh-controls-gallery-check/`。迁移仅覆盖默认尺寸和 Gallery 展示的状态，不承诺现有 GPUI API 或全部视觉像素兼容。本轮未覆盖原生深色、其他 DPI / 平台或讲述人的实际播报；高对比度是应用预览，不是系统主题专项复验。

## 统一图库：模态、输入与轮播

基准 `29a4d21`，叠加本轮图库接入、示例复用和 F2 焦点限定。Windows x64 10.0.26200、Rust 1.98.0、已发布 NSH 0.7.2，150% DPI、1560 × 1035 客户区。旧原型入口和公开组件签名不变，GPUI 不变。

[统一图库探针](../scripts/windows/smoke_unified_windows.py) 在同一原生窗口滚动至新增样例，检查 Dialog 打开时基础控件和下方样例不出现在 UIA 树中、Tab 在两个操作之间循环、Escape 归还正确触发器；输入框的左方向键移动光标而不翻页，F2 切换保持值、焦点和选区，遮罩不暴露可读值，离开输入框后 F2 不切换；轮播聚焦后双向回绕，并发出对应页的 UIA 名称变更。基准分支无下方样例，组合探针会在尝试显示样例时失败。

真实微软拼音组字在统一窗口呈现 `han'zi` 和候选窗口，空格提交「汉字」，Enter 将同样的值交给示例的提交回调。Windows 讲述人连续两轮在真实 Escape 后主动播报一次 `Open dialog`，无需重新聚焦或重读；UIA 同时确认两次焦点归还。测试后确认讲述人关闭。证据见仓库根目录的 `target/nsh-unified-check/{unified,ime,narrator}/`。

旧原型普通冒烟、统一窗口基础控件的浅色和高对比度预览、缩窄布局，以及格式、Clippy、Rust 测试、文档和锁定构建通过。统一窗口的讲述人专项只复验 Dialog，合并后的系统主题切换和其他平台未复验。

## 统一图库：反馈表单

基准 `0a5b66c`，叠加本轮 Field、Label、Textarea 和反馈表单差异。Windows x64 10.0.26200、Rust 1.98.0、已发布 NSH 0.7.2、150% DPI，客户区 1560 × 1035。独立 NSH 工作树修改，不改 GPUI 或上游 NSH。

[原生表单探针](../scripts/windows/smoke_form_windows.py) 分别在浅色与图库高对比度预览通过。它点击名称与反馈标签验证原生编辑器收到焦点，提交空表单核对必填错误、首个无效字段焦点和 UIA HelpText；补填后核对错误消失及短评只警告、不阻止提交。测试用 Unicode 输入 `短评`，再用 Enter 换行、用 Tab 移至只读 Reference 与提交按钮，确认 Reference 不可编辑，最终用 Enter 提交两行内容。表单只更新窗口确认信息，不联网、不持久化。

回归对照：横向标签列曾误写 `percentage(33.0)`，把只读编辑器挤出可用布局；改用表示 33% 的 `percentage(0.33)` 后可显示并导航。仅绑定 `accessibility_description` 时，Windows 探针无法在 HelpText 读到必填提示；改用 NSH 的 `hint` 后，提示与实时校验描述均可读。

格式、Clippy、Rust 测试、文档、两入口锁定构建和既有基础控件、统一图库、旧原型的普通冒烟均通过。表单初始、报错及提交证据位于仓库根 `target/nsh-form-check/`。新表单尚未执行真实系统高对比度、讲述人、中文 IME 组字或非 Windows 平台测试；探针没有单独读取 `IsDataValidForForm`，不把 HelpText 通过等同于该属性已验证。

## 可搜索反馈类别：单选 Combobox

基准 `061ce41`，叠加反馈类别组件与探针改动。Windows x64 10.0.26200、150% DPI、Rust 1.98.0、NSH 0.7.2。选中键由表单持有；搜索文字未确认时不进入提交结果。类别可不填，暂不做多选或自由输入。使用原版 NSH 的 RichEdit、列表、键盘路由和 UIA，不改 GPUI 或上游。

| 原生验证 | 结果 |
| --- | --- |
| [表单探针](../scripts/windows/smoke_form_windows.py)，浅色和 Gallery 高对比度预览 | 空结果、按字过滤、方向键跳过禁用 Billing、Enter 选中、Escape 收起并保留编辑焦点。取消无匹配输入后恢复原选择；提交包含明确确认的类别。UIA 核对 ComboBox 角色、展开属性和值 |
| 微软拼音，真实按键 | 键入 `zhongwen` 后出现系统候选；空格只将组字提交成「中文」，焦点和展开状态保持，未误选类别；随后 ↓、Enter 才选中「中文支持」 |
| Windows 讲述人，真实按键 | 基准只读出组合框及展开/折叠，没有读选项。增加等待受控值确认的 Polite 实时区域后，语音回顾读出 `Selected: Bug report`，无需主动重读；验证后讲述人恢复关闭 |

格式、Clippy、单测、文档、锁定构建，以及基础控件、统一图库和旧原型普通冒烟通过。证据存于仓库根 `target/nsh-combobox-check/`（包括 `ime/ime-candidate-desktop.png` 和 `narrator-fixed/recap.png`）。原生深色、其他系统对比主题、其他读屏器和平台不在本轮覆盖范围；讲述人验证的是标签、展开/折叠和确认选中项，不声称逐项方向键浏览播报已验证。

## Gallery 标题栏、导航与搜索

基准是 `280a332408cce4a393e0c9e9e7a88a8893afecdd`，验证范围是本节对应的 NSH Gallery 导航改动。环境为 Windows x64 10.0.26200、NSH 0.7.2、rustc 1.98.0，150% DPI，浅色和 Gallery 高对比度预览。宽窗客户区为 1560 × 1035 px。

Overview 保留完整示例，选单项可直接进入组件页。标题栏承载返回、搜索和系统窗口按钮。宽窗侧栏停靠，窄窗侧栏浮在页面上方。浮层右侧继续绘制原页面，透明点击层负责关闭侧栏。页面容器在浮层展开时禁用指针事件，并通过 UI Automation 属性隐藏子树。页面切换沿用同一批已挂载的组件和原生输入控件，避免重建 RichEdit。

| 命令或原生操作 | 结果 | 证据 |
|---|---|---|
| 独立 NSH workspace 的 fmt、Clippy、test、doc、锁定构建 | 通过 | Clippy 使用 `-D warnings`，两项 Rust 单测通过。依赖来自 NSH 发布包的原有离线缓存 |
| [导航探针](../scripts/windows/smoke_navigation_windows.py)，浅色和高对比度预览 | 通过 | `WM_NCHITTEST` 检查拖动、关闭、按钮与搜索输入；核对搜索、无结果、Enter、Escape、路由、返回和输入值保留。窄窗验证 Tab 循环、背景 UIA 隔离、外侧点击关闭和恢复宽窗。高对比度预览检查三个 caption 字形可见 |
| [基础控件探针](../scripts/windows/smoke_controls_windows.py)、[表单探针](../scripts/windows/smoke_form_windows.py)，浅色和高对比度预览 | 通过 | 既有按钮、选择控件、表单校验、原生编辑、Combobox 及提交 |
| [统一 Gallery 探针](../scripts/windows/smoke_unified_windows.py)及[旧原型探针](../scripts/windows/smoke_windows.py)，浅色 | 通过 | 复验 Dialog 与背景隔离、焦点归还、输入遮罩及 Carousel 键盘和循环 |

回归对照中，只有布局隐藏时，Button 页仍会在 UIA 树中暴露 Checkbox 的 `Select all channels`。NSH 允许显式设置 `PointerEvents::Auto` 的后代覆盖祖先的 `None`。按钮和原生编辑器容器仅在自身禁用或不活动时显式设置 `None`，其余状态继承容器的指针策略。导航探针要求背景退出 UIA，且 Tab 按顺序经过侧栏条目后回到导航开关。

宽窗侧栏展开时，内容面板左上使用 8 个逻辑像素圆角。顶部与左侧 1 个逻辑像素的描边沿圆角连续绘制，普通模式使用浅灰边框色，高对比度预览使用主题前景色。导航探针通过原生截图验证圆角露出的底色、圆弧描边和接近面板底部的分割线。截图位于仓库根的 `target/nsh-content-edge-check/`。

本次圆角与分割线以 `f7e7888800b88387e14b4e356a5cc1ab153135b0` 为基准。锁定构建、fmt、Clippy 和两项 Rust 单测通过。Windows 150% 下的导航与表单探针在浅色及 Gallery 高对比度预览均通过。把基准的原生截图交给新断言时，因缺少圆角后的顶部描边而失败。

窄窗浮层修复以 `0d0d420b287428f252ecc2fc3cd0d7cdf7076455` 为基准。导航探针对比侧栏展开前后右侧的页面像素，并点击右侧露出的编辑框，确认只关闭侧栏、焦点回到导航开关且已输入的值保留。基准截图在右侧页面像素对比中失败。Windows 150% 下的浅色与高对比度预览导航、表单探针均通过，浅色统一 Gallery 探针通过。独立 NSH 的锁定构建、fmt、Clippy、测试和文档构建通过。窄窗浮层的右上和右下角使用 8 个逻辑像素圆角，顶部、右侧和底部以 1 个逻辑像素描边相接。新增像素断言检查两个角露出页面，以及描边从横边沿圆弧接到右边；浅色和高对比度预览的直角浮层截图均被断言拒绝。最终复验截图位于仓库根的 `target/nsh-overlay-rounding-check/`。

初版导航证据保存在仓库根的 `target/nsh-navigation-check/`。此轮覆盖 Gallery 高对比度预览。系统高对比度主题的标题栏、深色、其他 DPI、讲述人实际播报和其他平台尚待复验。

标题栏按钮顺序以 `330207a3115dfa1a376a3ff96574f4a13532bae9` 为基准。返回按钮使用 WinUI 的返回字形，放在导航开关左侧。没有上一页时移出布局与 UIA 树。测试在原二进制上报错 `'Go back' still in the UIA tree`。修复后，Windows 150% 浅色与 Gallery 高对比度预览导航探针均通过，核对了空历史、有历史和消耗最后一条历史三个状态，也验证了标题栏原生命中与窄窗键盘路径。浅色表单和统一 Gallery 探针通过。切页时 UIA 提供程序可能暂时使树遍历或属性读取失效，探针在既有超时内重取完整快照。离线锁定构建、fmt、Clippy、Rust 单测和文档构建通过。截图位于仓库根的 `target/nsh-titlebar-check/`。

## Fluent System Icons

基准为 `330207a3115dfa1a376a3ff96574f4a13532bae9` 加上未提交的标题栏按钮修复。本轮仅修改独立 NSH 原型；GPUI Gallery 和 Windows 任务栏图标未改。上游 [Microsoft Fluent System Icons](https://github.com/microsoft/fluentui-system-icons/tree/a3de63245b4fa49c30e20d9838593a105affe774) 快照归档 SHA-256：`64cd92577fd2a47a7dca08607d1450716b604624e3ee750c3a0bcd77cb256f4d`。生成器 `--check` 核对了四个生成物。

Windows x64 10.0.26200、150% DPI、NSH 0.7.2、rustc 1.98.0。浅色和 Gallery 高对比度预览的[导航探针](../scripts/windows/smoke_navigation_windows.py)验证了打开 Icons、虚拟网格滚动、空结果、名称与尺寸及样式组合筛选、返回后保留筛选和窄窗可见性。对照原生截图，Apps 在宽窗显示、在窄窗随标题隐藏；单色图标随前景色渲染，Color 示例保留渐变。浅色表单和统一 Gallery 探针通过。

独立 NSH workspace 的离线锁定构建、fmt、Clippy、6 项单测和文档构建通过。单测读出全部 20,957 个 SVG 变体，并核对复制表达式保留确切尺寸、样式及书写方向。未向系统剪贴板写入测试数据；未复验讲述人实际播报、深色和其他 DPI。证据位于仓库根 `target/nsh-icons-check/`。

## 标题栏图标改用可移植 SVG

在上一节未提交改动的基础上，把 Segoe MDL2 Assets 返回、菜单字形换成同一上游快照的 16 DIP Arrow Left / Navigation Regular SVG，与 Apps 共用主题着色。按钮大小、原生命中、Tab 和 UIA、返回历史与窄窗行为均不变，未接入 macOS 窗口后端。

Windows 150% 浅色与 Gallery 高对比度预览的[导航探针](../scripts/windows/smoke_navigation_windows.py)均通过。探针验证两个按钮中心绘出了预期宽度的 SVG、菜单为三条分离笔画，同时继续覆盖标题栏命中、返回历史和窄窗键盘路径。替换前的原生二进制因菜单字形宽度为 16.0 DIP 而在 SVG 轮廓断言处失败。生成器核对六个生成物；离线锁定构建、fmt、Clippy、7 项单测和文档构建通过。截图在 `target/nsh-chrome-svg-check/`，未在 macOS 实测。

## 侧栏页面图标

在上一节未提交改动上为十个页面入口添加固定上游快照的 20 DIP Regular SVG，分组标签不变。SVG 与文字共用主题前景色，不增加 UIA 焦点站或可访问名称。资源单独嵌入，不要求打开完整图标目录。

Windows 150% 浅色和 Gallery 高对比度预览导航探针通过，覆盖宽窗停靠、窄窗浮层、图标与文字间隔、两种高对比度选中状态、直接点击图标和原有 Tab 顺序。旧版原生二进制在 Overview 的图标文字间距断言处失败。16 个生成物校验、离线锁定构建、fmt、Clippy 和 7 项 Rust 单测通过。截图位于 `target/nsh-sidebar-icons-check/`；未复验系统对比度主题、深色和其他平台。

## Settings 和应用主题

基准为 `860caa473af7faf4c581151e912b7b6f90edbbdf`。Windows x64 10.0.26200、150% DPI、NSH 0.7.2。侧栏新增固定 Settings 页脚，与组件列表独立滚动，在标题栏搜索筛选期间仍可访问。Theme 由 Gallery 会话持有，沿 NSH 的外观环境更新标题栏、侧栏和样例，包括原生输入框的占位文字。系统对比度颜色优先。

[导航探针](../scripts/windows/smoke_navigation_windows.py)在 Windows 原生窗口验证窄窗进入设置后按一次 Tab 到达主题选择器、宽窗停靠、短窗滚动后页脚位置、Light → Dark → Light、键盘展开和确认、Escape 关闭和 RichEdit 原值保留。NSH 0.7.2 的 Windows Tab 遍历仍会收集只应用 display:none 的零尺寸控件，Gallery 同时应用 visibility:hidden 将它们移出遍历。探针使用 UIA 名称检查当前主题，并对内容区、深色标题栏和停靠侧栏取像素。上一提交的原生二进制在 Settings 入口断言处失败。Gallery 高对比度预览验证主题选择器报告禁用，点击和键盘操作均不会展开。当前 NSH 的 Windows UIA 对 ComboBox 不实现 ValuePattern，且由角色报告 IsKeyboardFocusable，禁用验证以 IsEnabled 及实际交互为准。

离线锁定构建、fmt、Clippy、7 项 Rust 单测、文档和 19 项图标生成物校验通过。基础控件、表单与统一 Gallery 探针通过。证据位于仓库根的 `target/nsh-settings-check/`。本轮未切换实际 Windows 对比度设置，也未复验讲述人或其他 DPI。

## Window backdrop

以 `fcd659c` 为基准，在 Windows x64 10.0.26200、150% DPI、NSH 0.7.2、系统透明效果开启的环境运行[导航探针](../scripts/windows/smoke_navigation_windows.py)。探针用 UIA 核对选择器的焦点、展开和选中值，并在同一个 HWND 上通过 DWM 回读 Mica（2）、Mica Alt（4）、Desktop Acrylic（3）和 Solid（1）。高对比度预览启动时以实色显示并禁用选择器，DWM 保持未设置材质的默认值（0）。

浅色窗口的标题栏取样分别为 Mica `(238, 244, 249)`、Mica Alt `(203, 222, 236)`、Acrylic `(226, 226, 227)`、Solid `(255, 255, 255)`，内容区均为 `(245, 245, 245)`。深色 Mica 和 Solid 也保留独立内容区底色。切换后保留 RichEdit 原值和导航历史。截图和 UIA 快照位于仓库根的 `target/nsh-backdrop-check/`。本轮未测试旧版 Windows 或实际更改系统对比度主题。

Apple Silicon macOS 目标以 macOS 14.5 SDK 通过 Rust 交叉检查及 Clippy。AppKit 窗口的渲染及「降低透明度」运行时通知仍需在 macOS 桌面复验。

## NSH 主线切换

被测基准是合并提交 `8308aba989498229ddea203b3c25eafc9dcd5a90` 加本轮根工作区迁移。旧与新对照：仓库根默认启动器从 GPUI 工作区切换为 NSH Gallery；旧公共 GPUI API 不再由根清单提供，仍可通过[迁移档案](migration-from-gpui.md)复现。NSH 启动器、组件和已有行为一并迁移，不增加新组件。

Windows x64 10.0.26200、150% DPI、Rust 1.98.0、NSH 0.7.2。根工作区 fmt、Clippy、7 项 Rust 单测、文档和两个启动器构建通过。[导航](../scripts/windows/smoke_navigation_windows.py)的普通和高对比度预览、[表单](../scripts/windows/smoke_form_windows.py)、[基础控件](../scripts/windows/smoke_controls_windows.py)、[统一 Gallery](../scripts/windows/smoke_unified_windows.py)及[三组件独立示例](../scripts/windows/smoke_windows.py)的 Windows 原生探针通过，输出在本地 `target/nsh-cutover-check/`。本轮未再次修改真实辅助功能设置或复测 IME、讲述人，也未重新生成旧 GPUI 视觉基线；归档所指提交含原有 43 张 Windows PNG。

macOS Apple Silicon 目标通过 Clippy（包含所有目标，macOS 14.5 SDK 交叉工具链）。AppKit 桌面行为未复验；Windows 和 macOS 的 GitHub Actions 配置已更新，本地验证不代表托管 CI 已运行。固定来源的图标生成器核对 19 个资源。Windows 与 macOS 的锁定依赖经 crates.io 解析，仅使用公开注册表且不包含 GPUI。 Windows 两个启动器还从默认 crates.io 缓存独立构建成功，未使用之前的本地镜像。该独立构建首次在本机 Visual Studio Insiders 编译 `zstd-sys` 时遇到 MSVC D8050（无法将命令行放入调试记录），以 `CARGO_PROFILE_DEV_DEBUG=0` 重试通过；此临时设置未写入仓库。

[审计规则](../deny.toml)为 NSH 0.7.2 的传递依赖 chrono 和 ttf-parser 保留两个未维护公告例外（RUSTSEC-2026-0543、RUSTSEC-2026-0192）。在线拉取公告后另外发现 [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620)：NSH 的更新器通过 `ed25519-dalek` 锁定 `curve25519-dalek` 4.x，无法仅更新锁文件到修复版 5.1。锁定的 4.1.3 只有在 nightly 才会编译有问题的 AVX-512 后端；仓库和 CI 固定稳定 Rust 1.98.0，按该公告的稳定工具链规避方案记录单条例外，不关闭其他漏洞公告。维护者在更新 NSH、相关依赖或工具链时复核这三条。最终 `cargo deny --locked check` 使用在线更新后的 RustSec 数据库 `05e4504`（2026-11-29）通过公告、包限制、许可证及来源检查。

## Gallery 响应式侧栏

以 `8b74eda` 为基准。侧栏从 220 DIP 和单一 960 DIP 断点改为 WinUI NavigationView 的三档。客户区从 1008 DIP 起使用 320 DIP 停靠侧栏，手动收起为 48 DIP 图标栏。641 至不足 1008 DIP 默认显示图标栏，可展开为 320 DIP 浮层。低于 641 DIP 时关闭的侧栏完全隐藏。[WinUI 尺寸定义](https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/NavigationView/NavigationView.idl#L174-L200)

Windows x64 10.0.26200、150% DPI、Rust 1.98.0、NSH 0.7.2。[导航探针](../scripts/windows/smoke_navigation_windows.py)普通模式和 Gallery 高对比度预览通过。UIA 核对 640/641 和 1007/1008 DIP 两侧的布局、图标栏命名、键盘激活、浮层关闭后的焦点及固定 Settings。跨断点保留页面历史、按钮计数和 RichEdit 原值。现有深色、选中及悬停、主题和材质断言通过。旧版原生二进制在 320 DIP 宽度断言失败。控件、表单和统一 Gallery 探针通过。截图及 UIA 快照保存在本地 `target/nsh-pane-check/`。

两个启动器构建、fmt、Clippy、7 项 Rust 单测、文档和 `cargo deny --locked check` 通过。审计数据库为 `05e4504`（2026-11-29）。本机 MSVC 构建使用 `CARGO_PROFILE_DEV_DEBUG=0` 规避 D8050。未复验 macOS 桌面、Windows 实际高对比度主题或其他 DPI。

## Gallery Basic input 分组

以 `8634263` 为基准。Button 从 Controls 下的独立条目移动到可折叠的 Basic input 分组。分组复用 Checkbox 图标，默认收起。展开箭头按 [WinUI NavigationView 模板](https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/NavigationView/NavigationView_themeresources.xaml#L617-L624) 使用 12 × 12 DIP。Button 页面只有标题，Overview 继续展示原有 Button 示例及激活计数。

Windows x64 10.0.26200、150% DPI、Rust 1.98.0、NSH 0.7.2。[导航探针](../scripts/windows/smoke_navigation_windows.py)的普通模式和高对比度预览通过。探针核对分组的图标、UIA 展开状态、子条目缩进、图标栏的键盘路径、搜索时显示匹配子项、Button 空页和返回后的计数保留。控件、统一 Gallery 和表单探针通过。截图及 UIA 快照保存在本地 `target/nsh-basic-input-check/`。尺寸回归从收起和展开的截图测量箭头笔画，并通过点击箭头展开分组。旧 16 DIP 构建测得 9.3 DIP，超过断言上限 9 DIP。新版普通模式和高对比度预览均通过，证据在 `target/nsh-chevron-size-check/`。

两个启动器构建、fmt、Clippy、7 项 Rust 单测、文档及离线 `cargo deny --locked --offline check` 通过。审计使用缓存 `05e4504`（2026-11-29），未在线刷新。macOS 桌面和 Windows 实际高对比度主题未运行。

## NavigationView API 与独立 Gallery

以本地 `5431413` 加本轮未提交改动为基准。侧栏、标题栏、主题和材质由组件库公开，Gallery 在独立 Cargo 包里提供导航树、选中项、历史、页面焦点和设置值。Gallery 默认启动命令改为 `cargo run -p fluent-nsh-gallery --locked`，两个 Windows 可执行文件保留原名。Dialog 打开按钮和 TextInput 遮罩切换按钮改用公开 Fluent Button。

Windows x64 10.0.26200、150% DPI、Rust 1.98.0、NSH 0.7.2。工作区格式检查、Clippy、8 项 Rust 单测、文档及两个启动器构建通过。离线 `cargo deny --locked --offline check` 通过，使用 RustSec 缓存 `05e4504`（2026-11-29）。锁文件只新增 Gallery 包记录。本机构建使用 `CARGO_PROFILE_DEV_DEBUG=0`。Apple Silicon 目标通过 macOS 14.5 SDK 交叉 Clippy（全部目标），未执行 AppKit 桌面交互。

[导航探针](../scripts/windows/smoke_navigation_windows.py)的普通模式和高对比度预览通过，覆盖宽度断点、Basic input 展开、只含标题的 Button 页面、键盘、鼠标、焦点、历史、深色模式及同一 HWND 的四种材质。首次复验在鼠标停于 TextInput 行时读到了高对比度悬停色。探针现移开真实指针并等待各行恢复静止颜色，再核对图标。这两组最终证据位于本地 `target/navigation-api-check/final-normal-verified/` 和 `target/navigation-api-check/final-contrast-verified/`。控件、表单、统一 Gallery 与独立样例（普通、减少动效和高对比度预览）通过，证据同在 `target/navigation-api-check/`。临时独立调用方用公开 API 启动纯色窗口，再在同一 HWND 验证 Solid → Mica → Solid 的 DWM 值和像素。Windows 实际辅助功能设置和讲述人本轮未复验。

## 回归证据和限制

对照早期实现时，重建已聚焦的 RichEdit 在绘制期间触发 `RefCell already borrowed`。保留编辑器但省略显式恢复选区时，切换遮罩后光标落到末尾。Dialog 省略触发器焦点恢复时，在退出后的 UIA 断言失败。

原型的 NSH 模态窗口在退出动画结束时卸载，期间仍隔离背景输入。Carousel 的 UIA `Group` 在 Windows 报告 `IsKeyboardFocusable=false`，其实际键盘焦点及方向键路径已通过原生探针验证。运行中切换动画偏好、使用其他系统对比度主题及其他屏幕阅读器尚待复验。深色、其他 DPI、粘贴、只读及禁用交互也没有进行原生验证。

## Button 专页

以 `d1f9791` 加本轮未提交改动为基准。Basic input → Button 由只含标题改为 WinUI Gallery 的四组示例：文字按钮（配 Disable button 复选框与点击结果）、图形按钮（50 DIP 图画、独立可访问名称）、内置样式（Primary 与 Subtle 并排）、长文本换行（整宽一组、240 DIP 上限一组）。每组有 Source code 折叠区。触发器使用固定名称和 UI Automation 的展开状态。折叠时从可访问树及 Tab 顺序移除 Copy 和源码。

库层新增 `fluent_button_with(accessibility_label, appearance, disabled, press, content)`：任意子元素、显式可访问名称、与其他入口共享外观与 NSH 按钮行为（指针、键盘、焦点、禁用）。`fluent_button` 的签名、96 × 32 DIP 默认尺寸与调用方行为不变。外壳把前景色交给内容继承（`text_color` 与 SVG 的 `currentColor`），图形按钮因此随默认、强调、弱化外观换色。

页面骨架与 WinUI Gallery 对齐：28 DIP 的页标题留在 `36 / 16` DIP 的水平内边距上（不动标题），滚动区内容改用同一内边距并填满面板（去掉原来 1040 DIP 的上限与居中），所以标题、说明与卡片左缘同一条线，右侧不再留一列空白。卡片的最小宽度从 320 降到 300 DIP：1040 DIP 宽的窗口里面板只剩 720 DIP，内容扣掉两侧 36 DIP 后是 648 DIP，`2 × 320 + 16` 放不下两列，Overview 会塌成单列、`Reminders` 掉到视口外；`2 × 300 + 16 = 616` 仍能并排。这一条是被既有探针抓到的回归（`smoke_controls_windows.py` 报 `'Reminders' did not report {'toggle': 'Off'}`），改小后该探针恢复通过。导航探针的 `check_button_header` 也从写死的左边距改为断言标题左缘等于正文首段左缘（容差 1 物理像素），三种面板宽度都通过。

Windows x64 10.0.26200、150% DPI、Rust 1.98.0、NSH 0.7.2。[Button 探针](../scripts/windows/smoke_button_windows.py)普通模式通过：文字按钮激活后显示计数，勾选禁用后 UIA 报 `enabled = False` 且点击不再改写结果，取消后计数继续；图形按钮只有一个 UIA 节点（名称 `Graphic button example`，角色 Button），点击与空格都能激活；折叠触发器通过 UIA 报告 `Collapsed` 和 `Expanded`，鼠标、空格及 UIA 展开/收起操作均通过。展开时从触发器按 Tab 可到达 Copy，收起后则到达图形按钮。Copy 写入带导入和入口函数的完整 Rust 用法，文字示例以复制时的禁用值初始化；样式组的输出随激活更新；离开再返回后计数保留、标题重新获得焦点；560 DIP 宽窗仍可激活。深色主题下页面底色、卡片、代码块与按钮均可读。高对比度预览模式另跑一次，黑底白字、白描边与黄色焦点标记正常。

同一探针在 d1f9791 的独立 worktree 构建（Button 页只有标题）上运行，停在 'No clicks yet' did not appear，说明断言确实依赖本轮的新内容。

剪贴板通过 `CF_UNICODETEXT` 读取。真实系统高对比度主题、讲述人、其他 DPI 和 macOS 桌面未复验。

## 按钮边框

对照 WinUI 3 Gallery 的按钮截图核对官方源码：`Button_themeresources.xaml` 的 `ButtonBorderBrush` 指向 `ControlElevationBorderBrush`，`AccentButtonBorderBrush` 指向 `AccentControlElevationBorderBrush`，两者都定义在 `Common_themeresources_any.xaml`：

- 形状：`LinearGradientBrush`，`MappingMode="Absolute"`、`StartPoint="0,0"`、`EndPoint="0,3"`，因此只有控件顶部（或翻转后的底部）三个像素处于渐变里；`0.33` 处是 `ControlStrokeColorSecondary`，`1.0` 处是 `ControlStrokeColorDefault`。
- 翻转：**浅色字典**的 `ControlElevationBorderBrush`（第 382 行）带 `RelativeTransform` 的 `ScaleTransform ScaleY="-1" CenterY="0.5"`，深色字典的同一笔刷（第 186 行）**不带**。`AccentControlElevationBorderBrush` 两套字典都带翻转（第 198、397 行）。高对比度字典把两者都换成 `SystemColorWindowTextColor` 的纯色（第 506、508 行）。
- 于是：浅色默认按钮的强边在**底**（16.1% 黑），顶边与两侧是 6%；深色默认按钮的强边在**顶**（9.4% 白），底边与两侧是 7.1%；强调按钮两种主题的强边都在**底**（浅色 40% 黑、深色 13.7% 黑），其余三边 7.8% 白。
- 浅色 token：`#29000000`（16.1%）、`#0F000000`（5.9%）；强调 `#66000000`（40%）、`#14FFFFFF`（7.8%）。深色：`#18FFFFFF`（9.4%）、`#12FFFFFF`（7.1%）；强调 `#23000000`（13.7%）、`#14FFFFFF`（7.8%）。按下与禁用时普通按钮退成纯色柔端，强调按钮的边框为透明。

第一版实现把强边固定在顶部，相当于把深色字典的行为套到了浅色上——这是看图时被指出"加反了"的地方。现在按字典分开：[`Palette`](../src/theme.rs) 的内部颜色常量提供普通和强调描边的强弱两端，`src/controls.rs` 先用浅色字典的顺序铺顶底，再用 `dark(|style| ...)` 变体把两者对调；NSH 的边框只能逐边单色，所以强端独占一条边，三像素的过渡没有画。

[Button 探针](../scripts/windows/smoke_button_windows.py)在 150% DPI 下读客户区像素核对合成结果：浅色 Standard button 顶边 `(240, 240, 240)` = 5.9% 黑叠在 `#FFFFFF` 上、底边 `(214, 214, 214)` = 16.1%；Primary 顶边 `(34, 120, 194)` = 7.8% 白、底边 `(9, 65, 113)` = 40% 黑。深色 Standard 顶边 `(61, 61, 61)` = 9.4% 白叠在 `(41, 41, 41)` 上、底边 `(56, 56, 56)` = 7.1%；Primary 底边 `(15, 81, 141)` = 13.7% 黑叠在 `(17, 94, 163)` 上。高对比度预览下边缘为白色墨色、与黑色填充相差 200 以上。这些断言都写进了探针：普通模式、`--contrast-preview`、`smoke_controls_windows.py` 全部通过。

边界：我们只复刻"一条强边 + 三条柔边"，没有那三个像素的竖直渐变，所以 100% DPI 下强边是一行而不是三行由深到浅；Fluent 2 Web 的按钮本来就是四边同色（`colorNeutralStroke1`），改完后不再与 Web 一致，这是向 WinUI 靠拢的有意取舍。真实系统高对比度主题、其他 DPI 与 100% 缩放未复验。

## 按钮字重

WinUI 的 `Button_themeresources.xaml` 给 Button 样式设的是 `FontWeight="Normal"`、`FontSize="{ThemeResource ControlContentThemeFontSize}"`（14 DIP）与 `FontFamily="{ThemeResource ContentControlThemeFontFamily}"`，三套内置外观都不改字重。我们的文字入口原来用 `FontWeight::SEMIBOLD`（600），所以标签偏粗、按钮也随之略宽；图形与其他内容入口本来不吃这个字重，两个入口因此也不一致。

改为 `FontWeight::NORMAL`（400），字号仍是 14 DIP。150% DPI 下量 Standard button：半粗时按钮宽 214 物理像素（143 DIP）、内部 1071 个暗像素；改成常规后宽 205（137 DIP）、738 个暗像素。探针新增 `label_ink()`，裁掉边框后统计暗像素并断言 `600 < ink < 900`，这样再有人把字重调粗就会红。

## 内容区材质

对照 WinUI 3 的 `controls/dev/NavigationView/NavigationView_themeresources.xaml`：内容区不是一种独立材质，而是在窗口材质上叠一层半透明的层。

- 键：`NavigationViewContentBackground` = `LayerFillColorDefaultBrush`（浅色、深色字典第 8、74 行）；左栏是 `NavigationViewDefaultPaneBackground` = `AcrylicInAppFillColorDefaultBrush`（in-app 亚克力），展开时换成 `SolidBackgroundFillColorTransparent`（透明）；高对比度字典把内容区换成 `SystemColorWindowColor` 实色。
- 值：`LayerFillColorDefault` 浅色 `#80FFFFFF`（50% 白）、深色 `#4C3A3A3A`（30% 的 `#3A3A3A`）；描边 `CardStrokeColorDefault` 浅色 `#0F000000`（6%）、深色 `#19000000`（10%）。
- 几何：`NavigationViewContentGridBorderThickness` = `1,1,0,0`、`NavigationViewContentGridCornerRadius` = `8,0,0,0`，高对比度字典的描边是 `SystemControlTransparentBrush`。

Gallery 通过 [`navigation_view_with_content_background`](../src/navigation_view.rs) 传入 [`Palette::content_layer()`](../src/theme.rs)。默认 `navigation_view` 继续使用不透明的 `Palette::canvas`。高对比度采用同一实色且分割线透明。

像素核对（1560 × 1035 客户区、150% DPI）：内容区 `(247, 250, 252)`，正好是 50% 白叠在 Mica 的 `(238, 244, 249)` 上（`0.5 × 238 + 127.5 = 246.5`、`0.5 × 249 + 127.5 = 252`）；内容区顶边第 72 行 `(232, 235, 237)` 是内容色的 0.94 倍（6% 黑），半覆盖的第 73 行 `(240, 243, 245)`；左边在 `x = 480` 物理像素（320 DIP × 1.5）出现同样的描边。截图 `target/layer-check.png`，左上加倍后的圆角 `target/layer-corner.png`。

探针随之调整（`scripts/windows/smoke_navigation_windows.py`）：`check_docked_content_edge` 不再写死 `(224, 224, 224)`，改为在内容区内部取样、按 `0.94 × 内容` 逐通道推导描边，并断言浅色 Mica 下内容层相对 backdrop 至少差 2。高对比度预览则核对背景、内容和分割线位置均为黑色；`canvas_is` 同时接受不透明画布与"层叠在 backdrop 上"的结果；`check_sidebar_fill` 的基准点从行右侧外改到行的左侧外边，深色容差放宽到 6——深色 Mica 偏蓝，同一行的底色与旁边的面板会差到 5 个色阶。导航探针、Button 探针、controls 探针与 unified 探针均通过。

边界：左栏仍是透明而非 in-app 亚克力（模糊窗口内容没有实现）；层只有在窗口材质不是 Solid 时才看得出来；深色 Mica 的蓝色偏移让像素断言只能给 6 个色阶的容差；100% DPI、真实系统高对比度与 macOS 未复验。

### 内容底色填充到描边内沿

基于 `8e0b189` 和工作树中的 Button 审核修复，在 Windows x64 10.0.26200、150% DPI、Rust 1.98.0 和 NSH 0.7.2 下验证。停靠和紧凑图标栏布局采用 [WinUI Grid 的 InnerBorderEdge](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.grid.backgroundsizing) 绘制方式。内容底色从 1 DIP 上边和左边的内沿开始，外圆角为 8 DIP，内圆角为 7 DIP。共用 [NavigationView](../src/navigation_view.rs) 绘制路径适用于默认实色和调用方传入的内容底色。

- 深色 Solid 左边取样从窗口底色 `(41, 41, 41)` 到描边 `(37, 37, 37)`，再到内容 `(46, 46, 46)`。修复前第一个描边像素和窗口底色相同。[圆角前后对照](../target/navigation-inner-edge/dark-solid-comparison.png)。
- [导航探针](../scripts/windows/smoke_navigation_windows.py)普通和高对比度预览通过，覆盖停靠、紧凑图标栏和浮层的导航行为。浅色、深色 Mica 和深色 Solid 取样按相邻窗口像素计算预期描边色。旧版在浅色顶边断言失败，实测 `(232, 235, 237)`，期望 `(225, 230, 234)`。高对比度预览检查内容区和透明描边对应的黑色。浮层图标取样前将真实鼠标移到标题栏，以读取静止态。额外核对了深色紧凑图标栏的圆角和边线。Button 普通及高对比度预览、Unified Gallery 原生探针通过。
- 工作区构建、格式检查、11 项 Rust 测试、Clippy、文档及离线依赖审计通过。RustSec 缓存为 `05e4504`（2026-11-29），本轮未联网核对更新或撤回。真实系统高对比度、其他 DPI 和 macOS 桌面本轮未复验。

### 浮动侧栏 Acrylic

以 `8e0b189` 加工作树改动为基准。Windows x64 10.0.26200、150% DPI、NSH 0.7.2。浮层跟随 [WinUI NavigationView 的 Acrylic 资源](https://github.com/microsoft/microsoft-ui-xaml/blob/144a053ce9cff0862b425a468cf5621a22bc598c/controls/dev/NavigationView/NavigationView_themeresources.xaml#L5)，模糊窗口内页面，再叠加主题着色和 2% 的本地细颗粒。模糊和阴影由 NSH 绘制，混合算法有别于 WinUI Composition。

上一版深色浮层在一块空白区全部为 `(44, 44, 44)`。修复后同一区域约六成相邻像素有 1–4 级亮度差。深色浮层上方空白区和页面标题后方分别平均约 46.3 和 47.2，浅色分别约 250.3 和 245.2。放大对照保留原亮度。[深色前后与 WinUI 对照](../target/navigation-acrylic-grain/dark-grain-comparison.png)

[导航探针](../scripts/windows/smoke_navigation_windows.py)核对纹理、标题的模糊差异、圆角描边、外露页面及阴影。上一版二进制在新增颗粒断言失败。实测关闭 Windows 透明效果时，浅色 `#F9F9F9` 和深色 `#2C2C2C` 均无颗粒，之后恢复系统设置。高对比度预览为纯黑且无阴影。[浅色](../target/navigation-acrylic-grain/normal/overlay.png) · [深色](../target/navigation-acrylic-grain/normal/overlay-dark.png) · [对比度预览](../target/navigation-acrylic-grain/contrast/overlay.png) · [深色实色回退](../target/navigation-acrylic-grain/fallback/dark-fallback.png)

深色浮层分别衰减亮度对比和色度。Windows 原生探针比较同一轮播页面的紫色预览和蓝色卡片。旧版紫色区域平均为 (65.9, 64.9, 66.8)，新版为 (73.4, 59.7, 84.8)。新版蓝色区域平均为 (33.4, 55.5, 72.2)。浅色场景也保留两张浅色卡片的色相。旧版在新增色度断言失败。新版通过标题边缘、圆角、阴影、高对比度预览和关闭透明效果检查。[原生对照](../target/navigation-acrylic-color/carousel-color-comparison.png)

工作区构建、格式检查、Clippy、11 项 Rust 测试、文档生成、离线依赖审计、Apple Silicon 交叉 Clippy 和 Unified Gallery 原生探针均通过。真实 macOS 桌面和真实 Windows 高对比度主题本轮未复验。

## Button 审核修复复验

以 `8e0b189` 加本轮未提交改动为基准。Windows x64 10.0.26200，150% DPI，Rust 1.98.0，NSH 0.7.2。

- 从 Windows Gallery 实际点击 Copy，读取剪贴板导出的文字启用、文字禁用、图形、样式和换行五份 Rust。用 `rustc --edition=2024 --crate-type=lib --emit=metadata` 对公开依赖逐份编译通过。审核基准的图形示例报 `E0308`，换行示例的省略号无法解析。用同一外部编译方式确认旧版 `Palette` 和 `NavigationViewOptions` 的完整结构体字面量仍可用。
- [Button 探针](../scripts/windows/smoke_button_windows.py)普通和对比度预览通过。普通模式核对固定名称、UIA 展开/收起操作、Tab 顺序、从 Copy 收起后焦点回到触发器及剪贴板内容。旧版二进制在披露状态断言失败。实现采用与导航组相同的 NSH View 展开语义。
- [导航探针](../scripts/windows/smoke_navigation_windows.py)普通和对比度预览通过。停靠区普通模式仍核对圆角和分割线，高对比度预览核对内容区及分割线位置的系统预览色。Settings 选中底色在真实鼠标离开行后取样，以区分选中与选中加悬停。基础控件、Unified Gallery 和表单探针通过。
- 工作区格式检查、Clippy、11 项 Rust 测试、文档生成、构建和离线依赖审计通过。RustSec 缓存版本 `05e4504`（2026-11-29），本轮未联网核对更新或撤回。macOS Apple Silicon 目标的跨平台 Clippy 通过（macOS 14.5 SDK）。真实高对比度主题、讲述人和 macOS 桌面未复验。探针输出在 `target/button-review-fix/`。

## WinUI 样式规范对齐

以 `d715790` 加本轮未提交改动为基准。Windows x64 10.0.26200，150% DPI，Rust 1.98.0，NSH 0.7.2。按 [WinUI 样式规范](../docs/winui-style-guide.md) 修正颜色、控件度量、对话框与 Gallery 排版。

- 调色板改成"最底层实色加分层"：`canvas` 取 `SolidBackgroundFillColorBase`（`#F3F3F3` / `#202020`），`ink`、`muted`、`section_border` 在给定背景上按 WinUI 的 alpha 合成，混合在线性空间完成。实测 50% 白叠在 Mica `(238, 244, 249)` 上得到 `(244, 247, 250)`，与线性混合相符，sRGB 直接插值会得到 246。卡片描边 `CardStrokeColorDefault` 浅色 6%、深色 10%。
- 按钮改为 WinUI 的 `11, 5, 11, 6` 内边距、32 DIP 高、宽度随内容（原先固定 96 DIP 最小宽），字重 400。实测 `Standard button` 134.67 × 32、`Primary style button` 160 × 32、`Subtle style button` 152 × 32 DIP。抬升描边浅色下沿 16%、深色上沿 9.4%、强调按钮两种主题都在下沿，像素实测 `(240, 240, 240)` 与 `(214, 214, 214)`，与 WinUI 的 6% / 16% 一致。
- 复选框 20 DIP 方框、4 DIP 圆角、120 DIP 最小宽；单选 20 DIP 圆点、10 DIP 内点、120 DIP 最小宽；开关轨道 40 × 20 DIP、滑块 12 DIP、行程 20 DIP。对话框按 `ContentDialogMinWidth` / `MaxWidth` 改为 320–548 DIP，底色取窗口底色、描边浅色 16%、深色卡片描边、高对比度用文字色；实测宽度 544 DIP、底色 `(243, 243, 243)`、描边 `(204, 204, 204)`。
- 侧栏补齐四态：静止透明、悬停 `SubtleFillColorSecondary`、按下 `SubtleFillColorTertiary`、选中 `Secondary` 加 3 DIP 指示条。标题栏按钮同样有按下态，高对比度沿用系统高亮色。
- Gallery 排版对齐规范：页面标题 28 DIP、示例标题与卡片标题 14 DIP 半粗、状态行与代码块 12 DIP、Icons 页标题 28 DIP。
- [Button 探针](../scripts/windows/smoke_button_windows.py)普通与高对比度预览通过；[导航探针](../scripts/windows/smoke_navigation_windows.py)连续两次通过，新增真实鼠标按住的按下态取样；[基础控件](../scripts/windows/smoke_controls_windows.py)与 [Unified Gallery](../scripts/windows/smoke_unified_windows.py) 探针通过。
- 探针口径同步改为从相邻像素推导期望值：内容描边由 `0.94 × 内容色` 推出，浮层描边由局部填充色按 6% / 9.8% 推出，不再写死旧调色板的数值。
- 边界：强调色仍是固定蓝色而非系统强调色（NSH 无读取 API）；卡片表面保持不透明，规范表未列 `CardBackgroundFillColorDefault`；未实现文字缩放；浮动侧栏的模糊由 NSH 绘制，混合算法与 WinUI Composition 不同。100% DPI 与其他缩放、真实系统高对比度、讲述人与 macOS 桌面本轮未复验。

## Button 案例程序（showcase）

以当前未提交改动为基准，Windows x64 10.0.26200，150% DPI，NSH 0.7.2。新增 `showcase` 包，只渲染一个组件、不带 Gallery 外壳，用来逐项对照 WinUI Gallery 的 `ButtonPage.xaml`。

- 内容取自官方 `ButtonPage.xaml`（`6da9e3ab`）：`ButtonSimple`（文字按钮加 `Disable button` 与点击输出）、`ButtonWithImage`（50 × 50）、`ButtonBuiltInStyles`（WinUI 的三套内置样式 Default、Accent、Subtle）、`ButtonWrapping`（两条整宽长文本加两条 `MaxWidth=240` 换行按钮）。被官方注释掉的 `ButtonRevealStyle` 不实现。
- `specimen_theme` 支持 `--light`、`--dark`、`--high-contrast-preview`、`--reduced-motion`，探针据此产出三张渲染。
- [案例探针](../scripts/windows/smoke_button_specimen.py)通过：六个按钮与两条输出节点齐全；点文字按钮得到 `You clicked: Standard button`，第二次点击得到 `· 2 clicks`；勾选 `Disable button` 后按钮 `IsEnabled=False` 且点击不改变输出；取消勾选后再点得到 `· 3 clicks`；图形按钮点击与空格激活都生效；两个 240 DIP 上限的按钮宽度不超过 240 × 缩放且高度增长到三行，两条整宽按钮宽度不小于面板宽减 74 × 缩放；浅色、深色、高对比度三张截图的背景分别落在 `(243, 243, 243)`、`(32, 32, 32)`、`(0, 0, 0)`。
- 截图前把指针移出窗口并重发 `WM_MOUSEMOVE`，否则 `PrintWindow` 可能抓到悬停淡出的中间帧，第一条整宽按钮会显示成 `(245, 245, 245)`。
- 边界：案例程序只覆盖 Button；三套外观都是 WinUI 的内置样式，官方 Button 页同样只有这三项；真实系统高对比度、讲述人与 macOS 未在此程序上复验。

## 按钮下沿：与官方逐像素对照

用户反馈"白色为底的按钮下面那条灰色的线没有官方的深"。本轮直接打开本机安装的 WinUI 3 Gallery（`Microsoft.WinUI3ControlsGallery` 3.0.4，150% DPI）在 Button 页取像素，再与我们对齐。

- 官方实测（`Standard XAML` 按钮，UIA 屏幕坐标 `[681, 631, 248, 48]`，客户区原点 `(125, 186)`）：按钮填充 `(251, 251, 251)`，上沿与左右各两行 `(229, 229, 229)`，**下沿两行 `(204, 204, 204)`**，周围卡片 `(243, 243, 243)`。
- 差值来源：WinUI 的样式设 `BackgroundSizing="InnerBorderEdge"`，填充止于描边内沿，描边与**页面**做 alpha 合成——`ControlStrokeColorSecondary` 16.1% 黑叠在 243 上正好是 204。NSH 把描边画在填充**之上**，同样的 16.1% 白底合成得到 214，因此我们的线比官方浅 10 个色阶，正是用户看到的现象。
- 改法：`Palette::CONTROL_EDGE` / `CONTROL_EDGE_STRONG` 不再存原始 alpha，改存"WinUI 的描边色在页面底色上合成后的像素"，深色 `#303030`（48）与 `#353535`（53）。强调按钮的描边本来就叠在自己的强调色填充上，保持 alpha 不变。
- 浅色的两档按**墨量**而非像素值配平：1 DIP 在 150% 下是 1.5 设备像素，我们只能画一整行加一行半覆盖（例如 222 与 238），官方是两整行 229 / 204。按 `Σ(255−值)` 计墨量，官方上沿 52、下沿 102；取上沿 `#DEDEDE`（222/238，墨量 50，96%）与下沿 `#B6B6B6`（182/218，墨量 112，110%）最接近，深色下沿 48。
- 探针改为断言绝对像素：[Button 探针](../scripts/windows/smoke_button_windows.py) `check_border` 浅色断言 222 / 182、深色 53 / 48，强调按钮断言 `(34, 120, 194)` / `(9, 65, 113)` 与深色 `(36, 107, 170)` / `(15, 81, 141)`；普通与高对比度预览通过。浅色页面变短后，`check_border` 会先把目标滚到整块进入客户区再截图，否则采到的是滚动前的坐标。
- 新增单测 `the_elevation_edges_render_the_winui_pixels`（`src/theme.rs`）。
- 需要说明的是：本轮之后填充改为 WinUI 的 `ControlFillColorDefault`（`#B3FFFFFF` 叠在页面上即为 251），所以"我们是不透明 `#FFFFFF`"这条差异已经消失；剩下的差别只在描边内沿的合成顺序（见上一段）。

## 按钮配色与悬停：改按 WinUI 的令牌

用户看过官方 Gallery 的悬停效果后提出三条：用 WinUI 的命名（不要 Fluent Web 的 `primary/secondary/outline/subtle/transparent`）、按 WinUI 的 Button 颜色做（强调色不做系统读取，就用 WinUI 的蓝）、悬停也照 WinUI。

- 命名：`ButtonAppearance` 收成正交的三值 `Default`、`Accent`、`Subtle`，分别对应 `DefaultButtonStyle`、`AccentButtonStyle`、`SubtleButtonStyle`。原来的 `Primary/Secondary/Outline/Transparent` 全部移除，调用方同步改名。
- 填充：不再存不透明色号，改为存 WinUI 的不透明度图层——`ControlFillColorDefault #B3FFFFFF`、`…Secondary #80F9F9F9`、`…Tertiary #4DF9F9F9`、`…Disabled #4DF9F9F9`（深色 `#0FFFFFFF`／`#15FFFFFF`／`#08FFFFFF`／`#0BFFFFFF`），悬停与按压时与按钮背后的页面合成。强调色取 `SystemAccentColorDark1` 的默认值 `#0067C0`（深色取 `Light2` `#4CC2FF`），悬停／按压只把同一颜色降到 90%／80% 不透明度，文字用 `TextOnAccentFillColorPrimary`（浅色白、深色黑）。
- 实测（150% DPI，`showcase` 的 Button 案例程序，指针真实进入按钮）：浅色默认样式静止 `(251,251,251)` → 悬停 `(246,246,246)`；强调样式静止 `(0,103,192)` → 悬停 `(24,117,197)`；弱化样式静止页面 `(243,243,243)` → 悬停 `(234,234,234)`。深色分别为 `(45,45,45)` → `(50,50,50)`、`(76,194,255)` → `(72,178,233)`、`(32,32,32)` → `(45,45,45)`。与官方 Gallery 上量到的 251/246 和 `(0,103,192)`/`(25,117,197)` 一致（强调悬停差 1 个色阶，来自 90% 合成时的取整）。
- 探针：[`smoke_button_specimen.py`](../scripts/windows/smoke_button_specimen.py) 的 `check_styles` 现在同时断言静止与悬停六个数，`hover_fill` 会先把窗口抬到最前、再用 `SetCursorPos` 把指针放进按钮中心，量完移开。
- 排查记录：悬停一开始量不到，六种做法（`PostMessage`/`SendMessage` 的 `WM_MOUSEMOVE`、`SetCursorPos`、`SetForegroundWindow`、`mouse_event` 绝对移动、先移出再移入、每步等 1.5 秒）都只读到静止值。根因是坐标算错：UIA 的 `bounds` 已经是屏幕坐标，脚本又加了一次客户区原点，指针实际落在按钮外。改成直接使用 `bounds` 后一次通过。这条也写进了 `hover_fill` 的注释。
- 未验证：真实系统强调色（`HKCU\…\DWM\ColorizationColor` 变化后按钮不会跟着变，因为读不到系统色）、系统高对比度下的强调按钮、按下态与禁用态的像素（本轮只覆盖静止与悬停）、macOS 与 Linux。

## 界面字体

用户问"我们现在用的字体是什么"。此前我们没有设过字体族，只有源码面板显式用了 `Cascadia Mono`，其余全部继承平台默认。

- WinUI 3 的模板只写 `FontFamily="{ThemeResource ContentControlThemeFontFamily}"`，该资源是 `XamlAutoFontFamily`：Windows 11 上解析为 **Segoe UI Variable Text**，Windows 10 上回退 **Segoe UI**；两者度量相同（14 DIP 的 `Standard button` 在 150% 下都是 149 设备像素）。
- 不设族名时直接落到系统 UI 字体：本机（中文）是 **Microsoft YaHei UI**，同一串标签墨迹 163 × 17，比 Segoe UI 宽约 9%。
- 改法：新增 [`UI_FONT`](../src/theme.rs)，在 [`fluent_window`](../src/window.rs) 的内容根上按它设置族名，所有子元素继承；调用方仍可在自己的元素上覆盖。实验确认继承生效：把容器设成 `Segoe UI Variable Text` 或 `Segoe UI`，标签墨迹都是 149 × 16。
- 平台取值：`UI_FONT` 是 `Option<&str>`。Windows 是 `Some("Segoe UI")`；**macOS 与 Linux 是 `None`**，即不设族名、由 NSH 跟随平台 UI 字体（macOS 的 SF Pro、Linux 发行版自己的 UI 字体）。原因有两层：Segoe UI 只在 Windows 上安装（macOS/Linux 没有），且它是微软专有字体、不能随应用分发。若在 macOS 上强行写 `Segoe UI`，`nsh-platform-macos/src/text.rs` 的 `listed_fonts` 找不到族名，会打一条 `font family ... is not available; using the system font` 并回落到系统字体——功能不变，但每个窗口多一条无意义告警，所以改成不设。单测 `the_ui_font_follows_the_platform` 锁住这条平台差异。
- 探针加了字体证据：[案例程序探针](../scripts/windows/smoke_button_specimen.py) 的 `label_ink()` 断言 `Standard button` 的墨迹宽度等于 `round(149 × scale / 1.5) ± 5`；[Button 探针](../scripts/windows/smoke_button_windows.py) 的暗像素数从 738（YaHei）降到 538，界改为 470–620，并记录加粗（766）会越界。
- 差异与边界：只给一个族名，没有 Win11 Variable 字体的 optical size 轴；中文缺字仍由 DirectWrite 回退（与 WinUI 相同）；系统级"文字大小"缩放未验证；macOS/Linux 的字形与度量由各自系统字体决定，本仓库只有 Windows 的原生验证，macOS 仅 Apple Silicon 交叉 Clippy，因此"macOS 跟随 SF Pro"是读 NSH 源码得出的结论，未经真实窗口测量。
- 探针校准：换字体后页面变短，`smoke_navigation_windows.py` 的浅色 Acrylic 幽灵对比从约 3.2 降到 1.3（更亮的 `surface` 与分层墨色），阈值从 3 调到 1，并注明不透明窗格会量到 0.0。

## 按钮填充过渡：WinUI 的 83 ms

用户要求把按钮的动画也按 WinUI 做。官方 `Button_themeresources.xaml` 里，模板的 `ContentPresenter` 带 `<BrushTransition Duration="0:0:0.083" />`；四个视觉状态用 `DiscreteObjectKeyFrame KeyTime="0"` 同时赋 Background、BorderBrush、Foreground，本身没有时长。也就是说：**只有填充在过渡，其余是瞬切**。

- 改动：`src/controls.rs` 新增 `FILL_TRANSITION_MS: f32 = 83.0`，在 `button_shell` 的 `.bg(resting)` 之后接入 `.transition_colors().duration(FILL_TRANSITION_MS)`。全仓只有这一处构造 `nsh_base::button()`，`fluent_button` 与 `fluent_button_with` 都会经过它。
- 行为：三套外观的填充改为 83 ms 淡到新值，终值不变（`check_styles` 的六个静止/悬停断言仍全部通过）。
- 现场采样（150% DPI，浅色，`PrintWindow` 逐帧取按钮左侧内 5 px）：默认 `251 → 250@58ms → 248@70ms → 246@88ms`；强调 `(0,103,192) → (8,108,194)@58ms → (16,112,195)@71ms → (23,116,197)@85ms → (24,117,197)@102ms`。
- 回归证据：探针新增 `check_transition()`，要求末帧等于悬停终值、且样本中出现严格处于两个端点之间的中间值，并打印全部样本。定向破坏（删掉 `.transition_colors()` 与 `.duration(...)` 两行、重建、只跑该检查）报
  `'Default style button' jumped from (251, 251, 251) to (246, 246, 246) with no frame between: [(0, (251, 251, 251)), (20, (246, 246, 246)), …]`，三组采样全部首帧即终值；还原后重新通过。
- 时长复核（临时实验，未入库）：把常量临时改成 `830.0` 重建，同样的采样间隔下 `251 → 250@240ms → 249@300ms → 248@360–421ms → 246@481ms`，而 83 ms 版本在 120 ms 已到位。说明淡变长度确实由该常量决定，而不是碰巧命中了别的默认值。
- 精度边界：`PrintWindow` 每帧约 15 ms，且 251→246 只有 5 个灰阶，淡变尾部在量化后与终值不可分。因此本记录只能证明"过渡存在、长度随常量变化"，不能反推 easing 曲线或 83 ms 的精确落点。
- 已知偏差：NSH 的颜色过渡是一个整体（`TransitionProps::COLORS` 覆盖背景、边框、描边、阴影、文字），而 WinUI 只过渡背景。后果是边框与焦点环也会淡 83 ms。要拆开需要在按钮上再叠一层只做填充的元素，约 20 行且会改变命中与绘制顺序，本次不做，写进[样式规范](winui-style-guide.md#动效)的偏差说明。
- 验证矩阵（按用户要求不运行 gallery 测试）：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --exclude fluent-nsh-gallery --locked`（12 passed）、`cargo doc --workspace --no-deps --locked`、`cargo check -p fluent-nsh-gallery --locked` 全部通过；[案例程序探针](../scripts/windows/smoke_button_specimen.py) 的 light、dark、contrast 三组渲染全部通过。
- 未验证：深色与高对比度下的过渡采样（只采了浅色）、系统"关闭动画效果"时的实际表现（NSH 的 `reduce_motion` 分支决定瞬切，但探针没有切系统开关去断言）、边框与焦点环一起淡的观感是否可以接受、macOS 与 Linux。

### 按下时标签的变化

用户提出"按钮一直按住的时候字体透明度好像也变化了"，于是回头核对了官方模板。

- 官方：`ButtonForegroundPressed` 是 `TextFillColorSecondaryBrush`（浅色 `#9E000000`、深色 `#C5FFFFFF`），强调按钮是 `TextOnAccentFillColorSecondaryBrush`（浅色 `#B3FFFFFF`、深色 `#80000000`）；这些是 Pressed 状态里的 `DiscreteObjectKeyFrame KeyTime="0"`，**不参与** `BrushTransition`。也就是说：按住时文字一下子变淡、松手一下子回来，只有填充在过渡。
- 改前的实测（临时脚本逐帧取标签笔画的中心像素）：`fluent_button` 的标签在按住 280 ms 内一直是 `(26, 26, 26)`，完全不变——它的标签自己设了静止的 `ink`，把外壳 `.active` 里的按下色挡住了；而 `fluent_button_with` 的内容因为继承外壳颜色会变淡。同样是按钮，两条路径行为不一致，且前者与 WinUI 不符。
- 改法：`fluent_button` 的标签去掉自己的 `.text_color(...)`，改为继承外壳（外壳本来就有静止、禁用和 `.active` 的按下色），并删掉随之无用的 `ink` 绑定。
- 改后实测：默认 `(26, 26, 26)` → `(93, 93, 93)`（`#9E000000` 叠在 245 的按下填充上），强调 `(255, 255, 255)` → `(193, 218, 239)`（70% 白叠在按下填充上）；按住后的第一帧（38 ms）就已是终值，中间没有渐变帧——与"离散赋值"一致。
- 回归：[案例程序探针](../scripts/windows/smoke_button_specimen.py) 新增 `check_press_label()`，真实按下鼠标、连采 6 帧，要求每一帧都落在"静止"或"按下"两端（20% / 80% 分界），并打印两端值。定向破坏（把标签颜色钉回 `palette.ink`）报 `'Default style button' keeps its label at (26, 26, 26) while held: [(26, 26, 26), …]`；复原后探针重新通过。
- 未验证：深色下的按下标签、系统"关闭动画效果"时按下态的表现、键盘 Space 按住的像素。

### 弱化按钮的悬停动画：与官方逐帧对照

用户要求核对 WinUI 的 subtle button 悬停动画。官方模板里弱化按钮走的是同一个 `BrushTransition`（83 ms），起点 `SubtleFillColorTransparent`、终点 `SubtleFillColorSecondary`（浅色 `#09000000`，落在页面 `#F3F3F3` 上是 234）；文字在悬停时不换色。

两边都用"抬起窗口 + 真实绝对指针移动"逐帧采样按钮左侧内 5 px（150% DPI、浅色）：

| 时间 | 官方 Gallery | 本库 |
| --- | --- | --- |
| 静止 | 243 | 243 |
| ~50 ms | 240 | 240（58 ms） |
| ~72 ms | 238 | 237（70 ms） |
| 到位 | 234（91 ms） | 234（94 ms） |

结论：**终点值、淡变方向、时长与可见窗口都一致，不需要改代码**。两边的中间帧对齐在 1 个灰阶以内；`PrintWindow` 每帧约 15 ms、整段只有 9 个灰阶，无法据此区分 easing 曲线，只能说明"同样是 83 ms 的填充淡入"。

方法上的一个坑值得记下：只调 `SetCursorPos` 不会让 WinUI 的按钮进入悬停态，必须再发一次 `mouse_event(MOUSEEVENTF_MOVE|MOUSEEVENTF_ABSOLUTE)`（按虚拟屏幕尺寸归一化坐标）；本库的探针用 `SetCursorPos` 就够，两边机制不同。

回归方面：[案例程序探针](../scripts/windows/smoke_button_specimen.py) 的 `check_transition()` 现在覆盖三套外观（默认 251→246、强调 `(0,103,192)`→`(24,117,197)`、弱化 243→234），每一组都要求出现严格介于两端的中间帧且末帧等于终值；删掉 `.transition_colors()` 后三组同时失败。

### 反向淡出：官方有没有、我们要不要

用户问鼠标离开时是否也该有动画。官方仓库的答案是"有，但没有单独的离场动画"：`Button_themeresources.xaml` 把 `BrushTransition`（83 ms）挂在 `ContentPresenter.BackgroundTransition` 上，指针离开时进 `Normal` 状态，`Background` 被设回 `ControlFillColorDefaultBrush`——隐式过渡对两个方向一视同仁，于是同一段 83 ms 反向播一次。模板里没有 `PointerExited` 触发器、没有 `ExitThemeAnimation`，也没有缩放或位移。

我们的实现本来就是这条路（`src/controls.rs` 的 `.transition_colors().duration(83.0)` 挂在同一个元素上，状态变化时由 NSH 的 `transition::restyle` 驱动），实测也确实淡回去：

| 外观 | 悬停值 | 离开后逐帧 |
| --- | --- | --- |
| 默认 | 246 | `248@52ms → 249@73ms → 250@96ms → 251@120ms` |
| 强调 | (24,117,197) | `(19,114,196)@45ms → (5,106,193)@63ms → (2,104,192)@80ms → (0,103,192)@103ms` |
| 弱化 | 234 | `235@44ms → 237@59ms → 242@80ms → 243@102ms` |

所以不需要改产品代码；这一轮做的是把它写进回归，防止以后退化成瞬跳。

- `check_leave()`（[案例程序探针](../scripts/windows/smoke_button_specimen.py)）对三套外观各取离开后的 10 帧，要求末帧等于静止值、且样本里出现严格介于悬停值与静止值之间的中间帧；它排在进入检查之前，删掉 `.transition_colors()` 后先在这里失败：`'Default style button' jumped back from (246, 246, 246) to (251, 251, 251) with no frame between: [...]`。
- 探针自身修了一个坑：窗口刚出现时第一次把指针挪到按钮上可能被吞掉（读回静止值），现在 `hover_fill()` 会先把指针移开再移回、最多重试四次，直到读数变化为止。

### 2026-12-03 Button API 与状态样式

被测版本为 `8188dca` 加本轮未提交的 Button 差异。环境为 Windows x64 10.0.26200、150% 缩放、Segoe UI、rustc 1.98.0，使用 NSH 0.7.2 Windows 渲染器。

运行 `cargo build -p fluent-nsh-showcase --bin button --locked --offline` 后，执行 `python scripts/windows/smoke_button_specimen.py --out target/button-api-alignment/verified`。格式检查、12 项库测试、库与 showcase 的 Clippy 和文档生成均通过。Gallery 通过 `cargo check -p fluent-nsh-gallery --all-targets --locked --offline`。

- 用键盘激活动态文字按钮后，绘制文字和 UI Automation 名称同时从 `Save` 变成 `Saved`，焦点仍在按钮上。图标按钮以传入的名称暴露为一个 Button。基础指针与键盘激活、禁用填充和换行检查通过。
- 浅色和深色的 Subtle 悬停探针在同一帧读到已经到达目标色的边框和仍在过渡的背景，并检查按下、松开和移出。浅色的三种外观均采到淡入与淡出的背景中间值。83 ms 和线性缓动来自实现配置，屏幕采样包含输入派发和绘制的延迟。`--reduced-motion` 下，Subtle 进入和离开都只采到起点及终点颜色。
- 高对比度预览下，Default 和 Subtle 的悬停、按下从原来的浅灰底配白字换为黑底配黄字。Accent 的静止、悬停和按下分别测得黄底黑字、白底黑字、黑底黄字。真实 Windows 对比度主题和系统动画开关保留为待复验项。macOS 也未做原生验收。

本机证据保存在 `target/button-api-alignment/verified/`，含浅色、深色、高对比度、减少动效及动态标签的截图和日志。


## DropDownButton

用户要求按 WinUI 的 DropDownButton 做首个实现，规格先落在 [参数与状态](../controls/drop-down-button.md)。

- 官方源码（`winui3/release/1.5-stable`，提交 `4c6485c`）：模板是两列 Grid，`ContentPresenter` 与 12×12 的 `AnimatedIcon`；`Grid.BackgroundTransition` 为 83 ms `BrushTransition`，四个视觉状态全是 `DiscreteObjectKeyFrame KeyTime="0"`；chevron 静止取 `TextFillColorSecondary`、悬停与按下取 `Tertiary`、禁用取 `Disabled`，方向与文字相反；展开期间没有独立视觉状态。
- 官方 Gallery 3.0.4.0（150% 缩放）实测：文字触发器 117×48 物理像素即 78×32 DIP；菜单左沿与触发器对齐、顶部距触发器底部 6 物理像素即 4 DIP；指针、Space、Enter 都能展开并聚焦首项；Escape、空白点击与 Expand／Collapse 都通过。
- 本库实现：触发器是按钮形状的视图，接进 NSH `Menu` 的触发器槽；菜单表面画在 `Menu` 的子视图上；`fluent_menu_item` 负责行。`palette.ink_tertiary` 是这一轮新加的令牌（`TextFillColorTertiary`，浅色 `#72000000`、深色 `#87FFFFFF`）。
- 实测（150% DPI）：触发器 188×48 物理像素即 125×32 DIP；菜单 168×162 即 112×108 DIP；间距 6 物理像素即 4 DIP，左沿对齐；三行各 45 物理像素即 30 DIP；UIA 里触发器是单个 `Button` 节点，带 `expanded: Expanded|Collapsed` 与 `has_popup`，`Menu` 节点本身不可聚焦。
- 探针 `scripts/windows/smoke_drop_down_button.py` 覆盖：关闭态、指针打开的位置与尺寸、选择命令后的输出与回焦、Escape 回焦、Space 打开、图标触发器、禁用开关、浅色与深色的触发器填充（251/246 与 45/50）和深色菜单表面（41）。light 与 dark 两轮均通过，并保存了 `light.png`、`light-open.png`、`dark.png`、`dark-open.png`。
- 定向破坏（`target/breakage_drop_down.py`，逐个删一行、重建、跑整份探针、`finally` 还原并重建）三条全部按预期失败：删 `.offset(px(4.0))` 报 `the flyout sits 0.0 DIP below its trigger, not 4.0`；删触发器上的 `.disabled(disabled)` 报 `the switch did not disable the trigger`；删项的 `.on_select(select)` 报 `choosing a command did not report it`。
- 已知偏差：①NSH 弹层按自身边界裁剪，`shadow_lg()` 会被切成硬边灰框，所以菜单只有 1 DIP 发丝线、没有投影与亚克力底；②chevron 是静态 12 DIP SVG，不播 `AnimatedIcon` 的图形动画；③行内边距固定取窄版 11/4/11/5；④指针聚焦时也画焦点环，WinUI 只在键盘聚焦时画；⑤菜单入场没有动画。
- 未验证：贴边翻转与滚动跟随、系统返回键、展开态下指针悬停在触发器上的颜色、真实高对比度主题、macOS。

### 验证矩阵

按用户要求不带 gallery 运行测试。

- `cargo fmt --all --check`：通过。
- `cargo clippy --workspace --all-targets --locked -- -D warnings`：通过（只有既有的 unused dependency 警告）。
- `cargo test --workspace --exclude fluent-nsh-gallery --locked`：12 passed。
- `cargo doc --workspace --no-deps --locked`：通过。
- `cargo check -p fluent-nsh-gallery --locked`：通过（只编译，不运行）。
- `scripts/windows/smoke_drop_down_button.py`：light 与 dark 全部通过。

### 2026-12-03 DropDownButton 复用 Button 外壳

被测版本为 `8071ad4` 加本轮未提交的 DropDownButton 工作树，在 Windows x64 10.0.26200、150% 缩放、Segoe UI、NSH 0.7.2 Windows 渲染器下验收。文字、图标触发器复用 Default Button 外壳。菜单开合、定位和 UI Automation 状态由 NSH Menu 的触发器槽处理。

- 旧实现的文字触发器静止态上下描边同色，浅色都是 222，深色都是 48。按压文字浅色保持 26，深色保持 255。复用后，静止描边的上／下缘分别为浅色 222／182、深色 53／48。浅色按压文字从 26 切到 93，深色从 255 切到 206。Chevron 继续独立按状态着色。取样位置为控件水平中心的最外像素与文字实心笔画。
- [DropDownButton 探针](../scripts/windows/smoke_drop_down_button.py)通过浅色、深色、高对比度预览和应用减少动效四种模式。检查 32 DIP 触发器、4 DIP 菜单定位间距、单一有名称的 Button、Collapsed／Expanded、命令选择、禁用和 Escape 回焦。高对比度探针在同一帧检查文字、chevron 和边框。减少动效探针只采到背景起点与终点。[原 Button 探针](../scripts/windows/smoke_button_specimen.py)也通过。
- 格式检查、工作区 Clippy、12 项库测试、库与独立案例的文档构建均通过。仅构建 Button 与 DropDownButton 独立案例。工程 Gallery 通过编译检查。真实系统高对比度、系统动画开关、macOS 原生表现及菜单边界场景仍待复验。

旧版截图位于 `baseline/`，重构后截图和日志位于 `verified/`，Button 回归位于 `button-regression/`，均在本机 `target/drop-down-button-shared/` 下。

同一工作树后续单独加深了浅色静止态箭头。Windows 150% 原始像素对照中，箭头最深像素从 `#666666` 变为 `#565656`，按钮截图的差异只落在箭头内。本机对照图为 `target/drop-down-chevron-preview/comparison.png`。独立案例的浅色、深色、高对比度预览和应用减少动效探针均通过，格式检查、工作区 Clippy 与 12 项库测试通过。

### 2026-12-03 DropDownButton 菜单进出场

同一基准 `8071ad4` 加未提交的 DropDownButton 改动；Windows x64 10.0.26200、150% DPI、NSH 0.7.2。根据 [WinUI MenuPopupThemeTransition](controls/drop-down-button.md#菜单动效)接入 Menu popup presence 的 250 ms 裁剪揭示与 83 ms 线性淡出。NSH Windows 弹层根节点位移尝试未改变画面中的内容位置，故入场改为锚点一侧裁剪揭示；独立边框缩放及内容滑动未复现，chevron 仍为静态 SVG。

- 实际画面以原始物理像素采集，在菜单右侧内部 144 像素纵向条带上取样。旧实现的展开只采到 0／144 个白色像素，关闭只采到灰度 255／243。新实现从 71 个白色像素逐步到 106、122、131、137、142、144；关闭采到 254、252 等中间值。应用减少动效时只采到两个端点。取样时刻包含平台消息、绘制与截图延迟，不等同于配置的动画时长。
- [独立探针](../scripts/windows/smoke_drop_down_button.py)在四种模式通过，新增浅色展开方向、退场透明度及减少动效断言。最终证据位于本机 `target/drop-down-motion/final/`（两个 `*-menu-motion.json`），旧实现采样位于 `baseline/`。格式、workspace Clippy、12 项库测试、独立案例测试及 Rustdoc、Gallery 编译检查均通过；未构建或运行 Gallery。无依赖和公开 API 签名变化。
- 尚未验证贴边翻转的第一帧、快速反向、实际 Windows 系统设置、macOS 原生表现和官方窗口动效逐帧比对。

### 2026-12-03 DropDownButton 滑入与官方真实窗口对照

WinUI Gallery 3.0.4.0 在 Windows 150% DPI 实录：文字随面板下滑，菜单顶部固定裁剪，收起只有淡出。官方录制源为本机 `target/drop-down-motion/official-live/`（屏幕合成截帧，约 50–60 ms 采样间隔）。纯裁剪实现未移动文字；改用 NSH 原生 animated value 平移弹层内部面板，保留外部弹层定位和裁剪、Menu 退场与回焦。实际弹层 162 物理像素高，末项字形的最终原位匹配分数为 1.0，完整匹配的位移依次为 -81、-48、-32、-25、-19、-13、-9、-6、-3、-2、-1、0 像素（省略重复值）。退场截到 252／249／246 灰度后回到背景 243；应用减少动效时匹配字形的位移均为 0，背景也只取两个端点。

- 最终被测：`8071ad4` 加当前未提交 DropDownButton 工作树；Windows x64 10.0.26200、150% DPI、Segoe UI、NSH 0.7.2。`cargo build -p fluent-nsh-showcase --bin drop_down_button --locked --offline`、四模式独立探针、`cargo fmt --all --check`、workspace Clippy、12 项库测试与 showcase 测试、Gallery 编译检查、库和 showcase Rustdoc 均通过。未构建或运行工程 Gallery。锁文件未改。
- 新 [字形移动断言](../scripts/windows/smoke_drop_down_button.py)在旧纯裁剪可执行文件上失败（`menu text stayed in its final position during entry`），于最终实现通过。证据目录 `target/drop-down-motion/slide-final/`、`slide-final-frames/`、`reveal-regression/`；双栏慢放图 `official-vs-slide.gif`。采样间隔不同，非逐帧同步。
- 仍未单独复现 WinUI 的边框缩放或 Chevron AnimatedIcon；贴边翻转首帧、连续快速反向、真实系统偏好运行中切换和 macOS 原生尚未复验。

### 2026-12-03 DropDownButton 最小宽度对齐

同一基准 `8071ad4` 加未提交工作树，Windows x64 10.0.26200、150% DPI、NSH 0.7.2。按 WinUI `FlyoutThemeMinWidth` 96 DIP 内容宽度加两侧 1 DIP 描边，面板外宽最小 98 DIP；只保留官方的上下 2 DIP 面板内边距。实际三行短内容菜单从 168 px（112 DIP）变为 147 px（98 DIP），官方录制为 148 px（约 98.7 DIP，包含 DPI 舍入）。新定向断言在旧版可执行文件上失败（112.0 DIP wide, not 98.0），新实现通过。截图对比位于本机 `target/drop-down-width/final/width-comparison.png`。

首次回归的行选择探针在入场中读取 UIA 坐标、延迟后点击已移动的旧坐标失败；实测 Reply 行从 y=586 到 607，待行中心到达面板中心后点击选择成功。探针现在等待实际行位置到达，不再将过渡中的坐标用于最终态点击。四模式独立探针、fmt、workspace Clippy、12 项库测试及 showcase 测试、Gallery 编译检查、库和 showcase Rustdoc 均通过。未构建或运行工程 Gallery；触屏/手柄 240 DIP 最小内容宽度规则仍未实现。

### 2026-12-03 DropDownButton 官方 Flyout 描边

同一基准 `8071ad4` 加未提交工作树，Windows x64 10.0.26200、150% DPI、NSH 0.7.2。菜单改用 `SurfaceStrokeColorFlyout`（浅色 #0F000000、深色 #33000000，1 DIP；高对比度系统 WindowText、2 DIP），实色填充独立画在描边内缘；未改 Card 或 Dialog 描边。三行菜单常规外宽 98 DIP，高对比度 100 DIP，内容最小宽保持 96 DIP。

- 真实窗口四边取样：浅色最外层像素由 240 变为 229（内层仍 255），深色由 37 变为 26（内层仍 41）；高对比度由 1.5 物理像素覆盖变为 3 个完整白色物理像素。截图对比位于本机 `target/drop-down-border/border-comparison.png`。官方浅色实际截图的边缘因 Acrylic 和阴影合成呈约 219–231 灰度；本库仍无 Acrylic 和投影，不能声称像素完全一致。
- 新原生四边断言在旧版失败（`menu border is not the WinUI stroke`），修改后浅色、深色、高对比度预览及应用减少动效的独立探针通过（`target/drop-down-border/verified/`）。fmt、workspace Clippy、13 项库测试、showcase 测试、Gallery 编译检查、库与 showcase Rustdoc 通过；未构建或运行工程 Gallery。真实系统对比度主题、其他 DPI 与 macOS 原生效果未验证。公开 API 签名与依赖不变。

### 2026-12-03 DropDownButton 窗口内 Acrylic

同一基准 `8071ad4` 加未提交工作树，Windows x64 10.0.26200、150% DPI、NSH 0.7.2。系统 UISettings.AdvancedEffectsEnabled 返回 True；没有修改系统设置。菜单内层复用导航的 30 DIP 背景滤镜、浅深色着色及缓存噪点，提取到 `src/material.rs`；描边、宽度、滑入及退场不变。新案例 `--material-preview` 在蓝／紫色硬边上观察实际窗口像素，浅深色背景色保留但过渡平滑，高对比度预览全部回退纯黑。默认页面浅色菜单内部取样约 247–249，深色约 43–48。外沿仍为浅色 229、深色 26，高对比度为系统前景色 3 物理像素。

- 原生交互、描边、字形滑动、淡出、减少动效、三种材质预览全部通过，日志及取样 `target/drop-down-acrylic/final/`，原始截图对照 `material-comparison.png`。旧实色可执行文件被新的表面像素区间断言拒绝（255，而新浅色期望 244–252）。首次高对比度边框取样在亚像素滑动尚未停止时失败（第三像素 233），探针改为等待连续稳定原始帧，最终回归通过。fmt、workspace Clippy、13 项库测试、showcase 测试、Gallery check 和 Rustdoc 通过。
- 仅运行独立菜单案例，未构建或运行工程 Gallery；侧栏重构保留原有滤镜参数、噪点与判断路径，但未再次执行侧栏原生探针。实际关闭系统透明效果的回退、macOS 原生表现及不同 DPI 未实测；无系统 Desktop Acrylic 窗外模糊与独立投影。

### 2026-12-03 DropDownButton 独立案例主题切换

同一基准 `8071ad4` 加未提交工作树，Windows x64 10.0.26200、150% DPI、NSH 0.7.2。独立案例普通模式和 `--material-preview` 均提供 Dark theme 开关，复用 `FluentTheme::bind_appearance` 的响应式参数；高对比度时开关禁用，命令状态不重置。原生探针分别在同一个窗口内执行浅→深→浅，检查 UIA Toggle 状态、窗口底色、菜单描边与材质，并验证普通模式此前选择的 Reply 命令结果保持不变。全部通过，截图与日志位于 `target/drop-down-theme/verified/`，预览对照为 `target/drop-down-theme/theme-comparison.png`。fmt、workspace Clippy、13 项库测试、showcase 测试、Gallery 编译检查和 Rustdoc 均通过；未构建或运行工程 Gallery。macOS 原生未验证。

### 2026-12-03 DropDownButton 开合与焦点回归

基准 `49c8f31`，含工作树内的 DropDownButton 修复与菜单 ThemeShadow。Windows x64 10.0.26200、150% DPI、NSH 0.7.2。独立案例验证指针、Space、Enter、方向键与 UI Automation 展开后聚焦首项，展开后方向键移动、Escape 和选择后的回焦，以及重复 Expand／Collapse。触发器禁用且菜单受控时，Escape、命令选择与外部点击各请求一次关闭。调用方拒绝时维持展开，接受后菜单关闭。外部点击关闭时，背景复选框的状态保持不变。

旧提交二进制被新增的指针首项断言和轻关闭断言拒绝。受控回归复现夹具在旧提交上确认 Escape 与命令选择均未发送关闭请求。审核时的淡出帧灰度为 245–247，新的探针以同一次运行的全开和全关取样为参考，接受该过渡而仍拒绝无中间帧的阶跃。应用减少动效的探针确认即时开合。macOS 原生与触屏长按路径未验证。关闭态按 ↑ 的入口焦点由末项改为首项。

同一构建验证 ThemeShadow。面板完全展开后，在底边中央外侧 1、12 和 25 个物理像素取样，浅色由背景灰度 243 降至 214、227、238，深色由 32 降至 25、28、31。高对比度预览同一取样点与菜单关闭时一致。截图保存在 `target/drop-down-fix-verified/`，文件名以 `-shadow-settled.png` 结尾。

格式检查、workspace Clippy、14 项库测试、showcase 测试、Gallery 编译检查及 Windows 独立 DropDownButton、Button 探针均通过。

### 2026-12-03 DropDownButton 阴影随动与衰减

基准为 `49c8f31` 加工作树里的 DropDownButton 与 ThemeShadow 修改。对照官方 WinUI Gallery 3.0.4.0 与独立 `fluent-nsh-showcase` 菜单。环境为 Windows x64 10.0.26200、150% DPI、NSH 0.7.2、rustc 1.98.0。

- **入场和退场**。官方录像中阴影贴着向下移动的菜单底边。旧版在点击后约 102 ms 的一帧，最后一行字形仍高 33 px，实际底边附近无阴影，预定底边已暗 16 级。新版约 116 ms 的一帧，字形仍高 36 px，菜单当前底边外暗 30 级，预定底边外还是关闭态灰度。关闭取到阴影淡出的中间帧，应用减少动效时随面板即时切换。
- **浅色阴影**。在稳定底边中央向外 1／5／12／20／25 个物理像素，取相对关闭帧的灰度下降。官方为 28／24／14／4／1，旧版为 29／24／16／9／5，新版为 30／24／14／5／1。右边中央向外 1／5／12 px，官方 11／6／1，旧版 15／11／5，新版 10／6／1。
- **深色及高对比度**。新版深色在灰度 32 的案例背景上，底边下降 7／6／3／1／0，右边下降 3／1／0。官方深色菜单落在浅色样例背景上，底边前两点下降 53／46（背景灰度 249）。相对背景约为 21%／18%，新版约 22%／19%。高对比度预览的底边和右边取样都为零。
- **回归**。旧实现的原生帧重放无法通过随动及衰减断言。最终独立探针通过交互、三种主题、减少动效、材质及原地主题切换。格式检查、workspace Clippy 和 14 项库测试通过。原生帧与日志在 `target/drop-down-shadow-audit/`，最终取样位于 `final/`。
- **边界**。ThemeShadow 的现有调用者只有 DropDownButton。工程 Gallery 仅参与静态检查。本轮抽样覆盖默认朝下的菜单。贴边翻转、其它 DPI、真实系统高对比度／减少动效开关及 macOS 原生效果未复验。改动在工作树中。

### 2026-12-03 DropDownButton 左缘漏色

基准为 `49c8f31` 加工作树里的 DropDownButton 与 ThemeShadow 修改。Windows x64 10.0.26200、150% DPI、NSH 0.7.2。对照官方 WinUI Gallery 3.0.4.0 的独立菜单背板，将窗口内 Acrylic 和实色回退都延伸到 8 DIP 外圆角，保留 1 DIP 半透明 Flyout 描边及 2 DIP 高对比度系统描边。

- 深色窗口同坐标，菜单关闭时页面文字的 ClearType 边缘为 RGB (71, 146, 182)。打开旧菜单后，左缘第二个物理像素仍透出文字，最明显的像素为 (29, 29, 118)。打开新版后该位置为 (41, 41, 41)，左侧直线描边的两个物理像素均无可见蓝线。[修复前后原生截图](../target/drop-down-border-backdrop/comparison.png)
- 用相邻材质色与 WinUI 描边透明度核对四边。新版浅色最外像素灰度 232–233，官方对照的浅色直边代表样本为 225–231，二者背板不同。新版深色取样灰度 35–39，高对比度保持 3 个白色物理像素。原生探针沿左边缘扫描完整及部分覆盖的描边像素，旧版在 RGB (29, 29, 118) 失败，新版通过。
- 独立 Windows 探针通过交互、三种主题、减少动效、菜单阴影、材质和同窗主题切换。格式检查、workspace Clippy 和 14 项库测试通过。工程 Gallery 仅参与静态检查。实际关闭系统透明效果、其它 DPI 和 macOS 原生效果未复验。

### 2026-12-03 DropDownButton 桌面菜单行距

基准为 `49c8f31` 加工作树里的 DropDownButton 与 ThemeShadow 修改。Windows x64 10.0.26200、150% DPI、NSH 0.7.2、rustc 1.98.0。菜单项使用 WinUI 桌面窄版内边距（左／上／右／下 11／4／11／5 DIP）和外边距（左右 4 DIP、上下 2 DIP）。NSH 使用 18 DIP 正文行盒，单行合计 27 DIP，相邻行留 4 DIP。[官方模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml#L252-L307)

- 稳定展开后用 UI Automation 读取三条命令的矩形。官方 WinUI Gallery 3.0.4.0 的行高为 40／41／41 px，节距 47／47 px，面板高 151 px。修正前分别为 45／45／45、51／51、162 px。修正后为 39／41／40、47／46、149 px。两个间隙共 13 px，与官方相同。旧二进制在新版探针的首行 45 px 断言处失败。[修正前尺寸](../target/drop-down-item-spacing/before-layout.json) · [修正后尺寸](../target/drop-down-item-spacing/final-layout.json)
- 独立 Windows 探针通过浅色、深色、高对比度预览、减少动效、交互、材质和原地主题切换。格式检查、workspace Clippy、14 项库测试、showcase 测试、Rustdoc、Gallery 编译检查及离线依赖审计通过。RustSec 缓存为 `05e4504`（2026-11-29），未在线刷新。此次对照覆盖 Windows 150% DPI 的单行桌面命令。其它 DPI、触控／手柄版及 macOS 原生效果未复验。

### 2026-12-03 DropDownButton 菜单项图标

基准为 `49c8f31` 加工作树里的 DropDownButton 与 ThemeShadow 修改。Windows x64 10.0.26200、150% DPI、NSH 0.7.2。独立案例仅给图标触发器的 Send、Reply、Reply all 命令加入装饰图标；文字触发器仍为纯文字。对照 [WinUI 模板](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml#L336-L386)，使用 16 DIP 图标槽与 12 DIP 间距，文字列右移 28 DIP。

- 原生探针在浅色、深色和高对比度预览核对三种不同的图标轮廓、文字偏移、行尺寸及原有 UI Automation 名称；点击图标区域可选择命令，Escape 可收起并回焦。旧二进制在文字偏移断言失败；新二进制通过完整探针，包括减少动效、材质和原地主题切换。[浅色纯文字菜单](../target/drop-down-menu-icons/verified/light-text-trigger-flyout.png) · [浅色图标菜单](../target/drop-down-menu-icons/verified/light-icon-trigger-flyout.png) · [深色图标菜单](../target/drop-down-menu-icons/verified/dark-icon-trigger-flyout.png) · [高对比度预览](../target/drop-down-menu-icons/verified/contrast-icon-trigger-flyout.png)
- 格式检查、workspace Clippy、14 项库测试、showcase 测试、Rustdoc 和 Gallery 编译检查通过。未构建或启动工程 Gallery，未复验真实系统高对比度、其他 DPI 或 macOS。

### 2026-12-03 DropDownButton chevron 按压动效

基准为 `49c8f31` 加工作树里的 DropDownButton、ThemeShadow 与 chevron 修改，未提交。Windows x64 10.0.26200、150% DPI、NSH 0.7.2。对照 WinUI Gallery 3.0.4.0 原生窗口及[官方 AnimatedIcon 关键帧](https://github.com/microsoft/microsoft-ui-xaml/blob/4c6485cd706a43ede492deb3a544ae6c39f74b5a/controls/dev/AnimatedIcon/AnimatedVisuals/AnimatedChevronDownSmallVisualSource.cpp)。文字和图标两个触发器共用 12 DIP 固定盒；只移动内部箭头，未改 NavigationView 的静态 chevron，也未改公开 API。

- `python scripts/windows/smoke_drop_down_button.py --out target/drop-down-chevron-verified`：完整 Windows 原生探针通过。以同一槽内背景和箭头像素的对比度计算纵向重心：悬停位移不超过 0.003 DIP，按住约下移 1.89／1.91 DIP，松开两者均回弹至约 −0.75 DIP 后归位。快速点击先到达按下位置再回弹；Enter、Space 有相同反馈，↓ 可打开菜单但不移动箭头。应用减少动效预览只有按下／静止端点，无中间位移。仍通过三种主题、菜单开合、焦点、UIA、材质与原地主题切换检查。[文字轨迹](../target/drop-down-chevron-verified/email-actions-chevron-motion.json) · [图标轨迹](../target/drop-down-chevron-verified/more-actions-chevron-motion.json) · [减少动效轨迹](../target/drop-down-chevron-verified/reduced-email-actions-chevron-motion.json)
- [旧二进制](../target/drop-down-chevron-before/email-actions-chevron-motion.json) 按住仍没有位移，在新版探针的 1.875 DIP 断言处失败。中间版本的快速松开也被检出：NSH 响应式 effect 重跑会清除它拥有的续播任务，改由组件作用域持有后通过。
- `cargo fmt --all --check`、workspace Clippy（`--all-targets -- -D warnings`）、16 项库测试、showcase 测试、库与 showcase 的 Rustdoc 和 Gallery 编译检查通过；重建了独立 `drop_down_button` 二进制。未构建或启动工程 Gallery，未复验其他 DPI、真实系统减少动效切换和 macOS。

### 2026-12-05 HyperlinkButton

基准为 `a58e0b4` 加工作树里的 HyperlinkButton，未提交。Windows x64 10.0.26200、150% DPI、NSH 0.7.2、rustc 1.98.0。对照官方[主题资源](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/1.5-stable/controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml)与[控件实现](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/1.5-stable/dxaml/xcp/dxaml/lib/HyperLinkButton_Partial.cpp)。

- **角色与盒**。四个用例在 UI Automation 里都是 `ControlType.Hyperlink`，盒高 32 DIP（±1）。浅色静止 (0, 62, 146)、悬停 (0, 20, 100)、按下 (0, 99, 190)、禁用 (155, 155, 155)；悬停填充 (234, 234, 234)。深色静止与悬停同为 (147, 225, 244)、按下 (76, 195, 255)。高对比度预览取系统高亮色，禁用取系统灰。[浅色](../target/windows-hyperlink/light.png) · [深色](../target/windows-hyperlink/dark.png) · [高对比度预览](../target/windows-hyperlink/contrast.png) · [按下（浅色）](../target/windows-hyperlink/press-light.png) · [按下（深色）](../target/windows-hyperlink/press-dark.png)
- **静止取官方 `Dark2`**。浅色 `#003E92`、深色 `#93E1F4`；悬停把浅色文字加深到 `#001464`、同时换背景（深色前景不变），按下浅色 `#0063BE`、深色 `#4CC3FF`。官方浅色是 `Dark2`→`Dark3`→`Dark1`，本库是 `#003E92`→`#001464`→`#0063BE`；按住时文字对填充约 5.0:1（浅色）、7.3:1（深色）。理由与偏差记在[控件文档](controls/hyperlink-button.md)。
- **过渡**。悬停后在链接左内边距内按 8 ms 间隔取样：243 → 242 @44 ms → 239 @65 ms → 237 @92 ms → 235 @104 ms → 234 @117 ms（含输入到首帧的延迟），与模板的 `BrushTransition Duration="0:0:0.083"` 对齐；减少动效轮没有任何中间样本，首个可见帧即 234。
- **交互**。点击计数链接 `Clicks: 0` → `1` → `2`，Enter 再 → `3`；勾选禁用后两个触发器 `enabled == false` 且点击不增；悬停 0.9 s 后 UIA 树里没有含目标域名的节点，确认没有 WinUI 之外的提示气泡。
- **破坏证据**。删悬停色 → `hovering draws the text (0, 62, 146), not (0, 20, 100)`；删按下色 → `pressing draws the text (0, 62, 146), not (0, 99, 190)`；深色悬停改成 `#4CC3FF` → `hovering draws the text (76, 195, 255), not (147, 225, 244)`；悬停填充改成 `CLEAR` → `hovering paints (243, 243, 243), not SubtleFillColorSecondary (234, 234, 234)`；删禁用样式 → `(0, 62, 146), not (155, 155, 155)`；去掉禁用态的填充覆盖 → `a disabled link paints a hover fill (234, 234, 234)`。删掉悬停文字色这一条在浅色下重新成立（悬停 `#001464` 与静止 `#003E92` 不同）。
- **一条无法构造的破坏**。"把 `duration` 改成恒定 83 ms"在减少动效下仍看不到渐变：定向实验（恒定 83 ms，分别以 `--light --reduced-motion` 与 `--light` 启动并采样）显示减少动效轮从页面色直接落到悬停色、没有中间样本，普通轮才有 `(242, 242, 242)`、`(238, 238, 238)` 等中间值，说明压制来自平台而不是本库那条分支，删掉它不改变可观察行为。教训：破坏必须打到能改变可观察行为的位置。
- **回归**。`cargo fmt --all --check`、workspace Clippy（`--all-targets -- -D warnings`）、16 项库测试、Rustdoc、`cargo check -p fluent-nsh-gallery` 通过；独立 `hyperlink_button` 探针四轮（浅色、深色、高对比度预览、减少动效）通过。
- **边界**。未构建或启动工程 Gallery，未加像素基线；未复验 macOS、其它 DPI、真实系统高对比度与减少动效开关；静止色用库内固定的强调蓝，未跟系统 `AccentPalette` 联动；macOS 与 Linux 上该控件尚未实现。`ButtonPadding`、`ControlCornerRadius` 的字面值与 `UnderlineVisibleResourceDirective` 的默认值仍未在源码里找到。
