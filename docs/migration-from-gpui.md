# GPUI 迁移档案

旧主线归档在 `archive/gpui`，指向 `0bbf5eb7c5be09f80f1bd3eba82055cb99a451d8`。它保留旧版公开 API、运行时、组件规范、原生验证记录和 43 张 Windows 视觉基线。NSH 主线也保留该提交的 Git 祖先关系。

```sh
git show archive/gpui:README.zh-CN.md
git show archive/gpui:docs/subsystems/README.md
git ls-tree -r --name-only archive/gpui -- crates/fluent-gallery/tests/baselines/windows
git worktree add --detach ../fluent-gpui-archive archive/gpui
```

若本地没有归档标签，用上面的完整提交 SHA 替换命令中的标签名。在旧工作树运行 `cargo run -p fluent-gallery --locked`，可复核旧 Gallery 的交互。旧基线记录 GPUI 的输出，供 NSH 迁移核对样式与状态时参考。

[当前 Gallery](../gallery/src/component_gallery.rs)已经覆盖基础选择控件、文本输入、Dialog、Carousel、反馈表单、导航、图标和设置。后续迁移仍需逐项核对旧版的组件变体、状态与原生交互。例如 Sheet、Tabs、Accordion、Card 仍缺对应入口，现有 Combobox 仅覆盖可搜索单选。旧版 Linux Gallery 保存在归档中。当前 NSH Gallery 提供 Windows 和 macOS 启动入口。

保留 [Fluent token 数据](../design/fluent-tokens.json)及[快照脚本](../scripts/snapshot-tokens.mjs)供新组件查阅。图标使用 [NSH 资产生成器](../scripts/generate_icons.py)和同一固定版本的 Microsoft 上游快照。旧 Rust token 类型和旧版图标 API 可按归档中的组件行为追溯。
