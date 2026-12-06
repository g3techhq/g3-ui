//! `tabs.js` in Rust: a horizontal touch swipe across a `Tabs` selects the
//! adjacent tab on Dioxus Native.
//!
//! A press stays a tap until the finger has moved sideways past the slop.
//! Controls and gesture owners inside the tabs keep their own input.

use super::{
    Dom, listener,
    query::{attr, closest_class, computed, has_class, parent, tag},
};
use blitz_dom::{BaseDocument, NodeId};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc};

/// What keeps a horizontal drag for itself.
const OWNERS: [&str; 6] = [
    "g3-swipe-item",
    "g3-reorder",
    "g3-clock",
    "g3-wheel",
    "g3-shelf-track",
    "g3-segment-scrollable",
];

struct Swipe {
    pointer: i32,
    x: f64,
    y: f64,
    dx: f64,
    captured: bool,
}

/// The innermost swipeable `Tabs` around `node`, unless something between
/// them owns the gesture.
fn swipe_root(document: &BaseDocument, node: NodeId) -> Option<NodeId> {
    let mut current = Some(node);
    while let Some(id) = current {
        if has_class(document, id, "g3-tabs") {
            return (attr(document, id, "data-swipe").as_deref() == Some("true")).then_some(id);
        }
        let typing = matches!(
            tag(document, id).as_deref(),
            Some("input" | "textarea" | "select")
        );
        if typing
            || attr(document, id, "contenteditable").as_deref() == Some("true")
            || attr(document, id, "role").as_deref() == Some("slider")
            || OWNERS.iter().any(|class| has_class(document, id, class))
        {
            return None;
        }
        current = parent(document, id);
    }
    None
}

/// Click the tab beside the selected one: the next for a swipe towards the
/// start, the previous for one towards the end.
fn select_adjacent(document: &mut BaseDocument, root: NodeId, dx: f64) {
    let tabs: Vec<NodeId> = document
        .query_selector_all_in(root, "[role=\"tab\"]")
        .map(|tabs| tabs.into_iter().collect())
        .unwrap_or_default();
    let tabs: Vec<NodeId> = tabs
        .into_iter()
        .filter(|tab| {
            closest_class(document, *tab, "g3-tabs") == Some(root)
                && attr(document, *tab, "disabled").is_none()
                && attr(document, *tab, "aria-disabled").as_deref() != Some("true")
        })
        .collect();
    let selected = tabs
        .iter()
        .position(|tab| attr(document, *tab, "aria-selected").as_deref() == Some("true"));
    let Some(selected) = selected else {
        return;
    };
    let rtl = computed(document, root, "direction") == "rtl";
    let forwards = (dx < 0.0) != rtl;
    let next = if forwards {
        selected.checked_add(1)
    } else {
        selected.checked_sub(1)
    };
    if let Some(tab) = next.and_then(|index| tabs.get(index)) {
        document.click(*tab);
    }
}

/// The listeners for a `Tabs` root with this element id.
pub(crate) fn swipe_listeners(dom: Dom, root_id: String) -> Vec<Attribute> {
    let active = Rc::new(RefCell::new(None::<Swipe>));

    let down = {
        let (active, root_id) = (active.clone(), root_id.clone());
        listener("onpointerdown", move |event: Event<PointerData>| {
            if event.pointer_type() == "mouse" || !event.is_primary() || active.borrow().is_some() {
                return;
            }
            let point = event.client_coordinates();
            let ours = dom.with(|document| {
                let root = document.get_element_by_id(&root_id)?;
                let hit = document.hit(point.x as f32, point.y as f32)?;
                (swipe_root(document, hit.node_id) == Some(root)).then_some(())
            });
            if ours.flatten().is_some() {
                *active.borrow_mut() = Some(Swipe {
                    pointer: event.pointer_id(),
                    x: point.x,
                    y: point.y,
                    dx: 0.0,
                    captured: false,
                });
            }
        })
    };

    let moved = {
        let (active, root_id) = (active.clone(), root_id.clone());
        listener("onpointermove", move |event: Event<PointerData>| {
            let mut active = active.borrow_mut();
            let Some(swipe) = active
                .as_mut()
                .filter(|swipe| swipe.pointer == event.pointer_id())
            else {
                return;
            };
            let point = event.client_coordinates();
            swipe.dx = point.x - swipe.x;
            let dy = point.y - swipe.y;
            if !swipe.captured {
                if dy.abs() > 10.0 && dy.abs() >= swipe.dx.abs() {
                    *active = None;
                    return;
                }
                if swipe.dx.abs() <= 10.0 || swipe.dx.abs() <= dy.abs() {
                    return;
                }
                swipe.captured = true;
                let pointer = swipe.pointer;
                dom.with(|document| {
                    if let (Some(root), Some(pointer)) = (
                        document.get_element_by_id(&root_id),
                        BlitzPointerId::from_i32(pointer),
                    ) {
                        document.set_pointer_capture(root, pointer);
                    }
                });
            }
            event.prevent_default();
        })
    };

    let end = move |cancelled: bool| {
        let (active, root_id) = (active.clone(), root_id.clone());
        move |event: Event<PointerData>| {
            let swipe = {
                let mut active = active.borrow_mut();
                if active
                    .as_ref()
                    .is_none_or(|swipe| swipe.pointer != event.pointer_id())
                {
                    return;
                }
                active.take()
            };
            let Some(swipe) = swipe.filter(|swipe| swipe.captured) else {
                return;
            };
            if cancelled || swipe.dx.abs() < 48.0 {
                return;
            }
            dom.with(|document| {
                if let Some(root) = document.get_element_by_id(&root_id) {
                    select_adjacent(document, root, swipe.dx);
                }
            });
        }
    };

    vec![
        down,
        moved,
        listener("onpointerup", end(false)),
        listener("onpointercancel", end(true)),
    ]
}
