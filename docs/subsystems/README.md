# 子系统导航

通用要求见[工程规范](../code-standards.md)，公开能力与限制见[项目说明](../../README.zh-CN.md)。按任务选择入口并核对当前代码与测试。

| 职责 | 源码与验证 |
| --- | --- |
| 应用启动、主题及窗口 | [根清单](../../Cargo.toml)固定 NSH 版本。[主题 API](../../src/theme.rs)绑定应用外观并提供配色。[窗口 API](../../src/window.rs)封装 Windows 和 AppKit 启动、标题栏、材质与回退。[Gallery 启动器](../../gallery/src/main.rs)和[独立示例](../../gallery/src/bin/fluent-nsh.rs)使用公开 API。 |
| 导航与 Gallery | [NavigationView](../../src/navigation_view.rs)实现通用侧栏、展开收起、三档布局、搜索及返回交互。[Gallery](../../gallery/src/component_gallery.rs)持有示例状态，[导航接线](../../gallery/src/gallery_navigation.rs)提供分组、路由和历史，[设置页](../../gallery/src/gallery_settings.rs)调用主题及窗口 API。内容区在停靠和紧凑图标栏布局从圆角边框内沿起填充，描边直接叠在窗口底色上。浮动侧栏与下拉菜单使用 [共享窗口内 Acrylic](../../src/material.rs) 模糊窗口内内容并叠加着色和细颗粒，系统关闭透明效果和高对比度时各用相应实色。用[导航探针](../../scripts/windows/smoke_navigation_windows.py)验证布局、材质和边线，用[Button 探针](../../scripts/windows/smoke_button_windows.py)验证示例、剪贴板及源码区的 UI Automation 展开状态。 |
| 组件样式与受控状态 | [Button 参数与状态矩阵](../controls/button.md)、[按钮和选择控件](../../src/controls.rs)、[表单](../../src/form.rs)、[输入](../../src/text_input.rs)及[单选 Combobox](../../src/combobox.rs)。反馈表单的接线在[表单样例](../../gallery/src/form_demo.rs)，用[控件探针](../../scripts/windows/smoke_controls_windows.py)和[表单探针](../../scripts/windows/smoke_form_windows.py)验证。[DropDownButton](../controls/drop-down-button.md)复用 Button 外壳，Fluent 提供受控开合和轻关闭，菜单表面与阴影共用入场位移和退场时长，NSH 提供弹层、菜单项和键盘导航，可用[独立探针](../../scripts/windows/smoke_drop_down_button.py)验证。[HyperlinkButton](../controls/hyperlink-button.md)在 NSH 原生 Link 上只加外观：链接角色、手型光标与键盘激活由 Link 承担，跳转由 `nsh_core::open_url` 在回调之后执行，因此没有目标地址气泡，可用[独立探针](../../scripts/windows/smoke_hyperlink.py)验证。 |
| 弹窗、动效和无障碍 | [Dialog](../../src/dialog.rs)、[Carousel](../../src/carousel.rs)与[辅助功能选项](../../src/theme.rs)。[三组件探针](../../scripts/windows/smoke_windows.py)覆盖原生交互及预览模式，[统一 Gallery 探针](../../scripts/windows/smoke_unified_windows.py)覆盖跨组件焦点。 |
| 图标和设计参考 | [图标查找](../../src/icons.rs)、[图标浏览器](../../gallery/src/gallery_icons.rs)和[生成脚本](../../scripts/generate_icons.py)。[WinUI 样式规范](../winui-style-guide.md)记录字体、配色、几何和控件基准。[Fluent token 快照](../../design/fluent-tokens.json)供补充查询。 |

历史行为和视觉夹具可从 [GPUI 迁移档案](../migration-from-gpui.md)查阅。平台与主题的验证结果见 [Windows 验证记录](../validation-windows.md)。
