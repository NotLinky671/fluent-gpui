# Carousel Default Story 动效验证（2026-11-26）

## 问题与结果

上一版将 Fluent 三次贝塞尔曲线重映射到 360ms，首段仍明显早于用户指定的
[Fluent UI React v9 Carousel — Default](https://storybooks.fluentui.dev/react/?path=/story/components-carousel-carousel--default)。
它不是把同一条曲线放慢：React [传入的默认 duration 为 25](https://github.com/microsoft/fluentui/blob/master/packages/react-components/react-carousel/library/src/components/useEmblaCarousel.ts)，
[Embla 8.6](https://github.com/davidjerleke/embla-carousel/blob/v8.6.0/packages/embla-carousel/src/components/ScrollBody.ts)
用摩擦系数 0.68 和 60Hz 固定步长，先加速、再逐渐减速。

Chrome 实际操作 Story 的上一页箭头，1388px 的一页首个采样位移为 2.7197%，约 6ms 后为 4.3386%；
背景页未获得连续帧，完整参考轨迹由上游递推求得。GPUI 按真实经过时间插值前 72 个步长，最终归一化到精确落位，
同一经过时间的采样值不依赖先前画了多少帧。1200ms 上限是亚像素尾段近似，不是上游的停止条件。快速连续改变目标时仍使用 GPUI 原有的
重定向策略，不继承 Embla 速度。未改其他组件的主题曲线、拖拽支持、静止布局或控件语义。

- 原有公开 `slide_progress(progress, ease)` 保留为调用方提供 easing 的通用 helper；Carousel 自身改用
  [Embla 采样](../../crates/fluent-core/src/spec/carousel.rs#L87) 和[现有行偏移](../../crates/fluent-components/src/carousel.rs#L541)。
- [GPUI 逐帧用例](../../crates/fluent-components/src/carousel/motion_tests.rs#L349) 独立检查起步、中段、长尾、落位与停留；
  循环用例分别验证两侧同时可见的预览及图标裁剪、最后一个动效帧和精确落位帧。减少动效仍直接落位。
- 中英文 README 没有给出 Carousel 的具体时长或采样规则；共享说明在 [Carousel 子系统](../subsystems/carousel.md)。

## 验证环境与回归证据

基准 `09c1bfa94e1d07b2875693be4a928e95d04c5afa`，未提交 Carousel 轨迹、对应测试与文档改动。
Windows 10.0.26200 x64，rustc 1.98.0；原生基线使用本机 Windows/light 夹具，没有重录。

临时仅恢复 360ms 重映射采样器，运行 `cargo test --workspace --locked carousel::motion_tests::the_row_follows_the_default_story_motion_profile -- --exact`，
新用例在 17ms 失败：旧曲线已经移动 118/360px，期望约 10px。随后恢复新采样器，Carousel 专项 46 条组件用例和 12 条 spec 用例通过。

| 命令或原生操作 | 结果与证据 |
| --- | --- |
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 |
| `cargo test --workspace --locked` | 通过；440 条组件、191 条 spec，含新位移断言 |
| `cargo doc --workspace --no-deps --locked` | 通过；既有 `BLOB` 与 `crate::inert` 私有文档链接提示 |
| `cargo deny --offline --locked … check` | 通过；公告缓存为 RustSec `d1fe6ac`（2026-11-22），未刷新在线公告 |
| `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check` | 通过 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 复跑 3/3 通过，未更改基线。首跑仅 Tabs/Breadcrumb 的单项背景出现悬停形状偏差，两个 Carousel 夹具均未偏差。 |

未做逐帧原生录屏对比、跨平台、其他 DPI、不同刷新率下的手感验收；静止原生基线不证明动效手感。
