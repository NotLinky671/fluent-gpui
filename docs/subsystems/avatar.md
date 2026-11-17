# Avatar 专题

头像把一个人的身份压进一个正方形：一条显示名先变成首字母，也可能换成图片，再挂上 presence 徽标与 active 状态。三者互相影响（徽标尺寸随头像档位变，徽标位置决定图片是否被遮挡），因此规格集中在一个纯函数里，组件只负责把它画出来。

## 阅读顺序

1. [规格](../../crates/fluent-core/src/spec/avatar.rs)：`AvatarStyle` → `AvatarSpec`，以及 `initials` / `avatar_palette_for` 两个纯函数。
2. [组件](../../crates/fluent-components/src/avatar.rs)：builder、render、徽标与 presence 图形绘制。
3. [组规格](../../crates/fluent-core/src/spec/avatar_group.rs)：`AvatarGroupLayout`、`group()` 的几何表与 `partition()`。
4. [组组件](../../crates/fluent-components/src/avatar_group.rs)：行布局、堆叠分隔环与 `+N` 溢出面板。
5. [公开导出](../../crates/fluent-ui/src/lib.rs)：`Avatar`、`AvatarSize`、`AvatarShape`、`AvatarColor`、`AvatarPalette`、`AvatarActive`、`AvatarActiveAppearance`、`Presence`、`AvatarGroup`、`AvatarGroupLayout`。
6. [行为测试](../../crates/fluent-components/src/avatar/tests.rs) 与 [组行为测试](../../crates/fluent-components/src/avatar_group/tests.rs)。

## 规格来源

设计页 <https://fluent2.microsoft.design/components/web/react/core/avatar/usage> 是客户端渲染，`web_fetch` 只拿到导航壳；数值以 Fluent UI React `@fluentui/react-avatar@9.11.10` 的 `useAvatarStyles.styles.js`、`useAvatarStyles_unstable`、`useAvatar.js`、`usePresenceBadgeStyles.styles.js` 为准。

## 关键数值

| 项 | 规则 |
|---|---|
| 尺寸 | 16, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 96, 120, 128（默认 32） |
| 字号 | ≤24 `base100`；≤28 `base200`；≤40 `base300`；≤56 `base400`；≤96 `base500`；否则 `base600` |
| 方形圆角 | ≤24 `radiusSmall`；≤48 `radiusMedium`；≤72 `radiusLarge`；否则 `radiusXLarge` |
| 无内容时的 Person 图标 | 12 / 16 / 20 / 24 / 28 / 32 / 48 |
| active 外环宽度 | ≤48 `strokeWidthThick`；≤64 `strokeWidthThicker`；否则 `strokeWidthThickest` |
| active 外环圆角 | 与头像同心：`spec.radius + 环宽`，圆形仍是圆形，方形只增一个环厚 |
| 阴影 | ≤28 `shadow4`；≤48 `shadow8`；≤64 `shadow16`；否则 `shadow28` |
| 徽标直径 / 间隙 | ≥96: 28/2；≥64: 20/2；≥56: 16/1；≥40: 12/1；≥28: 10/1；否则 6/1 |

32px 的默认字号是 14px：旧实现的 12px 是错的，像素基线已按此重建。

## 首字母

`spec::avatar::initials(name, is_rtl, first_initial_only)` 复刻 `getInitials`：先删成对的括号段（`(…)`、`[…]`、`{…}`）与标点/控制字符，把连续空白压成一个空格；首个码点落在不支持文字区间（阿拉伯、谚文、平假名/片假名、CJK 等）或整串是电话号码时返回空。之后按空格分词：两个词取首 + 末，三个词取首 + 第三（跳过中间名），四个及以上只取首词首字母；`first_initial_only`（16px 档）永远只留一个字母，`is_rtl` 时交换前两个字母。

首字母为空时不会渲染空文本，而是落到 `FluentIcon::Person`——这条回退只有组件知道，规格只给 `icon_size`。

## 颜色

- `AvatarColor::Neutral`：`neutralBackground6` / `neutralForeground3`。
- `AvatarColor::Brand`：`brandBackgroundStatic` / `neutralForegroundStaticInverted`。
- `AvatarColor::Palette(p)`：`palette<Name>Background2` / `palette<Name>Foreground2`，外环用 `palette<Name>BorderActive`。
- `AvatarColor::Colorful`：用 `avatar_palette_for(id_for_color ?? name)` 复刻上游 `getHashCode` 的 32 位 JS 语义（UTF-16 code unit、`wrapping_shl`、`rem_euclid(30)`），从 30 个具名色里选一个。

## Presence 徽标

徽标是绝对定位在右下角的两层圆：外层是**版面底色的环**，宽度等于上表的"间隙"（64px 以下 1px、64px 起 2px），直径 = 徽标直径 + 2 × 间隙；内层是正好上表直径的状态色圆盘。`Offline` 与 `Unknown` 是白底 + 1px 描边（`hollow`），其余是实心色 + `neutralForegroundStaticInverted` 图标。

状态色：`Available` → `paletteLightGreenForeground3`；`Away` → `paletteMarigoldBackground3`；`Busy` / `DoNotDisturb` / `Blocked` → `paletteRedBackground3`；`OutOfOffice` → `paletteBerryForeground3`；`Offline` / `Unknown` → `neutralForeground3`。

内置图标集只有 20 个 UI 图标、没有 presence 家族，抓取脚本依赖的域名在本环境不可达，因此图形用 `PathBuilder` 在 canvas 里画：对勾、时钟、实心点、横杠、空心圈、斜向箭头、问号、禁止符。它们按 unit box 缩放，徽标再小也不会糊成一团。

## 无障碍

根元素发布 `role=Image`，名称由显示名（没有则首字母）、presence 文案与 active 状态拼成，例如 `Ada Lovelace available active`。图片、首字母、图标都是表现层，不单独发布节点；徽标也没有独立 role，符合上游 `role=img` 的单一节点模型。

身份不能由名字派生：访问节点由 `ElementId` 决定，两个同名头像会抢同一个节点（Debug 下 panic `Duplicate a11y node id`，Release 下第二个被静默丢弃）。默认 id 来自 `identity::at("avatar", window)`，由 GPUI 的当前元素结构位置决定：每个 `Drawable` 在 layout 分配父路径 + 直属子序号，并在 prepaint / paint 恢复该位置，因此缓存视图在 prepaint 才重建时也不会借用兄弟的序号。身份不包含名称、尺寸或全局渲染次数，也不依赖 `FluentRoot`。`Avatar::id` 可让身份跨插入、重排继续跟随业务数据；默认身份只保证结构位置不变时的稳定性。`Badge` / `CounterBadge` 用的是同一套规则，只有带文本（或显式 `.label()`）时才发布节点；圆点因此不发布任何节点，这也是它"没有数字"的语义证据。

## AvatarGroup

`AvatarGroup`（[规格](../../crates/fluent-core/src/spec/avatar_group.rs) + [组件](../../crates/fluent-components/src/avatar_group.rs)）把一组 `Avatar` 排成一行：spread 留出间隔，stack 相互叠压并在后画者外侧描一圈页面色分隔环；成员超过 `max_inline_items`（默认 5）时，行末的最后一个名额换成圆形 `+N` 按钮，点击弹出被隐藏成员的名单。规格来源仍是 `@fluentui/react-avatar@9.11.10` 的 `AvatarGroup/useAvatarGroupStyles`、`AvatarGroupItem/useAvatarGroupItemStyles.styles.js` 与 `AvatarGroupPopover/useAvatarGroupPopoverStyles.styles.js`。

| 项 | 规则 |
|---|---|
| spread 间距 | <20: `spacingHorizontalS`(8)；<32: `spacingHorizontalMNudge`(10)；<64: `spacingHorizontalL`(16)；其余 `spacingHorizontalXL`(20) |
| stack 重叠 | <24: `-spacingHorizontalXXS`(2)；<48: `-spacingHorizontalXS`(4)；<96: `-spacingHorizontalS`(8)；其余 `-spacingHorizontalL`(16) |
| stack 分隔环 | <56: `strokeWidthThick`；<72: `strokeWidthThicker`；否则 `strokeWidthThickest`，默认色 `colorNeutralBackground2` |
| `+N` 边框 | <36: `strokeWidthThin`；<56: `thick`；<72: `thicker`；否则 `thickest`；直径与头像相同 |
| `+N` 字号 / 行高 | 与头像同一档（`font_size_for` 与行高表） |
| 面板 | 固定宽 220、最小高 80、最大高 220、内边距 8；每行内边距 4、行内头像与名字间距 8 |
| 行内头像直径 | 组直径的一半向下取到尺寸档（16 → 16、32 → 16、64 → 32、128 → 64） |
| 溢出分区 | 保留**最后** `max_inline_items - 1` 位在内联行，其余（较早的成员）进面板，最后一位名额给触发器 |

分区是上游 `inlineCount = -(maxInlineItems - 1)` 的直接翻译：6 人 / 上限 5 时内联 4 人、面板 2 人；7 人 / 上限 5 时内联 4 人、`+3`。总人数不超过上限时没有触发器，`max_inline_items` 小于 2 时按 1 处理。

触发器与头像同节奏：上游把 `groupChildClassName` 同时 merge 到 `triggerButton`，因此 `+N` 也带一档与相邻头像相同的左间距，而不是紧贴前一个圆。开关状态存在 keyed state 里（`default_open` 只是初值），点击切换，`Escape` 关闭，点击面板外关闭；面板关闭后节点仍留在 AX 树里（Popover 的既有行为），所以测试用 `List` 角色的存在与否判定。

面板展开带 Fluent 的 surface reveal：首帧就按最终尺寸布局，350ms 内按四次方 ease-out 从透明到不透明，同时从高 4px 处落回原位，全程不缩放。曲线与时长来自 `fluent_core::spec::motion` 对 Fluent 文档菜单录屏的测量（`DURATION_SURFACE_REVEAL`、`surface_reveal_opacity`、`surface_reveal_offset`），`crate::motion::surface_reveal` 把它应用到任意锚定表面——菜单与这块面板共用同一份实现，改曲线只需要改一处。面板只在打开时挂载，新挂载无法从元素树里看出来，所以打开计数 `opens` 与开关一起放在 keyed state 里，每次打开加一，动画以它为 generation 重放；系统开启 reduce-motion 时直接显示最终状态。关闭没有动画：`Popover` 在关闭时把面板整个摘出元素树，没有能播放退场的挂载点。

行内头像的 `AvatarGroup` 不重算布局：组只决定圆心距、分隔环与触发器尺寸，头像自身的直径、字号、徽标与 active 环仍由 `Avatar` 的规格负责。行内头像的名字与 presence 仍各自发布 `role=Image` 节点，组不吞掉它们。

## 与上游的差异

1. **徽标没有挖孔遮罩，间隙改为后画的环。** 上游用 `radial-gradient` 在图片/首字母上挖出半径 `badgeRadius + badgeGap` 的洞，洞外再过半像素羽化；本版 GPUI 没有 mask API，改成在徽标后面画一个页面色圆环，宽度与上游的 `badgeGap` 相同，因此可见间隔一致（截图与基线都对过）。两处细微差别：环盖住的是图片像素而不是真的删掉（在纯色/首字母头像上无差别），以及没有 0.25px 的渐变羽化，150% 缩放下边缘更硬。
2. **inactive 没有缩放。** 上游叠加 `scale(.875)`；本版 GPUI 没有元素变换，只做 `opacity 0.8`，也不再画环与阴影（上游同样把 `::before/::after` 透明度归零）。
3. **图片没有加载失败回退。** GPUI 的 `img` 不暴露 onError/onLoad，`src` 为空不渲染之外没有别的分支；调用方需要自己保证 URL 有效。
4. **presence 图形是近似。** 造型按 Fluent 图标族的轮廓手绘，不是上游 SVG 的精确路径。
5. **没有 `pie` 布局。** 上游用 CSS `clip-path` 把同一个圆切成 3–4 个扇形（右半再 `scale(0.5)`），本版 GPUI 只有矩形 `ContentMask`，没有路径裁剪或 `mask` API，因此 `AvatarGroupLayout` 只有 `Spread` 与 `Stack` 两个变体。不提供近似的"半圆叠放"：那会在成员之间画出上游没有的接缝。面板行内头像按组直径的一半取档（64 → 32，与设计参考图一致）；上游条目默认 `Medium`(32)，所以 128px 组这里画 64px，是已知的差异。

## 验证入口

```text
cargo test -p fluent-core --lib spec::avatar --locked
cargo test -p fluent-core --lib spec::avatar_group --locked
cargo test -p fluent-components --lib avatar --locked
cargo test -p fluent-components --lib avatar_group --locked
cargo test -p fluent-components --lib feedback --locked
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

像素基线 `light-avatar-medium`、`light-avatar-sizes`、`light-avatar-presence`、`light-avatar-active` 覆盖四档常用尺寸、十四档全量表、八种 presence 与 active / inactive / square / brand / colorful；`light-avatar-group-spread`、`light-avatar-group-stack`、`light-avatar-group-overflow` 覆盖两种布局与打开状态的溢出面板。规格单测覆盖尺寸、字号、圆角、环宽与配色、阴影、徽标档位、哈希稳定性与首字母全部分支，组的单测覆盖两种布局的步进断点、分隔环与触发器边框、触发器字号、面板几何与分区边界；行为测试读取 `painted_quads` 与 accesskit 树，断言圆盘直径、外环、徽标位置、空心徽标、图片/首字母/图标三态与无障碍名称，组还断言 84 / 56 的圆心距、`+N` 的 64 直径与 3px 边框，溢出面板的 `List` / `ListItem` 结构与点击外部关闭，以及面板展开的三段透明度（首帧 <0.01、120ms 时 0.5–0.99、400ms 后 1.0）、高度不变、起点更高后落回、关闭再开重新淡入，和 reduce-motion 下的直接显示。

尚未验证：真实屏幕阅读器（尤其 `role=img` 与其名称的朗读）、深色与高对比度主题下的徽标对比、真实图片资源与 DPI 缩放。测试平台没有 headless renderer，`render_to_image` 不可用，所以圆点"没有数字"由 `light-badges-matrix` 基线与一次旧实现的像素对比佐证，而不是断言。
