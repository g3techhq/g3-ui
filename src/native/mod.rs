//! The Dioxus Native (Blitz) side of what the web view does in script.
//!
//! Dioxus Native has no JavaScript engine, so under the `native` feature the
//! scripts are not started and their work is done here in Rust, on the
//! renderer's own events and document. Everything in this module exists in
//! every build, and does nothing without the feature, so components call it
//! unconditionally and render the same markup everywhere. See
//! `docs/native.md`.

use dioxus::prelude::*;

#[cfg(feature = "native")]
mod clock;
#[cfg(feature = "native")]
mod focus;
#[cfg(feature = "native")]
mod infinite;
#[cfg(feature = "native")]
mod place;
#[cfg(feature = "native")]
mod query;
#[cfg(feature = "native")]
mod rating;
#[cfg(feature = "native")]
mod refresher;
#[cfg(feature = "native")]
mod reorder;
#[cfg(feature = "native")]
mod sheet;
#[cfg(feature = "native")]
mod strip;
#[cfg(feature = "native")]
mod swipe;
#[cfg(feature = "native")]
mod tabs;
#[cfg(feature = "native")]
mod wheel;

/// How often an open overlay is placed again, in case what it is placed
/// against has moved: once a frame.
#[cfg(feature = "native")]
const FRAME: std::time::Duration = std::time::Duration::from_millis(16);

/// Whether this build renders with Dioxus Native rather than in a browser or
/// a web view.
pub(crate) const NATIVE: bool = cfg!(feature = "native");

/// `script` for a web view, nothing on Dioxus Native: the source to hand
/// `use_dom_script` for behaviour that has a Rust counterpart here.
pub(crate) fn web_script(script: impl FnOnce() -> String) -> Option<String> {
    (!NATIVE).then(script)
}

/// What a bottom sheet can rest at: its detents as fractions of the app's
/// height, and the one it is at.
#[cfg(feature = "native")]
pub(crate) use sheet::Detents;
#[cfg(not(feature = "native"))]
#[derive(Clone, PartialEq, Default)]
pub(crate) struct Detents {
    pub(crate) fractions: Vec<f64>,
    pub(crate) current: usize,
}

/// The listeners that drag a bottom sheet by its handle (`sheet.js` in
/// Rust), to spread into the handle. Empty in a web view, where the script
/// does it. `send` gets the script's messages: `-1` dismiss, `-2` cycle the
/// detents, `n >= 0` settle on detent `n`.
pub(crate) fn use_sheet_drag(
    sheet: &str,
    handle: &str,
    detents: ReadSignal<Detents>,
    dismiss: f64,
    send: Callback<i64>,
) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        use_hook(|| {
            sheet::drag_listeners(
                dom,
                sheet.to_string(),
                handle.to_string(),
                detents,
                dismiss,
                send,
            )
        })
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (sheet, handle, detents, dismiss, send);
        Vec::new()
    }
}

/// The attributes that make an element an infinite scroll sentinel
/// (`infinite_scroll.js` in Rust), to spread into it: it reaches `margin`
/// pixels towards the list and calls `on_load` when that comes into view and
/// `blocked` (a page is loading, or all have) is false. `top` is whether it
/// sits before the first item. Empty in a web view, where the script does it.
pub(crate) fn use_infinite_scroll(
    id: &str,
    margin: u32,
    top: bool,
    blocked: ReadSignal<bool>,
    on_load: Callback<()>,
) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        // A sentinel that changes end is a different sentinel.
        let made = use_hook(|| {
            std::rc::Rc::new(std::cell::RefCell::new(None::<(bool, u32, Vec<Attribute>)>))
        });
        let mut made = made.borrow_mut();
        match &*made {
            Some((made_top, made_margin, attributes))
                if *made_top == top && *made_margin == margin =>
            {
                attributes.clone()
            }
            _ => {
                let attributes =
                    infinite::attributes(dom, id.to_string(), margin, top, blocked, on_load);
                *made = Some((top, margin, attributes.clone()));
                attributes
            }
        }
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (id, margin, top, blocked, on_load);
        Vec::new()
    }
}

/// The listeners for pull to refresh (`refresher.js` in Rust), to spread
/// into the refresher's root element. Empty in a web view, where the script
/// does it. `prompts` are the indicator's texts while pulling, past the
/// threshold and refreshing; `send` asks the app to refresh.
pub(crate) fn use_refresher_pull(
    root: &str,
    label: &str,
    threshold: f64,
    elastic: f64,
    prompts: [&str; 3],
    send: Callback<bool>,
) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        let prompts = crate::state::use_synced_signal(refresher::Prompts {
            pull: prompts[0].to_string(),
            release: prompts[1].to_string(),
            refreshing: prompts[2].to_string(),
        });
        use_hook(|| {
            refresher::pull_listeners(
                dom,
                refresher::Refresher {
                    root: root.to_string(),
                    label: label.to_string(),
                    threshold,
                    elastic,
                },
                prompts.into(),
                send,
            )
        })
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (root, label, threshold, elastic, prompts, send);
        Vec::new()
    }
}

/// The listeners that let a horizontal touch swipe across a `Tabs` select
/// the adjacent tab (`tabs.js` in Rust), to spread into its root element.
/// Empty in a web view, where the script does it.
pub(crate) fn use_tabs_swipe(root_id: &str) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        use_hook(|| tabs::swipe_listeners(dom, root_id.to_string()))
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = root_id;
        Vec::new()
    }
}

/// What opens or closes a swipe row from Rust on Dioxus Native (`"start"`,
/// `"end"`, `"left"`, `"right"` or `"close"`).
pub(crate) type SwipeCommand = std::rc::Rc<dyn Fn(&str)>;

/// A swipe row with element id `id` on Dioxus Native (`swipe.js` in Rust):
/// the listeners to spread into it, and what opens or closes it. `report`
/// hears the script's messages, as `(kind, [offset, ratio, committed])`.
/// Empty, and `None`, in a web view, where the script does it.
pub(crate) fn use_swipe_row(
    id: &str,
    report: Callback<(&'static str, [f64; 3])>,
) -> (Vec<Attribute>, Option<SwipeCommand>) {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        use_hook(|| {
            let row = swipe::row(dom, id.to_string(), report);
            (row.listeners, Some(row.command))
        })
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (id, report);
        (Vec::new(), None)
    }
}

/// What a clock dial's press reports: a value it landed on, or its end
/// (the script's `pick`, `release` and `cancel`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    not(feature = "native"),
    allow(dead_code, reason = "Only Dioxus Native reports these.")
)]
pub(crate) enum ClockGesture {
    Pick(u8),
    Release,
    Cancel,
}

/// The listeners for pressing and dragging the hand of the clock face with
/// element id `id` (`clock.js` in Rust), to spread into the face. Empty in a
/// web view, where the script does it.
pub(crate) fn use_clock_drag(id: &str, report: Callback<ClockGesture>) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        use_hook(|| clock::drag_listeners(dom, id.to_string(), report))
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (id, report);
        Vec::new()
    }
}

/// What a rating's drag reports: a value it landed on, or its end (the
/// script's `input` and `commit`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    not(feature = "native"),
    allow(dead_code, reason = "Only Dioxus Native reports these.")
)]
pub(crate) enum RatingGesture {
    Input(f64),
    Commit,
}

/// The listeners for pressing and dragging across the stars of an
/// interactive rating with element id `id` (`rating.js` in Rust), to spread
/// into its row. Empty in a web view, where the script does it.
pub(crate) fn use_rating_drag(id: &str, report: Callback<RatingGesture>) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        use_hook(|| rating::drag_listeners(dom, id.to_string(), report))
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (id, report);
        Vec::new()
    }
}

/// A `ReorderList` with element id `id` on Dioxus Native (`reorder.js` in
/// Rust): the listeners to spread into the list, which follow a drag one of
/// its handles starts (see [`use_reorder_handle`]). `report` hears a drop that
/// moves an item, as `(from, to)`. Empty in a web view, where the script does
/// it.
pub(crate) fn use_reorder_list(id: &str, report: Callback<(usize, usize)>) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        let list = use_hook(|| reorder::List::new(dom, id.to_string(), report));
        use_context_provider(|| list.clone());
        use_hook(|| list.listeners())
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (id, report);
        Vec::new()
    }
}

/// The listener to spread into a `ReorderHandle` on Dioxus Native, in the item
/// at `position` of the nearest [`use_reorder_list`]: a press starts the drag
/// unless `disabled`. Empty in a web view.
pub(crate) fn use_reorder_handle(
    position: Signal<usize>,
    disabled: Signal<bool>,
) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let list = use_context::<reorder::List>();
        use_hook(|| list.handle_listeners(position, disabled))
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (position, disabled);
        Vec::new()
    }
}

/// A strip that scrolls sideways (`hscroll.js` in Rust): the listeners to
/// spread into the strip with element id `id`, which mark the ends with more
/// past them as it scrolls or resizes. After each render it also keeps a
/// scrollable segment's indicator under the selected button and, when the
/// selection changes, scrolls the selected item into view. Empty in a web view
/// and when `enabled` is false.
pub(crate) fn use_strip(id: &str, enabled: bool) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        let revealed =
            use_hook(|| std::rc::Rc::new(std::cell::Cell::new(None::<blitz_dom::NodeId>)));
        if enabled {
            // After this render's changes reach the document, as the script's
            // mutation observer runs after them.
            let id = id.to_string();
            let revealed = revealed.clone();
            spawn(async move {
                for wait in [0, 16, 50, 120] {
                    dioxus_timers::sleep(std::time::Duration::from_millis(wait)).await;
                    let done = dom.with(|document| {
                        let first = revealed.get().is_none();
                        let selected = strip::selected_in(document, &id);
                        // Only a new selection moves the strip: a re-render for
                        // anything else leaves it where the user scrolled it.
                        if selected.is_some() && selected != revealed.get() {
                            revealed.set(strip::reveal_selected(document, &id, !first));
                        }
                        let placed_now = strip::place_indicator(document, &id);
                        strip::mark_edges(document, &id);
                        (document.get_element_by_id(&id).is_some(), placed_now)
                    });
                    let Some((found, placed_now)) = done else {
                        continue;
                    };
                    if placed_now {
                        dioxus_timers::sleep(FRAME).await;
                        dom.with(|document| strip::indicator_placed(document, &id));
                    }
                    if found {
                        return;
                    }
                }
            });
        }
        let id = id.to_string();
        use_hook(move || {
            let (scroll_id, resize_id) = (id.clone(), id);
            vec![
                listener("onscroll", move |_: Event<ScrollData>| {
                    dom.with(|document| strip::mark_edges(document, &scroll_id));
                }),
                listener("onresize", move |_: Event<ResizeData>| {
                    dom.with(|document| {
                        strip::mark_edges(document, &resize_id);
                        strip::place_indicator(document, &resize_id);
                    });
                }),
            ]
        })
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (id, enabled);
        Vec::new()
    }
}

/// A picker wheel column on Dioxus Native (`wheel.js` in Rust): scrolls the
/// column whose scroller has element id `scroll_id` to `index` (at once the
/// first time, smoothly after), and returns the listener to spread into that
/// scroller, which calls `report` with the row a scroll comes to rest on. The
/// engine snaps the rows itself. Empty in a web view, where the script does it.
pub(crate) fn use_wheel(
    scroll_id: &str,
    index: ReadSignal<usize>,
    report: Callback<usize>,
) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let dom = Dom::use_dom();
        let id = scroll_id.to_string();
        let mut placed = use_signal(|| false);
        let effect_id = id.clone();
        use_effect(move || {
            let index = index();
            if !dom.is_ready() {
                return;
            }
            let smooth = *placed.peek();
            let id = effect_id.clone();
            // The rows are laid out over the next frames the first time.
            spawn(async move {
                for wait in [0, 16, 50, 120, 250] {
                    dioxus_timers::sleep(std::time::Duration::from_millis(wait)).await;
                    if wheel::scroll_to(dom, &id, index, smooth) {
                        placed.set(true);
                        return;
                    }
                }
            });
        });
        use_hook(|| vec![wheel::settle_listener(dom, id, report)])
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (scroll_id, index, report);
        Vec::new()
    }
}

/// Listeners for an `img` that call `settled` with whether it loaded, to
/// spread into its attributes. Only attached on Dioxus Native: in a web view
/// `img.js` marks every image from inside the page, since a Rust handler per
/// image would hold up painting there.
pub(crate) fn on_image_settled(settled: impl FnMut(bool) + Clone + 'static) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let (mut loaded, mut failed) = (settled.clone(), settled);
        vec![
            listener("onload", move |_: Event<ImageData>| loaded(true)),
            listener("onerror", move |_: Event<ImageData>| failed(false)),
        ]
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = settled;
        Vec::new()
    }
}

/// An event listener to spread into an element's attributes, for a handler
/// only Dioxus Native needs. A listener built by hand gets the renderer's
/// own event data, which the `on...:` attribute would convert for it.
#[cfg(feature = "native")]
pub(crate) fn listener<T>(
    name: &'static str,
    mut handler: impl FnMut(Event<T>) + 'static,
) -> Attribute
where
    T: for<'a> From<&'a dioxus::html::PlatformEventData> + 'static,
{
    Attribute::new(
        name,
        dioxus::core::AttributeValue::listener(
            move |event: Event<dioxus::html::PlatformEventData>| {
                handler(event.map(|data| T::from(data)));
            },
        ),
        None,
        false,
    )
}

/// A listener for the element's border-box width in CSS pixels, to spread
/// into its attributes (`..native::on_width(..)`). It is only attached on
/// Dioxus Native: in a web view every Rust event handler is a round trip that
/// holds up painting, and a script watches the size there instead.
pub(crate) fn on_width(on_width: impl FnMut(f64) + 'static) -> Vec<Attribute> {
    #[cfg(feature = "native")]
    {
        let mut on_width = on_width;
        vec![Attribute::new(
            "onresize",
            // A listener built by hand gets the renderer's own event data, which the
            // `onresize:` attribute would convert for it.
            dioxus::core::AttributeValue::listener(
                move |event: Event<dioxus::html::PlatformEventData>| {
                    let event = event.map(|data| ResizeData::from(data));
                    if let Ok(size) = event.get_border_box_size() {
                        on_width(size.width);
                    }
                },
            ),
            None,
            false,
        )]
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = on_width;
        Vec::new()
    }
}

/// The width class `responsive.js` reports for a width in CSS pixels: 0 below
/// 48rem, 1 from 48rem, 2 from 64rem. The root font size is 16px here; a web
/// view's text zoom, which the script allows for, does not exist on native.
pub(crate) fn width_report(width: f64) -> u8 {
    let rem = width / 16.0;
    if rem >= 64.0 {
        2
    } else if rem >= 48.0 {
        1
    } else {
        0
    }
}

/// The document the app is rendered in, for the work scripts do in a web
/// view: finding elements, measuring them, moving focus, opening popovers.
///
/// [`AppWrapper`](crate::AppWrapper) provides it and learns the document
/// when its shell mounts, so an effect that needs it reads [`Dom::is_ready`]
/// to run again once it can be reached. Without the `native` feature there is
/// no document to reach and every method does nothing.
#[derive(Clone, Copy)]
pub(crate) struct Dom {
    #[cfg(feature = "native")]
    handle: Signal<Option<dioxus_native_dom::NodeHandle>>,
    /// The open surfaces that manage keyboard focus, oldest first.
    #[cfg(feature = "native")]
    focus: Signal<Vec<focus::FocusSession>>,
}

/// What an open surface asks of the keyboard: see
/// `overlay::use_overlay_focus_with`.
#[derive(Clone)]
#[cfg_attr(
    not(feature = "native"),
    allow(dead_code, reason = "Only Dioxus Native reads a request.")
)]
pub(crate) struct FocusRequest {
    /// The surface's element id.
    pub(crate) id: String,
    /// Whether Tab cycles inside the surface.
    pub(crate) trap: bool,
    /// A selector for the items the arrow keys move among.
    pub(crate) roving: Option<&'static str>,
    /// Called on Escape.
    pub(crate) on_escape: Callback<()>,
}

impl Dom {
    /// The app's `Dom`, provided by the outermost caller (the root
    /// `AppWrapper`), and the attributes that caller spreads into its element
    /// so the document is learned when it mounts.
    pub(crate) fn use_provider() -> (Self, Vec<Attribute>) {
        #[cfg(feature = "native")]
        {
            let inherited = use_hook(try_consume_context::<Dom>);
            let handle = use_signal(|| None);
            let focus = use_signal(Vec::new);
            let own = Dom { handle, focus };
            use_context_provider(|| inherited.unwrap_or(own));
            if inherited.is_some() {
                return (inherited.unwrap_or(own), Vec::new());
            }
            let mut handle = handle;
            let learn = Attribute::new(
                "onmounted",
                dioxus::core::AttributeValue::listener(
                    move |event: Event<dioxus::html::PlatformEventData>| {
                        let mounted = event.map(|data| MountedData::from(data));
                        if let Some(node) = mounted.downcast::<dioxus_native_dom::NodeHandle>() {
                            handle.set(Some(node.clone()));
                        }
                    },
                ),
                None,
                false,
            );
            // Keys reach the shell from whatever has focus inside it, as they
            // reach the document's listener in the script.
            let keys = Attribute::new(
                "onkeydown",
                dioxus::core::AttributeValue::listener(
                    move |event: Event<dioxus::html::PlatformEventData>| {
                        let event = event.map(|data| KeyboardData::from(data));
                        own.focus_key(&event);
                    },
                ),
                None,
                false,
            );
            (own, vec![learn, keys])
        }
        #[cfg(not(feature = "native"))]
        {
            (Dom {}, Vec::new())
        }
    }

    /// The app's `Dom`. Call below an `AppWrapper`.
    pub(crate) fn use_dom() -> Self {
        #[cfg(feature = "native")]
        {
            let handle = use_signal(|| None);
            let focus = use_signal(Vec::new);
            use_hook(|| try_consume_context::<Dom>().unwrap_or(Dom { handle, focus }))
        }
        #[cfg(not(feature = "native"))]
        {
            Dom {}
        }
    }

    /// The app's `Dom` from inside an event handler or an effect, where a
    /// hook cannot be called.
    pub(crate) fn current() -> Option<Self> {
        #[cfg(feature = "native")]
        {
            try_consume_context::<Dom>()
        }
        #[cfg(not(feature = "native"))]
        {
            Some(Dom {})
        }
    }

    /// Whether the document can be reached yet. Subscribes the caller, so an
    /// effect that read `false` runs again when it can.
    pub(crate) fn is_ready(self) -> bool {
        #[cfg(feature = "native")]
        {
            self.handle.read().is_some()
        }
        #[cfg(not(feature = "native"))]
        {
            false
        }
    }
}

impl Dom {
    /// Set inline style properties on the document's root element.
    pub(crate) fn set_root_style(self, properties: &[(&str, &str)]) {
        #[cfg(feature = "native")]
        self.with(|document| {
            let root = document.root_element().id;
            for (name, value) in properties {
                document.set_style_property(root, name, value);
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = properties;
    }
}

impl Dom {
    /// Put the overlay layer with this id in the top layer, as `layers.js`
    /// does with `showPopover()`. `restart` shows it again if it is already
    /// there, which moves it above the layers opened since. Returns whether
    /// it is showing.
    pub(crate) fn show_layer(self, id: &str, restart: bool) -> bool {
        #[cfg(feature = "native")]
        {
            self.with(|document| {
                let Some(layer) = document.get_element_by_id(id) else {
                    return false;
                };
                // Placed before it shows, so its first frame is in the app.
                place::confine(document, layer, &mut place::Confined::default());
                if restart && document.is_popover_open(layer) {
                    document.hide_popover(layer);
                }
                document.is_popover_open(layer) || document.show_popover(layer)
            })
            .unwrap_or(false)
        }
        #[cfg(not(feature = "native"))]
        {
            let _ = (id, restart);
            false
        }
    }

    /// Keep the overlay layer with this id inside its app while `alive`
    /// says it is showing: the page around a device preview can scroll or
    /// resize under an open sheet. Call from the component that owns it.
    pub(crate) fn follow_layer(self, id: String, alive: impl Fn() -> bool + 'static) {
        #[cfg(feature = "native")]
        spawn(async move {
            let mut confined = place::Confined::default();
            while alive() {
                self.with(|document| {
                    if let Some(layer) = document.get_element_by_id(&id) {
                        place::confine(document, layer, &mut confined);
                    }
                });
                dioxus_timers::sleep(FRAME).await;
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = (id, alive);
    }

    /// Place the popover panel with this id beside its trigger, as
    /// `popover.js` does, and keep it there while `alive` says it is open.
    /// `placement` is the side asked for (`bottom-start`, ...). Call from the
    /// component that owns it, after its layer has been shown.
    pub(crate) fn follow_popover(
        self,
        id: String,
        placement: &'static str,
        alive: impl Fn() -> bool + 'static,
    ) {
        #[cfg(feature = "native")]
        {
            let mut fitted = place::Fitted::default();
            let mut fit = move || {
                self.with(|document| {
                    if let Some(panel) = document.get_element_by_id(&id) {
                        place::fit(document, panel, placement, &mut fitted);
                    }
                });
            };
            // Now, so the panel's first frame is in its place.
            fit();
            spawn(async move {
                loop {
                    dioxus_timers::sleep(FRAME).await;
                    if !alive() {
                        break;
                    }
                    fit();
                }
            });
        }
        #[cfg(not(feature = "native"))]
        let _ = (id, placement, alive);
    }

    /// Describe a popover on the control that opens it (`aria-haspopup`,
    /// `aria-expanded`, `aria-controls`). `anchor_id` is the element that
    /// wraps the trigger.
    pub(crate) fn describe_trigger(self, anchor_id: &str, popup: &str, open: bool, panel_id: &str) {
        #[cfg(feature = "native")]
        self.with(|document| {
            if let Some(anchor) = document.get_element_by_id(anchor_id) {
                place::describe_trigger(document, anchor, popup, open, panel_id);
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = (anchor_id, popup, open, panel_id);
    }

    /// Point the control beside the tooltip with this id at it
    /// (`aria-describedby`), or with `on` false take that away again.
    pub(crate) fn describe_by_tooltip(self, id: &str, on: bool) {
        #[cfg(feature = "native")]
        self.with(|document| {
            if let Some(tip) = document.get_element_by_id(id) {
                place::describe_by_tooltip(document, tip, on);
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = (id, on);
    }

    /// Take the overlay layer with this id out of the top layer.
    pub(crate) fn hide_layer(self, id: &str) {
        #[cfg(feature = "native")]
        self.with(|document| {
            if let Some(layer) = document.get_element_by_id(id) {
                document.hide_popover(layer);
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = id;
    }
}

impl Dom {
    /// Focus the element with this id, scrolling it into view.
    pub(crate) fn focus_id(self, id: &str) {
        #[cfg(feature = "native")]
        self.with(|document| {
            if let Some(node) = document.get_element_by_id(id) {
                document.set_focus_to(node);
                document.scroll_into_view(
                    node,
                    blitz_dom::ScrollBehavior::Instant,
                    blitz_dom::ScrollLogicalPosition::Nearest,
                    blitz_dom::ScrollLogicalPosition::Nearest,
                );
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = id;
    }

    /// Centre the first element matching `selector` inside the element with
    /// this id in its scroller, and focus it.
    pub(crate) fn reveal_in(self, id: &str, selector: &str) {
        #[cfg(feature = "native")]
        self.with(|document| {
            let Some(scope) = document.get_element_by_id(id) else {
                return;
            };
            let Ok(Some(node)) = document.query_selector_in(scope, selector) else {
                return;
            };
            document.scroll_into_view(
                node,
                blitz_dom::ScrollBehavior::Instant,
                blitz_dom::ScrollLogicalPosition::Center,
                blitz_dom::ScrollLogicalPosition::Nearest,
            );
            document.set_focus_to(node);
        });
        #[cfg(not(feature = "native"))]
        let _ = (id, selector);
    }

    /// Add or remove a class on the document's body. (A wasm build sets it
    /// through the browser's DOM instead.)
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_body_class(self, class: &str, on: bool) {
        #[cfg(feature = "native")]
        self.with(|document| {
            let Some(body) = document.find_body_node() else {
                return;
            };
            let body_id = body.id;
            let current = body
                .attr(blitz_dom::local_name!("class"))
                .unwrap_or_default()
                .to_string();
            let mut classes: Vec<&str> = current
                .split_whitespace()
                .filter(|name| *name != class)
                .collect();
            if on {
                classes.push(class);
            }
            document.mutate().set_attribute(
                body_id,
                blitz_dom::qual_name!("class"),
                &classes.join(" "),
            );
        });
        #[cfg(not(feature = "native"))]
        let _ = (class, on);
    }

    /// Put the text of the input with this id back to `value`.
    pub(crate) fn set_input_value(self, id: &str, value: &str) {
        #[cfg(feature = "native")]
        self.with(|document| {
            if let Some(node) = document.get_element_by_id(id) {
                document
                    .mutate()
                    .set_attribute(node, blitz_dom::qual_name!("value"), value);
            }
        });
        #[cfg(not(feature = "native"))]
        let _ = (id, value);
    }

    /// Keep the keyboard on an open surface, as `focus.js` does: `request`
    /// while it is open, `None` once it has closed. `key` identifies the
    /// surface across calls.
    pub(crate) fn focus_surface(self, key: u64, request: Option<FocusRequest>) {
        #[cfg(feature = "native")]
        {
            let mut sessions = self.focus;
            let position = sessions
                .peek()
                .iter()
                .position(|session| session.key == key);
            match (request, position) {
                (Some(request), Some(index)) => {
                    let mut sessions = sessions.write();
                    sessions[index].trap = request.trap;
                    sessions[index].on_escape = request.on_escape;
                }
                (Some(request), None) => {
                    let previous = self
                        .with(|document| focus::previous_focus(document))
                        .flatten();
                    let session = focus::FocusSession {
                        key,
                        id: request.id,
                        trap: request.trap,
                        roving: request.roving,
                        on_escape: request.on_escape,
                        previous,
                    };
                    sessions.write().push(session.clone());
                    // The surface's content and its layer appear over the next
                    // turns: try until it can take focus, as the script waits
                    // a frame and then 50ms.
                    spawn(async move {
                        for wait in [0, 20, 50, 120] {
                            dioxus_timers::sleep(std::time::Duration::from_millis(wait)).await;
                            let still_top =
                                sessions.peek().last().is_some_and(|top| top.key == key);
                            if !still_top {
                                return;
                            }
                            if self.with(|document| focus::enter(document, &session)) == Some(true)
                            {
                                return;
                            }
                        }
                    });
                }
                (None, Some(index)) => {
                    let (session, was_top, below) = {
                        let mut sessions = sessions.write();
                        let was_top = index + 1 == sessions.len();
                        let session = sessions.remove(index);
                        (session, was_top, sessions.last().cloned())
                    };
                    self.with(|document| focus::leave(document, &session, was_top, below.as_ref()));
                }
                (None, None) => {}
            }
        }
        #[cfg(not(feature = "native"))]
        let _ = (key, request);
    }
}

#[cfg(feature = "native")]
impl Dom {
    /// A key pressed somewhere in the shell: the surface on top answers it.
    fn focus_key(self, event: &Event<KeyboardData>) {
        let Some(session) = self.focus.peek().last().cloned() else {
            return;
        };
        let (key, modifiers) = (event.key(), event.modifiers());
        match self.with(|document| focus::key(document, &session, &key, modifiers)) {
            Some(focus::KeyOutcome::Escape) => {
                event.stop_propagation();
                event.prevent_default();
                session.on_escape.call(());
            }
            Some(focus::KeyOutcome::Handled) => event.prevent_default(),
            Some(focus::KeyOutcome::Ignored) | None => {}
        }
    }

    /// Run `work` on the document. `None` before the shell has mounted, and
    /// while the renderer itself is using the document.
    pub(crate) fn with<R>(self, work: impl FnOnce(&mut blitz_dom::BaseDocument) -> R) -> Option<R> {
        let handle = self.handle.peek().clone()?;
        let mut document = handle.try_doc_mut()?;
        Some(work(&mut document))
    }
}
