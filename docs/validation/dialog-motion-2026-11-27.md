# Dialog 进入动画（2026-11-27）

## 现象

`Dialog` 打开时卡片与 scrim 直接出现在最终状态：没有缩放，也没有淡入。`crates/fluent-components/src/dialog.rs` 里 `motion`、`animation`、`duration`、`Instant` 四个词在改动前零命中——组件从来没实现过 Enter 动画。

## 上游依据

`@fluentui/react-dialog@9.18.7`：

- `lib/components/DialogSurface/useDialogSurfaceStyles.styles.js` 里**没有任何 transition/animation**。root 是 `position: fixed`、`max-width: 600px`、`border-radius: borderRadiusXLarge`、`box-shadow: shadow64`；backdrop 是 `position: fixed; inset: 0; background-color: colorBackgroundOverlay`；关闭但挂载时两者只加 `pointer-events: none`。
- 动画来自两个 presence 组件：`lib/components/DialogSurfaceMotion.js` 是 `createPresenceComponentVariant(Scale, { outScale: 0.85, easing: motionTokens.curveDecelerateMid, duration: motionTokens.durationGentle, exitEasing: motionTokens.curveAccelerateMin, exitDuration: motionTokens.durationGentle })`；`lib/components/DialogBackdropMotion.js` 是 `Fade` 的变体（`duration: motionTokens.durationGentle`）。
- `@fluentui/react-motion-components-preview@0.15.11` 的 `Scale` 同时跑两个原子：`scaleAtom(outScale → inScale)` 与 `fadeAtom(0 → 1)`，`animateOpacity` 默认 `true`；`Fade` 默认 `curveEasyEase`。
- `@fluentui/react-motion@9.16.6` 的 `motionTokens`：`durationGentle = 250`，`curveDecelerateMid = cubic-bezier(0,0,0,1)`，`curveAccelerateMin = cubic-bezier(0.8,0,0.78,1)`，`curveEasyEase = cubic-bezier(0.33,0,0.67,1)`。

本仓库 `crates/fluent-tokens/src/generated.rs` 已有同值曲线（`decelerate_mid`、`accelerate_min`、`easy_ease`），所以只补一个时长常量。

## 改法

| 层 | 改动 |
| --- | --- |
| token | 无（曲线已存在） |
| spec | `crates/fluent-core/src/spec/motion.rs` 加 `DURATION_GENTLE = 250ms`；`crates/fluent-core/src/spec/dialog.rs` 加 `DIALOG_ENTER`（= gentle）、`DIALOG_ENTER_SCALE = 0.85`、`enter_progress`、`enter_scale`、`enter_opacity`、`scrim_at` |
| vendor | `vendor/gpui-pre/src/scene.rs` 加 `Scene::replay_scaled`、`Primitive::scaled_and_clipped` 与 `scale_point/bounds/corners/edges`；`vendor/gpui-pre/src/window.rs` 加 `Window::paint_with_scale` |
| 组件 | `crates/fluent-components/src/dialog.rs` 加 `DialogEnter`、`Scaled` 元素、`dialog-enter-<id>` keyed 时间戳，卡片按 `enter_scale`/`enter_opacity` 包装，scrim 按 `easy_ease` 单独淡入 |

缩放落在绘制期而不是布局期，因为 GPUI 的布局元素没有 transform：`Transformation` 只存在于 `vendor/gpui-pre/src/elements/svg.rs`。`Scaled` 的 `prepaint` 用 `Window::prepaint_with_copy`（禁用该子树的 view 缓存），`paint` 用 `Window::paint_with_scale` 把闭包画出的图元按 `bounds.center()` 缩放后重放；命中区、Tab 顺序与 AX 树都在布局期决定，因此不受影响。透明度不能复用 `Window::with_element_opacity`（crate-private），改由子元素 `.opacity()` 承担，效果相同。

起始时刻存在 window keyed state，重绘不重启；关闭时清空该记录，下次打开重新计时；`cx.reduce_motion()` 为真时不建记录，直接以最终尺寸绘制。

## 回归

`crates/fluent-components/src/dialog/tests.rs`，探针读 `painted_quads()`（按 `scale_factor` 归一），800×600 窗口、卡片最终 600×164：

| 测试 | 断言 |
| --- | --- |
| `the_surface_grows_in_from_the_fluent_out_scale` | 首帧宽 510 ± 1.5（= 600 × 0.85）、alpha < 0.01、无 scrim；125ms 时宽与 alpha 都严格在两端之间；再 200ms 后 600 ± 1、alpha 1、scrim alpha 0.4 |
| `the_scrim_rides_its_own_curve_not_the_surface_one` | 125ms 时 scrim ≈ 0.2 ± 0.03（0.4 × easyEase(0.5)），同一帧卡片 alpha > 0.8（decelerateMid(0.5) ≈ 0.89） |
| `a_repaint_does_not_restart_the_growth` | 同一时刻连画多帧，宽度不变；150ms 后继续收缩到终点 |
| `closing_and_reopening_grows_the_surface_again` | 关闭再打开，首帧又回到 510 |
| `reduced_motion_opens_at_full_size` | `reduce_motion` 下首帧就是 600 / alpha 1 / scrim 0.4 |

实测（临时探针，已删除）：首帧 `(x, y, w, h) = (145, 230, 510, 139)`、alpha 0；125ms `(105, 219, 590, 161)`、alpha 0.89、scrim 0.2；落位 `(100, 218, 600, 164)`、alpha 1、scrim 0.4。测试时钟不会自行前进（连画 5 帧 delta 全为 0），所以 125ms 精确对应 progress 0.5。

两条既有测试因为"打开首帧不是最终尺寸"需要先推进时间：`a_card_never_widens_past_a_narrow_window`（否则按圆角找卡片会因圆角被缩而落空）与 `a_non_modal_dialog_paints_below_an_open_modal`（否则 scrim alpha 还是 0）。

## 破坏证据

`target/breakage_dialog_motion.py`，逐条改坏、只跑受影响的测试、`finally` 还原并 `os.utime`：

| 破坏 | 结果 |
| --- | --- |
| 不包 `Scaled`（无动画） | 生长、重开两条 RED |
| scrim 改用卡片曲线 | 曲线分离 RED |
| 忽略 `reduce_motion` | 减少动效 RED |
| 去掉 `slot.is_none()`（每帧重启） | 重绘重启 RED |
| 关闭时不清记录 | 重开 RED |
| `paint_with_scale` 里直接画 | 生长 RED |
| `replay_scaled` 传 `1.0` 代替 `factor` | 生长 RED |

第七例第一次写错方向（只改四边形的圆角缩放，而 bounds 在 match 之后统一缩放），测试仍 GREEN，说明"圆角坏了但尺寸对"不是这条测试能看见的；改成让 `replay_scaled` 整体按 1.0 重放才真正复现"没有缩放"。

## 检查

| 命令 | 结果 |
| --- | --- |
| `cargo test -p fluent-components --lib dialog::tests --locked` | 49 passed |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 |
| `python scripts/vendor-patches.py` | 见下 |

`cargo clippy -p gpui-pre --all-targets` 会因 vendored 测试资源缺失而失败（`include_bytes!("../examples/image/exif-orientation-rotate-180.jpg")` 等），这是 vendored 包未携带测试资源的既有环境问题，工作区矩阵不带 `-p gpui-pre`。

vendor 补丁：本机 `scripts/vendor-patches.py` 在 `tempfile.TemporaryDirectory` 清理时被沙箱拒绝 chmod（`[WinError 5]`），残留的 `target/vendor-patch-check` 目录也删不掉。改用同一份脚本的函数、在 `target/vendor-patch-check-3` 的普通 git 目录里重建并校验：`gpui-base` 未变、`gpui-pre` 更新，104 个文件全部由补丁重建一致。CI 不运行该脚本。

## 未验证

- **退出动画没有实现**：gpui-base 宿主在 `open == false` 时直接返回空 `div()`，卸载即结束。要让退出动画存在，必须让宿主在关闭后继续存活 250ms，期间焦点陷阱、Escape、`Enter → Confirm` 与 AX 模态隔离都会继续生效，属于行为风险，本轮不做，已在 `docs/subsystems/overlays.md` 记为已知缺口。
- **文字是否随缩放**：`painted_quads()` 与 `painted_monochrome_sprites()` 在对话框上都拿不到文本，单测只能验证卡片与 scrim 的几何。文本走的是同一套图元重放（`Primitive::Path` 的顶点与 sprite 的变换矩阵都参与缩放），但没有自动化证据，需要看像素基线或真实窗口。
- **真实窗口的动态观感**：测试用 `advance_clock` 手动推进，帧率、撕裂与实际 250ms 的手感未在原生窗口验证。
- **平台与主题**：只在 web_light 下断言；高对比度与 dark 未覆盖。
