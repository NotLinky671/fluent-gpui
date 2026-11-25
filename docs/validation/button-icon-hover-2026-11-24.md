# 悬停时按钮图标变成品牌色（2026-11-24）

## 现象

用户指出：把鼠标放在 Carousel 的左右箭头上，官方网站的箭头会变成蓝色，我们的仍是灰色。

## 根因

两个箭头是 subtle 的 `Button`，图标按设计继承按钮的文字颜色（`crates/fluent-components/src/button.rs`
里的注释原本就写着"图标继承文字颜色，所以 hover/pressed 自动染色"）。这个继承对四种外观都对，
但上游给 **subtle 单独写了图标规则**：

```css
.root:hover                      { color: var(--colorNeutralForeground2Hover); }
.root:hover .fui-Button__icon             { color: var(--colorNeutralForeground2BrandHover); }
.root:hover:active .fui-Button__icon      { color: var(--colorNeutralForeground2BrandPressed); }
```

来源：`@fluentui/react-button@9.11.3` 的 `lib/components/Button/useButtonStyles.styles.js`。
也就是说 subtle 的**文字**走中性灰（`neutral_foreground_2_hover`），**图标**走品牌色
（`neutral_foreground_2_brand_hover` / `…_brand_pressed`）。我们只实现了文字那一半，
图标于是跟着变灰。

## 改法

| 层 | 改动 |
| --- | --- |
| spec（`crates/fluent-core/src/spec/button.rs`） | `ButtonSpec` 新增 `icon_hover`、`icon_pressed`；subtle 取品牌悬停/按下色，其余外观等于 `hover.foreground` / `pressed.foreground` |
| 组件（`crates/fluent-components/src/button.rs`） | 仅当两个字段与文字色不同（即 subtle）时给图标显式 `.color()`，并用 `motion::state_color` 过渡；禁用态优先 `disabled.foreground`；其余外观不设色，继续继承 |

把"要不要单独染色"做成 spec 的结论而不是组件里的外观分支，是为了让这条特例只有一个出处：
外观表改了，spec 测试会先红。

代价：subtle 按钮上调用方对文字颜色的覆盖不会传到图标。上游的 `!important` 规则同样会忽略调用方的覆盖，
所以这不是回退。

## 回归

| 测试 | 断言 |
| --- | --- |
| `cargo test -p fluent-core --lib spec::button` → `only_a_subtle_button_brands_its_icon` | subtle：文字色是 `…2Hover/_pressed`、图标色是 `…2BrandHover/_BrandPressed`；其余四种外观两两相等 |
| `cargo test -p fluent-components --lib button::icon_brand_tests` → `a_subtle_icon_turns_brand_coloured_while_the_pointer_is_on_it` | 静止是中性前景 2，悬停是品牌悬停色，按下是品牌按下色（量 `painted_monochrome_sprites()` 的 `color`） |
| 同上 → `a_secondary_icon_keeps_the_label_colour` | secondary 静止 `neutral_foreground_1`、悬停 `neutral_foreground_1_hover`，且两者都不等于品牌悬停色 |

三条都在真实窗口级测试里派发 `PlatformInput::MouseMove` / `MouseDown`，不是只调内部状态。

## 定向破坏

`target/breakage_icon_brand.py`，逐条打补丁、只跑受影响的 `--exact`、`finally` 还原并更新 mtime：

| 破坏 | 结果 |
| --- | --- |
| spec 里 subtle 改回 `(hover.foreground, pressed.foreground)` | subtle 测试 FAILED |
| 组件 `let branded = false;`（图标不再显式设色） | subtle 测试 FAILED |
| spec 的兜底分支也改成品牌色（所有外观都染） | secondary 测试 FAILED |

第二次破坏最初写成 `let branded = false && spec.icon_hover != …`，由于条件是两行 `||`，
`&&` 先结合成 `(false && A) || B`，B 仍为真，测试**假通过**；脚本改成整段替换 `let branded = false;`
后才真正破坏。这条记在这里，是因为它正说明"破坏必须真的改变行为"。

## 检查

| 命令 | 结果 |
| --- | --- |
| `cargo test -p fluent-components --lib button:: --locked` | 15 passed |
| `cargo test -p fluent-core --lib spec::button --locked` | 18 passed |
| `cargo fmt --all --check` | 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0（仅既有 3 条 unused workspace dependency 提示） |
| `cargo test --workspace --locked` | 见交付报告 |
| `cargo doc --workspace --no-deps --locked` | 0（两条既有私有项链接告警） |
| `cargo test -p fluent-gallery --features screenshot --test baselines --locked` | 3 passed（41 张全等；基线取静止帧，图标静止色未变） |
| `FLUENT_GALLERY_SMOKE=1 cargo run -p fluent-gallery` | 0 |

`cargo deny check` 未运行：沙箱对 `~/.cargo` 只读，advisory 数据库无法加锁。

## 未验证

- **原生窗口目视**：悬停变蓝只在测试窗口里量过颜色，没有在真实窗口里用眼睛确认过渡的观感
  （本机前台窗口锁不允许脚本激活窗口，前几轮已记录）。
- 过渡的中间帧颜色没有单独断言：`state_color` 的动画本身由 Accordion/菜单那几轮覆盖。
- 高对比度主题下的图标染色未验证（主题里没有对应色板，仍是既有缺口）。
