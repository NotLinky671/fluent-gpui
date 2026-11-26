# Combobox

对照 [Fluent 2 Combobox usage](https://fluent2.microsoft.design/components/web/react/core/combobox/usage)。用于允许直接输入并筛选建议的选择器；如果用户不应输入文本，优先使用其他选择控件。

```rust
use fluent_ui::{Combobox, ComboboxOption, InputState};
use gpui::AppContext as _;

// 在视图构造时创建；将 input 存为视图字段，不要每次 render 重建。
let input = cx.new(|cx| InputState::new(window, cx));
let field = Combobox::new(&input)
    .label("Fruit")
    .placeholder("Search fruit")
    .default_selected(["apple"])
    .options([
        ComboboxOption::new("apple", "Apple"),
        ComboboxOption::new("pear", "Pear"),
    ]);
```

- `label` 是可见名称；`placeholder` 只提示输入，不能替代名称。若外部已有标签，使用 `accessibility_label` 提供对应的播报名。每个选项有唯一、稳定的值和独立的纯文本；`content` 可用工厂定制非交互式内容，筛选、播报和单选回填仍使用纯文本。
- 单选选中后关闭并显示选项文本。`multiselect(true)` 使用复选指示，切换后保持弹层和当前筛选；关闭后恢复空输入/占位提示。建议调用方另行展示选中摘要。
- `allow_freeform(true)` 只用于单选；Enter 提交未匹配的非空文本，通过 `on_freeform`（而不是 `on_change`）通知。`selected` 与 `open` 是受控的，回调只提出下一状态，调用方需要更新属性才能接受；`default_selected`、`default_open` 只在首次挂载时读入。`InputState` 留给原生编辑、选择、IME 和焦点，Combobox 负责设置显示内容。
- Up/Down 移动到可用项，Enter 接受当前项；Space 正常输入，显式方向键导航后才改为激活当前项。Escape、Tab 和外部点击可关闭；Tab/Shift+Tab 遵循所在焦点陷阱。弹层不取走编辑器焦点，选项点击和滚动也不会将焦点移出。因上层遮挡或裁切而未命中弹层的点击不属于其内部。

实现位于 [组件](../../crates/fluent-components/src/combobox.rs)、[spec](../../crates/fluent-core/src/spec/combobox.rs)与 [Gallery 示例](../../crates/fluent-gallery/src/sections/controls.rs)。弹层使用当前帧的输入边界和命中记录，详见[弹层](overlays.md)；键盘接线见[焦点](focus.md)。原生 AccessKit 发布编辑器名称和值、组合框展开态、列表和选项选择态。当前文本引擎不支持将外部列表的 active descendant / controls 关系补到真正聚焦的编辑器节点；读屏与真实 IME 行为需平台验证。
