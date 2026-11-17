# 审核修复：Badge / Avatar 的四处缺陷（2026-11-17）

对提交 `cff94af`（`feat(feedback): Fluent Badge and Avatar, from the upstream stylesheets`）的四处审核问题：重复文本的徽标抢同一个无障碍节点、Unicode 姓名让电话号判断越界 panic、圆点里仍画出数字、方形头像的 active 环画成圆形。本文只记录本次改动与可复现证据。

## 1. 同名徽标抢同一个访问节点

**现象**：同一父容器里两个 `CounterBadge::new(7)` 生成同一个 `ElementId`。Debug 下启用无障碍直接 panic（`Duplicate a11y node id`），Release 下第二个节点被静默丢弃。

**根因**：`Badge::render` 与 `CounterBadge::render` 都把显示文本拼进 `ElementId::Name(format!("counter-badge-{label}"))`。`vendor/gpui-pre/src/element.rs` 的 `prepaint` 用父链 + 元素 `id()` 算出 `global_id`，`window/a11y.rs` 的 `can_push` 只按这个 id 去重，因此"文本相同"等价于"节点相同"。

**初次修法（已被下文复审修复替代）**：`FluentRoot` 每帧重置同名计数，三个组件用名称 + 序号区分同名兄弟，另提供显式 id。它能消除同帧重复，却不能保证跨帧或缓存重绘的身份稳定，因而不能作为最终修法。最终身份只依赖元素树位置，见下文。

## 2. `is_phone_number` 在 Unicode 大写字母上 panic

**现象**：`initials("İpek X", false, false)` 报 `start byte index 8 is out of bounds for string of length 7`。

**根因**：`is_phone_number` 先用 `name.to_lowercase()` 得到折叠串，再用折叠串里 `find("ext")` / `find('x')` 的**字节偏移**去切原始的 `name`。"İ"（U+0130）折叠成 "i" + U+0307，长度变化，偏移在原件里越界。

**修法**：查找与切片都改用同一个折叠串（`&lower[..pos]` / `&lower[pos + 3..]`），语义不变。

## 3. 圆点里仍有数字

**现象**：`CounterBadge::new(7).dot(true)` 只把尺寸换成 `BadgeSize::Tiny`，数字仍作为文本子节点传进 `BadgeParts`，6px 圆点里出现迷你 "7"。

**上游依据**（`@fluentui/react-badge@9.4.2/lib/components/CounterBadge/useCounterBadge.js`）：

```js
if ((count !== 0 || showZero) && !dot && !state.root.children) {
    state.root.children = count > overflowCount ? `${overflowCount}+` : `${count}`;
}
```

即圆点永不产生文本子节点，但零计数时圆点仍然渲染（可见性只看有没有子文本）。

**修法**：`text` 在 `dot` 时置空，`label` 在 `dot` 时不再回落到计数；零计数仍渲染圆点；`BadgeParts` 改为只有 `(id, label)` 同时存在才发布 `role=Image` 节点。

## 4. 方形头像的 active 环被画成圆形

**现象**：48px 方形头像圆角 4px，52px 外环圆角却按 `radius.circular` 画成 26px，描边穿过方形头像内部。

**修法**：外环圆角改为 `spec.radius + 环宽`，与头像同心——圆形仍是圆形（24 + 2 = 26），方形是 4 + 2 = 6。

## 回归测试

| 测试 | 断言 |
|---|---|
| `feedback::tests::two_badges_with_the_same_text_each_publish_a_node` | 两个计数 7 + 两个 "New" 发布 4 个 `Image` 节点，`accesskit_id` 两两不同 |
| `feedback::tests::a_counter_dot_paints_no_numeral` | 圆点一个节点都不发布；6px 方块仍然被绘制 |
| `feedback::tests::a_counter_badge_paints_its_number` | 普通计数仍发布 `aria.label = "7"`（防"什么都不发布"的假通过） |
| `avatar::tests::two_avatars_with_the_same_name_each_publish_a_node` | 同名两个头像各发布一个节点，id 不同 |
| `avatar::tests::the_active_ring_follows_the_shape_it_surrounds` | 方形与圆形各一组：`环圆角 = 圆盘圆角 + 环宽`；方形圆角 < 8 且环圆角小于 `radius.circular`；圆形圆盘圆角 > 20 |
| `spec::avatar::tests::a_unicode_capital_does_not_panic_in_the_phone_check` | `İpek X` → `İX`、`İpek Yılmaz` → `İY`、`İPEK` → `İ` |
| `spec::avatar::tests::non_ascii_names_keep_their_own_letters` | `Élodie Durand` → `ÉD`、`Анна Петрова` → `АП`、`Ana María López` → `AL`、`王小明` → 空 |
| `spec::avatar::tests::phone_numbers_are_recognised_after_case_folding` | 五种电话/分机写法都返回空；`Ximena` → `X`、`Ana Ximenes` → `AX` |

## 旧实现上的失败证据

用 `target/evidence_review.py` 把每处生产代码改回旧实现，只跑对应测试：

| 改回 | 结果 |
|---|---|
| 用文本派生 `counter-badge-{label}` | `two_badges_with_the_same_text_each_publish_a_node` FAILED，panic 在 `vendor/gpui-pre/src/window/a11y.rs:452` 的 `Duplicate a11y node id` |
| `is_phone_number` 用折叠串的偏移切原始串 | `a_unicode_capital_does_not_panic_in_the_phone_check` FAILED，panic 在 `crates/fluent-core/src/spec/avatar.rs:700` |
| 外环改回 `tokens.radius.circular` | `the_active_ring_follows_the_shape_it_surrounds` FAILED，断在 `crates/fluent-components/src/avatar/tests.rs` |
| `let text = if false {`（圆点保留数字） | 单元测试**无法**判别：测试平台的文本不进 a11y 树、`render_to_image` 无 headless renderer。改用像素：同一夹具渲染两次（旧/新）逐像素比对，差异 **15 px**，包围盒 `(167,344)-(170,348)`，正是圆点里的 "7"；放大对照见 `target/dot-compare.png`（旧图左、新图右） |

`light-badges-matrix.png` 随之重录，与旧基线的差异同样是这 15 px；其余 29 张基线不变。

## 初次修复检查结果（历史记录）

```text
cargo fmt --all --check                                        exit 0
cargo clippy --workspace --all-targets --locked -- -D warnings  exit 0
cargo test --workspace --locked                                492 passed / 0 failed / 1 ignored
cargo test -p fluent-gallery --features screenshot --test baselines --locked   3 passed（30 张）
```

初次修复未重跑 `cargo doc`、`cargo deny`、`cargo xtask gen-tokens/gen-icons --check` 与图库冒烟；本次复审修复的实际结果见下文。

## 5. 复审：默认身份必须跨帧与缓存重绘稳定

初次修法的全局同名序号仍有两处问题：没有 FluentRoot 时每帧递增；存在 FluentRoot 时，缓存命中的兄弟不 render，后一个兄弟会取得不同的序号。名称参与 key 还会使改名或计数变化替换节点。

最终修法：

- vendored GPUI 的 Drawable 在 request_layout 分配父结构路径 + 直属子序号，保存该位置与子计数，并在 prepaint / paint 恢复；每帧只重置根位置。缓存视图在 prepaint 才重建，也在自己的位置下布局。
- Window::automatic_element_id(namespace) 提供当前位置身份；三个组件通过 identity::at 使用各自 namespace，不包含名称或尺寸，也没有跨组件全局计数。FluentRoot 的 begin_pass 已移除。
- 原有显式 ElementId 机制保持原义。默认身份保证固定结构位置的跨帧稳定；插入、删除或重排时，要让身份跟随业务数据，仍应传 Badge / CounterBadge 的 element_id 或 Avatar::id。

新测试在 crates/fluent-components/src/identity/tests.rs，四个测试均遍历 Badge、CounterBadge、Avatar，读取真实 accesskit_id：

| 测试 | 断言 |
|---|---|
| default_identity_survives_redraw_without_fluent_root | 同一调用点循环创建的两个同名兄弟各有节点，连续完整重绘身份不变 |
| default_identity_survives_name_and_count_changes | 文案和计数从 7 改为 8，节点身份不变 |
| default_identity_survives_a_cached_sibling | 左侧 render 次数不变，右侧宽度 80→81 触发一次重建；后者发布的身份仍属于前一帧 |
| explicit_identity_survives_reordering | 对调两个项目，逐个名称对应的显式身份不变，避免仅比较 ID 集合的假通过 |

旧计数实现上前三个测试均失败。无 Root 连续重绘与文案变化会改变身份；缓存案例在确认左侧命中、右侧重建后，Badge 的 id 从此前两个节点 12318856438412489506 / 5262510270527523325 之外变成 11551353224977871889。最终结构位置实现通过前三项；显式 ID 重排另外验证现有调用方覆盖默认值的能力。

本轮平台为 Windows amd64，rustc 1.98.0 (88d9e12ae 2026-08-18)、cargo 1.98.0 (797e8a9bc 2026-08-05)。上方 492 项是初次修复的历史结果，本轮验证如下：

| 检查 | 结果 |
|---|---|
| cargo fmt --all --check；两个 vendored Rust 文件的 rustfmt --check；git diff --check | 通过 |
| cargo clippy --workspace --all-targets --locked -- -D warnings | 通过 |
| cargo test --workspace --locked | 通过：496 passed / 0 failed / 1 ignored；其中组件 327、核心 144 |
| cargo doc --workspace --no-deps --locked | 通过 |
| cargo xtask gen-tokens --check；gen-icons --check；tasks --check | 通过，39 个本地任务索引一致 |
| Windows screenshot baselines | 通过：3 个测试、30 张 light 夹具比较；未重录基线 |
| FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery --locked | 通过，原生窗口启动并退出 |
| 最终强化的 cargo test -p fluent-components --lib identity::tests --locked | 通过：4 passed，包含逐名称校验显式 ID 的重排断言 |
| cargo deny check | 通过（exit 0）；普通沙箱首次无法锁定 Cargo 公告数据库，扩大访问范围后重跑成功；保留 51 条既有 warning[duplicate]，无 error |

此次变更保留了修复开始前已有的 Unicode、圆点、方形外环修复及其图片，不创建提交。AX 树测试不是实际辅助技术朗读的验证；macOS、Linux 与真实屏幕阅读器本轮未验证。

## 6. 徽标与头像之间没有白色间隔

**现象**：官网头像的 presence 小圆与头像大圆之间露出一圈页面底色，我们的小圆直接贴在大圆上（用户提供的对照图）。

**根因**：`render_badge` 把页面色环画在**徽标直径内部**——外层容器就是 `badge.diameter`，`padding` 只有 `strokeWidthThin`（1px），内层圆盘再减去两侧各 1px。于是状态圆盘只有 26px（应为 28px），间隔挤在徽标自己的 28px 里；`AvatarBadgeSpec.gap` 一直被记录却从未参与渲染，64px 起本该有的 2px 间隔也永远是 1px。

**上游依据**（`@fluentui/react-avatar@9.11.10/lib/components/Avatar/useAvatarStyles.styles.js`）：

```css
/* 头像本体（图片、首字母、图标，以及 active 环）都带同一张遮罩 */
mask-image: radial-gradient(circle at bottom <badgeRadius> <align> <badgeRadius>,
  transparent calc(<badgeRadius> + <badgeGap> - 0.25px),
  white    calc(<badgeRadius> + <badgeGap> + 0.25px));
```

即洞的半径是 `badgeRadius + badgeGap`，露出的是页面底色；徽标圆盘本身仍是 `2 * badgeRadius`。`badgeGap` 在 64px 以下的档位是 `strokeWidthThin`（1px），`large` / `extra-large` 档是 `strokeWidthThick`（2px）。

**修法**：本版 GPUI 没有 mask API，改为在徽标后面先画一圈页面色环：外层直径 = `badge.diameter + 2 * badge.gap`，`padding` = `badge.gap`，定位按 `badge.gap` 向外让开（`bottom/right: -gap`），内层圆盘回到完整的 `badge.diameter`。效果与上游一致的地方：间隔宽度、圆盘直径、贴角位置；不一致的地方：环盖住图片像素而不是真的删掉，且没有上游那 0.25px 的渐变羽化。

**回归**：

| 测试 | 断言 |
|---|---|
| `avatar::tests::the_badge_paints_a_page_gap_as_wide_as_the_fluent_badge_gap` | 96px 头像（徽标 28 / 间隙 2）画 28px 圆盘 + 32px 页面环；40px 头像（12 / 1）画 12px 圆盘 + 14px 环；两者圆盘都要在环里居中 |
| `avatar::tests::a_presence_badge_sits_in_the_bottom_right_corner` | 96px 头像：页面环 32px、圆盘 28px、仍贴右下角（`disc.x + 96 - 28 - 2`） |
| `avatar::tests::an_offline_badge_is_hollow` | 空心徽标是 28px 描边圆盘 |

**旧实现上的失败证据**（`target/breakage_badge_gap.py` 把 `render_badge` 改回"环在直径内部"的写法，只跑 `avatar::tests`）：

| 失败测试 | 报错 |
|---|---|
| `the_badge_paints_a_page_gap_as_wide_as_the_fluent_badge_gap` | `a 28px badge needs a 32px page gap` |
| `a_presence_badge_sits_in_the_bottom_right_corner` | `a 96px avatar needs a 32px badge gap` |
| `an_offline_badge_is_hollow` | `an offline badge must be a stroked 28px disc` |

**基线与原生**：`light-avatar-presence` 重录，差异 3782 px（2.547%），其余 29 张不变；真窗口截图 `target/avatar-gap-native.png` 上八种 presence 都能看到灰色头像与彩色徽标之间的页面色间隔，与用户给的官网对照图一致。

**检查**：`cargo test -p fluent-components --lib avatar::` 13 passed；`cargo test -p fluent-gallery --features screenshot --test baselines` 3 passed（30 张）。
## 未验证

- 真实屏幕阅读器对"同文案两个徽标各自朗读"的表现（本机 `AXIsProcessTrusted()` 为 false）。
- 深色与高对比度主题下圆点与环的对比度。
- 高 DPI（125%/200%）下 6px 圆点与 2px 环的像素取整。
- 圆点数字的自动化像素断言：测试平台没有 headless renderer，只能用基线图片与一次性的旧实现对比。
