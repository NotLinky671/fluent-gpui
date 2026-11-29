# NSH 原型 Windows 验证

## 问题与结果

在独立 Cargo workspace 中验证 Dialog、TextInput 和 Carousel 能否使用 crates.io 发布的 NSH 0.7.2 实现。Gallery 将三个组件放在同一原生窗口，代码入口和运行方法见[原型说明](README.md)。现有的 GPUI 组件和 Gallery 不参与这次构建。

- Dialog 通过原生模态容器维持键盘循环，用动画呈现退出，并在卸载后显式归还触发器焦点。
- TextInput 保留两个 RichEdit 编辑器，按遮罩状态启用其中一个。切换时向新的编辑器恢复焦点和 UTF-16 选区，旧编辑器清空值并退出指针、焦点及 UIA 路径。
- Carousel 用 NSH 原生动画保持连续位移，循环接缝两侧显示被动预览。其 UIA 分组名称描述当前页面，视觉轨道从 UIA 隐藏。

## 验证记录

验证对象为与本记录一同提交的 `nsh/` 内容，父提交为 `73558072659ee4f14f374e6b11738cdf6890e32c`。依赖来自锁文件中的 NSH 0.7.2 发布包，本机使用离线 registry 缓存。对照的 NSH 上游工作树为 `0c29b5e3351128f489fe53bfb167160801707191`，Git 工作树干净。

环境为 Windows x64 10.0.26200，rustc 1.98.0，Python 3.14.7，Pillow 13.0.0。原生窗口使用 NSH 的 Windows 渲染器和默认系统字体，浅色原型，150% DPI，客户区 1440 × 1230 px。

| 命令或原生操作 | 结果 | 证据 |
| --- | --- | --- |
| `cargo fmt --all --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo build --locked` | 通过 | 在独立 Cargo workspace 运行 |
| `cargo test --workspace --locked`、`cargo doc --workspace --no-deps --locked` | 通过 | 原型暂无 Rust 单测或文档测试，交互由 Windows 探针断言 |
| Dialog，Escape、主按钮、点击遮罩 | 通过 | 验证 Cancel 初始焦点、Tab 循环、模态期间背景退出 UIA、退出期间隐藏 Dialog 角色和焦点、动画后焦点回到触发器 |
| TextInput，直接 Unicode 编辑、F2 切换遮罩、Enter 提交 | 通过 | 自动探针验证原生光标、遮罩像素、单个可见的 `Edit`、`IsPassword`、焦点、UTF-16 光标位置和精确提交值；另在前台用 Ctrl+A 选中 `Fluent 文字`，确认遮罩开关往返都保留 `0–9` 的选区和焦点 |
| TextInput，微软拼音预编辑、候选及提交 | 通过 | 在同一桌面会话中显式激活微软拼音配置后，Windows Forms 原生文本框对照和原型均将 `hanzi` 加空格提交为「汉字」。原型显示带下划线的 `han'zi` 预编辑，候选窗出现在光标旁。再按 Enter，UIA 树中出现 `Submitted: 汉字`。复核步骤见[原型说明](README.md) |
| Carousel，UIA 调用 Previous、Next 按钮、方向键及半程反向 | 通过 | 验证循环后居中项、反向后落点、UIA 当前页名称和预览隔离 |

[Windows 探针](smoke_windows.py)在指定输出目录生成 `native.log`、各阶段 PNG 和 UIA JSON。本机运行的输出目录为仓库根的 `target/nsh-prototype-validation/`。

同一 `c5b7aea9e3be6b5f94dbc6c733a6db2df3bec265` 原型二进制上复验了中文 IME。首次仅确认 zh-CN 键盘布局，两种文本框都输入拉丁字母。复验先在原生对照窗口激活微软拼音配置并确认组字成功，再在原型窗口检查候选和提交。证据保留在本机验证目录的 `ime-candidate-desktop.png`、`ime-committed-uia.json` 和 `ime-submitted-uia.json`。

## 回归证据和限制

对照早期实现时，重建已聚焦的 RichEdit 在绘制期间触发 `RefCell already borrowed`。保留编辑器但省略显式恢复选区时，切换遮罩后光标落到末尾。Dialog 省略触发器焦点恢复时，在退出后的 UIA 断言失败。

原型的 NSH 模态窗口在退出动画结束时卸载，期间仍隔离背景输入。Carousel 的 UIA `Group` 在 Windows 报告 `IsKeyboardFocusable=false`，其实际键盘焦点及方向键路径已通过原生探针验证。Windows 动画效果和高对比度未完成原生复验。当前会话尝试临时关闭动画效果时，`SPI_SETCLIENTAREAANIMATION` 返回 Win32 错误 5，扩大权限请求超时。回读确认动画仍开启，高对比度仍关闭。源码核对确认 Dialog 和 Carousel 读取 NSH 的 `reduce_motion()`，组件颜色当前使用固定浅色值。深色、其他 DPI、粘贴、只读及禁用交互也没有进行原生验证。
