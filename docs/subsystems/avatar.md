# Avatar 专题

头像把一个人的身份压进一个正方形：一条显示名先变成首字母，也可能换成图片，再挂上 presence 徽标与 active 状态。三者互相影响（徽标尺寸随头像档位变，徽标位置决定图片是否被遮挡），因此规格集中在一个纯函数里，组件只负责把它画出来。

## 阅读顺序

1. [规格](../../crates/fluent-core/src/spec/avatar.rs)：`AvatarStyle` → `AvatarSpec`，以及 `initials` / `avatar_palette_for` 两个纯函数。
2. [组件](../../crates/fluent-components/src/avatar.rs)：builder、render、徽标与 presence 图形绘制。
3. [公开导出](../../crates/fluent-ui/src/lib.rs)：`Avatar`、`AvatarSize`、`AvatarShape`、`AvatarColor`、`AvatarPalette`、`AvatarActive`、`AvatarActiveAppearance`、`Presence`。
4. [行为测试](../../crates/fluent-components/src/avatar/tests.rs)。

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

徽标是绝对定位在右下角的两层圆：外层直径是上表的档位，底色 `neutralBackground1`，`padding` 1px；内层是状态色圆盘。`Offline` 与 `Unknown` 是白底 + 1px 描边（`hollow`），其余是实心色 + `neutralForegroundStaticInverted` 图标。

状态色：`Available` → `paletteLightGreenForeground3`；`Away` → `paletteMarigoldBackground3`；`Busy` / `DoNotDisturb` / `Blocked` → `paletteRedBackground3`；`OutOfOffice` → `paletteBerryForeground3`；`Offline` / `Unknown` → `neutralForeground3`。

内置图标集只有 20 个 UI 图标、没有 presence 家族，抓取脚本依赖的域名在本环境不可达，因此图形用 `PathBuilder` 在 canvas 里画：对勾、时钟、实心点、横杠、空心圈、斜向箭头、问号、禁止符。它们按 unit box 缩放，徽标再小也不会糊成一团。

## 无障碍

根元素发布 `role=Image`，名称由显示名（没有则首字母）、presence 文案与 active 状态拼成，例如 `Ada Lovelace available active`。图片、首字母、图标都是表现层，不单独发布节点；徽标也没有独立 role，符合上游 `role=img` 的单一节点模型。

身份不能由名字派生：访问节点由 `ElementId` 决定，两个同名头像会抢同一个节点（Debug 下 panic `Duplicate a11y node id`，Release 下第二个被静默丢弃）。默认 id 来自 `identity::at("avatar", window)`，由 GPUI 的当前元素结构位置决定：每个 `Drawable` 在 layout 分配父路径 + 直属子序号，并在 prepaint / paint 恢复该位置，因此缓存视图在 prepaint 才重建时也不会借用兄弟的序号。身份不包含名称、尺寸或全局渲染次数，也不依赖 `FluentRoot`。`Avatar::id` 可让身份跨插入、重排继续跟随业务数据；默认身份只保证结构位置不变时的稳定性。`Badge` / `CounterBadge` 用的是同一套规则，只有带文本（或显式 `.label()`）时才发布节点；圆点因此不发布任何节点，这也是它"没有数字"的语义证据。

## 与上游的差异

1. **徽标没有挖孔遮罩。** 上游用 `radial-gradient` 在图片/首字母上裁出徽标大小的洞；本版 GPUI 没有 mask API，改用徽标外层的 1px 页面色环形成间隙。差距在深色图片上可见：环是页面色，不是图片本身。
2. **inactive 没有缩放。** 上游叠加 `scale(.875)`；本版 GPUI 没有元素变换，只做 `opacity 0.8`，也不再画环与阴影（上游同样把 `::before/::after` 透明度归零）。
3. **图片没有加载失败回退。** GPUI 的 `img` 不暴露 onError/onLoad，`src` 为空不渲染之外没有别的分支；调用方需要自己保证 URL 有效。
4. **presence 图形是近似。** 造型按 Fluent 图标族的轮廓手绘，不是上游 SVG 的精确路径。

## 验证入口

```text
cargo test -p fluent-core --lib spec::avatar --locked
cargo test -p fluent-components --lib avatar --locked
cargo test -p fluent-components --lib feedback --locked
cargo test -p fluent-gallery --features screenshot --test baselines --locked
```

像素基线 `light-avatar-medium`、`light-avatar-sizes`、`light-avatar-presence`、`light-avatar-active` 覆盖四档常用尺寸、十四档全量表、八种 presence 与 active / inactive / square / brand / colorful。规格单测覆盖尺寸、字号、圆角、环宽与配色、阴影、徽标档位、哈希稳定性与首字母全部分支；行为测试读取 `painted_quads` 与 accesskit 树，断言圆盘直径、外环、徽标位置、空心徽标、图片/首字母/图标三态与无障碍名称。

尚未验证：真实屏幕阅读器（尤其 `role=img` 与其名称的朗读）、深色与高对比度主题下的徽标对比、真实图片资源与 DPI 缩放。测试平台没有 headless renderer，`render_to_image` 不可用，所以圆点"没有数字"由 `light-badges-matrix` 基线与一次旧实现的像素对比佐证，而不是断言。
