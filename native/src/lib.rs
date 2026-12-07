//! g3-ui on Dioxus Native (Blitz). See `docs/native.md`.
//!
//! The same components and the same stylesheet as the web and web view
//! builds, driven by Dioxus Native instead of a browser.

pub mod gallery;
pub mod scenes;

use blitz_dom::{DocumentConfig, StyleThreading};
use blitz_html::HtmlProvider;
use blitz_test_harness::Harness;
use blitz_traits::shell::{ColorScheme, Viewport};
use dioxus::prelude::*;
use dioxus_native_dom::{BackHandlers, DioxusDocument};
use g3_ui::{AppWrapper, ComponentMode, Theme, component_playground_demos};
use std::sync::Arc;

/// One playground demo in the app wrapper.
#[derive(Clone, Props)]
pub struct DemoPageProps {
    /// The demo's render function (`ComponentPlaygroundDemo::render`).
    pub render: fn() -> Element,
    /// iOS or Material.
    pub mode: ComponentMode,
}

impl PartialEq for DemoPageProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.render, other.render) && self.mode == other.mode
    }
}

/// The page `examples/ssr_gallery.rs` writes as HTML, as a component: the
/// demo inside `AppWrapper`, which brings the stylesheet with it.
#[allow(non_snake_case, reason = "A Dioxus component.")]
pub fn DemoPage(props: DemoPageProps) -> Element {
    rsx! {
        document::Style { "html, body {{ margin: 0; }}" }
        AppWrapper { mode: props.mode, theme: Theme::default_light(), {(props.render)()} }
    }
}

/// A demo's file name stem: its component name in lowercase with dashes.
pub fn slug(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The size and scale of a headless document.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    /// Width in CSS pixels.
    pub width: u32,
    /// Height in CSS pixels.
    pub height: u32,
    /// Device pixels per CSS pixel.
    pub scale: f32,
}

impl Default for Screen {
    /// A phone: 390x844 at 1x.
    fn default() -> Self {
        Self {
            width: 390,
            height: 844,
            scale: 1.0,
        }
    }
}

/// Mounts a demo's render function in a headless Dioxus Native document: the
/// real components in a `VirtualDom`, styled and laid out by Blitz, with no
/// window. The harness clicks, types and reads the DOM.
///
/// Timers in components need a Tokio runtime to be entered first (see
/// [`runtime`]), as Dioxus Native's own event loop provides.
pub fn mount(
    render: fn() -> Element,
    mode: ComponentMode,
    screen: Screen,
) -> Harness<DioxusDocument> {
    mount_with_net(render, mode, screen, None)
}

/// Mounts a whole page, such as [`gallery::Gallery`], which brings its own
/// `AppWrapper`s: nothing is put around it. Styles are resolved in parallel,
/// as Dioxus Native's event loop does.
pub fn mount_page(page: fn() -> Element, screen: Screen) -> Harness<DioxusDocument> {
    let mut document = DioxusDocument::new(
        VirtualDom::new(page),
        DocumentConfig {
            style_threading: StyleThreading::Parallel,
            viewport: Some(Viewport::new(
                (screen.width as f32 * screen.scale) as u32,
                (screen.height as f32 * screen.scale) as u32,
                screen.scale,
                ColorScheme::Light,
            )),
            html_parser_provider: Some(Arc::new(HtmlProvider)),
            native_svg: Some(true),
            ..Default::default()
        },
    );
    document.initial_build();
    let mut harness = Harness::wrap(document);
    for _ in 0..4 {
        harness.pump();
    }
    harness
}

/// [`mount`] with something to answer the document's requests (images):
/// without one nothing it asks for ever arrives. URLs resolve against
/// `http://example.com/`.
pub fn mount_with_net(
    render: fn() -> Element,
    mode: ComponentMode,
    screen: Screen,
    net: Option<Arc<dyn blitz_traits::net::NetProvider>>,
) -> Harness<DioxusDocument> {
    mount_with(render, mode, screen, net, None)
}

/// Mounts the playground demo of the component called `name` with the Back
/// handlers a window provides, and returns them, so a test can offer the
/// system's Back as a device would ([`BackHandlers::handle`]).
pub fn mount_demo_with_back(
    name: &str,
    mode: ComponentMode,
) -> (Harness<DioxusDocument>, std::rc::Rc<BackHandlers>) {
    let demo = component_playground_demos()
        .into_iter()
        .find(|demo| slug(demo.descriptor.name) == name)
        .unwrap_or_else(|| panic!("no playground demo called {name}"));
    mount_with_back(demo.render, mode)
}

/// [`mount`] with the Back handlers a window provides, returned so a test can
/// offer the system's Back ([`BackHandlers::handle`]).
pub fn mount_with_back(
    render: fn() -> Element,
    mode: ComponentMode,
) -> (Harness<DioxusDocument>, std::rc::Rc<BackHandlers>) {
    let handlers = std::rc::Rc::new(BackHandlers::default());
    let page = mount_with(
        render,
        mode,
        Screen::default(),
        None,
        Some(handlers.clone()),
    );
    (page, handlers)
}

fn mount_with(
    render: fn() -> Element,
    mode: ComponentMode,
    screen: Screen,
    net: Option<Arc<dyn blitz_traits::net::NetProvider>>,
    back_handlers: Option<std::rc::Rc<BackHandlers>>,
) -> Harness<DioxusDocument> {
    let mut vdom = VirtualDom::new_with_props(DemoPage, DemoPageProps { render, mode });
    if let Some(handlers) = back_handlers {
        vdom = vdom.with_root_context(handlers);
    }
    let mut document = DioxusDocument::new(
        vdom,
        DocumentConfig {
            viewport: Some(Viewport::new(
                (screen.width as f32 * screen.scale) as u32,
                (screen.height as f32 * screen.scale) as u32,
                screen.scale,
                ColorScheme::Light,
            )),
            html_parser_provider: Some(Arc::new(HtmlProvider)),
            base_url: net.is_some().then(|| "http://example.com/".to_string()),
            net_provider: net,
            // Inline SVG from the DOM, so the stylesheet reaches icons.
            native_svg: Some(true),
            ..Default::default()
        },
    );
    document.initial_build();
    let mut harness = Harness::wrap(document);
    // Effects, mount events and resize observers settle over a few turns.
    for _ in 0..4 {
        harness.pump();
    }
    harness
}

/// Mounts the playground demo of the component called `name` (as [`slug`]
/// writes it: `segmentgroup`, `bottomsheet`).
pub fn mount_demo(name: &str, mode: ComponentMode) -> Harness<DioxusDocument> {
    let demo = component_playground_demos()
        .into_iter()
        .find(|demo| slug(demo.descriptor.name) == name)
        .unwrap_or_else(|| panic!("no playground demo called {name}"));
    mount(demo.render, mode, Screen::default())
}

/// A Tokio runtime for headless documents. Enter it (`let _entered =
/// runtime.enter();`) before mounting. Its clock is virtual: timers fire when
/// [`settle`] moves it, not as the wall clock passes.
pub fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("a Tokio runtime")
}

/// Let `millis` of timers pass (exit delays, the wait before focus moves) and
/// the document take up what they did, a frame's worth at a time.
pub fn settle(page: &mut Harness<DioxusDocument>, runtime: &tokio::runtime::Runtime, millis: u64) {
    let mut left = millis;
    loop {
        page.tick(0.016);
        if left == 0 {
            break;
        }
        let step = left.min(16);
        runtime.block_on(tokio::time::sleep(std::time::Duration::from_millis(step)));
        left -= step;
    }
    page.tick(0.016);
}
