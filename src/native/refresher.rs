//! `refresher.js` in Rust: pull to refresh on Dioxus Native.
//!
//! A downward drag that starts with the nearest scroller at its top pulls
//! the content down, with resistance past the threshold, and letting go
//! past the threshold asks for a refresh. The indicator's state belongs to
//! the gesture: it stays `refreshing` until the app's flag clears.

use super::{
    Dom, listener,
    query::{attr, computed, parent, set_attr, set_px},
};
use blitz_dom::{BaseDocument, NodeId};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc, time::Duration};

/// What the indicator says while pulling, past the threshold, and
/// refreshing.
#[derive(Clone, PartialEq, Default)]
pub(crate) struct Prompts {
    pub(crate) pull: String,
    pub(crate) release: String,
    pub(crate) refreshing: String,
}

/// The element ids and numbers of one refresher.
#[derive(Clone)]
pub(crate) struct Refresher {
    pub(crate) root: String,
    pub(crate) label: String,
    /// The pull, in pixels, that triggers a refresh.
    pub(crate) threshold: f64,
    /// How much of the movement past the threshold the content follows.
    pub(crate) elastic: f64,
}

#[derive(Default)]
struct Pull {
    dragging: bool,
    engaged: bool,
    captured: bool,
    pending: bool,
    start: (f64, f64),
    distance: f64,
}

/// Whether the nearest ancestor that scrolls is at its top (or nothing
/// scrolls).
fn at_top(document: &BaseDocument, root: NodeId) -> bool {
    let mut current = parent(document, root);
    while let Some(id) = current {
        let overflow = computed(document, id, "overflow-y");
        if let Some(node) = document.get_node(id)
            && (overflow == "auto" || overflow == "scroll")
            && node.scroll_height() > node.client_height()
        {
            return node.scroll_offset().y <= 0.0;
        }
        current = parent(document, id);
    }
    true
}

fn flag(document: &BaseDocument, root: NodeId, name: &str) -> bool {
    attr(document, root, name).as_deref() == Some("true")
}

fn set_label(document: &mut BaseDocument, label: &str, text: &str) {
    let text_node = document
        .get_element_by_id(label)
        .and_then(|label| document.get_node(label))
        .and_then(|label| label.children.first().copied());
    if let Some(text_node) = text_node {
        document.mutate().set_node_text(text_node, text);
    }
}

impl Refresher {
    fn set_pull(&self, document: &mut BaseDocument, prompts: &Prompts, distance: f64) {
        let Some(root) = document.get_element_by_id(&self.root) else {
            return;
        };
        set_px(document, root, "--g3-refresher-pull", Some(distance));
        document.set_style_property(
            root,
            "--g3-refresher-progress",
            &(distance / self.threshold).min(1.4).to_string(),
        );
        let state = if distance > 0.0 { "pulling" } else { "idle" };
        set_attr(document, root, "data-state", Some(state));
        let text = if distance >= self.threshold {
            &prompts.release
        } else {
            &prompts.pull
        };
        set_label(document, &self.label, text);
    }
}

/// The listeners for a refresher's root element. `send` asks the app to
/// refresh.
pub(crate) fn pull_listeners(
    dom: Dom,
    refresher: Refresher,
    prompts: ReadSignal<Prompts>,
    send: Callback<bool>,
) -> Vec<Attribute> {
    let pull = Rc::new(RefCell::new(Pull::default()));

    let down = {
        let (pull, refresher) = (pull.clone(), refresher.clone());
        listener("onpointerdown", move |event: Event<PointerData>| {
            let mut pull = pull.borrow_mut();
            if pull.dragging || pull.pending || !event.is_primary() {
                return;
            }
            let ready = dom.with(|document| {
                document
                    .get_element_by_id(&refresher.root)
                    .is_some_and(|root| {
                        !flag(document, root, "data-refreshing")
                            && !flag(document, root, "data-disabled")
                            && at_top(document, root)
                    })
            });
            if ready != Some(true) {
                return;
            }
            let point = event.client_coordinates();
            *pull = Pull {
                dragging: true,
                start: (point.x, point.y),
                ..Pull::default()
            };
        })
    };

    let moved = {
        let (pull, refresher) = (pull.clone(), refresher.clone());
        listener("onpointermove", move |event: Event<PointerData>| {
            let mut pull = pull.borrow_mut();
            if !pull.dragging {
                return;
            }
            let point = event.client_coordinates();
            let (dx, dy) = (point.x - pull.start.0, point.y - pull.start.1);
            // A sideways drag belongs to whatever scrolls sideways under the
            // finger, such as a chip strip.
            if !pull.engaged && dx.abs() > dy.abs() {
                pull.dragging = false;
                return;
            }
            let prompts = prompts.peek().clone();
            if dy <= 0.0 {
                if pull.engaged {
                    pull.engaged = false;
                    pull.distance = 0.0;
                    dom.with(|document| refresher.set_pull(document, &prompts, 0.0));
                }
                return;
            }
            let pointer = event.pointer_id();
            let threshold = refresher.threshold;
            let distance = if dy > threshold {
                threshold + (dy - threshold) * refresher.elastic
            } else {
                dy
            }
            .min(threshold * 2.5);
            let engaged = dom.with(|document| {
                let root = document.get_element_by_id(&refresher.root)?;
                if !pull.engaged && !at_top(document, root) {
                    return None;
                }
                // A pull starts on the refresher but may end anywhere. Taken
                // once the finger is past a tap, so a press inside still
                // clicks what it pressed.
                if !pull.captured
                    && dy > 4.0
                    && let Some(pointer) = BlitzPointerId::from_i32(pointer)
                {
                    document.set_pointer_capture(root, pointer);
                    pull.captured = true;
                }
                refresher.set_pull(document, &prompts, distance);
                Some(())
            });
            if engaged.flatten().is_some() {
                pull.engaged = true;
                pull.distance = distance;
                event.prevent_default();
            }
        })
    };

    let up = {
        let (pull, refresher) = (pull.clone(), refresher.clone());
        listener("onpointerup", move |_: Event<PointerData>| {
            let mut state = pull.borrow_mut();
            if !state.dragging {
                return;
            }
            state.dragging = false;
            if !state.engaged {
                return;
            }
            state.engaged = false;
            let prompts_now = prompts.peek().clone();
            if state.distance < refresher.threshold {
                state.distance = 0.0;
                dom.with(|document| refresher.set_pull(document, &prompts_now, 0.0));
                return;
            }
            state.pending = true;
            drop(state);
            dom.with(|document| {
                let Some(root) = document.get_element_by_id(&refresher.root) else {
                    return;
                };
                set_px(document, root, "--g3-refresher-pull", Some(0.0));
                document.set_style_property(root, "--g3-refresher-progress", "1");
                set_attr(document, root, "data-state", Some("refreshing"));
                set_label(document, &refresher.label, &prompts_now.refreshing);
            });
            send.call(true);
            // The indicator goes back once the app's `refreshing` flag has
            // cleared; a fast refresh may never re-render the label.
            let (pull, refresher) = (pull.clone(), refresher.clone());
            spawn(async move {
                loop {
                    dioxus_timers::sleep(Duration::from_millis(100)).await;
                    let prompts = prompts.peek().clone();
                    let settled = dom.with(|document| {
                        let Some(root) = document.get_element_by_id(&refresher.root) else {
                            return true;
                        };
                        if flag(document, root, "data-refreshing") {
                            set_label(document, &refresher.label, &prompts.refreshing);
                            return false;
                        }
                        set_attr(document, root, "data-state", Some("idle"));
                        document.set_style_property(root, "--g3-refresher-progress", "0");
                        set_label(document, &refresher.label, &prompts.pull);
                        true
                    });
                    if settled != Some(false) {
                        pull.borrow_mut().pending = false;
                        break;
                    }
                }
            });
        })
    };

    let cancel = listener("onpointercancel", move |_: Event<PointerData>| {
        let mut pull = pull.borrow_mut();
        pull.dragging = false;
        pull.engaged = false;
        pull.distance = 0.0;
        let prompts = prompts.peek().clone();
        dom.with(|document| refresher.set_pull(document, &prompts, 0.0));
    });

    vec![down, moved, up, cancel]
}
