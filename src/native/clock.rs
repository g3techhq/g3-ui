//! `clock.js` in Rust: pressing and dragging the hand of a `ClockDial` on
//! Dioxus Native.
//!
//! The value under the finger is measured from the face's centre (hours, or
//! on a 24-hour dial the inner ring for 13 to 23 and 0, or minutes), and each
//! one the drag lands on is reported; so is the end of the press, which moves
//! a time picker on from hours to minutes. The face is marked
//! `data-dragging` meanwhile.

use super::{
    ClockGesture, Dom, listener,
    query::{attr, rect, set_attr},
};
use blitz_traits::events::BlitzPointerId;
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc};

/// The dial's design size, and its rings' radii, in its own pixels.
const SIZE: f64 = 256.0;
const OUTER_RADIUS: f64 = 100.0;
const INNER_RADIUS: f64 = 64.0;

/// The value under a point `(dx, dy)` from the centre, in the dial's pixels.
fn value_at(mode: &str, dx: f64, dy: f64) -> u8 {
    let angle = (dx.atan2(-dy).to_degrees() + 360.0) % 360.0;
    if mode == "minutes" {
        return ((angle / 6.0).round() as u32 % 60) as u8;
    }
    let hour = ((angle / 30.0).round() as u32 % 12) as u8;
    if mode == "hours24" && dx.hypot(dy) < (OUTER_RADIUS + INNER_RADIUS) / 2.0 {
        return if hour == 0 { 0 } else { hour + 12 };
    }
    if hour == 0 { 12 } else { hour }
}

/// The listeners for the face with element id `id`.
pub(crate) fn drag_listeners(
    dom: Dom,
    id: String,
    report: Callback<ClockGesture>,
) -> Vec<Attribute> {
    let active = Rc::new(Cell::new(None::<i32>));
    let last = Rc::new(Cell::new(None::<u8>));

    let pick = {
        let (id, last) = (id.clone(), last.clone());
        move |x: f64, y: f64| {
            let value = dom
                .with(|document| {
                    let face = document.get_element_by_id(&id)?;
                    let bounds = rect(document, face)?;
                    if bounds.width() <= 0.0 {
                        return None;
                    }
                    // Scaled in case the dial is drawn smaller than its design.
                    let scale = SIZE / bounds.width();
                    let dx = (x - bounds.left - bounds.width() / 2.0) * scale;
                    let dy = (y - bounds.top - bounds.height() / 2.0) * scale;
                    let mode = attr(document, face, "data-mode").unwrap_or_default();
                    Some(value_at(&mode, dx, dy))
                })
                .flatten();
            if let Some(value) = value
                && last.get() != Some(value)
            {
                last.set(Some(value));
                report.call(ClockGesture::Pick(value));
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
                if let Some(face) = document.get_element_by_id(&id) {
                    // Keeps the pointer coming to the dial past its edge.
                    if let Some(pointer) = BlitzPointerId::from_i32(pointer) {
                        document.set_pointer_capture(face, pointer);
                    }
                    set_attr(document, face, "data-dragging", Some("true"));
                }
            });
            active.set(Some(pointer));
            last.set(None);
            let point = event.client_coordinates();
            pick(point.x, point.y);
        })
    };

    let moved = {
        let active = active.clone();
        listener("onpointermove", move |event: Event<PointerData>| {
            if active.get() == Some(event.pointer_id()) {
                let point = event.client_coordinates();
                pick(point.x, point.y);
            }
        })
    };

    let end = move |gesture: ClockGesture| {
        let (active, id) = (active.clone(), id.clone());
        move |event: Event<PointerData>| {
            if active.get() != Some(event.pointer_id()) {
                return;
            }
            active.set(None);
            dom.with(|document| {
                if let Some(face) = document.get_element_by_id(&id) {
                    set_attr(document, face, "data-dragging", None);
                }
            });
            // After the click this release makes: a time picker answers the
            // release by swapping the hours dial for the minutes one, and a
            // click sent to a face that is gone would land on the dialog's
            // scrim and close it.
            spawn(async move {
                dioxus_timers::sleep(super::FRAME).await;
                report.call(gesture);
            });
        }
    };
    vec![
        down,
        moved,
        listener("onpointerup", end(ClockGesture::Release)),
        listener("onpointercancel", end(ClockGesture::Cancel)),
    ]
}

#[cfg(test)]
mod tests {
    use super::value_at;

    #[test]
    fn hours_minutes_and_the_inner_ring() {
        assert_eq!(value_at("hours12", 0.0, -100.0), 12);
        assert_eq!(value_at("hours12", 100.0, 0.0), 3);
        assert_eq!(value_at("minutes", 0.0, 100.0), 30);
        assert_eq!(value_at("hours24", 0.0, -60.0), 0);
        assert_eq!(value_at("hours24", 60.0, 0.0), 15);
        assert_eq!(value_at("hours24", 100.0, 0.0), 3);
    }
}
