//! The element behind every tappable component: a `<button>`, a plain link,
//! or a router link, chosen from the props the caller set.
use crate::theme::use_strings;
use dioxus::prelude::*;
use dioxus::router::RouterContext;
#[cfg(feature = "transitions")]
use g3_route_transitions::{RouteNavigation, use_route_navigation};

/// Where a tappable component navigates, built from a route, a path, or a URL.
///
/// A component takes this rather than a bare
/// [`NavigationTarget`](dioxus::prelude::NavigationTarget) so a route can be
/// passed straight in, the way [`Link`](dioxus::prelude::Link) takes one:
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// # fn demo() -> Element {
/// # #[derive(Routable, Clone, Debug, PartialEq)]
/// # enum Route { #[route("/")] Profile {} }
/// # #[component] fn Profile() -> Element { rsx! {} }
/// # rsx! {
/// Item { label: "Profile", to: Route::Profile {} }
/// # }
/// # }
/// ```
///
/// An absent `to` leaves the component a button.
#[derive(Clone, PartialEq, Default)]
pub struct Destination(Option<NavigationTarget>);

impl<R: Routable> From<R> for Destination {
    fn from(route: R) -> Self {
        Self(Some(NavigationTarget::from(route)))
    }
}

impl Destination {
    /// The target, or `None` when nothing was set.
    pub fn target(self) -> Option<NavigationTarget> {
        self.0
    }

    /// Whether anything was set.
    pub fn is_some(&self) -> bool {
        self.0.is_some()
    }
}

/// Where a tappable component goes when activated.
#[derive(Clone, PartialEq, Default)]
pub(crate) enum Target {
    /// No navigation: a `<button>`.
    #[default]
    Action,
    /// A plain `<a href>`.
    Href { href: String, new_tab: bool },
    /// A Dioxus router link.
    Route { to: NavigationTarget, new_tab: bool },
}

impl Target {
    pub(crate) fn from_props(href: Option<String>, to: Destination, new_tab: bool) -> Self {
        match (to.target(), href) {
            (Some(to), _) => Target::Route { to, new_tab },
            (None, Some(href)) => Target::Href { href, new_tab },
            (None, None) => Target::Action,
        }
    }

    pub(crate) fn is_link(&self) -> bool {
        !matches!(self, Target::Action)
    }
}

/// How `to:` destinations and [`BackButton`](crate::BackButton) navigate.
///
/// With the `transitions` feature, and an app that registered its `Route`
/// through `g3_route_transitions::use_browser_history_transitions`, they
/// animate. Otherwise they navigate as a plain router link does.
#[derive(Clone, Copy)]
pub(crate) struct Navigation {
    #[cfg(feature = "transitions")]
    animated: Option<RouteNavigation>,
}

/// Read while rendering: the registration is context, which a click handler
/// cannot look up.
pub(crate) fn use_navigation() -> Navigation {
    Navigation {
        #[cfg(feature = "transitions")]
        animated: use_route_navigation(),
    }
}

impl Navigation {
    /// Whether [`Navigation::go`] animates, so a `Link` should leave the
    /// navigation to it (`onclick_only`).
    pub(crate) fn animates(self) -> bool {
        #[cfg(feature = "transitions")]
        return self.animated.is_some();
        #[cfg(not(feature = "transitions"))]
        false
    }

    /// Navigate to `to`, animated when the app's `Route` parses it.
    pub(crate) fn go(self, to: NavigationTarget) {
        #[cfg(feature = "transitions")]
        if let Some(navigation) = self.animated.and_then(|animated| animated.navigate(&to)) {
            // In this component's scope, beneath the router the navigation
            // looks up (the root scope sits above it). The page being left
            // unmounts once the route changes, ending the task then, as a
            // handwritten `animated_navigate` handler's task ends.
            spawn(navigation);
            return;
        }
        navigator().push(to);
    }

    /// Go back, or to `fallback` when there is no history, animated. `false`
    /// when animation is unavailable and the caller must navigate itself.
    pub(crate) fn back_or_navigate(self, fallback: Option<NavigationTarget>) -> bool {
        #[cfg(feature = "transitions")]
        if let Some(animated) = self.animated {
            spawn(animated.back_or_navigate(fallback));
            return true;
        }
        let _ = fallback;
        false
    }
}

/// HTML `type` of a `<button>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ButtonType {
    /// A plain button that does nothing on its own.
    #[default]
    Button,
    /// Submits its form.
    Submit,
    /// Resets its form.
    Reset,
}

impl ButtonType {
    fn as_str(self) -> &'static str {
        match self {
            ButtonType::Button => "button",
            ButtonType::Submit => "submit",
            ButtonType::Reset => "reset",
        }
    }
}

#[component]
pub(crate) fn Pressable(
    class: String,
    #[props(default)] target: Target,
    #[props(default)] disabled: bool,
    // Ignores presses but keeps focus, for work in progress: a pressed button
    // that became `disabled` would drop focus to the page.
    #[props(default)] busy: bool,
    #[props(default)] button_type: ButtonType,
    // Marks the element `aria-current="page"`. An attribute set to `None`
    // removes one already there, which would undo the mark a router `Link`
    // gives itself, so this adds it only when it is needed.
    #[props(default)] current: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let strings = use_strings()();
    let navigation = use_navigation();
    let new_tab_note = rsx! {
        span { class: "g3-sr-only", " {strings.opens_in_new_tab}" }
    };
    let mut attributes = attributes;
    if busy {
        attributes.push(Attribute::new("aria-disabled", "true", None, false));
    }
    let link_marks_itself = match &target {
        Target::Route {
            to: NavigationTarget::Internal(path),
            ..
        } => try_consume_context::<RouterContext>()
            .is_some_and(|router| *path == router.full_route_string()),
        _ => false,
    };
    if current && !link_marks_itself {
        attributes.push(Attribute::new("aria-current", "page", None, false));
    }
    let handle_click = move |event: MouseEvent| {
        if disabled || busy {
            event.prevent_default();
            return;
        }
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
    };
    match target {
        Target::Action => rsx! {
            button {
                class,
                r#type: button_type.as_str(),
                disabled,
                onclick: handle_click,
                ..attributes,
                {children}
            }
        },
        // A disabled link has no href, so it cannot be followed or focused.
        Target::Href { .. } | Target::Route { .. } if disabled => rsx! {
            a {
                class,
                role: "link",
                aria_disabled: "true",
                ..attributes,
                {children}
            }
        },
        Target::Href { href, new_tab } => rsx! {
            a {
                class,
                href,
                target: new_tab.then_some("_blank"),
                rel: new_tab.then_some("noopener noreferrer"),
                onclick: handle_click,
                ..attributes,
                {children}
                if new_tab {
                    {new_tab_note}
                }
            }
        },
        Target::Route { to, new_tab } => {
            // `Link` calls this only for a plain primary click that stays in
            // the tab; with modifier keys, or `new_tab`, the browser follows
            // the href. When the navigation animates, `onclick_only` stops
            // `Link` pushing the route itself.
            let animates = navigation.animates();
            let destination = to.clone();
            let route_click = move |event: MouseEvent| {
                if disabled || busy {
                    event.prevent_default();
                    return;
                }
                if let Some(onclick) = onclick {
                    onclick.call(event);
                }
                if animates {
                    navigation.go(destination.clone());
                }
            };

            rsx! {
                Link {
                    class,
                    to,
                    new_tab,
                    onclick: route_click,
                    onclick_only: animates,
                    attributes,
                    {children}
                    if new_tab {
                        {new_tab_note}
                    }
                }
            }
        }
    }
}
