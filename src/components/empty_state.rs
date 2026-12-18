//! A panel for a screen with nothing to show: no results, nothing saved yet,
//! or a load that failed.
use super::button::{Button, ButtonFill};
use super::color::Color;
use super::text::HeadingLevel;
use crate::theme::{merge_classes, use_strings};
use dioxus::prelude::*;
use dioxus_icons::lucide::CircleAlert;

/// What fills a screen, or a part of one, when there is nothing to show:
/// an icon, a headline, a line of explanation, and usually a way forward.
///
/// Use it for an empty list ("No saved rounds"), a search with no matches,
/// or a load that failed. A failure is `color: Color::Danger`, which tints the
/// icon and announces the panel to screen readers as it appears.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// # fn demo() -> Element {
/// # fn start_round() {}
/// rsx! {
///     EmptyState {
///         title: "No rounds yet",
///         action: rsx! { Button { onclick: move |_| start_round(), "Start a round" } },
///         "Rounds you play show up here."
///     }
/// }
/// # }
/// ```
///
/// While the data is still loading, show a [`Spinner`](crate::Spinner) or
/// [`Skeleton`](crate::Skeleton) instead; this is for once it has arrived.
#[component]
pub fn EmptyState(
    /// The headline, such as "No results".
    title: String,
    /// An icon or small illustration above the title.
    icon: Option<Element>,
    /// A way forward, usually a [`Button`](crate::Button).
    action: Option<Element>,
    /// Tone. Defaults to [`Color::Neutral`]; use [`Color::Danger`] for a
    /// failed load.
    color: Option<Color>,
    /// Heading level of the title. Defaults to
    /// [`HeadingLevel::H2`](crate::HeadingLevel::H2); set it so the page's
    /// headings do not skip a level.
    heading_level: Option<HeadingLevel>,
    /// Extra classes for the panel.
    class: Option<String>,
    /// The explanation under the title.
    children: Element,
) -> Element {
    let color = color.unwrap_or(Color::Neutral);
    // A failure should be heard when it replaces the content; an empty list
    // is simply part of the page.
    let role = (color == Color::Danger).then_some("alert");

    rsx! {
        div {
            class: merge_classes("g3-empty-state", class.as_deref()),
            "data-color": color.as_str(),
            role,
            if let Some(icon) = icon {
                div { class: "g3-empty-state-icon", aria_hidden: "true", {icon} }
            }
            super::text::Heading {
                level: heading_level.unwrap_or_default(),
                class: "g3-empty-state-title",
                "{title}"
            }

            div { class: "g3-empty-state-message", {children} }
            if let Some(action) = action {
                div { class: "g3-empty-state-action", {action} }
            }
        }
    }
}

/// What a screen shows in place of data it could not load: an
/// [`EmptyState`] in [`Color::Danger`] with an alert icon, announced to screen
/// readers, and a retry button when `on_retry` is set.
///
/// The text comes from [`Strings`](crate::Strings) (`load_failed_title`,
/// `load_failed_message`, `retry`), so it is translated with the rest of the
/// app. Show the server's own error text in logs, not here.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// # fn demo(rounds: Option<Result<Vec<String>, String>>, mut reload: impl FnMut() + 'static) -> Element {
/// rsx! {
///     match rounds {
///         None => rsx! { Spinner { center: true } },
///         Some(Err(_)) => rsx! { LoadFailed { on_retry: move |_| reload() } },
///         Some(Ok(rounds)) => rsx! {
///             for round in rounds {
///                 Item { label: round }
///             }
///         },
///     }
/// }
/// # }
/// ```
#[component]
pub fn LoadFailed(
    /// Show a retry button that calls this.
    on_retry: Option<EventHandler<MouseEvent>>,
    /// The headline. Defaults to
    /// [`Strings::load_failed_title`](crate::Strings::load_failed_title).
    title: Option<String>,
    /// Heading level of the title. Defaults to
    /// [`HeadingLevel::H2`](crate::HeadingLevel::H2).
    heading_level: Option<HeadingLevel>,
    /// The explanation under the title. Defaults to
    /// [`Strings::load_failed_message`](crate::Strings::load_failed_message).
    message: Option<String>,
    /// Extra classes for the panel.
    class: Option<String>,
) -> Element {
    let strings = use_strings()();
    let title = title.unwrap_or(strings.load_failed_title);
    let message = message.unwrap_or(strings.load_failed_message);
    let retry = strings.retry;

    rsx! {
        EmptyState {
            title,
            color: Color::Danger,
            heading_level,
            class,
            icon: rsx! {
                CircleAlert { size: 40 }
            },
            action: on_retry.map(|on_retry| rsx! {
                Button { fill: ButtonFill::Outline, onclick: on_retry, "{retry}" }
            }),
            "{message}"
        }
    }
}

#[cfg(feature = "playground")]
#[component]
fn EmptyStatePlaygroundDemo() -> Element {
    use dioxus_icons::lucide::{Flag, SearchX};
    let kind = use_signal(|| 0_usize);

    rsx! {
        crate::PlaygroundDemoFrame {
            controls: rsx! {
                crate::SegmentGroup { value: kind, label: "State",
                    crate::SegmentButton { value: 0_usize, "Empty" }
                    crate::SegmentButton { value: 1_usize, "No results" }
                    crate::SegmentButton { value: 2_usize, "Error" }
                }
            },
            match kind() {
                1 => rsx! {
                    EmptyState {
                        title: "No courses match",
                        icon: rsx! { SearchX { size: 40 } },
                        "Try a shorter name, or search by town."
                    }
                },
                2 => rsx! {
                    LoadFailed { on_retry: |_| {} }
                },
                _ => rsx! {
                    EmptyState {
                        title: "No rounds yet",
                        icon: rsx! { Flag { size: 40 } },
                        action: rsx! { crate::Button { "Start a round" } },
                        "Rounds you play show up here."
                    }
                },
            }
        }
    }
}

crate::g3_playground! {
    name: "EmptyState",
    description: "What a screen shows when there is nothing in it, or the load failed.",
    demo: EmptyStatePlaygroundDemo,
    source: "src/components/empty_state.rs",
}
