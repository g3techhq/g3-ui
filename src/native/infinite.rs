//! `infinite_scroll.js` in Rust: asking for the next page when the end of a
//! list comes near, on Dioxus Native.
//!
//! The script watches its sentinel with an `IntersectionObserver` whose root
//! margin starts loading early. Here the sentinel's own box is stretched by
//! that margin towards the list (a negative margin and the same padding, so
//! nothing else moves) and its `onvisible` says when it has come into view.

use super::{
    Dom, FRAME, listener,
    query::{computed, parent},
};
use blitz_dom::{BaseDocument, NodeId, ScrollBehavior};
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};

/// The nearest ancestor that scrolls: a page's content, or a table that
/// scrolls inside its own frame.
fn scroller(document: &BaseDocument, sentinel: NodeId) -> Option<NodeId> {
    let mut current = parent(document, sentinel);
    while let Some(id) = current {
        let overflow = computed(document, id, "overflow-y");
        if overflow == "auto" || overflow == "scroll" {
            return Some(id);
        }
        current = parent(document, id);
    }
    None
}

/// How far the scroller is from its bottom, and how tall its content is.
fn place(document: &BaseDocument, sentinel: &str) -> Option<(NodeId, f64, f64)> {
    let sentinel = document.get_element_by_id(sentinel)?;
    let scroller = scroller(document, sentinel)?;
    let node = document.get_node(scroller)?;
    let height = f64::from(node.scroll_height());
    Some((scroller, height - node.scroll_offset().y, height))
}

/// One sentinel: where it is, and what it is waiting for.
struct Sentinel {
    dom: Dom,
    id: String,
    /// Whether it sits before the first item.
    top: bool,
    /// Whether a page is loading or everything has loaded.
    blocked: ReadSignal<bool>,
    on_load: Callback<()>,
    /// In view.
    visible: Cell<bool>,
    /// Which request is being followed up.
    request: Cell<u64>,
}

impl Sentinel {
    /// Ask for a page if the sentinel is in view and nothing is loading, and
    /// follow the request until its rows have landed.
    fn load(self: &Rc<Self>) {
        if !self.visible.get() || *self.blocked.peek() {
            return;
        }
        let token = self.request.get() + 1;
        self.request.set(token);
        // Loading above the view would push what the user is reading down,
        // so their distance from the bottom is kept while rows arrive.
        let before = self
            .dom
            .with(|document| place(document, &self.id))
            .flatten();
        self.on_load.call(());

        let this = self.clone();
        spawn(async move {
            let mut loaded = false;
            let mut landed = 0;
            // Followed for ten seconds: a page that never arrives is not asked
            // for again until the sentinel leaves the view and returns.
            for _ in 0..600 {
                dioxus_timers::sleep(FRAME).await;
                if this.request.get() != token {
                    return;
                }
                let loading = *this.blocked.peek();
                loaded |= loading;
                let now = this
                    .dom
                    .with(|document| place(document, &this.id))
                    .flatten();
                let grew = matches!(
                    (before, now),
                    (Some((_, _, before)), Some((_, _, now))) if now != before
                );
                if this.top
                    && let (Some((_, from_bottom, _)), Some((scroller, _, height))) = (before, now)
                {
                    this.dom.with(|document| {
                        document.scroll_to(
                            scroller,
                            0.0,
                            height - from_bottom,
                            ScrollBehavior::Instant,
                        );
                    });
                }
                if loading {
                    continue;
                }
                // The page has landed, or was synchronous and only grew the
                // list. The place is held through one more layout.
                if loaded || grew {
                    landed += 1;
                    if landed >= 2 {
                        // `onvisible` only speaks when visibility changes, and
                        // the sentinel may still be in view with room to fill.
                        this.load();
                        return;
                    }
                }
            }
        });
    }
}

/// The attributes for the sentinel with element id `id`: its stretch by
/// `margin` pixels towards the list, and the listener that asks for a page.
/// `top` is whether it sits before the first item. `blocked` is whether a
/// page is loading or everything has loaded.
pub(crate) fn attributes(
    dom: Dom,
    id: String,
    margin: u32,
    top: bool,
    blocked: ReadSignal<bool>,
    on_load: Callback<()>,
) -> Vec<Attribute> {
    let side = if top { "bottom" } else { "top" };
    let stretch = Attribute::new(
        "style",
        format!("margin-{side}: -{margin}px; padding-{side}: {margin}px; pointer-events: none;"),
        None,
        false,
    );
    let sentinel = Rc::new(Sentinel {
        dom,
        id,
        top,
        blocked,
        on_load,
        visible: Cell::new(false),
        request: Cell::new(0),
    });
    let seen = listener("onvisible", move |event: Event<VisibleData>| {
        let intersecting = event.is_intersecting().unwrap_or(false);
        sentinel.visible.set(intersecting);
        if intersecting {
            sentinel.load();
        }
    });

    vec![stretch, seen]
}
