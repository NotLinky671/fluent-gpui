# Fluent 2 Checkbox 验证记录

## 问题与结果

- 原有 Checkbox 支持两态。此改动增加 `CheckboxState::Mixed`、命名的 `CheckboxGroup` 和键盘焦点环。点击或按 Space 激活半选项时请求选中。Gallery 的全选示例根据子项计算父项状态，并在父项激活时更新所有子项。[Fluent 2 Checkbox 用法](https://fluent2.microsoft.design/components/web/react/core/checkbox/usage)
- `checked`、`default_checked`、`on_change` 继续支持原有调用。可见标签同时用作无障碍名称，只有无可见标签时才使用 `accessibility_label`。多行标签与首行的方框对齐，指针在控件外释放时恢复正常配色。
- 影响范围为 [Checkbox 组件](../../crates/fluent-components/src/selection.rs)、[样式计算](../../crates/fluent-core/src/spec/selection.rs)、[Gallery 选择控件](../../crates/fluent-gallery/src/sections/controls.rs)和公开导出。Radio、RadioGroup、Switch 复用的交互逻辑没有改动，继续由现有工作区测试与选择控件像素夹具检查。用法与限制已同步到[英文 README](../../README.md)、[中文 README](../../README.zh-CN.md)、[无障碍清单](../a11y-checklist.md)和[焦点专题](../subsystems/focus.md)。

## 验证记录

基准为 `15a81a2bd45f850fa25825e926e54c3af95a43fb`，测试针对本记录所在提交的 Checkbox 变更。环境为 Windows x64 10.0.26200、rustc 1.98.0（`88d9e12ae`）、150% 缩放（144 DPI）、系统字体 Segoe UI Variable 与 Microsoft YaHei，使用 GPUI 在 Windows 上的默认原生渲染器。像素检查启用了 reduced motion。

| 检查 | 结果与证据 |
|---|---|
| `cargo test -p fluent-components --lib --locked selection::checkbox_tests` | 通过。13 项 GPUI 测试覆盖点击标签、Space、受控值保留、非受控值更新、禁用、外部释放、键盘焦点环与稳定布局、多行标签首行对齐、三态及分组 AccessKit 语义。 |
| 外部释放的定向回归 | 移除外部释放接线后，`a_press_dragged_outside_does_not_keep_the_pressed_colours` 在描边颜色断言中失败，仍为按下态的 `#4d4d4d`，期望回到 `#616161`。恢复接线后重新编译并通过。 |
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo doc --workspace --no-deps --locked` | 均通过，包含相关的 Radio、RadioGroup、Switch 和 Gallery 测试。 |
| `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check`、`cargo xtask tasks --check` | 均通过。 |
| `cargo deny check` | 使用同一审计策略，把公告数据库放在工作区可写目录，并用 Git OpenSSL 后端更新数据库。advisories、bans、licenses、sources 均通过，保留既有重复依赖和 yanked 警告。 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 通过。首次比较中，未选中夹具的 819 个变化像素（3.033%）都在标签区域，已核对为标签颜色调整。新增了覆盖默认尺寸、大号、长标签及禁用态的[半选基线](../../crates/fluent-gallery/tests/baselines/windows/light-checkbox-mixed.png)。更新这两张 PNG 后，在比较模式下 42 个夹具全部通过，原有选中夹具与基线的 SHA-256 一致。 |
| Windows 原生截图 | 审阅选择控件在浅色、深色和高对比度下的截图，另检查 380 逻辑像素宽的浅色 Gallery，以及深色和高对比度下的半选夹具。 |

## 验证边界

AccessKit 测试检查节点角色、名称、三态值及禁用节点的 Click/Focus 动作。当前调试树不公开原生 disabled 字段，真实屏幕阅读器播报也尚未实测。焦点环绘制在元素外，祖先裁剪溢出时会截断。此轮的原生视觉检查在 Windows 执行。
