//! Sideways scrolling for a strip that overflows its width: a scrollable
//! [`SegmentGroup`](crate::SegmentGroup) or a [`Shelf`](crate::Shelf).
use super::overlay::js_string;
use dioxus::prelude::*;

/// Touch already pans a strip natively. This adds the pointer cases a desktop
/// needs, marks the edges that have more past them, and keeps a selected item
/// in view.
///
/// Two things it takes care not to do. A wheel over a strip already against
/// one of its ends is left to the page, so a strip can never trap the page
/// beneath it. And wheel deltas are converted from lines and pages to pixels
/// first, since a three-line scroll read as three pixels looks like nothing
/// happened at all.
const SCRIPT: &str = include_str!("hscroll.js");

/// Gives the element with this id sideways scrolling, once it is mounted.
/// `enabled` lets a component switch it on only when it overflows by design.
/// Returns the listeners to spread into that element: on Dioxus Native the
/// script's work is done in Rust (`native::use_strip`); empty in a web view.
pub(crate) fn use_horizontal_scroll(id: String, enabled: bool) -> Vec<Attribute> {
    super::script::use_dom_script::<()>(
        crate::native::web_script(|| SCRIPT.replace("__ID__", &js_string(&id))).filter(|_| enabled),
        |_| {},
    );
    crate::native::use_strip(&id, enabled)
}

#[cfg(test)]
mod tests {
    use super::SCRIPT;

    #[test]
    fn a_wheel_at_a_stop_is_left_to_the_page() {
        // The early return has to come before preventDefault, or the strip
        // traps the page whenever it is scrolled to an end.
        let stop = SCRIPT.find("Against a stop").expect("stop check");
        let prevent = SCRIPT
            .rfind("event.preventDefault();")
            .expect("preventDefault");
        assert!(stop < prevent);
    }

    #[test]
    fn wheel_lines_and_pages_become_pixels() {
        assert!(SCRIPT.contains("event.deltaMode === 1"));
        assert!(SCRIPT.contains("event.deltaMode === 2"));
    }

    #[test]
    fn a_mouse_drag_coasts_to_a_stop_instead_of_snapping() {
        assert!(SCRIPT.contains("const coast"));
        assert!(SCRIPT.contains("wheelTarget"));
        // The stylesheet snaps touch alone; the script must not snap either,
        // or a released drag jumps to the nearest item.
        assert!(!SCRIPT.contains("nearestSnap"));
    }
}
