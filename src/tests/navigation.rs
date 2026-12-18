//! Router destinations: which `NavItem` is current, and the links `to:`
//! renders.
use super::*;
use crate::components::route_is_current;
use dioxus::history::{History, MemoryHistory};
use std::rc::Rc;

#[test]
fn a_route_is_current_on_itself_and_the_pages_beneath_it() {
    assert!(route_is_current("/library", "/library", false));
    assert!(route_is_current("/library", "/library/42", false));
    assert!(route_is_current(
        "/library/",
        "/library?sort=new#top",
        false
    ));
    assert!(!route_is_current("/library", "/library-old", false));
    assert!(!route_is_current("/library", "/library/42", true));
    // The root would otherwise be current everywhere.
    assert!(route_is_current("/", "/", false));
    assert!(route_is_current("/", "/?tab=1", false));
    assert!(!route_is_current("/", "/library", false));
}

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/library")]
        Library {},
        #[route("/library/:id")]
        Book { id: u32 },
}

#[component]
fn Home() -> Element {
    rsx! {}
}

#[component]
fn Library() -> Element {
    rsx! {}
}

#[component]
fn Book(id: u32) -> Element {
    rsx! { "book {id}" }
}

#[component]
fn Shell() -> Element {
    rsx! {
        NavBar {
            NavItem { label: "Home", to: Route::Home {} }
            NavItem { label: "Library", to: Route::Library {} }
            NavItem { label: "Shelf", to: Route::Library {}, exact: true }
            NavItem { label: "Pinned", to: Route::Library {}, selected: false }
        }
        Outlet::<Route> {}
    }
}

fn at(path: &'static str) -> String {
    thread_local! {
        static PATH: std::cell::Cell<&'static str> = const { std::cell::Cell::new("/") };
    }
    PATH.with(|cell| cell.set(path));
    fn app() -> Element {
        let path = PATH.with(std::cell::Cell::get);
        use_context_provider(|| Rc::new(MemoryHistory::with_initial_path(path)) as Rc<dyn History>);

        rsx! { Router::<Route> {} }
    }
    render(app)
}

/// The opening tag of the nav item named `label`.
fn item<'a>(html: &'a str, label: &str) -> &'a str {
    element_with_attribute(html, &format!("aria-label=\"{label}\""))
}

#[test]
fn nav_items_are_current_beneath_their_route() {
    let html = at("/library/42");
    assert!(!item(&html, "Home").contains("aria-current"));
    assert!(item(&html, "Library").contains("aria-current=\"page\""));
    assert!(!item(&html, "Shelf").contains("aria-current"));
    assert!(!item(&html, "Pinned").contains("aria-current"));
}

#[test]
fn nav_items_mark_their_own_route_once() {
    let html = at("/library");
    for label in ["Library", "Shelf"] {
        let tag = item(&html, label);
        assert_eq!(tag.matches("aria-current").count(), 1, "{tag}");
    }
    assert!(!item(&html, "Home").contains("aria-current"));

    let html = at("/");
    assert!(item(&html, "Home").contains("aria-current=\"page\""));
    assert!(!item(&html, "Library").contains("aria-current"));
}

#[test]
fn destinations_render_real_links() {
    let html = at("/");
    assert!(item(&html, "Library").starts_with("<a"));
    assert!(item(&html, "Library").contains("href=\"/library\""));
}
