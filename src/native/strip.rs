//! `hscroll.js` in Rust: a strip that scrolls sideways (a scrollable segment
//! or tab list, a shelf), on Dioxus Native.
//!
//! A finger pans and snaps the strip natively. What the script adds, done
//! here: marking the ends that have more past them (`data-overflow-start` and
//! `-end`, which the stylesheet fades), sliding a scrollable segment's
//! indicator under its selected button, and keeping the selected item in
//! view. A mouse drag and a vertical wheel over the strip, which the script
//! also handles for desktop browsers, are not ported.

use super::query::{attr, set_attr};
use blitz_dom::{BaseDocument, NodeId, ScrollBehavior};

/// How far from an end the selected item is kept, in CSS pixels.
const MARGIN: f64 = 16.0;

/// The strip's selected item: a direct child with `aria-checked` or
/// `aria-selected` "true".
fn selected(document: &BaseDocument, strip: NodeId) -> Option<NodeId> {
    let node = document.get_node(strip)?;
    node.children.iter().copied().find(|&child| {
        attr(document, child, "aria-checked").as_deref() == Some("true")
            || attr(document, child, "aria-selected").as_deref() == Some("true")
    })
}

/// The selected item of the strip with this id.
pub(super) fn selected_in(document: &BaseDocument, id: &str) -> Option<NodeId> {
    selected(document, document.get_element_by_id(id)?)
}

/// Mark the ends of the strip with this id that have more past them.
pub(super) fn mark_edges(document: &mut BaseDocument, id: &str) {
    let Some(strip) = document.get_element_by_id(id) else {
        return;
    };
    let Some(node) = document.get_node(strip) else {
        return;
    };
    let position = node.scroll_offset().x;
    let max = f64::from(node.scroll_width()) - f64::from(node.client_width());
    let start = (position > 1.0).to_string();
    let end = (position < max - 1.0).to_string();
    set_attr(document, strip, "data-overflow-start", Some(&start));
    set_attr(document, strip, "data-overflow-end", Some(&end));
}

/// Place a scrollable segment's indicator under its selected button. Returns
/// whether it was placed for the first time: the caller marks it placed a frame
/// later, so that the first placement is not animated.
pub(super) fn place_indicator(document: &mut BaseDocument, id: &str) -> bool {
    let Some(strip) = document.get_element_by_id(id) else {
        return false;
    };
    let is_segment = attr(document, strip, "class").is_some_and(|class| {
        class
            .split_whitespace()
            .any(|c| c == "g3-segment-scrollable")
    });
    if !is_segment {
        return false;
    }
    let Some(button) = selected(document, strip) else {
        set_attr(document, strip, "data-indicator-placed", None);
        return false;
    };
    let Some(layout) = document.get_node(button).map(|node| *node.final_layout()) else {
        return false;
    };
    document.set_style_property(
        strip,
        "--g3-segment-indicator-left",
        &format!("{}px", layout.location.x),
    );
    document.set_style_property(
        strip,
        "--g3-segment-indicator-width",
        &format!("{}px", layout.size.width),
    );
    attr(document, strip, "data-indicator-placed").is_none()
}

/// Mark the indicator of the strip with this id placed: it slides from now on.
pub(super) fn indicator_placed(document: &mut BaseDocument, id: &str) {
    if let Some(strip) = document.get_element_by_id(id) {
        set_attr(document, strip, "data-indicator-placed", Some(""));
    }
}

/// Scroll the strip with this id so that its selected item is in view, with a
/// margin from the ends; smoothly with `animate`. Returns the item, or `None`
/// while there is none (or the strip is not there yet).
pub(super) fn reveal_selected(
    document: &mut BaseDocument,
    id: &str,
    animate: bool,
) -> Option<NodeId> {
    let strip = document.get_element_by_id(id)?;
    let item = selected(document, strip)?;
    let node = document.get_node(strip)?;
    let position = node.scroll_offset().x;
    let width = f64::from(node.client_width());
    let layout = document.get_node(item)?.final_layout();
    let left = f64::from(layout.location.x);
    let right = left + f64::from(layout.size.width);
    let behavior = if animate {
        ScrollBehavior::Smooth
    } else {
        ScrollBehavior::Instant
    };
    if left < position + MARGIN {
        document.scroll_to(strip, left - MARGIN, 0.0, behavior);
    } else if right > position + width - MARGIN {
        document.scroll_to(strip, right - width + MARGIN, 0.0, behavior);
    }
    Some(item)
}
