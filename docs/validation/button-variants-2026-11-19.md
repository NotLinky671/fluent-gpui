# 按钮族的四种类型与选中态（2026-11-19）

本轮依据 Fluent 2 官网 [Button usage](https://fluent2.microsoft.design/components/web/react/core/button/usage)
核对现有实现，补齐其中缺失的三种派生（Compound、Toggle、Split），并按上游
`@fluentui/react-button@9.11.3` 的样式表取具体数值。`Menu button` 由既有的
`MenuTrigger` 承担，本轮只做核对，不改实现。

## 改动前的差距

| 类型 | 上游定义 | 改动前 |
|---|---|---|
| Button | 单一动作 | 已有五种外观、三档尺寸、三种形状、图标位置 |
| Compound | 标题 + 副标题两行，padding 上下不对称 | 没有，`Button` 只有单行 |
| Toggle | 给 Button/Compound 加 `checked` 两态 | `ButtonProps` 没有 `checked` |
| Split | 主操作 + 菜单半边，中间是一条分隔线 | 没有 |
| Menu | 只开菜单 | `MenuTrigger` 已有 |

## 改法

1. `crates/fluent-core/src/spec/button.rs`：`ButtonProps` 增 `checked` 与 `compound`，
   `ButtonSpec` 增 `compound: Option<CompoundStyle>`。选中态走新的
   `resolve_checked`，把静止色换成上游 `*Selected` 色板，hover / pressed 仍用普通交互色；
   两行样式走新的 `resolve_compound`（三档 padding、标题与副行字号、副行五套颜色、
   40px 图标与 12px 间距）。
2. `crates/fluent-components/src/button.rs`：`description(text)` 打开 compound，
   `checked(bool)` 只改色板不翻转状态；副行颜色按 hover/pressed 走
   `motion::state_color` 淡入淡出，与其它文字颜色同一套过渡。
3. `crates/fluent-components/src/split_button.rs`：新组件，两半都是 `crate::Button`，
   主半右两角归零、箭头左两角归零且 `border_l(0)`（分隔线就是主半的右边框）；
   箭头 `min_h(control_height)` 才能与主半等高；箭头点击取反**屏幕上的值**再回调，
   与 `MenuTrigger` 的受控规则一致。
4. `Button::icon_named`：图标槽位接受目录名字，与 `Icon::named` 同一份 artwork，
   名字不在目录里就画空（画廊的 B / I / U 用它）。

## 回归证据

新测试 8 条：spec 3 条、`button/variant_tests.rs` 3 条、`split_button/tests.rs` 2 条。
每条都先在旧实现或定向破坏下取到红灯：

| 破坏 | 目标测试 | 结果 |
|---|---|---|
| spec 里 `if props.checked` → `if false` | `a_checked_toggle_paints_the_selected_surface` | FAILED |
| `checked()` 吞掉调用方的值 | `a_checked_toggle_paints_the_selected_surface` | FAILED |
| compound 的上 padding 退回单行 padding | `a_compound_button_stands_two_lines_tall` | FAILED |
| 两半之间加 4px 间距 | `the_two_halves_are_flush` | FAILED |
| 箭头点击请求"当前值"而不是取反 | `only_the_menu_half_opens_the_menu` | FAILED |

`clicking_a_toggle_leaves_the_state_to_its_caller` 没有对应的破坏样本：组件不持有
任何选中状态，无法制造"自己翻转"的旧实现；该测试靠"点击后表面仍是未选中色"
反过来约束任何内部翻转的写法。

## 实测几何

`split_button/tests.rs` 的临时探针（已删）在 1.5 倍缩放的测试窗口里读到：
主半 `x=20 y=20 w=96 h=32`、箭头 `x=116 y=20 w=32 h=32`（`96 + 20 = 116`，同一 y 与高），
点箭头后菜单 `x=116 y=56 w=195 h=74`。

## 视觉检查

`FLUENT_GALLERY_SECTION=buttons FLUENT_GALLERY_SIZE=900x1000` 截图为 1350×1500：
toggle 行 B 选中（浅灰底，其余两个透明）、compound 行两张两行按钮（secondary 与 primary，
副行颜色分别为 neutral2 与 onBrand）、split 行 "Accept" 与更深色的箭头半边紧贴等高。

## 检查结果

```text
cargo test -p fluent-core --lib spec::button --locked         17 passed
cargo test -p fluent-components --lib button::variant_tests    3 passed
cargo test -p fluent-components --lib split_button             2 passed
cargo build -p fluent-gallery --locked                         ok
```

完整矩阵（fmt / clippy / workspace / doc / 基线 / 冒烟 / deny）见交付说明。

## 未验证项

- 只做了测试平台与图库截图；原生窗口里的 hover / pressed / 焦点态没有逐个截图。
- Split 两半的 Tab 顺序（先主半后箭头）没有键盘测试，只有点击测试。
- 深色与高对比度下的选中态没有截图；outline 的选中态在浅色下与静止态相同（上游行为）。
- 没有 `aria-pressed`，toggle 的开关状态没有发布到无障碍树。

## 接缝修正（2026-11-19 补，用户截图指出）

现象：split 按钮两半之间有一级台阶，右半（箭头）比左半（"Accept"）高 2 物理像素，
接缝处上下各露一条。对照官方参考图（同一尺寸的 728×480 截图），两半同色且
没有分隔线（曾怀疑是缺一条分隔线，逐列取色推翻）。

实测（`target/buttons-fix.png`，900×1000 逻辑尺寸取得 1350×1500，1.5 倍缩放）：

| 位置 | 修正前 | 修正后 |
|---|---|---|
| 主半（x=250 列） | y 937..982，46 物理像素 = 30.67 逻辑 | y 937..984，48 物理像素 = 32 逻辑 |
| 箭头（x=350 列） | y 937..984，48 物理像素 = 32 逻辑 | 同左，48 |
| 接缝处 x=329…331 | 46 息 48，有台阶 | 逐列都是 48，无台阶 |

根因：只给箭头加了 `min_h(control_height)`（`padding_y*2 + line_height + border*2`）。
箭头无文字，高度恰好等于控件高度；主半有文字，高度来自**字体的行盒**
（18.67 px）而不是 token 的 `line_height`（20 px），于是比箭头矮 1.33 px。

修法：两半都钉到同一个 `control_height`，并把根容器改成
`div().flex().items_stretch()`（两半始终共一行）。

回归证据：

- `crates/fluent-components/src/split_button/tests.rs` 的 `both_halves_keep_the_control_height`：
  小/中/大三档各开一个窗口，断言两半高度都等于 `padding_y*2 + line_height + border*2`（24 / 32 / 40）。
- fixture `split-button` + 基线 `crates/fluent-gallery/tests/baselines/windows/light-split-button.png`
  （240×60，3,278 B）。定向破坏（去掉主半的 `min_h`）：
  `split-button: 820 px differ (2.531%)`，差异集中在 y=67/68 那条底边（x 84..227）。
- 注意：单元测试用的测试字体行盒恰好等于 token，所以那一层**看不见**这个缺陷；
  像素基线才是真正兜住它的那一层，这一点写进了两个测试的文档注释。

## 多行接缝与菜单锚点（2026-11-19 审核后修复）

- 基准 `70f4d9b9d908de1cf80a5c58bce6bd0183315fee`；本节验证该提交以上未提交的 SplitButton 布局、回归测试和 Gallery 夹具变更。没有改公共 API、样式 token 或打开状态归属。
- 回归输入：主按钮标签从 `Accept` 切成 `Accept\nNow`，旧实现同帧测到主半底边 72、箭头底边 52（逻辑像素）。根容器拉伸了直属子节点，但中间的 block 包装没有把高度交给实际绘制/命中的按钮。
- 修复：保留单行控件高度下限；通过 Button 测量包装和 MenuDropdown / Popover 触发器包装传递交叉轴拉伸。箭头宽度、分隔线和两个点击目标不变；绝对定位的面板不参与按钮行布局。普通 Button、MenuTrigger 和其他 Popover 调用方均未启用这条接线。
- [行为回归](../../crates/fluent-components/src/split_button/tests.rs)在旧实现上 **3 通过 / 1 失败**（底边 72 != 52），修复后 **4 通过**。新增断言覆盖两半首帧等高、扩展区独立命中、打开面板距箭头底边 4px、打开时切回单行首帧重定位。
- 原生夹具 `split-button-multiline`：Windows 10.0.26200.9974 / AMD64，rustc 1.98.0 (88d9e12ae 2026-08-18)，Gallery 默认系统字体和 GPUI Windows 渲染路径，360×240 逻辑画布 → 540×360 PNG（150% 缩放），reduced motion。浅色、深色、高对比度三张截图均看到等高的多行按钮和下方菜单；窄画布内，菜单按原有视口限位规则向左收。已审核的浅色图作为[新增基线](../../crates/fluent-gallery/tests/baselines/windows/light-split-button-multiline.png)，不重录单行或其他旧图。
- 此处原生证据为稳定截图，不是物理鼠标、键盘或读屏验收；动态切换和点击由 GPUI 回归覆盖。本次没有复测其他 DPI、macOS 或 Linux；如需发布级覆盖，由组件维护者在目标平台补测。

| 检查 | 本轮结果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo doc --workspace --no-deps --locked` | 通过 |
| `cargo test --workspace --locked` | 563 通过、0 失败、1 忽略（组件 358、spec/core 168） |
| `cargo run -p xtask --locked -- gen-tokens --check`、`cargo run -p xtask --locked -- gen-icons --check`、`cargo xtask tasks --check` | 通过；39 个本地任务索引同步 |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 通过，含 36 个 Windows 浅色夹具的像素比对 |
| `cargo deny check` | 通过；首次受工作区沙箱限制，无法锁定只读公告数据库；授权原样重试退出 0，仅 51 条既有重复版本告警 |

工作区与基线检查的完整本地日志为 `target/split-button-multiline-checks.log`。本次修复未提交。

## 官方单行展开示例的对照修正

上一节的多行夹具是布局回归，不是官方示例；上一节的 4 px 间隙和旧箭头宽度也是当时记录，不再是 SplitButton 的规则。

- 对照用户提供的单行 `Accept` 展开截图和 [Fluent UI 的 SplitButton story](https://raw.githubusercontent.com/microsoft/fluentui/master/packages/react-components/react-button/stories/src/SplitButton/SplitButtonDefault.stories.tsx)。官方以 `below-end` 放置菜单；[SplitButton 样式](https://unpkg.com/@fluentui/react-button@9.11.3/lib/components/SplitButton/useSplitButtonStyles.styles.js)给出 24 px 箭头最小宽度和 Primary 的 on-brand 分隔线，[MenuButton 样式](https://unpkg.com/@fluentui/react-button@9.11.3/lib/components/MenuButton/useMenuButtonStyles.styles.js)给出展开色板与 chevron 尺寸。
- GPUI 回归先验证到旧菜单右缘 311 px、箭头右缘 148 px，不贴齐；修复后 5 项 split 用例通过，检查贴底、右对齐、选中色板、分隔线和再点箭头关闭，多行变高/恢复的点击区域与锚点也通过。另有靠窗口底部翻到上方的定位回归。
- Windows 浅色原生夹具 `split-button-open` 在 150% 缩放输出 546×360 PNG：单行 Accept、加深箭头、白色分隔线以及贴底右对齐的两行纯文本菜单。仅录入检查过的 [单行关闭](../../crates/fluent-gallery/tests/baselines/windows/light-split-button.png)、[单行展开](../../crates/fluent-gallery/tests/baselines/windows/light-split-button-open.png)和[多行展开](../../crates/fluent-gallery/tests/baselines/windows/light-split-button-multiline.png)；其他基线未改。截图不代表物理指针、读屏、深色/高对比度或其他平台的本轮验收。
- 本轮 fmt、Clippy、doc、token / icon 生成检查及任务索引检查均通过；工作区测试 **565 通过 / 1 忽略**，Windows 基线 **3 通过**（37 个夹具）。本地日志：`target/split-open-checks.log`。
- `cargo deny check` 首次因沙箱无法锁公告数据库退出 1，授权后原样重跑退出 0；本地日志：`target/split-open-deny.log`。
