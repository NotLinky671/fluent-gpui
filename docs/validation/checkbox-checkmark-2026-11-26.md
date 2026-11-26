# Checkbox 选中勾号验证记录

## 问题与结果

Windows Gallery 的选中勾号比 Fluent 2 参考图更宽、线条更细。旧实现将通用 20px regular 图标缩小到指示器尺寸。默认 16px 外框现用 `Checkmark12Filled`，大号 20px 外框现用 `Checkmark16Filled`，分别按 12px、16px 绘制。禁用的选中项使用同样的字形，并取禁用前景色。[Fluent React Checkbox 渲染逻辑](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/react-components/react-checkbox/library/src/components/Checkbox/useCheckbox.tsx)

公开 API、布局尺寸和交互逻辑沿用原实现。默认与 `Small` 共用 16px 外框，`Large` 使用 20px。菜单和徽标继续使用通用 `FluentIcon::Checkmark`，Radio 和 Switch 分别绘制自己的指示器。两张资产的更新方式见[图标专题](../subsystems/icons.md)，三态行为与无障碍范围见[原 Checkbox 验证记录](checkbox-fluent2-2026-11-26.md)。

## 验证记录

基准是 `2a46645345235766f0d155a5eaf69ef71496238e`。测试在 Windows x64 10.0.26200、rustc 1.98.0（`88d9e12ae`）、150% 缩放（144 DPI）下执行。原生截图使用 GPUI 的 Windows 默认渲染器和系统字体 Segoe UI Variable，启用 reduced motion。

改动前原生 `checkbox-checked` 截图的 SHA-256 为 `8fec0d5d04b69378f48e7dc84a70920db5851bbdc0d42f16301681aab42ceb53`，与旧基线一致。150% 下，默认复选框的外框宽 24 个物理像素。对用户参考图和原生截图使用相同的红通道阈值（≥ 120），旧勾号宽 14px，覆盖 25 个像素；新勾号宽 12px，覆盖 42 个像素；参考图宽 12px，覆盖 34 个像素。覆盖面积取决于抗锯齿与栅格化。截图用于比较大小和笔画观感，官方 SVG 是字形来源。

改动前后的原生 PNG 对照仅在指示器内出现超过 3 的通道差异。`checkbox-checked` 有 66 个像素超差（0.244%）。新增 `checkbox-checkmark` 夹具覆盖默认、大号、禁用默认、禁用大号，四个指示器分别有 66、84、61、77 个像素超差。两个夹具均超过 0.1% 的仓库阈值，旧图可触发视觉回归；本次只更新了对应的两张浅色基线。在深色和高对比度窗口中也人工复核了四种状态。

子代理在同一 GPUI 测试中绘制 Checkbox 和两个相同的 20px 图标，分别验证默认、大号的绘制尺寸与图集项。将 Checkbox 的已选分支临时还原为通用 `Icon` 后，图集项相等，测试失败。恢复逐尺寸 SVG 后测试通过。工作区检查也覆盖已有的三态、回调、焦点与无障碍测试。

用 `node scripts/snapshot-icons.mjs --checkmark-marks` 重新获取两张 SVG，生成文件与仓库资产的 SHA-256 一致。

| 命令或操作 | 结果 | 证据 |
| --- | --- | --- |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 通过 | 3 项测试通过，Windows 浅色夹具共 43 个，见 `baselines.log` |
| `cargo fmt --all --check` 与 `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 | `fmt.log`、`clippy.log` |
| `cargo test --workspace --locked` | 通过 | `fluent-components` 440 项通过，含勾号图集回归，见 `tests.log` |
| `cargo doc --workspace --no-deps --locked` | 通过 | `docs.log` 保留了既有的两条私有项链接警告 |
| `cargo deny check` | 通过 | `deny.log`，使用相同规则的工作区临时配置写入公告数据库 |
| `cargo run -p xtask --locked -- gen-tokens --check` 与 `cargo run -p xtask --locked -- gen-icons --check` | 通过 | `tokens.log`、`icons.log` |
| `cargo xtask gen-icon-catalog --check` 与 `cargo xtask gen-icons-all --check` | 通过 | `gen-icon-catalog.log`、`gen-icons-all.log` |
| `cargo xtask tasks --check` | 通过 | `tasks.log`，本地规格和任务入口已同步 |

日志与临时原生截图在工作区 `target/checkmark-verification/`。本次原生验证在 Windows 150% 下完成，其他系统与缩放比例未实拍。此次本地提交包含经过验证的组件、夹具、两张 PNG、资产与说明。
