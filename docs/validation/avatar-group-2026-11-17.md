# AvatarGroup：Fluent 2 排布与溢出面板（2026-11-17）

## 需求

用户要求按 <https://fluent2.microsoft.design/components/web/react/core/avatargroup/usage> 实现 AvatarGroup，完成后提交。设计页是客户端渲染，规格以 Fluent UI React `@fluentui/react-avatar` 的 `useAvatarGroupStyles.styles.js`、`useAvatarGroupPopoverStyles.styles.js`、`renderAvatarGroup`、`partitionAvatarGroupItems` 为准；参考图四张：spread、stack、pie 三片、spread + “+3” 打开的面板。

## 改了什么

| 层 | 文件 | 内容 |
|---|---|---|
| 规格 | `crates/fluent-core/src/spec/avatar_group.rs`（新） | `AvatarGroupLayout`（Spread / Stack）、`AvatarGroupSpec`（step / overlap / separator / trigger / panel / entry_size）、`group(theme, size, layout)`、`partition(total, max_inline_items)` |
| 组件 | `crates/fluent-components/src/avatar_group.rs`（新） | `AvatarGroup` builder（`layout` / `size` / `max_inline_items` / `label` / `default_open`）、spread 行、stack 行与分隔环、“+N” 触发器、`Popover` 面板与成员行 |
| 导出 | `crates/fluent-components/src/lib.rs`、`crates/fluent-ui/src/lib.rs` | `avatar_group` 模块、`AvatarGroup`、`AvatarGroupLayout` |
| Avatar 访问器 | `crates/fluent-components/src/avatar.rs` | `name()` 与 `avatar_shape()`：面板行要名字，stack 分隔环要跟着头像形状圆角 |
| 图库 | `crates/fluent-gallery/src/fixtures.rs`、`src/main.rs`、`src/sections/controls.rs` | 新夹具 `avatar-group-spread` / `avatar-group-stack` / `avatar-group-overflow`；controls 头像区补一行三组（spread / stack / `max_inline_items(3)` 默认展开） |
| 文档 | `docs/subsystems/avatar.md`（加 AvatarGroup 一节）、`docs/subsystems/README.md`、`docs/a11y-checklist.md`、两个 README | 数值表、分区规则、无障碍契约、pie 差异与未验证项 |
| 动画规格 | `crates/fluent-core/src/spec/motion.rs` | `DURATION_SURFACE_REVEAL`、`surface_reveal_opacity`、`surface_reveal_offset`：把已测量的菜单淡入曲线提成通用锚定表面入口，附 1 项单测 |
| 动画实现 | `crates/fluent-components/src/motion.rs` | `surface_reveal(container, key, generation, ...)`：keyed state 记录 (generation, 起点)，按进度淡入并下移 4px，reduce-motion 与已完成时原样返回 |
| 复用与接线 | `crates/fluent-components/src/menu/render.rs`、`crates/fluent-components/src/avatar_group.rs` | 菜单的 `reveal` 改为调用同一实现（行为与像素不变，菜单的 reveal 测试仍通过）；组把面板包进 `surface_reveal`，并在 keyed state 里把 `bool` 换成 `OpenState { open, opens }`，每次打开 `opens += 1` 作为动画 generation |

## 布局与数值

- **spread**：相邻头像的圆心间距由头像直径决定——<20 → `spacingHorizontalS`(8)、<32 → `MNudge`(10)、<64 → `L`(16)、其余 `XL`(20)。
- **stack**：重叠量 <24 → `XXS`(2)、<48 → `XS`(4)、<96 → `S`(8)、其余 `L`(16)，所以后一个头像压在前一个上面，间距是负值。每个头像带一圈 `colorNeutralBackground2` 分隔环，环宽 <56 → `thin`(1)、<72 → `thicker`(3)、否则 `thickest`(4)——与上游 `separator` 同步增长。
- **“+N”**：直径与头像相同，边框 <36 → `thin`、<56 → `thick`、<72 → `thicker`、否则 `thickest`，字号与行高按头像档位取（与 Avatar 同一张表）。它与头像同一节奏，所以跟在前一位后面时补一个 `spacingHorizontal` 的左边距（上游把 `groupChildClassName` 也 merge 到 `triggerButton`）。
- **面板**：宽 220，最小高 80、最大高 220，内边距 8，行内边距 4，行内头像与名字间距 8；行内头像取组头像直径的一半再向下取档（16/32/64/128 → 16/16/32/64）。
- **分区**：保留最后 `max_inline_items - 1` 位内联，较早的成员进面板，最后一个名额给触发器。6 位 / 上限 5 → 4 内联 + 面板 2；7 位 / 上限 5 → 4 内联 + “+3”；不超过上限 → 没有触发器。`max_inline_items < 2` 按 1 处理，不会 panic。

## 展开动画

用户看完溢出面板的基线图后要求“给这个展开加一个动画”。面板原来是瞬间出现的，这里补一段入场动画：

| 项 | 取值 | 依据 |
|---|---|---|
| 时长 | 350ms | `DURATION_MENU_REVEAL` 的同一次测量（Fluent 文档菜单录屏） |
| 透明度 | `1 - (1 - p)^4` | 四次方 ease-out，录屏采样误差 <5% |
| 位移 | `-4 * (1 - opacity)` | 首帧比静止位置高 4px，与淡入同一曲线收尾 |
| 尺寸 | 不变 | 录屏中面板宽高、左右边与顶边全程不动，是淡入不是生长 |
| 重放 | 每次打开 | 面板只在打开时挂载，故用 `opens` 计数作为 generation |
| 减少动态 | 立即到终态 | `cx.reduce_motion()` 时不进入动画 |
| 关闭 | 无动画 | `Popover` 关闭时把面板摘出元素树，没有退场挂载点 |

实现上把菜单的 reveal 抽成 `crate::motion::surface_reveal`，菜单与面板共用；曲线留在 `fluent_core::spec::motion`，组件层不写数字。像素证据：用一次临时补丁（`FLUENT_GALLERY_SCREENSHOT_FRAMES`，已还原）从 `avatar-group-overflow` 夹具逐帧导出：第 0 帧面板全透明、第 1 帧约 0.8 透明度且位置略高、第 4 帧与既有基线**逐字节相同**（sha256 `6ea6141e…`），说明动画结束后基线无需重录。33 张基线仍全绿。

## 与上游的差异

1. **不实现 pie**。上游 `pie` 用 CSS `clip-path` + `scale(0.5)` 把 64px 头像切成半圆和两个象限；GPUI 的 `ContentMask` 只有矩形裁剪，没有路径裁剪与遮罩。放大参考图确认上游是「整张图被硬切」，没有可用的近似形状：画半圆会多出上游没有的接缝，所以直接不提供这个 layout，并在文档里记为缺口。
2. **面板行头像是半尺寸**。上游 `AvatarGroupPopover` 的条目默认 32px，不分组长；这里按参考图（64px 组、行内头像明显更小）取组直径的一半，128px 组会画 64px 的行。
3. **溢出面板没有焦点陷阱**。面板里只有静态文本行、没有可聚焦控件；`Popover` 的陷阱在没有可聚焦子项时会把焦点困在面板容器（容器不在 Tab 序列里）。键盘用户可在触发器上按 `Esc` 关闭，但 `Tab` 会离开面板且不关闭它。
4. **没有悬停提示**。上游组会给每个头像挂 `Tooltip` 显示全名；本次只给触发器 `aria_label`，头像自己的 `role=Image` 名称已带全名。

## 行为测试（`crates/fluent-components/src/avatar_group/tests.rs`，9 项）

| 测试 | 断言的可观察结果 |
|---|---|
| `the_spread_layout_leaves_the_upstream_gap_between_discs` | 64px 组四人，圆盘依次落在 0 / 84 / 168 / 252（间距 20） |
| `the_stack_layout_overlaps_the_discs` | 64px 组四人，间距 56（重叠 8），每个头像带分隔环 |
| `a_group_at_the_limit_has_no_overflow_trigger` | 5 位 / 上限 5：5 个圆盘、没有触发器、没有面板 |
| `seven_members_keep_four_inline_and_overflow_three` | 7 位 / 上限 5：4 个圆盘 + “+3” 触发器（64px、3px 边框），组名 “7 people” |
| `the_trigger_opens_a_panel_listing_the_hidden_members` | 点开后 1 个 `List` + 3 个 `ListItem`，行内三个 32px 头像 |
| `a_press_outside_the_panel_closes_it_again` | 面板外按下后 `List` 节点消失 |
| `the_overflow_panel_fades_in_when_it_opens` | 首帧面板已按最终尺寸布局但 alpha <0.01；120ms 时 0.5<alpha<0.99 且高度不变；400ms 后 alpha=1.0，且起点比静止位置更高 |
| `reopening_the_panel_plays_the_fade_again` | 首次展开走完动画；点外部关闭后再次点开，首帧又回到 alpha <0.01 |
| `reduce_motion_opens_the_panel_without_a_fade` | 开启减少动态后点开，面板首帧 alpha 即为 1.0 |

规格单测 11 项：spread 四档断点、stack 四档负间距、分隔环随尺寸增长、触发器边框四档、触发器字号/行高、行内头像半尺寸、面板固定尺寸（宽 220 / 高 80–220）、不超上限不分区、超一位移两个进面板、保留最新成员、退化输入（0 位、上限 0/1）不 panic。

## 像素基线

新增 `light-avatar-group-spread`（600×150）、`light-avatar-group-stack`（480×150）、`light-avatar-group-overflow`（660×450，默认展开面板）。三张均以 `FLUENT_GALLERY_REDUCE_MOTION=1`、light 外观生成，`fixtures_match_baselines` 通过；组基线把基线总数推到 33。

## 未验证

- 真实屏幕阅读器朗读 `Group` / `List` / `ListItem` 与 “+N more” 的组合语义。
- 深色与高对比度下的分隔环、触发器边框对比度（取上游 token，未逐对测量）。
- 超过 220 高的面板滚动（只有上限与内边距，没有真实长列表的滚动条基线）。
- RTL：布局没有镜像，`+N` 仍挂在尾部。
- 动画只在无头测试时钟与 1.5× 截图下看过：真机 60Hz/120Hz 的观感、以及低端机掉帧时的插值没有逐帧测量。
- 没有退场动画（见上表）。

## 验证记录（最终）

- 被测版本：`3ab0e9972f2a60ac4437e9abb7be4f854d53761c` + 本主题未提交改动。环境：Windows / `x86_64-pc-windows-msvc`，`rustc 1.98.0 (88d9e12ae 2026-08-18)`、`cargo 1.98.0 (797e8a9bc 2026-08-05)`，浅色主题 100%。

| 命令 | 结果与证据 |
|---|---|
| `cargo test -p fluent-core --lib spec::avatar_group --locked` | 通过，11 passed |
| `cargo test -p fluent-components --lib avatar_group --locked` | 通过，9 passed |
| `cargo test -p fluent-core --lib spec::motion --locked` | 通过，11 passed（含新增的 `a_surface_reveals_on_the_measured_menu_ramp`） |
| `cargo test -p fluent-components --lib menu::reveal --locked` | 通过，1 passed（菜单改走共享实现后行为未变） |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 通过；33 张 Windows / light 基线全绿 |
| `cargo fmt --all --check` | 通过，exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 通过，exit 0 |
| `cargo test --workspace --locked` | 通过，exit 0 |
| `cargo doc --workspace --no-deps --locked` | 通过，exit 0，0 warning |
| `cargo deny check` | 通过，exit 0。收尾时新发布的 `RUSTSEC-2026-0543`（`chrono` 不再维护，经 vendored `gpui-base` / `gpui-pre` 进入依赖树，无安全升级路径）让告警检查失败；按 `deny.toml` 既有做法在 `ignore` 里逐条登记该编号，未关闭整类 `unmaintained` |
| `cargo xtask gen-tokens --check` / `cargo xtask gen-icons --check` | 生成物 up to date |

## PR 记录

### 问题与结果

- 问题：仓库只有单人头像，没有 AvatarGroup；Fluent 2 的组排布（spread / stack / 溢出面板）完全缺失。
- 修改前 → 修改后：无 → `AvatarGroup::new().layout(Spread|Stack)`，可选 `max_inline_items` 触发 “+N” 与浮层成员列表；`Avatar` 新增两个只读访问器供组复用。
- 兼容性：只有新增（新模块、新导出、`Avatar` 两个 `&self` 方法），没有改动既有签名。
- 范围与跳过：pie 不做（GPUI 无路径裁剪，见差异 1）；无悬停提示；面板无焦点陷阱。未动 Badge/CounterBadge 的并行改动。唯一与本主题无关的改动是 `deny.toml` 里登记 `RUSTSEC-2026-0543`，否则全工作区的 `cargo deny check` 会因新公告失败。
- 动画（后续提交）：`AvatarGroup` 的溢出面板改为淡入 + 4px 落位；菜单的 reveal 抽到 `crate::motion::surface_reveal` 共用，菜单像素与测试不变；新增 3 项窗口测试与 1 项规格测试。
