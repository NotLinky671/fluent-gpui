//! Behaviour tests for `Combobox`.
//!
//! These drive the real element with pointer and keyboard events in a test
//! window and read the accessibility tree the window publishes. They do not
//! inspect builder fields or internal state.

use super::*;
use crate::root::FluentRoot;
use gpui::{
    AppContext, Context, InputEvent as _, KeyBinding, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, PlatformInput, Render, TestAppContext, Window, WindowHandle, point, px, size,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Clone, Default)]
struct Recorder {
    changes: Rc<RefCell<Vec<Vec<SharedString>>>>,
    freeform: Rc<RefCell<Vec<String>>>,
    open_changes: Rc<RefCell<Vec<bool>>>,
}

struct Harness {
    input: Entity<InputState>,
    label: Option<SharedString>,
    multiselect: bool,
    disabled: bool,
    allow_freeform: bool,
    default_open: bool,
    controlled: Option<Vec<SharedString>>,
    controlled_open: Option<bool>,
    width: Option<gpui::Pixels>,
    recorder: Recorder,
}

impl Render for Harness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let changes = self.recorder.changes.clone();
        let freeform = self.recorder.freeform.clone();
        let open_changes = self.recorder.open_changes.clone();
        let mut field = Combobox::new(&self.input)
            .options([
                ComboboxOption::new("apple", "Apple"),
                ComboboxOption::new("banana", "Banana"),
                ComboboxOption::new("cherry", "Cherry"),
                ComboboxOption::new("grape", "Grape"),
                ComboboxOption::new("kiwi", "Kiwi").disabled(true),
                ComboboxOption::new("pear", "Pear"),
            ])
            .default_open(self.default_open)
            .disabled(self.disabled)
            .multiselect(self.multiselect)
            .allow_freeform(self.allow_freeform)
            .on_change(move |values, _, _| {
                changes.borrow_mut().push(values.to_vec());
            })
            .on_freeform(move |text, _, _| {
                freeform.borrow_mut().push(text.to_owned());
            })
            .on_open_change(move |open, _, _| {
                open_changes.borrow_mut().push(open);
            });
        if let Some(label) = self.label.clone() {
            field = field.label(label);
        }
        if let Some(selected) = self.controlled.clone() {
            field = field.selected(selected);
        } else if self.multiselect {
            field = field.default_selected(["apple"]);
        }
        if let Some(open) = self.controlled_open {
            field = field.open(open);
        }
        if let Some(width) = self.width {
            field = field.w(width);
        }
        FluentRoot::new().p(px(20.)).child(field)
    }
}

#[derive(Default)]
struct Setup {
    multiselect: bool,
    disabled: bool,
    allow_freeform: bool,
    default_open: bool,
    controlled: Option<Vec<&'static str>>,
    label: Option<&'static str>,
    controlled_open: Option<bool>,
    width: Option<gpui::Pixels>,
}

fn open(
    cx: &mut TestAppContext,
    setup: Setup,
) -> (WindowHandle<Harness>, Entity<InputState>, Recorder) {
    cx.update(fluent_core::gpui_compat::init_base);
    cx.update(|cx| {
        cx.bind_keys([
            KeyBinding::new(
                "down",
                crate::ComboboxNext,
                Some(crate::COMBOBOX_BINDING_CONTEXT),
            ),
            KeyBinding::new(
                "up",
                crate::ComboboxPrev,
                Some(crate::COMBOBOX_BINDING_CONTEXT),
            ),
            KeyBinding::new(
                "escape",
                crate::ComboboxEscape,
                Some(crate::COMBOBOX_BINDING_CONTEXT),
            ),
            KeyBinding::new(
                "tab",
                crate::ComboboxTab,
                Some(crate::COMBOBOX_BINDING_CONTEXT),
            ),
            KeyBinding::new(
                "shift-tab",
                crate::ComboboxTabBackward,
                Some(crate::COMBOBOX_BINDING_CONTEXT),
            ),
        ]);
    });
    let recorder = Recorder::default();
    let recorder_for_view = recorder.clone();
    let slot: Rc<RefCell<Option<Entity<InputState>>>> = Rc::new(RefCell::new(None));
    let slot_for_view = slot.clone();
    let window = cx.open_window(size(px(600.), px(400.)), move |window, cx| {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search fruit"));
        slot_for_view.borrow_mut().replace(input.clone());
        Harness {
            input,
            label: setup.label.map(SharedString::from),
            multiselect: setup.multiselect,
            disabled: setup.disabled,
            allow_freeform: setup.allow_freeform,
            default_open: setup.default_open,
            controlled_open: setup.controlled_open,
            width: setup.width,
            controlled: setup.controlled.map(|values| {
                values
                    .into_iter()
                    .map(SharedString::from)
                    .collect::<Vec<_>>()
            }),
            recorder: recorder_for_view,
        }
    });
    cx.run_until_parked();
    let input = slot.borrow().clone().expect("the view built its input");
    (window, input, recorder)
}

fn draw(cx: &mut TestAppContext, window: WindowHandle<Harness>) {
    cx.update_window(window.into(), |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn tree(cx: &mut TestAppContext, window: WindowHandle<Harness>) -> Value {
    cx.enable_accessibility();
    draw(cx, window);
    let json = cx
        .update_window(window.into(), |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("the window must publish an accessibility tree");
    serde_json::from_str(&json).expect("the debug tree is valid JSON")
}

fn nodes_with_role<'a>(tree: &'a Value, role: &str) -> Vec<&'a Value> {
    tree["nodes"]
        .as_object()
        .expect("nodes object")
        .values()
        .filter(|node| node["aria"]["role"].as_str() == Some(role))
        .collect()
}

fn click(
    cx: &mut TestAppContext,
    window: WindowHandle<Harness>,
    position: gpui::Point<gpui::Pixels>,
) {
    cx.update_window(window.into(), move |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
    cx.run_until_parked();
}

fn key(cx: &mut TestAppContext, window: WindowHandle<Harness>, key: &'static str) {
    cx.simulate_keystrokes(window.into(), key);
}

fn type_text(cx: &mut TestAppContext, window: WindowHandle<Harness>, text: &str) {
    for character in text.chars() {
        match character {
            ' ' => key(cx, window, "space"),
            _ => cx.simulate_input(window.into(), &character.to_string()),
        }
    }
}

fn is_focused(
    cx: &mut TestAppContext,
    window: WindowHandle<Harness>,
    input: &Entity<InputState>,
) -> bool {
    cx.update_window(window.into(), |_, window, cx| {
        input
            .read(cx)
            .presentation()
            .focus_handle()
            .is_focused(window)
    })
    .unwrap()
}

fn value(cx: &mut TestAppContext, input: &Entity<InputState>) -> String {
    cx.update(|cx| input.read(cx).value().to_string())
}

#[gpui::test]
fn first_frame_publishes_combobox_and_listbox_roles(cx: &mut TestAppContext) {
    cx.enable_accessibility();
    let (window, _input, _recorder) = open(
        cx,
        Setup {
            default_open: true,
            label: Some("Fruit"),
            ..Setup::default()
        },
    );
    let tree = tree(cx, window);

    let combo = nodes_with_role(&tree, "ComboBox");
    assert_eq!(combo.len(), 1, "tree: {tree}");
    assert_eq!(combo[0]["aria"]["label"].as_str(), Some("Fruit"));
    assert_eq!(
        combo[0]["aria"]["expanded"].as_bool(),
        Some(true),
        "an open combobox must announce expanded"
    );
    assert_eq!(
        nodes_with_role(&tree, "EditableComboBox").len(),
        1,
        "the focused editor must publish the editable-combobox role, tree: {tree}"
    );
    assert_eq!(
        nodes_with_role(&tree, "ListBox").len(),
        1,
        "an open combobox must publish one option list, tree: {tree}"
    );
}

#[gpui::test]
fn a_click_opens_the_list_and_keeps_focus_in_the_input(cx: &mut TestAppContext) {
    cx.enable_accessibility();
    let (window, input, recorder) = open(cx, Setup::default());
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    let tree = tree(cx, window);

    assert_eq!(
        nodes_with_role(&tree, "ListBox").len(),
        1,
        "clicking the field must open the list, tree: {tree}"
    );
    assert!(
        is_focused(cx, window, &input),
        "focus must stay in the input"
    );
    assert_eq!(recorder.open_changes.borrow().last(), Some(&true));
}

#[gpui::test]
fn typing_filters_the_options_without_stealing_focus(cx: &mut TestAppContext) {
    cx.enable_accessibility();
    let (window, input, _recorder) = open(cx, Setup::default());
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    key(cx, window, "secondary-a");
    type_text(cx, window, "ban");
    let tree = tree(cx, window);

    let labels: Vec<_> = nodes_with_role(&tree, "ListBoxOption")
        .iter()
        .filter_map(|node| node["aria"]["label"].as_str())
        .collect();
    assert_eq!(labels, vec!["Banana"], "tree: {tree}");
    assert_eq!(value(cx, &input), "ban");
    assert!(is_focused(cx, window, &input), "typing must not move focus");
}

#[gpui::test]
fn arrow_and_enter_choose_a_single_option_and_close(cx: &mut TestAppContext) {
    cx.enable_accessibility();
    let (window, input, recorder) = open(cx, Setup::default());
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    key(cx, window, "secondary-a");
    type_text(cx, window, "ban");
    key(cx, window, "down");
    key(cx, window, "enter");
    let tree = tree(cx, window);

    assert_eq!(value(cx, &input), "Banana");
    assert_eq!(
        recorder.changes.borrow().last().map(Vec::as_slice),
        Some(&[SharedString::from("banana")][..])
    );
    assert_eq!(
        nodes_with_role(&tree, "ListBox").len(),
        0,
        "choosing a single option must close the list, tree: {tree}"
    );
    assert!(is_focused(cx, window, &input));
}

#[gpui::test]
fn escape_dismisses_and_reconciles_the_selected_text(cx: &mut TestAppContext) {
    let (window, input, _recorder) = open(
        cx,
        Setup {
            controlled: Some(vec!["apple"]),
            ..Setup::default()
        },
    );
    draw(cx, window);
    assert_eq!(value(cx, &input), "Apple");
    click(cx, window, point(px(60.), px(36.)));
    key(cx, window, "secondary-a");
    type_text(cx, window, "ba");
    key(cx, window, "escape");
    draw(cx, window);

    assert_eq!(
        value(cx, &input),
        "Apple",
        "dismissal must put the committed selection back in the field"
    );
}

#[gpui::test]
fn a_rejected_controlled_selection_is_reconciled(cx: &mut TestAppContext) {
    let (window, input, recorder) = open(
        cx,
        Setup {
            controlled: Some(vec!["apple"]),
            ..Setup::default()
        },
    );
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    key(cx, window, "secondary-a");
    type_text(cx, window, "ban");
    key(cx, window, "down");
    key(cx, window, "enter");
    assert_eq!(
        recorder.changes.borrow().last().map(Vec::as_slice),
        Some(&[SharedString::from("banana")][..])
    );
    draw(cx, window);
    assert_eq!(
        value(cx, &input),
        "Apple",
        "when the controlled caller keeps the old value the field must match it"
    );
}

#[gpui::test]
fn multi_select_toggles_keeps_the_query_and_stays_open(cx: &mut TestAppContext) {
    cx.enable_accessibility();
    let (window, input, recorder) = open(
        cx,
        Setup {
            multiselect: true,
            ..Setup::default()
        },
    );
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    key(cx, window, "secondary-a");
    type_text(cx, window, "ban");
    key(cx, window, "down");
    key(cx, window, "enter");
    let tree = tree(cx, window);

    assert_eq!(
        recorder.changes.borrow().last().map(Vec::as_slice),
        Some(&[SharedString::from("apple"), SharedString::from("banana")][..])
    );
    assert_eq!(
        value(cx, &input),
        "ban",
        "multi-select must not replace the query with the option text"
    );
    assert_eq!(
        nodes_with_role(&tree, "ListBox").len(),
        1,
        "multi-select must stay open after a toggle, tree: {tree}"
    );
    let selected: Vec<_> = nodes_with_role(&tree, "ListBoxOption")
        .iter()
        .filter(|node| node["aria"]["selected"].as_bool() == Some(true))
        .filter_map(|node| node["aria"]["label"].as_str())
        .collect();
    assert_eq!(selected, vec!["Banana"], "tree: {tree}");
}

#[gpui::test]
fn space_types_normally_until_arrow_navigation_then_activates(cx: &mut TestAppContext) {
    let (window, input, recorder) = open(cx, Setup::default());
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    type_text(cx, window, "a");
    key(cx, window, "space");
    assert_eq!(value(cx, &input), "a ");
    assert!(
        recorder.changes.borrow().is_empty(),
        "Space without keyboard navigation must not choose an option"
    );

    key(cx, window, "down");
    key(cx, window, "space");
    assert_eq!(value(cx, &input), "Apple");
    assert_eq!(
        recorder.changes.borrow().last().map(Vec::as_slice),
        Some(&[SharedString::from("apple")][..])
    );
}

#[gpui::test]
fn freeform_enter_keeps_the_typed_text_and_reports_it(cx: &mut TestAppContext) {
    let (window, input, recorder) = open(
        cx,
        Setup {
            allow_freeform: true,
            ..Setup::default()
        },
    );
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    type_text(cx, window, "dragon");
    key(cx, window, "enter");

    assert_eq!(value(cx, &input), "dragon");
    assert_eq!(
        recorder.freeform.borrow().as_slice(),
        &["dragon".to_owned()]
    );
    assert!(recorder.changes.borrow().is_empty());
}

#[gpui::test]
fn a_disabled_combobox_neither_opens_nor_takes_focus(cx: &mut TestAppContext) {
    cx.enable_accessibility();
    let (window, input, _recorder) = open(
        cx,
        Setup {
            disabled: true,
            ..Setup::default()
        },
    );
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    let tree = tree(cx, window);

    assert_eq!(
        nodes_with_role(&tree, "ListBox").len(),
        0,
        "a disabled combobox must not open, tree: {tree}"
    );
    assert!(!is_focused(cx, window, &input));
}

#[gpui::test]
fn opening_at_a_custom_width_paints_a_clickable_panel_on_the_same_frame(cx: &mut TestAppContext) {
    let (window, input, recorder) = open(
        cx,
        Setup {
            multiselect: true,
            width: Some(px(260.)),
            ..Setup::default()
        },
    );
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    draw(cx, window);
    // Inside a 260px-wide panel but beyond the minimum-width fallback.
    click(cx, window, point(px(268.), px(68.)));
    assert_eq!(
        recorder.changes.borrow().last(),
        Some(&vec![]),
        "the first checkbox toggles off"
    );
    assert!(
        is_focused(cx, window, &input),
        "clicking an option must leave focus in the editor"
    );
    assert_eq!(*recorder.open_changes.borrow(), vec![true]);
    draw(cx, window);
    // Outside the actual panel and trigger, even though vertically between rows.
    click(cx, window, point(px(350.), px(68.)));
    assert_eq!(*recorder.open_changes.borrow(), vec![true, false]);
    assert!(!is_focused(cx, window, &input));
}

#[gpui::test]
fn accepting_controlled_open_preserves_the_pending_query(cx: &mut TestAppContext) {
    let (window, input, recorder) = open(
        cx,
        Setup {
            controlled_open: Some(false),
            ..Setup::default()
        },
    );
    draw(cx, window);
    let focus = cx.update(|cx| input.read(cx).presentation().focus_handle().clone());
    cx.update_window(window.into(), move |_, window, cx| window.focus(&focus, cx))
        .unwrap();
    draw(cx, window);
    type_text(cx, window, "ban");
    assert!(nodes_with_role(&tree(cx, window), "ListBox").is_empty());
    assert_eq!(recorder.open_changes.borrow().last(), Some(&true));
    window
        .update(cx, |harness, _, cx| {
            harness.controlled_open = Some(true);
            cx.notify();
        })
        .unwrap();
    let tree = tree(cx, window);
    let choices = nodes_with_role(&tree, "ListBoxOption");
    assert_eq!(choices.len(), 1, "{tree}");
    assert_eq!(choices[0]["aria"]["label"], "Banana");
    assert_eq!(value(cx, &input), "ban");
}

#[gpui::test]
fn disabled_options_are_skipped_and_explicit_reenable_restores_editing(cx: &mut TestAppContext) {
    let (window, input, recorder) = open(
        cx,
        Setup {
            disabled: true,
            ..Setup::default()
        },
    );
    window
        .update(cx, |harness, _, cx| {
            harness.disabled = false;
            cx.notify();
        })
        .unwrap();
    draw(cx, window);
    click(cx, window, point(px(60.), px(36.)));
    assert!(is_focused(cx, window, &input));
    type_text(cx, window, "kiwi");
    key(cx, window, "down");
    key(cx, window, "enter");
    assert!(recorder.changes.borrow().is_empty());
    let tree = tree(cx, window);
    assert_eq!(nodes_with_role(&tree, "ListBoxOption").len(), 1);
    key(cx, window, "escape");
    assert_eq!(value(cx, &input), "");
}
