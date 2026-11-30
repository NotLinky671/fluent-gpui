# 子系统导航

通用要求见[工程规范](../code-standards.md)，公开能力与限制见[项目说明](../../README.zh-CN.md)。按任务选择入口并核对当前代码与测试。

| 职责 | 源码与验证 |
| --- | --- |
| 应用启动和平台依赖 | [根清单](../../Cargo.toml)固定 NSH 版本。[Gallery 启动器](../../src/bin/fluent-nsh-gallery.rs)使用 Windows 或 AppKit 后端。[独立示例](../../src/main.rs)用于 Windows 上的 Dialog、TextInput 与 Carousel 探针。 |
| Gallery 布局、导航、设置 | [Gallery 根组件](../../src/component_gallery.rs)保留样例状态，[导航](../../src/gallery_navigation.rs)处理 320 DIP 停靠及浮层、48 DIP 图标栏、可展开的 Basic input 分组、搜索和历史，跨宽度断点保留页面状态。[设置](../../src/gallery_settings.rs)及[窗口材质](../../src/gallery_backdrop.rs)控制主题和平台回退。用[导航探针](../../scripts/windows/smoke_navigation_windows.py)验证。 |
| 组件样式与受控状态 | [按钮和选择控件](../../src/controls.rs)、[表单](../../src/form.rs)、[输入](../../src/text_input.rs)及[单选 Combobox](../../src/combobox.rs)。反馈表单的接线在[表单样例](../../src/form_demo.rs)，用[控件探针](../../scripts/windows/smoke_controls_windows.py)和[表单探针](../../scripts/windows/smoke_form_windows.py)验证。 |
| 弹窗、动效和无障碍 | [Dialog](../../src/dialog.rs)、[Carousel](../../src/carousel.rs)与[辅助功能选项](../../src/accessibility.rs)。[三组件探针](../../scripts/windows/smoke_windows.py)覆盖原生交互及预览模式，[统一 Gallery 探针](../../scripts/windows/smoke_unified_windows.py)覆盖跨组件焦点。 |
| 图标和设计参考 | [图标查找](../../src/icons.rs)、[图标浏览器](../../src/gallery_icons.rs)和[生成脚本](../../scripts/generate_icons.py)。[Fluent token 快照](../../design/fluent-tokens.json)供组件样式参考。 |

历史行为和视觉夹具可从 [GPUI 迁移档案](../migration-from-gpui.md)查阅。平台与主题的验证结果见 [Windows 验证记录](../validation-windows.md)。
