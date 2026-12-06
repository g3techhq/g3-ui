//! The Dioxus Native (Blitz) side of what the web view does in script.
//!
//! Dioxus Native has no JavaScript engine, so under the `native` feature the
//! scripts are not started and their work is done here in Rust, on the
//! renderer's own events and document. Everything in this module exists in
//! every build, and does nothing without the feature, so components call it
//! unconditionally and render the same markup everywhere. See
//! `docs/native.md`.

use dioxus::prelude::*;

/// Whether this build renders with Dioxus Native rather than in a browser or
/// a web view.
pub(crate) const NATIVE: bool = cfg!(feature = "native");

/// `script` for a web view, nothing on Dioxus Native: the source to hand
/// `use_dom_script` for behaviour that has a Rust counterpart here.
pub(crate) fn web_script(script: impl FnOnce() -> String) -> Option<String> {
    (!NATIVE).then(script)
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
