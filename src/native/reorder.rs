//! `reorder.js` in Rust: dragging an item of a `ReorderList` by its handle on
//! Dioxus Native.
//!
//! A press on a handle starts the drag and is the handle's alone (a swipe row
//! around it does not hear it). The list takes the pointer, the dragged item
//! follows it, and the others step aside for it: rows by the dragged row's
//! height, grid cells into the next slot. On release the item glides into its
//! slot and the move is reported once; every item is held where the drop
//! left it until the app's reorder reaches the page, so the dropped item
//! never flashes back to where it started. A drop where it began, or a
//! cancel, slides everything back.

use super::{
    Dom, FRAME, listener,
    query::{Rect, attr, has_class, rect, set_attr},
};
use blitz_dom::{BaseDocument, NodeId};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc, time::Duration};

/// Longest a dropped item waits for the app to reorder the list before it
/// gives up and lets go.
const SETTLE: Duration = Duration::from_millis(400);

/// How long a dropped item takes to glide into its slot (`--g3-reorder-drop`
/// in the stylesheet), and a little more.
const DROP: Duration = Duration::from_millis(200 + 80);

/// A drag under way, measured as it began.
struct Drag {
    pointer: i32,
    /// The list's own items, in order.
    rows: Vec<NodeId>,
    grid: bool,
    from: usize,
    target: usize,
    start: (f64, f64),
    delta: (f64, f64),
    rects: Vec<Rect>,
    centers: Vec<(f64, f64)>,
}

impl Drag {
    /// Where the item would land, given the pointer and the middle of every
    /// item before the drag began. Rows: past the middle of each row the
    /// pointer has crossed, so rows of any height work. Grid: the cell whose
    /// middle is nearest, wherever it wraps.
    fn target_at(&self, x: f64, y: f64) -> usize {
        if self.grid {
            let mut target = self.from;
            let mut nearest = f64::INFINITY;
            for (index, &(cx, cy)) in self.centers.iter().enumerate() {
                let distance = (cx - x).powi(2) + (cy - y).powi(2);
                if distance < nearest {
                    nearest = distance;
                    target = index;
                }
            }
            return target;
        }
        let mut target = self.from;
        for (index, &(_, middle)) in self.centers.iter().enumerate() {
            if index < self.from && y < middle {
                target = target.min(index);
            }
            if index > self.from && y > middle {
                target = target.max(index);
            }
        }
        target
    }

    /// How far an item that is not being dragged moves aside: toward the place
    /// the dragged item left, when the drag passes over it.
    fn shift(&self, index: usize) -> (f64, f64) {
        let slot = if self.from < self.target && index > self.from && index <= self.target {
            index - 1
        } else if self.target < self.from && index >= self.target && index < self.from {
            index + 1
        } else {
            return (0.0, 0.0);
        };
        if !self.grid {
            let height = self.rects[self.from].height();
            return (0.0, if slot < index { -height } else { height });
        }
        let (ox, oy) = self.centers[index];
        let (sx, sy) = self.centers[slot];
        (sx - ox, sy - oy)
    }

    /// Where the dragged item's slot is, from where it started.
    fn slot_offset(&self) -> (f64, f64) {
        if self.grid {
            let (ox, oy) = self.centers[self.from];
            let (tx, ty) = self.centers[self.target];
            return (tx - ox, ty - oy);
        }
        let (from, to) = (self.rects[self.from], self.rects[self.target]);
        let dy = if self.target > self.from {
            to.bottom - from.bottom
        } else {
            to.top - from.top
        };
        (0.0, dy)
    }

    fn paint(&self, document: &mut BaseDocument) {
        for (index, &row) in self.rows.iter().enumerate() {
            let offset = if index == self.from {
                (if self.grid { self.delta.0 } else { 0.0 }, self.delta.1)
            } else {
                self.shift(index)
            };
            translate(document, row, offset);
        }
    }
}

/// Move `row` by `(x, y)`, or put it back with zero.
fn translate(document: &mut BaseDocument, row: NodeId, (x, y): (f64, f64)) {
    if x != 0.0 || y != 0.0 {
        document.set_style_property(row, "transform", &format!("translate3d({x}px, {y}px, 0)"));
    } else {
        document.remove_style_property(row, "transform");
    }
}

/// The items of `list`, in order, skipping any in a list nested inside it.
fn rows_of(document: &BaseDocument, list: NodeId) -> Vec<NodeId> {
    fn walk(document: &BaseDocument, node: NodeId, rows: &mut Vec<NodeId>) {
        let Some(children) = document.get_node(node).map(|node| node.children.clone()) else {
            return;
        };
        for child in children {
            if has_class(document, child, "g3-reorder") {
                continue;
            }
            if has_class(document, child, "g3-reorder-item") {
                rows.push(child);
            }
            walk(document, child, rows);
        }
    }
    let mut rows = Vec::new();
    walk(document, list, &mut rows);
    let index = |row: &NodeId| {
        attr(document, *row, "data-index")
            .and_then(|index| index.parse::<usize>().ok())
            .unwrap_or(usize::MAX)
    };
    rows.sort_by_key(index);
    rows
}

/// Whether `row` is still the item it was when the drag began.
fn is_row(document: &BaseDocument, row: NodeId) -> bool {
    document.get_node(row).is_some() && has_class(document, row, "g3-reorder-item")
}

/// Let go of every item and of the list.
fn clear(document: &mut BaseDocument, list: &str, rows: &[NodeId]) {
    for &row in rows {
        if is_row(document, row) {
            document.remove_style_property(row, "transform");
            set_attr(document, row, "data-dragging", None);
            set_attr(document, row, "data-settling", None);
        }
    }
    if let Some(list) = document.get_element_by_id(list) {
        set_attr(document, list, "data-dragging", None);
    }
}

/// A `ReorderList`'s drag, shared by the list and its handles.
#[derive(Clone)]
pub(crate) struct List {
    dom: Dom,
    id: String,
    active: Rc<RefCell<Option<Drag>>>,
    report: Callback<(usize, usize)>,
}

impl List {
    pub(crate) fn new(dom: Dom, id: String, report: Callback<(usize, usize)>) -> Self {
        Self {
            dom,
            id,
            active: Rc::default(),
            report,
        }
    }

    /// The listeners for the list: it holds the pointer once a handle starts
    /// a drag.
    pub(crate) fn listeners(&self) -> Vec<Attribute> {
        let moved = {
            let list = self.clone();
            listener("onpointermove", move |event: Event<PointerData>| {
                let point = event.client_coordinates();
                let mut active = list.active.borrow_mut();
                let Some(drag) = active
                    .as_mut()
                    .filter(|drag| drag.pointer == event.pointer_id())
                else {
                    return;
                };
                drag.delta = (point.x - drag.start.0, point.y - drag.start.1);
                drag.target = drag.target_at(point.x, point.y);
                list.dom.with(|document| drag.paint(document));
            })
        };
        let up = {
            let list = self.clone();
            listener("onpointerup", move |event: Event<PointerData>| {
                if let Some(drag) = list.take(event.pointer_id()) {
                    list.release(drag);
                }
            })
        };
        let cancel = {
            let list = self.clone();
            listener("onpointercancel", move |event: Event<PointerData>| {
                if let Some(drag) = list.take(event.pointer_id()) {
                    list.put_back(drag);
                }
            })
        };
        vec![moved, up, cancel]
    }

    /// The listener for a handle in the item at `position`.
    pub(crate) fn handle_listeners(
        &self,
        position: Signal<usize>,
        disabled: Signal<bool>,
    ) -> Vec<Attribute> {
        let list = self.clone();
        vec![listener(
            "onpointerdown",
            move |event: Event<PointerData>| {
                if disabled() || list.active.borrow().is_some() {
                    return;
                }
                // The press is for dragging: neither the row nor a swipe row
                // around it hears it.
                event.prevent_default();
                event.stop_propagation();
                let pointer = event.pointer_id();
                let point = event.client_coordinates();
                let index = position.peek().to_string();
                let drag = list
                    .dom
                    .with(|document| {
                        let node = document.get_element_by_id(&list.id)?;
                        // A list still settling its last drop takes no new drag.
                        if attr(document, node, "data-dragging").as_deref() == Some("true") {
                            return None;
                        }
                        let rows = rows_of(document, node);
                        let from = rows.iter().position(|&row| {
                            attr(document, row, "data-index").as_deref() == Some(&index)
                        })?;
                        let rects = rows
                            .iter()
                            .map(|&row| rect(document, row))
                            .collect::<Option<Vec<_>>>()?;
                        let centers = rects
                            .iter()
                            .map(|rect| {
                                (
                                    (rect.left + rect.right) / 2.0,
                                    (rect.top + rect.bottom) / 2.0,
                                )
                            })
                            .collect();
                        if let Some(id) = BlitzPointerId::from_i32(pointer) {
                            document.set_pointer_capture(node, id);
                        }
                        set_attr(document, node, "data-dragging", Some("true"));
                        set_attr(document, rows[from], "data-dragging", Some("true"));
                        Some(Drag {
                            pointer,
                            grid: attr(document, node, "data-layout").as_deref() == Some("grid"),
                            rows,
                            from,
                            target: from,
                            start: (point.x, point.y),
                            delta: (0.0, 0.0),
                            rects,
                            centers,
                        })
                    })
                    .flatten();
                *list.active.borrow_mut() = drag;
            },
        )]
    }

    /// The drag with this pointer, ended.
    fn take(&self, pointer: i32) -> Option<Drag> {
        let mut active = self.active.borrow_mut();
        if active.as_ref()?.pointer != pointer {
            return None;
        }
        active.take()
    }

    /// Glide the dragged item from the pointer into `offset`, and wait for it.
    async fn glide(&self, drag: &Drag, offset: (f64, f64)) {
        let at = (if drag.grid { drag.delta.0 } else { 0.0 }, drag.delta.1);
        if at == offset {
            return;
        }
        let row = drag.rows[drag.from];
        self.dom.with(|document| {
            if is_row(document, row) {
                set_attr(document, row, "data-settling", Some("true"));
                translate(document, row, offset);
            }
        });
        dioxus_timers::sleep(DROP).await;
    }

    fn release(&self, mut drag: Drag) {
        if drag.target == drag.from {
            return self.put_back(drag);
        }
        let list = self.clone();
        spawn(async move {
            list.glide(&drag, drag.slot_offset()).await;
            // Hold every item where the drop left it until the app's reorder
            // reaches the page (the dragged item, keyed, takes its new
            // index), then let go in the same frame.
            let (from, to) = (drag.from, drag.target);
            let dragged = drag.rows[from];
            list.report.call((from, to));
            let mut waited = Duration::ZERO;
            while waited < SETTLE {
                dioxus_timers::sleep(FRAME).await;
                waited += FRAME;
                let moved = list
                    .dom
                    .with(|document| {
                        !is_row(document, dragged)
                            || attr(document, dragged, "data-index") != Some(from.to_string())
                    })
                    .unwrap_or(true);
                if moved {
                    break;
                }
            }
            drag.target = drag.from;
            list.dom
                .with(|document| clear(document, &list.id, &drag.rows));
        });
    }

    /// Slide everything back to where the drag began.
    fn put_back(&self, mut drag: Drag) {
        drag.target = drag.from;
        self.dom.with(|document| {
            for (index, &row) in drag.rows.iter().enumerate() {
                if index != drag.from && is_row(document, row) {
                    document.remove_style_property(row, "transform");
                }
            }
        });
        let list = self.clone();
        spawn(async move {
            list.glide(&drag, (0.0, 0.0)).await;
            list.dom
                .with(|document| clear(document, &list.id, &drag.rows));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(heights: &[f64]) -> Drag {
        let mut top = 0.0;
        let rects: Vec<Rect> = heights
            .iter()
            .map(|&height| {
                let rect = Rect {
                    left: 0.0,
                    top,
                    right: 100.0,
                    bottom: top + height,
                };
                top += height;
                rect
            })
            .collect();
        Drag {
            pointer: 1,
            rows: Vec::new(),
            grid: false,
            from: 0,
            target: 0,
            start: (0.0, 0.0),
            delta: (0.0, 0.0),
            centers: rects
                .iter()
                .map(|rect| (50.0, (rect.top + rect.bottom) / 2.0))
                .collect(),
            rects,
        }
    }

    #[test]
    fn a_row_lands_past_the_middle_of_each_row_crossed() {
        let mut drag = rows(&[40.0, 40.0, 80.0, 40.0]);
        drag.from = 1;
        // Middles at 20, 60, 120 and 180.
        assert_eq!(drag.target_at(50.0, 119.0), 1);
        assert_eq!(drag.target_at(50.0, 121.0), 2);
        assert_eq!(drag.target_at(50.0, 181.0), 3);
        assert_eq!(drag.target_at(50.0, 19.0), 0);
    }

    #[test]
    fn rows_passed_over_step_aside_by_the_dragged_rows_height() {
        let mut drag = rows(&[40.0, 60.0, 40.0, 40.0]);
        drag.from = 1;
        drag.target = 3;
        assert_eq!(drag.shift(0), (0.0, 0.0));
        assert_eq!(drag.shift(2), (0.0, -60.0));
        assert_eq!(drag.shift(3), (0.0, -60.0));
        // The slot is where the last row passed over ends.
        assert_eq!(drag.slot_offset(), (0.0, 180.0 - 100.0));
    }

    #[test]
    fn a_cell_steps_into_the_next_slot_even_across_a_wrap() {
        let mut drag = rows(&[]);
        drag.grid = true;
        drag.centers = vec![(50.0, 50.0), (150.0, 50.0), (50.0, 150.0), (150.0, 150.0)];
        drag.from = 3;
        drag.target = 0;
        assert_eq!(drag.target_at(40.0, 40.0), 0);
        // Cell 1 steps into cell 2's slot, on the row below.
        assert_eq!(drag.shift(1), (-100.0, 100.0));
        assert_eq!(drag.slot_offset(), (-100.0, -100.0));
    }
}
