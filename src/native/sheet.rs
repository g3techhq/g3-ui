//! `sheet.js` in Rust: dragging a bottom sheet by its handle on Dioxus
//! Native.
//!
//! A sheet with detents follows the finger by height and settles on the
//! nearest one; a sheet without them slides down and closes past the dismiss
//! distance. A tap or a key press on the handle cycles the detents, or
//! closes a sheet that has none. The outcome is the script's message: `-1`
//! dismiss, `-2` cycle, `n >= 0` settle on detent `n`.

use super::{
    Dom, listener,
    query::{rect, set_attr, set_px},
};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Drag {
    dragging: bool,
    dragged: bool,
    start_y: f64,
    delta_y: f64,
    start_height: f64,
    fraction: f64,
    detents: Vec<f64>,
}

/// What the sheet can rest at now: its detents as fractions of the app's
/// height, and the one it is at.
#[derive(Clone, PartialEq, Default)]
pub(crate) struct Detents {
    pub(crate) fractions: Vec<f64>,
    pub(crate) current: usize,
}

/// The listeners for a sheet's handle. `sheet` and `handle` are element ids,
/// `dismiss` the distance in pixels past which a drag closes the sheet.
pub(crate) fn drag_listeners(
    dom: Dom,
    sheet: String,
    handle: String,
    detents: ReadSignal<Detents>,
    dismiss: f64,
    send: Callback<i64>,
) -> Vec<Attribute> {
    let drag = Rc::new(RefCell::new(Drag::default()));

    let reset = {
        let sheet = sheet.clone();
        move |drag: &mut Drag| {
            drag.dragging = false;
            dom.with(|document| {
                if let Some(sheet) = document.get_element_by_id(&sheet) {
                    set_attr(document, sheet, "data-dragging", None);
                    document.remove_style_property(sheet, "height");
                    set_px(document, sheet, "--g3-sheet-drag-y", Some(0.0));
                }
            });
        }
    };

    let down = {
        let (drag, sheet, handle) = (drag.clone(), sheet.clone(), handle.clone());
        listener("onpointerdown", move |event: Event<PointerData>| {
            let now = detents.peek().clone();
            let started = dom.with(|document| {
                let sheet = document.get_element_by_id(&sheet)?;
                let height = rect(document, sheet)?.height();
                set_attr(document, sheet, "data-dragging", Some("true"));
                if let (Some(handle), Some(pointer)) = (
                    document.get_element_by_id(&handle),
                    BlitzPointerId::from_i32(event.pointer_id()),
                ) {
                    document.set_pointer_capture(handle, pointer);
                }
                Some(height)
            });
            let Some(Some(start_height)) = started else {
                return;
            };
            let mut drag = drag.borrow_mut();
            *drag = Drag {
                dragging: true,
                dragged: false,
                start_y: event.client_coordinates().y,
                delta_y: 0.0,
                start_height,
                fraction: now
                    .fractions
                    .get(now.current.min(now.fractions.len().saturating_sub(1)))
                    .copied()
                    .filter(|fraction| *fraction > 0.0)
                    .unwrap_or(1.0),
                detents: now.fractions,
            };
            event.prevent_default();
        })
    };

    let moved = {
        let (drag, sheet) = (drag.clone(), sheet.clone());
        listener("onpointermove", move |event: Event<PointerData>| {
            let mut drag = drag.borrow_mut();
            if !drag.dragging {
                return;
            }
            drag.delta_y = event.client_coordinates().y - drag.start_y;
            if drag.delta_y.abs() > 4.0 {
                drag.dragged = true;
            }
            let (delta, start_height, sized) =
                (drag.delta_y, drag.start_height, !drag.detents.is_empty());
            dom.with(|document| {
                let Some(sheet) = document.get_element_by_id(&sheet) else {
                    return;
                };
                if sized {
                    set_px(
                        document,
                        sheet,
                        "height",
                        Some((start_height - delta).max(0.0)),
                    );
                } else {
                    set_px(document, sheet, "--g3-sheet-drag-y", Some(delta.max(0.0)));
                }
            });
            event.prevent_default();
        })
    };

    let up = {
        let (drag, sheet, reset) = (drag.clone(), sheet.clone(), reset.clone());
        listener("onpointerup", move |_: Event<PointerData>| {
            let mut drag = drag.borrow_mut();
            if !drag.dragging {
                return;
            }
            if !drag.dragged {
                reset(&mut drag);
                return;
            }
            if drag.detents.is_empty() {
                let dismissed = drag.delta_y > dismiss;
                reset(&mut drag);
                if dismissed {
                    send.call(-1);
                }
                return;
            }
            let ceiling = drag.start_height / drag.fraction;
            let height = drag.start_height - drag.delta_y;
            if height < drag.detents[0] * ceiling - dismiss {
                reset(&mut drag);
                send.call(-1);
                return;
            }
            let distance = |detent: &f64| (detent * ceiling - height).abs();
            let nearest = (0..drag.detents.len())
                .min_by(|a, b| distance(&drag.detents[*a]).total_cmp(&distance(&drag.detents[*b])))
                .unwrap_or(0);
            let detent = drag.detents[nearest];
            drag.dragging = false;
            // Select the CSS-sized destination while keeping the pixel height
            // from the drag. Transitions come back, that starting geometry is
            // laid out, and only then is the pixel height released, so the
            // sheet settles smoothly from where the finger left it.
            dom.with(|document| {
                let Some(sheet) = document.get_element_by_id(&sheet) else {
                    return;
                };
                document.set_style_property(sheet, "--g3-sheet-detent", &detent.to_string());
                set_px(document, sheet, "--g3-sheet-drag-y", Some(0.0));
                set_attr(document, sheet, "data-dragging", None);
                document.flush_layout();
                document.remove_style_property(sheet, "height");
            });
            send.call(nearest as i64);
        })
    };

    let cancel = {
        let (drag, reset) = (drag.clone(), reset.clone());
        listener("onpointercancel", move |_: Event<PointerData>| {
            let mut drag = drag.borrow_mut();
            drag.dragged = false;
            reset(&mut drag);
        })
    };

    // Keyboard and plain taps: cycle detents, or close a sheet without any.
    let click = listener("onclick", move |event: Event<MouseData>| {
        let mut drag = drag.borrow_mut();
        if drag.dragged {
            drag.dragged = false;
            event.prevent_default();
            return;
        }
        drop(drag);
        send.call(if detents.peek().fractions.is_empty() {
            -1
        } else {
            -2
        });
    });

    vec![down, moved, up, cancel, click]
}
