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
