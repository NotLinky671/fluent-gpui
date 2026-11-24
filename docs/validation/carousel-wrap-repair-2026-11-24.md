# Carousel 循环滑行修复验证（2026-11-24）

## 问题与结果

| 操作 | 修复前 | 修复后 |
| --- | --- | --- |
| 从第 4 张环绕到第 1 张，中途将 4 张缩为 2 张 | 继续使用旧轨道位置，当前帧没有幻灯片 | 按新页数与有效索引当帧落位 |
| 使用 `.peek(px(24.))`，从末张环绕到首张 | 首张落位后，后继页预览要额外重绘才出现 | 首张与后继页预览同帧落位 |
| 两页循环时分别按上一张和下一张 | 两个方向请求同一索引，上一张也从右侧滑入 | 保留请求方向，到达目标索引时按对应方向滑动 |
| 单页时点击箭头或用键盘激活箭头 | 上一张、下一张都可能上报当前页 | 两个箭头均禁用，指针和键盘都不发切页请求 |
| 六页循环时从第 1 张选第 5 张 | 向前滑四步 | 向后滑两步。两条路线等长时按索引顺序滑行 |

滑行变化位于 [Carousel 组件](../../crates/fluent-components/src/carousel.rs)，公开 API 保持兼容。
检查了组件内的指针、键盘、缩略图、步进标记、受控索引和自动播放入口。样式规格与共享动效 token 无改动。
已同步 [Carousel 说明](../subsystems/carousel.md)、[中文 README](../../README.zh-CN.md) 和 [英文 README](../../README.md)。

## 验证记录

基于 `ce37efa596ab1f67a6bfa343167e0574c600fc38`，包含本次未提交改动。环境为 Windows NT 10.0.26200.0、
`x86_64-pc-windows-msvc`、rustc 1.98.0。日志位于工作区 `target/carousel-wrap-repair-checks/`。

| 命令 | 结果 | 证据 |
| --- | --- | --- |
| `cargo fmt --all --check` | 通过 | 格式检查退出 0 |
| `cargo test -p fluent-components -p fluent-core --lib carousel --locked` | 通过 | 组件 40 条，规格 12 条 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过 | 退出 0 |
| `cargo test --workspace --locked` | 通过 | 642 条通过，1 条忽略 |
| `cargo doc --workspace --no-deps --locked` | 通过 | 退出 0，保留 `AllEntry → BLOB` 和 `carousel → inert` 两条既有私有项链接告警 |
| `cargo deny check` | 失败 | 默认 RustSec 缓存目录只读，无法取得独占锁 |
| `cargo deny --offline --locked --config <临时配置> check` | 通过 | 使用 RustSec 本地快照 `d1fe6ac`（2026-11-21 作者日期），advisories、bans、licenses、sources 全通过。公告覆盖截至该快照 |
| `cargo run -p xtask --locked -- gen-tokens --check` | 通过 | token 生成物一致 |
| `cargo run -p xtask --locked -- gen-icons --check` | 通过 | icon 生成物一致 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 通过 | 3 条通过，含 Windows 浅色主题轮播静态基线 |

[动效回归](../../crates/fluent-components/src/carousel/motion_tests.rs)新增的五个用例在旧实现上全部失败，同组原有 11 条通过。
修复后五个用例全部通过。[键盘回归](../../crates/fluent-components/src/carousel/review_tests.rs)另覆盖单页的两个禁用箭头。

GPUI 用例通过可控时钟验证滑行方向和每帧位置。真实窗口中的动态滑行、其他平台和主题、不同 DPI 及真实读屏行为尚未验证。
