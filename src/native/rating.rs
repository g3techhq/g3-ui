//! `rating.js` in Rust: pressing and dragging across the stars of a `Rating`
//! on Dioxus Native.
//!
//! The press picks the value under the finger and the drag follows it, by
//! whole stars or halves; each value it lands on is reported as the script's
//! `input`, and the end of the drag (release, cancel, or leaving the stars)
//! as `commit`. A press never clears the rating: that is the keyboard's Home.

use super::{
    Dom, RatingGesture, listener,
    query::{attr, rect},
};
use blitz_dom::{BaseDocument, NodeId};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};

/// The value a pointer at `client_x` (CSS pixels) picks in the row with this
/// id. Snaps to whole stars, or halves when the row allows them.
fn value_at(document: &BaseDocument, row: NodeId, client_x: f64) -> Option<f64> {
    let stars: Vec<NodeId> = document
        .get_node(row)?
        .children
        .iter()
        .copied()
        .filter(|&child| {
            attr(document, child, "class")
                .is_some_and(|class| class.split_whitespace().any(|c| c == "g3-rating-star"))
        })
        .collect();
    let max = stars.len();
    let first = rect(document, *stars.first()?)?;
    let size = first.width();
    if size <= 0.0 {
        return None;
    }
    // Measured, so the stars may shrink to fit and the gap may change.
    let pitch = match stars.get(1).and_then(|&second| rect(document, second)) {
        Some(second) => (second.left - first.left).abs(),
        None => size,
    }
    .max(1.0);
    let offset = client_x - first.left;
    let index = ((offset / pitch).floor().max(0.0) as usize).min(max - 1);
    let half = attr(document, row, "data-half").as_deref() == Some("true");
    let step = if half && offset - index as f64 * pitch < size / 2.0 {
        0.5
    } else {
        1.0
    };
    let least = if half { 0.5 } else { 1.0 };
    Some((index as f64 + step).clamp(least, max as f64))
}

/// The listeners for an interactive rating row with element id `id`.
pub(crate) fn drag_listeners(
    dom: Dom,
    id: String,
    report: Callback<RatingGesture>,
) -> Vec<Attribute> {
    // The pointer being followed, and the last value reported.
    let active = Rc::new(Cell::new(None::<i32>));
    let last = Rc::new(Cell::new(None::<f64>));

    let pick = {
        let (id, last) = (id.clone(), last.clone());
        move |client_x: f64| {
            let value = dom
                .with(|document| {
                    let row = document.get_element_by_id(&id)?;
                    value_at(document, row, client_x)
                })
                .flatten();
            if let Some(value) = value
                && last.get() != Some(value)
            {
                last.set(Some(value));
                report.call(RatingGesture::Input(value));
            }
        }
    };

    let down = {
        let (active, last, id, pick) = (active.clone(), last.clone(), id.clone(), pick.clone());
        listener("onpointerdown", move |event: Event<PointerData>| {
            if active.get().is_some() {
                return;
            }
            let pointer = event.pointer_id();
            dom.with(|document| {
                if let (Some(row), Some(pointer)) = (
                    document.get_element_by_id(&id),
                    BlitzPointerId::from_i32(pointer),
                ) {
                    document.set_pointer_capture(row, pointer);
                }
            });
            active.set(Some(pointer));
            last.set(None);
            event.prevent_default();
            pick(event.client_coordinates().x);
        })
    };

    let moved = {
        let active = active.clone();
        listener("onpointermove", move |event: Event<PointerData>| {
            if active.get() == Some(event.pointer_id()) {
                pick(event.client_coordinates().x);
            }
        })
    };

    let finish = move |event: Event<PointerData>| {
        if active.get() == Some(event.pointer_id()) {
            active.set(None);
            report.call(RatingGesture::Commit);
        }
    };
    vec![
        down,
        moved,
        listener("onpointerup", finish.clone()),
        listener("onpointercancel", finish.clone()),
        listener("onpointerleave", finish),
    ]
}
