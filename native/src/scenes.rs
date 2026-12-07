//! Screens for measuring frame times: the shapes an app is made of, at a
//! size that makes the engine work. The headless `frames` binary steps
//! through them, and the windowed gallery lists them so the same screens can
//! be timed on a device.

use dioxus::prelude::*;
use g3_route_transitions::{
    RouteTransitionBaseRegion, RouteTransitionPageRegion, animated_back_or_navigate,
    animated_navigate,
};
use g3_ui::prelude::*;

/// How many rows [`LongList`] has.
pub const LONG_LIST_ROWS: usize = 300;

/// A page with a header and a long list of rows, each with a label, a
/// detail line and metadata: the commonest screen there is.
#[allow(non_snake_case, reason = "A Dioxus component.")]
pub fn LongList() -> Element {
    rsx! {
        Header { title: "Rounds" }
        Content {
            List { lines: ListLines::Full,
                for row in 0..LONG_LIST_ROWS {
                    Item {
                        key: "{row}",
                        label: format!("Round {}", row + 1),
                        description: format!("Pebble Creek, {} holes", 9 + (row % 2) * 9),
                        metadata: format!("{}", 68 + row % 9),
                        onclick: |_| {},
                    }
                }
            }
        }
    }
}

/// The routes of [`Transitions`]: a stack of pages and a sheet.
#[derive(Clone, PartialEq, Routable, g3_route_transitions::RouteTransitions)]
#[rustfmt::skip]
enum TransitionRoute {
    #[transition(layer = stack_root)]
    #[route("/")]
    Home {},
    #[transition(layer = stack_page)]
    #[route("/details/:id")]
    Details { id: u32 },
    #[transition(layer = sheet)]
    #[route("/compose")]
    Compose {},
}

/// A routed app whose navigations run View Transitions in the engine: a page
/// pushed and popped (Forward, Backward), a page replaced (CrossFade), and a
/// sheet presented and dismissed.
#[allow(non_snake_case, reason = "A Dioxus component.")]
pub fn Transitions() -> Element {
    rsx! {
        g3_route_transitions::RouteTransitionApp {
            Router::<TransitionRoute> {}
        }
    }
}

const PAGE: &str = "position: absolute; inset: 0; padding: 24px; display: flex; flex-direction: column; gap: 12px; font: 18px system-ui, sans-serif;";

#[allow(non_snake_case, reason = "A Dioxus component.")]
#[component]
fn Home() -> Element {
    rsx! {
        RouteTransitionBaseRegion {
            RouteTransitionPageRegion {
                div { style: "{PAGE} background: #dbeafe;",
                    h1 { "Home" }
                    button { onclick: move |_| async move { animated_navigate(TransitionRoute::Details { id: 1 }).await }, "Open details" }
                    button { onclick: move |_| async move { animated_navigate(TransitionRoute::Compose {}).await }, "Compose" }
                }
            }
        }
    }
}

#[allow(non_snake_case, reason = "A Dioxus component.")]
#[component]
fn Details(id: u32) -> Element {
    rsx! {
        RouteTransitionBaseRegion {
            RouteTransitionPageRegion {
                div { style: "{PAGE} background: #fde68a;",
                    h1 { "Details {id}" }
                    button { onclick: move |_| async move { animated_back_or_navigate(TransitionRoute::Home {}).await }, "Back" }
                    button { onclick: move |_| async move { animated_navigate(TransitionRoute::Details { id: id + 1 }).await }, "Next" }
                }
            }
        }
    }
}

#[allow(non_snake_case, reason = "A Dioxus component.")]
#[component]
fn Compose() -> Element {
    rsx! {
        div { style: "{PAGE} background: #bbf7d0;",
            h1 { "Compose" }
            button { onclick: move |_| async move { animated_back_or_navigate(TransitionRoute::Home {}).await }, "Close" }
        }
    }
}
