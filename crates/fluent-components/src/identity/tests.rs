//! Default accessibility identities must survive both full and cached redraws.
use std::{cell::Cell, rc::Rc};

use crate::{Avatar, Badge, CounterBadge, FluentRoot};
use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, StyleRefinement,
    Styled as _, TestAppContext, Window, WindowHandle, div, px, size,
};

#[derive(Clone, Copy, Debug)]
enum Kind {
    Badge,
    Counter,
    Avatar,
}

impl Kind {
    fn element(self, value: u32) -> gpui::AnyElement {
        self.identified_element(value, None)
    }

    fn identified_element(self, value: u32, id: Option<gpui::ElementId>) -> gpui::AnyElement {
        let name = format!("Person {value}");
        match self {
            Self::Badge => {
                let badge = Badge::new(name.clone()).label(name);
                if let Some(id) = id {
                    badge.element_id(id).into_any_element()
                } else {
                    badge.into_any_element()
                }
            }
            Self::Counter => {
                let badge = CounterBadge::new(value);
                if let Some(id) = id {
                    badge.element_id(id).into_any_element()
                } else {
                    badge.into_any_element()
                }
            }
            Self::Avatar => {
                let avatar = Avatar::new(name);
                if let Some(id) = id {
                    avatar.id(id).into_any_element()
                } else {
                    avatar.into_any_element()
                }
            }
        }
    }
}

struct Repeated {
    kind: Kind,
    value: u32,
    root: bool,
}
impl Render for Repeated {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // A loop intentionally uses the same construction site for both siblings.
        let row = div()
            .flex()
            .children((0..2).map(|_| self.kind.element(self.value)));
        if self.root {
            FluentRoot::new().child(row).into_any_element()
        } else {
            row.into_any_element()
        }
    }
}

fn draw<T: Render>(cx: &mut TestAppContext, handle: WindowHandle<T>, refresh: bool) {
    cx.update_window(handle.into(), |_, window, cx| {
        if refresh {
            window.refresh();
        }
        window.draw(cx).clear(cx);
    })
    .unwrap();
}

fn named_ids<T: Render>(cx: &mut TestAppContext, handle: WindowHandle<T>) -> Vec<(String, String)> {
    let json = cx
        .update_window(handle.into(), |_, window, _| window.debug_a11y_tree_json())
        .unwrap()
        .expect("enabled accessibility tree");
    let json: serde_json::Value = serde_json::from_str(&json).unwrap();
    let mut ids: Vec<(String, String)> = json["nodes"]
        .as_object()
        .unwrap()
        .values()
        .filter(|node| node["aria"]["role"].as_str() == Some("Image"))
        .map(|node| {
            (
                node["aria"]["label"].as_str().unwrap().to_owned(),
                node["accesskit_id"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    ids.sort_unstable();
    ids
}

fn ids<T: Render>(cx: &mut TestAppContext, handle: WindowHandle<T>) -> Vec<String> {
    let mut ids: Vec<_> = named_ids(cx, handle)
        .into_iter()
        .map(|(_, id)| id)
        .collect();
    ids.sort_unstable();
    ids
}

#[gpui::test]
fn default_identity_survives_redraw_without_fluent_root(cx: &mut TestAppContext) {
    cx.update(fluent_core::gpui_compat::init_base);
    for kind in [Kind::Badge, Kind::Counter, Kind::Avatar] {
        let handle = cx.open_window(size(px(400.), px(160.)), move |_, _| Repeated {
            kind,
            value: 7,
            root: false,
        });
        cx.enable_accessibility();
        draw(cx, handle, true);
        let before = ids(cx, handle);
        assert_eq!(before.len(), 2, "{kind:?}: both siblings must publish");
        assert_ne!(before[0], before[1]);
        draw(cx, handle, true);
        assert_eq!(
            ids(cx, handle),
            before,
            "{kind:?}: unchanged redraw changed identity"
        );
    }
}

#[gpui::test]
fn default_identity_survives_name_and_count_changes(cx: &mut TestAppContext) {
    cx.update(fluent_core::gpui_compat::init_base);
    for kind in [Kind::Badge, Kind::Counter, Kind::Avatar] {
        let handle = cx.open_window(size(px(400.), px(160.)), move |_, _| Repeated {
            kind,
            value: 7,
            root: true,
        });
        cx.enable_accessibility();
        draw(cx, handle, true);
        let before = ids(cx, handle);
        assert_eq!(before.len(), 2);
        handle
            .update(cx, |view, _, cx| {
                view.value = 8;
                cx.notify();
            })
            .unwrap();
        draw(cx, handle, true);
        assert_eq!(ids(cx, handle), before, "{kind:?}: content is not identity");
    }
}

struct Reordered {
    kind: Kind,
    reverse: bool,
}
impl Render for Reordered {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let order = if self.reverse { [1, 0] } else { [0, 1] };
        FluentRoot::new().child(div().flex().children(order.map(|slot| {
            self.kind.identified_element(
                7 + slot as u32,
                Some(gpui::ElementId::NamedInteger("record".into(), slot)),
            )
        })))
    }
}

#[gpui::test]
fn explicit_identity_survives_reordering(cx: &mut TestAppContext) {
    cx.update(fluent_core::gpui_compat::init_base);
    for kind in [Kind::Badge, Kind::Counter, Kind::Avatar] {
        let handle = cx.open_window(size(px(400.), px(160.)), move |_, _| Reordered {
            kind,
            reverse: false,
        });
        cx.enable_accessibility();
        draw(cx, handle, true);
        let before = named_ids(cx, handle);
        assert_eq!(before.len(), 2);
        handle
            .update(cx, |view, _, _| {
                view.reverse = true;
            })
            .unwrap();
        draw(cx, handle, true);
        assert_eq!(
            named_ids(cx, handle),
            before,
            "{kind:?}: each name must keep its explicit id across position changes"
        );
    }
}

struct Child {
    kind: Kind,
    renders: Rc<Cell<usize>>,
}
impl Render for Child {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.renders.set(self.renders.get() + 1);
        self.kind.element(7)
    }
}
struct Cached {
    left: Entity<Child>,
    right: Entity<Child>,
    width: f32,
}
impl Render for Cached {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        FluentRoot::new().child(
            div()
                .flex()
                .child(
                    self.left
                        .clone()
                        .cached(StyleRefinement::default().w(px(80.)).h(px(48.))),
                )
                .child(
                    self.right
                        .clone()
                        .cached(StyleRefinement::default().w(px(self.width)).h(px(48.))),
                ),
        )
    }
}

#[gpui::test]
fn default_identity_survives_a_cached_sibling(cx: &mut TestAppContext) {
    cx.update(fluent_core::gpui_compat::init_base);
    for kind in [Kind::Badge, Kind::Counter, Kind::Avatar] {
        let left = Rc::new(Cell::new(0));
        let right = Rc::new(Cell::new(0));
        let (left_count, right_count) = (left.clone(), right.clone());
        let handle = cx.open_window(size(px(400.), px(160.)), move |_, cx| Cached {
            left: cx.new(|_| Child {
                kind,
                renders: left,
            }),
            right: cx.new(|_| Child {
                kind,
                renders: right,
            }),
            width: 80.,
        });
        cx.enable_accessibility();
        draw(cx, handle, true);
        let before = ids(cx, handle);
        assert_eq!(before.len(), 2);
        let counts = (left_count.get(), right_count.get());
        handle
            .update(cx, |view, _, _| {
                view.width = 81.;
            })
            .unwrap();
        draw(cx, handle, false);
        assert_eq!(
            left_count.get(),
            counts.0,
            "left view must actually hit the cache"
        );
        assert_eq!(
            right_count.get(),
            counts.1 + 1,
            "right view must actually render"
        );
        // GPUI's debug snapshot may contain only nodes from the invalidated view.
        let after = ids(cx, handle);
        assert!(!after.is_empty(), "{kind:?}: invalidated view must publish");
        assert!(
            after.iter().all(|id| before.contains(id)),
            "{kind:?}: cached sibling changed ids: {before:?} -> {after:?}"
        );
    }
}
