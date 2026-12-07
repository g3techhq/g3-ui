//! `swipe.js` in Rust: swiping a `SwipeItem` row on Dioxus Native.
//!
//! A press becomes a swipe once the finger has moved sideways past the slop
//! and further than it moved up or down; then the row takes the pointer and
//! the page stops scrolling. The row follows the finger, uncovering an edge's
//! actions (reveal), or running one past a threshold (activate), or sliding
//! away and collapsing (dismiss). A press held still is a long press.
//! Reports use the script's kinds and `[offset, ratio, committed]` values.
//! Left-to-right rows only; the stand-in toast the script shows for a
//! confirmed activate swipe is not needed here, where the app's own toast
//! appears in the same frame.

use super::{
    Dom, listener,
    query::{attr, rect, set_attr},
};
use blitz_dom::{BaseDocument, NodeId};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc, time::Duration};

const REVEAL_WIDTH: f64 = 88.0;
const ACTIVATE_WIDTH: f64 = 136.0;
const DISMISS_WIDTH: f64 = 104.0;
const FULL_SWIPE_MARGIN: f64 = 30.0;
const ELASTIC_FACTOR: f64 = 0.55;
const ACTIVATE_RATIO: f64 = 0.48;
const ACTIVATE_SOFTENING: f64 = 0.72;
const DISMISS_OFFSET: f64 = 430.0;
const DISMISS_EXIT: Duration = Duration::from_millis(560);
const DISMISS_COLLAPSE: Duration = Duration::from_millis(180);
const LONG_PRESS: Duration = Duration::from_millis(500);
const LONG_PRESS_SLOP: f64 = 8.0;
const HORIZONTAL_SLOP: f64 = 10.0;

/// A report to the row: the script's message kind and values.
pub(crate) type SwipeReport = (&'static str, [f64; 3]);

#[derive(Clone, Copy, PartialEq)]
enum Behavior {
    Reveal,
    Activate,
    Dismiss,
}

#[derive(Clone, Copy)]
struct Edge {
    behavior: Behavior,
    width: f64,
}

#[derive(Clone, Copy, Default)]
struct Geometry {
    start: Option<Edge>,
    end: Option<Edge>,
}

impl Geometry {
    fn edge(self, offset: f64) -> Option<Edge> {
        if offset > 0.0 {
            self.start
        } else if offset < 0.0 {
            self.end
        } else {
            None
        }
    }
}

struct Gesture {
    pointer: i32,
    x: f64,
    y: f64,
    base: f64,
    resting: f64,
    geometry: Geometry,
    offset: f64,
    horizontal: bool,
    moved: bool,
    long_pressed: bool,
    serial: u64,
}

#[derive(Default)]
struct Row {
    rest: f64,
    active: Option<Gesture>,
    serial: u64,
}

fn edge_for(document: &BaseDocument, row: NodeId, side: &str) -> Option<Edge> {
    if attr(document, row, &format!("data-has-{side}")).as_deref() != Some("true") {
        return None;
    }
    let behavior = match attr(document, row, &format!("data-{side}-behavior")).as_deref() {
        Some("activate") => Behavior::Activate,
        Some("dismiss") => Behavior::Dismiss,
        _ => Behavior::Reveal,
    };
    let width = match behavior {
        Behavior::Activate => ACTIVATE_WIDTH,
        Behavior::Dismiss => DISMISS_WIDTH,
        // Revealed actions are as wide as their buttons.
        Behavior::Reveal => {
            let class = format!("g3-swipe-actions-{side}");
            document
                .get_node(row)
                .and_then(|node| {
                    node.children.iter().copied().find(|&child| {
                        attr(document, child, "class")
                            .is_some_and(|c| c.split_whitespace().any(|c| c == class))
                    })
                })
                .and_then(|actions| rect(document, actions))
                .map(|bounds| bounds.width())
                .filter(|width| *width > 0.0)
                .unwrap_or(REVEAL_WIDTH)
                .max(1.0)
        }
    };
    Some(Edge { behavior, width })
}

fn geometry(document: &BaseDocument, row: NodeId) -> Geometry {
    Geometry {
        start: edge_for(document, row, "start"),
        end: edge_for(document, row, "end"),
    }
}

/// Where the row sits for a raw drag distance toward `edge`.
fn offset_for(edge: Edge, raw: f64) -> f64 {
    let limit = edge.width.max(1.0);
    match edge.behavior {
        Behavior::Reveal => raw.clamp(-edge.width, edge.width),
        Behavior::Dismiss => {
            if raw > limit {
                limit + (raw - limit) * ELASTIC_FACTOR
            } else if raw < -limit {
                -limit + (raw + limit) * ELASTIC_FACTOR
            } else {
                raw
            }
        }
        Behavior::Activate => {
            let soften_from = limit * ACTIVATE_SOFTENING;
            let distance = raw.abs();
            if distance <= soften_from {
                return raw;
            }
            let extra = distance - soften_from;
            let remaining = (limit - soften_from).max(1.0);
            raw.signum() * (soften_from + remaining * (extra / (extra + remaining)))
        }
    }
}

fn committed_at(edge: Edge, offset: f64) -> bool {
    match edge.behavior {
        Behavior::Activate => offset.abs() >= edge.width * ACTIVATE_RATIO,
        _ => offset.abs() >= edge.width + FULL_SWIPE_MARGIN,
    }
}

fn values(offset: f64, edge: Option<Edge>, committed: bool) -> [f64; 3] {
    let ratio = edge.map_or(0.0, |edge| offset / edge.width);
    [offset, ratio, if committed { 1.0 } else { 0.0 }]
}

/// Draw the row at `offset`, through the custom properties and attributes
/// the stylesheet reads.
fn paint(
    document: &mut BaseDocument,
    row: NodeId,
    offset: f64,
    dragging: bool,
    geometry: Geometry,
) {
    let edge = geometry.edge(offset);
    let width = edge.map_or(REVEAL_WIDTH, |edge| edge.width);
    document.set_style_property(row, "--g3-swipe-offset", &format!("{offset}px"));
    document.set_style_property(
        row,
        "--g3-swipe-progress",
        &(offset / width).abs().min(1.4).to_string(),
    );
    document.set_style_property(
        row,
        "--g3-swipe-exit",
        if offset < 0.0 { "-1" } else { "1" },
    );
    set_attr(document, row, "data-dragging", dragging.then_some("true"));
    let exposed = if offset > 0.0 {
        Some("start")
    } else if offset < 0.0 {
        Some("end")
    } else {
        None
    };
    set_attr(document, row, "data-exposed", exposed);
    let committed =
        edge.is_some_and(|edge| edge.behavior != Behavior::Reveal && committed_at(edge, offset));
    set_attr(document, row, "data-committed", committed.then_some("true"));
}

fn idle(document: &BaseDocument, row: NodeId) -> bool {
    attr(document, row, "data-state").is_none_or(|state| state == "idle")
}

/// The swipe row with element id `id`: its listeners, and what opens or
/// closes it from Rust (`"start"`, `"end"`, `"left"`, `"right"`, `"close"`).
pub(crate) struct SwipeRow {
    pub(crate) listeners: Vec<Attribute>,
    pub(crate) command: Rc<dyn Fn(&str)>,
}

pub(crate) fn row(dom: Dom, id: String, report: Callback<SwipeReport>) -> SwipeRow {
    let state = Rc::new(RefCell::new(Row::default()));

    // Settle the row at `offset`, and tell Rust if that is a new place.
    let rest = {
        let (state, id) = (state.clone(), id.clone());
        Rc::new(move |offset: f64, geometry: Option<Geometry>| {
            let geometry = dom
                .with(|document| {
                    let row = document.get_element_by_id(&id)?;
                    let geometry = geometry.unwrap_or_else(|| self::geometry(document, row));
                    paint(document, row, offset, false, geometry);
                    Some(geometry)
                })
                .flatten();
            let Some(geometry) = geometry else { return };
            let changed = {
                let mut state = state.borrow_mut();
                let changed = state.rest != offset;
                state.rest = offset;
                changed
            };
            if changed {
                report.call(("rest", values(offset, geometry.edge(offset), false)));
            }
        })
    };

    let down = {
        let (state, id) = (state.clone(), id.clone());
        listener("onpointerdown", move |event: Event<PointerData>| {
            if !event.is_primary() {
                return;
            }
            let mouse = event.pointer_type() == "mouse";
            let found = dom
                .with(|document| {
                    let row = document.get_element_by_id(&id)?;
                    let refuse = attr(document, row, "data-disabled").as_deref() == Some("true")
                        || !idle(document, row)
                        || (mouse
                            && attr(document, row, "data-mouse-swipe").as_deref() == Some("false"));
                    let long_press =
                        attr(document, row, "data-long-press").as_deref() == Some("true");
                    (!refuse).then(|| (geometry(document, row), long_press))
                })
                .flatten();
            let Some((geometry, long_press)) = found else {
                return;
            };
            let point = event.client_coordinates();
            let serial = {
                let mut state = state.borrow_mut();
                if state.active.is_some() {
                    return;
                }
                state.serial += 1;
                let resting = state.rest;
                let serial = state.serial;
                state.active = Some(Gesture {
                    pointer: event.pointer_id(),
                    x: point.x,
                    y: point.y,
                    base: resting,
                    resting,
                    geometry,
                    offset: resting,
                    horizontal: false,
                    moved: false,
                    long_pressed: false,
                    serial,
                });
                serial
            };
            if long_press {
                let state = state.clone();
                spawn(async move {
                    dioxus_timers::sleep(LONG_PRESS).await;
                    let pressed = {
                        let mut state = state.borrow_mut();
                        match state.active.as_mut() {
                            Some(gesture)
                                if gesture.serial == serial
                                    && !gesture.moved
                                    && !gesture.long_pressed =>
                            {
                                gesture.long_pressed = true;
                                true
                            }
                            _ => false,
                        }
                    };
                    if pressed {
                        report.call(("long-press", [0.0; 3]));
                    }
                });
            }
        })
    };

    let moved = {
        let (state, id) = (state.clone(), id.clone());
        listener("onpointermove", move |event: Event<PointerData>| {
            let point = event.client_coordinates();
            let mut guard = state.borrow_mut();
            let Some(gesture) = guard
                .active
                .as_mut()
                .filter(|gesture| gesture.pointer == event.pointer_id())
            else {
                return;
            };
            let dx = point.x - gesture.x;
            let dy = point.y - gesture.y;
            if !gesture.moved && dx.hypot(dy) > LONG_PRESS_SLOP {
                gesture.moved = true;
            }
            if !gesture.horizontal {
                if dy.abs() > HORIZONTAL_SLOP && dy.abs() >= dx.abs() {
                    guard.active = None;
                    return;
                }
                if dx.abs() <= HORIZONTAL_SLOP || dx.abs() <= dy.abs() {
                    return;
                }
                gesture.horizontal = true;
                // Only a swipe takes the pointer: a tap keeps its button.
                let pointer = gesture.pointer;
                dom.with(|document| {
                    if let (Some(row), Some(pointer)) = (
                        document.get_element_by_id(&id),
                        BlitzPointerId::from_i32(pointer),
                    ) {
                        document.set_pointer_capture(row, pointer);
                    }
                });
            }
            // A sideways drag must not scroll the page.
            event.prevent_default();
            let raw = gesture.base + dx;
            let geometry = gesture.geometry;
            gesture.offset = geometry.edge(raw).map_or(0.0, |edge| offset_for(edge, raw));
            let offset = gesture.offset;
            drop(guard);
            let reports = dom
                .with(|document| {
                    let row = document.get_element_by_id(&id)?;
                    paint(document, row, offset, true, geometry);
                    Some(attr(document, row, "data-report-swipe").as_deref() == Some("true"))
                })
                .flatten()
                .unwrap_or(false);
            if let Some(edge) = geometry.edge(offset).filter(|_| reports) {
                report.call((
                    "move",
                    values(offset, Some(edge), committed_at(edge, offset)),
                ));
            }
        })
    };

    let up = {
        let (state, id, rest) = (state.clone(), id.clone(), rest.clone());
        listener("onpointerup", move |event: Event<PointerData>| {
            let gesture = {
                let mut state = state.borrow_mut();
                if state
                    .active
                    .as_ref()
                    .is_none_or(|g| g.pointer != event.pointer_id())
                {
                    return;
                }
                state.active.take()
            };
            let Some(gesture) = gesture else { return };
            // The release that ends a swipe or a long press must not also
            // press the row.
            if gesture.long_pressed || gesture.horizontal {
                event.prevent_default();
            }
            if !gesture.horizontal {
                return;
            }
            let (offset, geometry) = (gesture.offset, gesture.geometry);
            let Some(edge) = geometry.edge(offset) else {
                return rest(0.0, Some(geometry));
            };
            let committed = committed_at(edge, offset);
            match edge.behavior {
                Behavior::Reveal => {
                    let to = if offset.abs() > edge.width / 2.0 {
                        offset.signum() * edge.width
                    } else {
                        0.0
                    };
                    rest(to, Some(geometry));
                }
                Behavior::Activate => {
                    if committed {
                        report.call(("activate", values(offset, Some(edge), true)));
                    }
                    rest(0.0, Some(geometry));
                }
                Behavior::Dismiss if !committed => rest(0.0, Some(geometry)),
                Behavior::Dismiss => {
                    // Slide out, then collapse from the row's own height.
                    let id = id.clone();
                    dom.with(|document| {
                        if let Some(row) = document.get_element_by_id(&id) {
                            if let Some(bounds) = rect(document, row) {
                                let height = format!("{}px", bounds.height());
                                document.set_style_property(row, "--g3-swipe-row-height", &height);
                            }
                            paint(
                                document,
                                row,
                                DISMISS_OFFSET * offset.signum(),
                                false,
                                geometry,
                            );
                            set_attr(document, row, "data-state", Some("exiting"));
                        }
                    });
                    spawn(async move {
                        dioxus_timers::sleep(DISMISS_EXIT).await;
                        dom.with(|document| {
                            if let Some(row) = document.get_element_by_id(&id) {
                                set_attr(document, row, "data-state", Some("collapsing"));
                            }
                        });
                        dioxus_timers::sleep(DISMISS_COLLAPSE).await;
                        report.call(("dismiss", values(offset, Some(edge), true)));
                    });
                }
            }
        })
    };

    let cancel = {
        let (state, id, rest) = (state.clone(), id.clone(), rest.clone());
        listener("onpointercancel", move |event: Event<PointerData>| {
            let gesture = {
                let mut state = state.borrow_mut();
                if state
                    .active
                    .as_ref()
                    .is_none_or(|g| g.pointer != event.pointer_id())
                {
                    return;
                }
                state.active.take()
            };
            let Some(gesture) = gesture else { return };
            let still = dom
                .with(|document| {
                    document
                        .get_element_by_id(&id)
                        .is_some_and(|row| idle(document, row))
                })
                .unwrap_or(false);
            if still {
                rest(gesture.resting, Some(gesture.geometry));
            }
        })
    };

    let command: Rc<dyn Fn(&str)> = {
        let (state, rest) = (state.clone(), rest.clone());
        Rc::new(move |to: &str| {
            if state.borrow().active.is_some() {
                return;
            }
            let target = dom
                .with(|document| {
                    let row = document.get_element_by_id(&id)?;
                    if !idle(document, row) {
                        return None;
                    }
                    let side = match to {
                        "close" => return Some(0.0),
                        "left" | "end" => "end",
                        _ => "start",
                    };
                    // Whatever the edge's swipe does, this uncovers its buttons.
                    if attr(document, row, &format!("data-has-{side}")).as_deref() != Some("true") {
                        return None;
                    }
                    let width = edge_for(document, row, side)
                        .map(|edge| {
                            if edge.behavior == Behavior::Reveal {
                                edge.width
                            } else {
                                REVEAL_WIDTH
                            }
                        })
                        .unwrap_or(REVEAL_WIDTH);
                    Some(if side == "start" { width } else { -width })
                })
                .flatten();
            if let Some(offset) = target {
                rest(offset, None);
            }
        })
    };

    SwipeRow {
        listeners: vec![down, moved, up, cancel],
        command,
    }
}
