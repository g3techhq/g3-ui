//! Where an open overlay goes on Dioxus Native: `layers.js` (a layer stays
//! inside an app that does not fill the window) and `popover.js` (a panel
//! opens beside its trigger, on the side with room) in Rust.
//!
//! Both scripts run again on every scroll and resize in the page. Here the
//! caller runs [`confine`] and [`fit`] once a frame while the overlay shows,
//! and each returns early when nothing it measures has moved.

use super::query::{
    Rect, attr, closest_class, computed, computed_px, has_class, parent, rect, rem, set_attr,
    set_px, window,
};
use blitz_dom::{BaseDocument, NodeId};

/// The radius of whatever clips the app, so the confined layer follows its
/// rounded corners. Looks a few levels up for a clipping box that matches
/// the app's own.
fn inner_radius(document: &BaseDocument, app: NodeId, app_box: Rect) -> f64 {
    let mut next = Some(app);
    for _ in 0..4 {
        let Some(node) = next else {
            break;
        };
        next = parent(document, node);
        if computed(document, node, "overflow-x") == "visible" {
            continue;
        }
        let radius = computed_px(document, node, "border-top-left-radius").unwrap_or(0.0);
        if radius <= 0.0 {
            continue;
        }
        let Some(outer) = rect(document, node) else {
            return 0.0;
        };
        let border = |side: &str| {
            computed_px(document, node, &format!("border-{side}-width")).unwrap_or(0.0)
        };
        let (top, left, right, bottom) = (
            border("top"),
            border("left"),
            border("right"),
            border("bottom"),
        );
        let near = |a: f64, b: f64| (a - b).abs() <= 2.0;
        if near(outer.left + left, app_box.left)
            && near(outer.top + top, app_box.top)
            && near(outer.right - right, app_box.right)
            && near(outer.bottom - bottom, app_box.bottom)
        {
            return (radius - top.max(left)).max(0.0);
        }
        return 0.0;
    }
    0.0
}

/// What [`confine`] last measured, so it does nothing while that holds.
#[derive(Default)]
pub(crate) struct Confined(Option<(Option<Rect>, (f64, f64))>);

/// Keep the overlay layer inside its app when the app does not fill the
/// window (a device preview, an embedded app), so its scrim and sheet stay
/// inside the app as they would in a full-window one.
pub(crate) fn confine(document: &mut BaseDocument, layer: NodeId, last: &mut Confined) {
    let app = parent(document, layer).and_then(|node| closest_class(document, node, "g3-app"));
    let app_box = app.and_then(|app| rect(document, app));
    let (width, height) = window(document);
    let measured = (app_box, (width, height));
    if last.0 == Some(measured) {
        return;
    }
    last.0 = Some(measured);

    let (Some(app), Some(app_box)) = (app, app_box) else {
        set_attr(document, layer, "data-g3-confined", None);
        return;
    };
    let fills = app_box.left <= 0.5
        && app_box.top <= 0.5
        && app_box.right >= width - 0.5
        && app_box.bottom >= height - 0.5;
    if fills {
        set_attr(document, layer, "data-g3-confined", None);
        return;
    }
    // An app that starts below other content and runs past the window keeps
    // its layer on screen, so bottom sheets and toasts stay reachable.
    let left = app_box.left.max(0.0);
    let top = app_box.top.max(0.0);
    let right = app_box.right.min(width);
    let bottom = app_box.bottom.min(height);
    let clipped = left > app_box.left + 0.5
        || top > app_box.top + 0.5
        || right < app_box.right - 0.5
        || bottom < app_box.bottom - 0.5;
    // A clipped edge is the window's, not the app's rounded corner.
    let radius = if clipped {
        0.0
    } else {
        inner_radius(document, app, app_box)
    };
    set_attr(document, layer, "data-g3-confined", Some(""));
    set_px(document, layer, "--g3-layer-top", Some(top));
    set_px(document, layer, "--g3-layer-left", Some(left));
    set_px(
        document,
        layer,
        "--g3-layer-width",
        Some((right - left).max(0.0)),
    );
    set_px(
        document,
        layer,
        "--g3-layer-height",
        Some((bottom - top).max(0.0)),
    );
    set_px(document, layer, "--g3-layer-radius", Some(radius));
}

/// What a popover's placement was last worked out from and what it found.
#[derive(Default)]
pub(crate) struct Fitted {
    /// The stylesheet's own height cap, read while no room limit is set.
    cap: Option<f64>,
    /// The room limit the panel has now.
    room: Option<f64>,
    measured: Option<Measured>,
}

#[derive(Clone, Copy, PartialEq)]
struct Measured {
    anchor: Option<Rect>,
    app: Option<Rect>,
    window: (f64, f64),
    /// The panel's layout width and content height.
    panel: (f64, f64),
}

fn measure(
    document: &BaseDocument,
    panel: NodeId,
    anchor: Option<NodeId>,
    app: Option<NodeId>,
) -> Measured {
    let size = document.get_node(panel).map_or((0.0, 0.0), |node| {
        (
            f64::from(node.final_layout().size.width),
            f64::from(node.scroll_height()),
        )
    });
    Measured {
        anchor: anchor.and_then(|anchor| rect(document, anchor)),
        app: app.and_then(|app| rect(document, app)),
        window: window(document),
        panel: size,
    }
}

/// Place the popover panel beside its trigger: below or above, at the
/// trigger's start or end edge, whichever has room, inside the app and the
/// window. `base` is the placement asked for (`bottom-start`, ...). A sheet
/// popover in a narrow app is left to the stylesheet, which lays it out as a
/// bottom sheet.
pub(crate) fn fit(document: &mut BaseDocument, panel: NodeId, base: &str, last: &mut Fitted) {
    let anchor = closest_class(document, panel, "g3-popover-anchor");
    let app = closest_class(document, panel, "g3-app");
    if last.measured.is_none() {
        // The panel has only just been shown: lay it out before measuring.
        document.flush_layout();
    }
    let before = measure(document, panel, anchor, app);
    if last.measured == Some(before) {
        return;
    }
    let resized = last
        .measured
        .is_some_and(|measured| measured.window != before.window);

    let (width, height) = before.window;
    let app_box = before.app.unwrap_or(Rect {
        left: 0.0,
        top: 0.0,
        right: width,
        bottom: height,
    });
    // Compact select sheets keep their bottom-sheet geometry. Every anchored
    // panel uses window coordinates; the top-layer wrapper then guarantees
    // that a scroll pane or transformed route cannot clip it.
    let sheet = has_class(document, panel, "g3-popover-sheet");
    let rem = rem(document);
    // The stylesheet's query is `48rem` of the app shell. There is no text
    // zoom here to make the script's probe necessary.
    let compact_sheet = sheet && app_box.width() < 48.0 * rem;
    if sheet {
        let layout = if compact_sheet { "sheet" } else { "popover" };
        set_attr(document, panel, "data-g3-sheet-layout", Some(layout));
    }
    set_attr(
        document,
        panel,
        "data-g3-fixed-position",
        (!compact_sheet).then_some(""),
    );

    let anchor = anchor.filter(|_| !compact_sheet);
    let Some(anchor) = anchor else {
        document.remove_style_property(panel, "--g3-popover-room");
        last.room = None;
        document.flush_layout();
        last.measured = Some(measure(document, panel, None, app));
        return;
    };
    let Some(anchor_box) = rect(document, anchor) else {
        return;
    };

    // The stylesheet's own height cap, read while no room limit is set.
    // Lifting the limit to read it would lay the panel out taller and cut the
    // list's scroll position, so it is lifted only on the first fit and when
    // the window resizes, which can change the cap.
    if last.cap.is_none() || resized {
        document.remove_style_property(panel, "--g3-popover-room");
        last.room = None;
    }
    set_px(
        document,
        panel,
        "--g3-popover-anchor-width",
        Some(anchor_box.width()),
    );
    document.flush_layout();
    if last.room.is_none() {
        last.cap = Some(computed_px(document, panel, "max-height").unwrap_or(f64::INFINITY));
    }
    let cap = last.cap.unwrap_or(f64::INFINITY);

    let bounds = Rect {
        left: app_box.left.max(0.0) + 8.0,
        right: app_box.right.min(width) - 8.0,
        top: app_box.top.max(0.0) + 8.0,
        bottom: app_box.bottom.min(height) - 8.0,
    };
    // Layout sizes, not the drawn box: the entrance animation scales the
    // panel. The height is what the panel wants, whatever room limit it has.
    let Some(node) = document.get_node(panel) else {
        return;
    };
    let layout = node.final_layout();
    let borders = f64::from(layout.border.top + layout.border.bottom);
    let wanted = (f64::from(node.scroll_height()) + borders).min(cap);
    let panel_width = f64::from(layout.size.width);

    let (mut vertical, mut horizontal) = base.split_once('-').unwrap_or(("bottom", "start"));
    let rtl = computed(document, panel, "direction") == "rtl";
    let left_for = |side: &str| {
        if (side == "start") != rtl {
            anchor_box.left
        } else {
            anchor_box.right - panel_width
        }
    };
    let mut left = left_for(horizontal);
    if left < bounds.left || left + panel_width > bounds.right {
        horizontal = if horizontal == "start" {
            "end"
        } else {
            "start"
        };
        left = left_for(horizontal);
    }
    // Opens on its own side if it fits, else on the other side if it fits
    // there or there is more room there. Too tall for either, it scrolls
    // within that room rather than covering its trigger, down to 10rem.
    let room_for = |side: &str| {
        if side == "bottom" {
            bounds.bottom - anchor_box.bottom - 6.0
        } else {
            anchor_box.top - 6.0 - bounds.top
        }
    };
    let other = if vertical == "bottom" {
        "top"
    } else {
        "bottom"
    };
    if wanted > room_for(vertical)
        && (wanted <= room_for(other) || room_for(other) > room_for(vertical))
    {
        vertical = other;
    }
    let panel_height = wanted.min(room_for(vertical).max(10.0 * rem));
    let room = (panel_height < wanted).then_some(panel_height);
    if room != last.room {
        set_px(document, panel, "--g3-popover-room", room);
        last.room = room;
    }
    let top = if vertical == "bottom" {
        anchor_box.bottom + 6.0
    } else {
        anchor_box.top - panel_height - 6.0
    };
    // `max` then `min`, as the script clamps: a panel wider than the bounds
    // keeps its start edge inside them.
    let left = left.min(bounds.right - panel_width).max(bounds.left);
    let top = top.min(bounds.bottom - panel_height).max(bounds.top);
    set_px(document, panel, "--g3-popover-fixed-left", Some(left));
    set_px(document, panel, "--g3-popover-fixed-top", Some(top));
    set_attr(
        document,
        panel,
        "data-placement",
        Some(&format!("{vertical}-{horizontal}")),
    );

    // What the next frame will measure if nothing moves.
    document.flush_layout();
    last.measured = Some(measure(document, panel, Some(anchor), app));
}

/// Describe the panel on the control that opens it: what kind of popup it
/// is, whether it is open, and which element it is. The trigger is the
/// caller's own element, so these are set on it in the document. Attributes
/// the caller already set are left alone.
pub(crate) fn describe_trigger(
    document: &mut BaseDocument,
    anchor: NodeId,
    popup: &str,
    open: bool,
    panel_id: &str,
) {
    const CONTROL: &str = "button, a, [role=button], [tabindex]";
    let Some(children) = document.get_node(anchor).map(|node| node.children.clone()) else {
        return;
    };
    let trigger = children.into_iter().find(|child| {
        document
            .get_node(*child)
            .is_some_and(|node| node.element_data().is_some())
            && !["g3-popover", "g3-popover-backdrop", "g3-overlay-layer"]
                .iter()
                .any(|class| has_class(document, *child, class))
    });
    let Some(trigger) = trigger else {
        return;
    };
    let is_control = document
        .query_selector_all_in(anchor, CONTROL)
        .is_ok_and(|matches| matches.into_iter().any(|node| node == trigger));
    let control = if is_control {
        Some(trigger)
    } else {
        document.query_selector_in(trigger, CONTROL).ok().flatten()
    };
    let Some(control) = control else {
        return;
    };
    if attr(document, control, "aria-haspopup").is_none()
        || attr(document, control, "data-g3-popup").as_deref() == Some("true")
    {
        set_attr(document, control, "aria-haspopup", Some(popup));
        set_attr(document, control, "data-g3-popup", Some("true"));
    }
    set_attr(
        document,
        control,
        "aria-expanded",
        Some(if open { "true" } else { "false" }),
    );
    // Point at the panel only while it is open: a closed one may not exist.
    if open {
        set_attr(document, control, "aria-controls", Some(panel_id));
    } else if attr(document, control, "aria-controls").as_deref() == Some(panel_id) {
        set_attr(document, control, "aria-controls", None);
    }
}

/// Point the first focusable element beside a tooltip at it with
/// `aria-describedby`, as `tooltip.js` does, unless the app already
/// described that element itself. With `on` false, take the link away again.
pub(crate) fn describe_by_tooltip(document: &mut BaseDocument, tip: NodeId, on: bool) {
    const FOCUSABLE: &str = "a[href],button,input,select,textarea,[tabindex]";
    let Some(tip_id) = attr(document, tip, "id") else {
        return;
    };
    let Some(anchor) = parent(document, tip) else {
        return;
    };
    let control = document
        .query_selector_in(anchor, FOCUSABLE)
        .ok()
        .flatten()
        .filter(|control| *control != tip);
    let Some(control) = control else {
        return;
    };
    let described = attr(document, control, "aria-describedby");
    match (on, described.as_deref()) {
        (true, None) => set_attr(document, control, "aria-describedby", Some(&tip_id)),
        (false, Some(by)) if by == tip_id => set_attr(document, control, "aria-describedby", None),
        // A description the app supplied, or ours already.
        _ => {}
    }
}
