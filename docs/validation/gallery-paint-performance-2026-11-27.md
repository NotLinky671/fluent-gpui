# Gallery 绘制性能验证（2026-11-27）

## 问题与结果

完整 Gallery 的 Dialog 开合在高刷屏上明显慢于单独分区。保持动画时长、组件交互、页面顺序和公开 API 不变：[开发构建配置](../../Cargo.toml#L49)对 `gpui-base`、`fluent-components`、`fluent-gallery` 启用 `opt-level = 2`；[Gallery 渲染入口](../../crates/fluent-gallery/src/main.rs)在指定 `FLUENT_GALLERY_SECTION` 时只构建该分区。完整模式仍构建所有分区，完整模式的提升主要来自开发构建配置。未升级依赖，未引入缓存或虚拟化。更高的优化级别可能增加这些 crate 的编译耗时，本次未测编译速度差异。

## 同机实测

优化前以 `e47dc45` 为基准，优化后应用后来纳入 `73558072659ee4f14f374e6b11738cdf6890e32c` 的性能改动。两边均叠加当时工作区中的 Dialog 字形变换修复和 Paint FPS 徽标，并编入相同的临时 GPUI 计时。表中数值对应这组带计时的同机对照。Windows x64 10.0.26200，rustc 1.98.0，light，150% DPI，165 Hz，窗口客户区 1350 × 960 px。每组点击打开 Dialog 6 次、按 Esc 关闭 6 次；每次统计输入后 250 ms 内的帧。各阶段取所有时间窗内的样本，帧间隔只计算同一次输入后的相邻帧。

| 指标 | 完整 Gallery 优化前 | 完整 Gallery 优化后 | 优化后仅 Dialog |
| --- | ---: | ---: | ---: |
| 帧间隔中位数 / P95 | 15.10 / 16.91 ms | 11.50 / 12.76 ms | 6.10 / 6.60 ms |
| 250 ms 内绘制帧数中位数 | 16.5 | 21.5 | 42.5 |
| 构建元素树和请求布局（中位数） | 5.516 ms | 3.543 ms | 0.285 ms |
| 求解布局及预绘制（中位数） | 4.695 ms | 3.881 ms | 0.204 ms |
| 绘制场景（中位数） | 2.769 ms | 2.353 ms | 0.353 ms |
| 上述 CPU 阶段合计（逐帧后取中位数） | 13.070 ms | 9.892 ms | 0.849 ms |
| 平台 draw 调用（中位数） | 0.433 ms | 0.398 ms | 0.379 ms |

按帧间隔中位数换算，完整 Gallery 约 66 → 87 Paint FPS。这里测的是应用绘制节奏，未单独测量 GPU 完成或实际呈现时间。完整 Gallery 仍超出该屏约 6.1 ms 的刷新预算。若继续优化，可先减少动画帧中与 Dialog 无关的构建和布局，再验证滚动、焦点、无障碍和浮层行为。

本机的计时日志和每轮记录位于忽略目录 `target/gallery-phases-paired-{before,final,dialog}/`；计时、采样与汇总脚本分别为 `target/gallery-frame-trace.ps1`、`target/measure-gallery-paint.py` 和 `target/summarize-gallery-frame-trace.py`。采样后按字节还原临时修改的 GPUI 窗口源码，并重建默认调试可执行文件。

## 最终代码验证

下表记录包含 Dialog 字形变换修复和 Paint FPS 徽标的最终工作区，验证时已移除临时 GPUI 计时。另在独立工作树审核提交 `73558072659ee4f14f374e6b11738cdf6890e32c`，通过格式检查、Cargo 元数据和 Git 差异检查，并单独完成 Gallery 全目标检查、2 项 Gallery 测试及 Windows/light 的 3 项截图基线测试。截图基线首次运行出现 Sheet 的 Cancel 悬停像素差异，父提交也曾出现，复跑通过。原生 Windows 下的完整和仅 Dialog 模式均验证了打开及 Esc 关闭。

| 检查 | 结果 |
| --- | --- |
| `cargo fmt --all --check`、`git diff --check` | 通过 |
| `cargo build -p fluent-gallery --locked`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` | 通过 |
| `cargo doc --workspace --no-deps --locked` | 通过，有 `BLOB` 和 `crate::inert` 的私有项目链接警告 |
| `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check` | 通过 |
| `cargo deny --offline --locked --config <本地配置> check` | 通过。默认公告库路径不可加锁；配置指向工作区副本，使用 2026-11-22 的 RustSec 快照 `d1fe6ac`，未验证更新的公告 |
| 最终无计时程序：完整与单分区模式分别点击打开 Dialog、按 Esc 关闭 | 通过：原生采样确认入退场渐变与关闭后表面消失 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | Windows/light，3 项通过，未更新基线 |

没有添加跨硬件 FPS 门槛，性能变化以旧构建的同机对照验证。发布构建、其他平台及其他设备的帧率未测。完整检查日志留在本机 `target/gallery-performance-checks/`。

## Paint FPS 徽标复验

在 `d2315cbde5f33add483e4569c57582225f759635` 上叠加 Dialog 字形修复和本次 Paint FPS 改动，使用独立 Cargo 构建目录。Windows x64 10.0.26200、rustc 1.98.0、浅色、150% DPI、客户区 1350 × 960 px。普通 Gallery 在窗口绘制时采样最近八个帧间隔，500 ms 无绘制后下一次绘制清空采样，徽标不主动请求绘制。

在完整 Gallery 和 Dialog 单分区分别点击 Open dialog，再按 Escape。各采集 15 张原生画面，确认动画中徽标持续可见且数字随绘制更新。GPUI 测试覆盖采样窗口和空闲后的重置。Windows/light 截图基线套件确认截图路径无徽标造成的像素变化。截图和检查日志位于本机 `target/nov29-main-verify/`。
