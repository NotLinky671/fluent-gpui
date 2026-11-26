# Fluent 2 Combobox 验证记录

## 问题与结果

以 [Fluent 2 Combobox usage](https://fluent2.microsoft.design/components/web/react/core/combobox/usage) 为行为参考。本库原先没有可编辑的选项选择器；现在可以在保留原生编辑器焦点的情况下筛选建议、键盘或指针选择、用复选指示多选、以及提交自由文本。受控选择和弹层只提出变更请求，非受控默认值只在挂载时使用。未改动已有组件的公开 API、依赖版本或 token 快照。

[Combobox 实现](../../crates/fluent-components/src/combobox.rs)、[规格](../../crates/fluent-core/src/spec/combobox.rs)、[行为测试](../../crates/fluent-components/src/combobox/tests.rs)和 [Gallery 示例](../../crates/fluent-gallery/src/sections/controls.rs)分别覆盖组件、主题规格、GPUI 行为和原生示例。复用了 TextInput 的编辑和焦点、Popover 的定位和关闭、FluentRoot 的焦点陷阱遍历；同帧对齐宽度与真实弹层命中记录是 Combobox 专用接线，不改变现有菜单定位规则。同步了 [Combobox 指南](../subsystems/combobox.md)、[焦点](../subsystems/focus.md)、[弹层](../subsystems/overlays.md)、[无障碍清单](../a11y-checklist.md)和中英文 README。

## 验证记录

基准为 `b2a0d2aeefbf4614e4f1fad10e0c30dcc1f4845f`，加本次 Combobox 代码和文档；此前独立工作树基于 `09c1bfa94e1d07b2875693be4a928e95d04c5afa`。环境为 Windows x64 10.0.26200，rustc 1.98.0（`88d9e12ae`）。验证期间采用独立的 Cargo 目标目录，避免旧工作树与刚提交的 Carousel 代码复用不一致的本地 crate 产物。

回归证据：修复前，从筛选 `ban` 按 Enter 已回填 `Banana`，但原生编辑器随后报告一次值未改变的 Change，同项列表重新打开；测试 `arrow_and_enter_choose_a_single_option_and_close` 失败。记录最近观察到的真实值并忽略无变化事件后，回归测试通过。另覆盖了受控打开确认后保留筛选、拒绝受控选择后恢复已接受的值，以及自定义宽度首帧点击列表仍保留焦点。

### 检查结果

- `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo doc --workspace --no-deps --locked` 均通过；其中 Combobox 有 13 项 GPUI 行为测试和 7 项规格测试。
- `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check` 均通过。`cargo deny --locked --config target/combobox-verification/deny.workspace.toml check` 通过；临时配置只将咨询数据库移到工作区可写目录，依赖和审计规则不变。
- `cargo test -p fluent-gallery --features screenshot --test baselines --locked` 通过，未更新既有截图基线。`cargo build -p fluent-gallery --features screenshot --locked` 通过。
- 在 Windows Gallery 原生窗口（150% / 144 DPI，Segoe UI Variable Text）检查了浅色、深色、高对比度的 `640x540` 逻辑像素截图及 `380x540` 的窄窗截图。交互验证：浅色输入 `b` 后用方向键定位 `Banana`，Enter 回填并收起；深色多选点击取消勾选 `Apple`，弹层与输入焦点保持，Escape 收起。窄窗高对比度的自动交互因窗口未取得前台而未验证；静态高对比度截图和窄窗截图均成功。

### 未验证与限制

- 现在发布原生编辑器值/名称、组合框展开状态、列表以及选项选择/禁用状态，未在 Windows Narrator 或 macOS VoiceOver 做读屏回归；原生输入节点没有跨弹层的 active descendant / controls 关系。详见[组件指南](../subsystems/combobox.md)。
- 本次没有更改输入法实现；合成状态有按键保护，未使用真实中文 IME 做组合输入回归。暂未在 macOS、Linux 或其他缩放比例做原生验证；由组件维护者后续补验。

本文随本地 Combobox 提交，未推送。
