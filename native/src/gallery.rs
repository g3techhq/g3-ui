//! The gallery the windowed binary shows: a list of the timed screens and
//! of every playground demo beside the selected one. A component of the
//! library so that tests and the frame timer can mount the very page a
//! device runs.

use crate::DemoPage;
use dioxus::prelude::*;
use g3_ui::{ComponentMode, component_playground_demos};

/// A page of the gallery: its name in the list and what draws it.
type Page = (&'static str, fn() -> Element);

/// The whole gallery.
#[allow(non_snake_case, reason = "A Dioxus component.")]
pub fn Gallery() -> Element {
    // The screens for timing frames first, then every playground demo.
    let pages = use_hook(|| {
        let mut pages: Vec<Page> = vec![
            ("Long list", crate::scenes::LongList),
            ("Transitions", crate::scenes::Transitions),
        ];
        pages.extend(
            component_playground_demos()
                .into_iter()
                .map(|demo| (demo.descriptor.name, demo.render)),
        );
        pages
    });
    let mut selected = use_signal(|| 0_usize);
    let mut mode = use_signal(|| ComponentMode::Md);
    let render = pages[selected()].1;

    rsx! {
        document::Style { {CHROME} }
        div { class: "native-gallery",
            nav { class: "native-gallery-nav",
                button {
                    class: "native-gallery-mode",
                    onclick: move |_| {
                        let next = match mode() {
                            ComponentMode::Ios => ComponentMode::Md,
                            ComponentMode::Md => ComponentMode::Ios,
                        };
                        mode.set(next);
                    },
                    "Mode: {mode().as_str()}"
                }
                for (index , (name , _)) in pages.iter().enumerate() {
                    button {
                        key: "{name}",
                        class: "native-gallery-link",
                        "data-page": "{name}",
                        "aria-current": if index == selected() { "page" },
                        onclick: move |_| selected.set(index),
                        "{name}"
                    }
                }
            }
            main { class: "native-gallery-page",
                // Remount on a change of demo or mode, as a route change would.
                {
                    rsx! {
                        DemoPage { key: "{selected()}-{mode().as_str()}", render, mode: mode() }
                    }
                }
            }
        }
    }
}

const CHROME: &str = r#"
html, body { margin: 0; height: 100%; }
/* The gallery fills the screen under the system's bars (AppWrapper asks for
   viewport-fit=cover) and keeps itself clear of them, as a device frame
   would: the demos inside are told of no safe area. */
.native-gallery { display: flex; height: 100vh; box-sizing: border-box; font-family: system-ui, sans-serif;
    padding: env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
    --g3-safe-area-top: 0px; --g3-safe-area-right: 0px; --g3-safe-area-bottom: 0px; --g3-safe-area-left: 0px; }
/* Sheets, toasts and dialogs sit in the window, not the frame, and reach
   under the system's bars like a real app's: they keep clear of them. */
.native-gallery .g3-overlay-layer {
    --g3-safe-area-top: env(safe-area-inset-top); --g3-safe-area-right: env(safe-area-inset-right);
    --g3-safe-area-bottom: env(safe-area-inset-bottom); --g3-safe-area-left: env(safe-area-inset-left); }
.native-gallery-nav { flex: none; width: 200px; overflow-y: scroll; padding: 8px; border-right: 1px solid #d4d4d8;
    display: flex; flex-direction: column; gap: 2px; background: #fafafa; }
.native-gallery-nav button { all: unset; padding: 6px 10px; border-radius: 6px; font: 14px system-ui, sans-serif; cursor: pointer; }
.native-gallery-nav button:hover { background: #e4e4e7; }
.native-gallery-nav button[aria-current="page"] { background: #0a66d8; color: white; }
.native-gallery-mode { font-weight: 600 !important; margin-bottom: 6px; }
.native-gallery-page { flex: 1; min-width: 0; overflow-y: scroll; position: relative; }
/* An app fills the screen (`100dvh`, and its route transition region at least that);
   inside the frame it fills the page, which is the screen less the system's bars. At full
   height it overflowed the page by them, and a fling past the end of a list scrolled the
   whole page. */
.native-gallery-page > .g3-app-shell { height: 100%; min-height: 0; }
"#;
