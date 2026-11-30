# Dialog 开合动画验证（2026-11-27）

## 问题与结果

- 基于 `08eed43`。上一提交实现了打开时的中心缩放和淡入。关闭首帧会直接卸载卡片和遮罩。本次补齐 250 ms 退场，并将开合统一到一条可反向的时间轴。
- 在官方 Fluent UI React v9 Default Story 读取实际 Web Animations 关键帧。卡片入场从 0.85 缩放到 1，透明度从 0 到 1，使用 `cubic-bezier(0,0,0,1)`。退场数值反向，使用 `cubic-bezier(0.8,0,0.78,1)`。遮罩独立执行 `cubic-bezier(0.33,0,0.67,1)` 淡入淡出。两层每个方向均为 250 ms。[Default Story](https://storybooks.fluentui.dev/react/iframe.html?id=components-dialog--default&viewMode=story) · [卡片源码](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-dialog/library/src/components/DialogSurfaceMotion.ts) · [遮罩源码](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-dialog/library/src/components/DialogBackdropMotion.ts)
- 普通、警报和非模态 Dialog 共用开合进度。关闭首帧即释放焦点、指针、Tab 和 AX 模态隔离，卡片保留到退场结束。途中反向从当前可见进度继续。开启 reduced motion 会立即完成当前动画。保持组件挂载并用 `open` 驱动，即可完成退场。
- 核对同类宿主。Dialog 和 AlertDialog 复用 gpui-base 布局。非模态路径没有遮罩。Sheet 有自己的滑动和焦点归还时机。Carousel 复用 `Inert`，工作区测试覆盖该调用方。[子系统说明](../subsystems/overlays.md)

## 验证记录

使用 08eed43 加本次提交的差异。环境为 Windows 11 build 26200、x86_64、rustc 1.98.0。原生采样使用 Fluent Gallery、亮色、150% DPI、Segoe UI Variable Text，截图为 1350×960 像素。

| 命令或原生操作 | 结果 | 证据 |
| --- | --- | --- |
| `cargo test -p fluent-components -p fluent-core --lib dialog --locked` | 通过 | 57 条组件测试、4 条 spec 测试。覆盖独立曲线、退场终点、反向首帧、运行时 reduced motion、三种宿主的退场焦点与模态释放。 |
| `cargo fmt --all --check` 与 `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 | 格式与 Clippy 无错误。 |
| `cargo test --workspace --locked` | 通过 | 组件 483 条、核心 198 条，余下工作区套件也通过。 |
| `cargo doc --workspace --no-deps --locked` | 通过 | 现有 `AllEntry → BLOB`、`carousel → crate::inert` 私有链接警告。 |
| `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check` | 通过 | 派生文件与输入一致。 |
| `cargo deny check` | 通过（离线库） | 默认缓存锁受限，隔离缓存在线更新报 SChannel `SEC_E_NO_CREDENTIALS`。用 RustSec 快照 `d1fe6ac`（2026-11-21）离线检查通过，保留既有依赖警告。 |
| 重建并核对 vendor 补丁 | 通过 | 用 [vendor 导出器](../../scripts/vendor-patches.py) 重建 gpui-base 和 gpui-pre，对比分别 212 和 104 个文件。 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 通过 | Windows 像素基线 3 条通过。 |
| Windows Gallery 打开普通 Dialog，再按 Escape | 通过 | 入场采样宽 878 → 900 px。退场采样宽 900 → 848 px，遮罩区域灰阶 154 → 227，随后还原为 255。退场中仍能看到标题及按钮一起缩小，触发按钮已重新取得焦点。记录从输入采样，用于观察时序。 |

定向破坏：把退场曲线从 `accelerate_min` 改成 `decelerate_mid` 后，125 ms 时卡片透明度约 0.110，曲线测试失败（期望约 0.811）。移除非模态子 Dialog 的 inert 焦点检查后，嵌套退场焦点测试失败。还原后两条测试通过。

原生动态采样覆盖 Windows 亮色普通 Dialog。其余平台、其他主题的动态效果，以及读屏器实际播报未验证。同步了中英文 README、子系统和 vendor 说明。验证记录随本次提交保存。

## 后续修正：按钮字形与表面同步缩放

修复基于 `e47dc45`。最终复验使用 `d2315cbde5f33add483e4569c57582225f759635` 加字形修复和独立的 Gallery Paint FPS 改动，在全新的 Cargo 构建目录重新编译。GPUI 回放缩放时已缩放字形的绘制边界，原实现又把同一个缩放乘进字形矩阵。着色器因此把文字的位置和尺寸再次缩放。现在将字形自身的矩阵换算到已缩放的坐标系，同步修正单色和亚像素字形。[GPUI 回放](../../vendor/gpui-pre/src/scene.rs)

在同一台 Windows 机器上以 150% DPI、亮色、Segoe UI Variable Text 点击 Open dialog。文字中心用像素亮度差加权，以各自按钮左边缘为 0%、右边缘为 100%。35 ms 以输入释放为起点，采样时的按钮宽度修复前为 129 px、修复后为 127 px。

| 文字 | 修复前 35 ms | 修复后 35 ms | 稳态 |
| --- | ---: | ---: | ---: |
| Save | 24.33% | 49.00% | 49.15% |
| Cancel | 36.61% | 49.35% | 50.19% |

回归测试在同一个 Dialog 按钮内放置旋转图标。GPUI 测试平台可栅格化图标，图标与单色文字走同一种绘制图元。测试对比入场中与稳态时图元角点相对按钮的位置，旧实现测试失败，修正后通过。定向测试通过 58 条组件测试和 4 条 spec 测试。[回归测试](../../crates/fluent-components/src/dialog/tests.rs)

格式、Clippy、工作区测试、rustdoc、token 与图标生成校验、vendor 补丁重建及 Windows 像素基线均通过。工作区通过 484 条组件测试、198 条核心测试和其余套件，Windows 像素基线通过 3 条。rustdoc 保留上表两条既有警告。依赖审计使用离线 RustSec 快照 `d1fe6ac`（2026-11-22）通过。

原生采样覆盖 Windows 普通 Dialog 的入场和 Escape 退场。独立构建验证后，重新构建默认的 Gallery 可执行文件，并取消 `FLUENT_GALLERY_SECTION`、滚动到完整 Gallery 的 Open dialog 入口复测。最初复测在 127 ms 采样到 Save 和 Cancel 的文字中心分别为 48.90% 和 50.28%。独立构建复验在完整 Gallery 的 126 ms 采样到 48.99% 和 50.05%，Dialog 单分区的 35 ms 采样到 49.46% 和 50.64%。两次复验的稳态均为 49.15% 和 50.19%。截图与日志保存在本机 `target/nov29-main-verify/`。其他平台和主题的动态效果未验证。
