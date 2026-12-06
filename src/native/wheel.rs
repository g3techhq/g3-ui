//! `wheel.js` in Rust: a picker wheel column on Dioxus Native.
//!
//! The engine snaps the column itself, from the stylesheet's `scroll-snap-type`
//! on `.g3-wheel-scroll` and `scroll-snap-align` on its rows, as a browser
//! does. What is left is what the script adds: scrolling to the value the app
//! sets, and reporting the row the column comes to rest on, moved to the
//! nearest one that is not disabled.

use super::{Dom, listener, query::attr};
use blitz_dom::{BaseDocument, NodeId, ScrollBehavior};
use dioxus::prelude::*;

/// The rows of the column scrolling inside `scroller`, with whether each is
/// disabled, and the height of one.
fn rows(document: &BaseDocument, scroller: NodeId) -> Option<(Vec<bool>, f64)> {
    let items = document
        .query_selector_all_in(scroller, ".g3-wheel-item")
        .ok()?;
    let first = document.get_node(*items.first()?)?;
    let step = f64::from(first.final_layout().size.height);
    let disabled = items
        .iter()
        .map(|&item| attr(document, item, "data-disabled").as_deref() == Some("true"))
        .collect();
    (step > 0.0).then_some((disabled, step))
}

/// Scroll the column with this scroller id to row `index`. Returns false while
/// it cannot yet: before the column is laid out.
pub(super) fn scroll_to(dom: Dom, id: &str, index: usize, smooth: bool) -> bool {
    dom.with(|document| {
        let Some(scroller) = document.get_element_by_id(id) else {
            return false;
        };
        let Some((_, step)) = rows(document, scroller) else {
            return false;
        };
        let top = index as f64 * step;
        let current = document
            .get_node(scroller)
            .map_or(0.0, |node| node.scroll_offset().y);
        if (current - top).abs() > 1.0 {
            let behavior = if smooth {
                ScrollBehavior::Smooth
            } else {
                ScrollBehavior::Instant
            };
            document.scroll_to(scroller, 0.0, top, behavior);
        }
        true
    })
    .unwrap_or(false)
}

/// The listener for the column's scroller that reports, once a scroll ends,
/// the row it rests on. A disabled row is passed over for the nearest enabled
/// one, which the column then scrolls to.
pub(super) fn settle_listener(dom: Dom, id: String, report: Callback<usize>) -> Attribute {
    listener("onscrollend", move |_: Event<ScrollData>| {
        let settled = dom
            .with(|document| {
                let scroller = document.get_element_by_id(&id)?;
                let (disabled, step) = rows(document, scroller)?;
                let top = document.get_node(scroller)?.scroll_offset().y;
                let last = disabled.len().checked_sub(1)?;
                let requested = ((top / step).round().max(0.0) as usize).min(last);
                let index = (0..=last)
                    .filter(|&row| !disabled[row])
                    .min_by_key(|&row| row.abs_diff(requested))?;
                if index != requested {
                    document.scroll_to(scroller, 0.0, index as f64 * step, ScrollBehavior::Smooth);
                }
                Some(index)
            })
            .flatten();
        if let Some(index) = settled {
            report.call(index);
        }
    })
}
