//! The playground demos in a Dioxus Native window.
//!
//! ```sh
//! cargo run --features native
//! ```

use dioxus::prelude::*;
use dioxus_native::Config;
use g3_ui::{ComponentMode, component_playground_demos};
use g3_ui_native::DemoPage;

fn main() {
    dioxus_native::launch_cfg(
        App,
        vec![],
        vec![Box::new(Config::new().with_native_svg(true))],
    );
}

/// Android starts a native activity here rather than at `main`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: dioxus_native::AndroidApp) {
    dioxus_native::set_android_app(android_app);
    main();
}

#[allow(non_snake_case, reason = "A Dioxus component.")]
fn App() -> Element {
    // The screens for timing frames first, then every playground demo.
    let pages = use_hook(|| {
        let mut pages: Vec<(&'static str, fn() -> Element)> =
            vec![("Long list", g3_ui_native::scenes::LongList)];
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
.native-gallery { display: flex; height: 100vh; font-family: system-ui, sans-serif; }
.native-gallery-nav { flex: none; width: 200px; overflow-y: scroll; padding: 8px; border-right: 1px solid #d4d4d8;
    display: flex; flex-direction: column; gap: 2px; background: #fafafa; }
.native-gallery-nav button { all: unset; padding: 6px 10px; border-radius: 6px; font: 14px system-ui, sans-serif; cursor: pointer; }
.native-gallery-nav button:hover { background: #e4e4e7; }
.native-gallery-nav button[aria-current="page"] { background: #0a66d8; color: white; }
.native-gallery-mode { font-weight: 600 !important; margin-bottom: 6px; }
.native-gallery-page { flex: 1; min-width: 0; overflow-y: scroll; position: relative; }
"#;
