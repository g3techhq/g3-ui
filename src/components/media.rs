//! Images and tooltips.
use super::gesture::{GestureScript, use_page_script};
use super::overlay::js_string;
use crate::state::use_element_id;
use crate::theme::{classes, merge_classes};
use dioxus::prelude::*;

/// How an [`Img`] fills its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ImgFit {
    /// Fill the box, cropping the image.
    #[default]
    Cover,
    /// Fit inside the box, letterboxing the image.
    Contain,
}

/// Marks each [`Img`] loaded or failed in the webview. See `img.js` for why.
const IMG_SCRIPT: GestureScript = GestureScript {
    name: "g3-ui.img",
    source: include_str!("img.js"),
};

/// An image that loads lazily, holds its space with a placeholder while it
/// loads, and shows `fallback` if it fails. Like Ionic's `ion-img`.
///
/// The wrapper's `data-state` (`loading`, `loaded` or `error`) is set in the
/// page rather than by a Rust `onload`, which on native renderers would
/// block the webview once per image.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// # fn demo() -> Element {
/// # struct Course { photo: String, name: String }
/// # let course = Course { photo: String::new(), name: String::new() };
/// rsx! { Img { src: course.photo, alt: course.name, aspect_ratio: "16 / 9" } }
/// # }
/// ```
#[component]
pub fn Img(
    /// Image URL.
    src: String,
    /// Text alternative. Use `""` for a decorative image.
    alt: String,
    /// Box proportions, as a CSS `aspect-ratio` such as `"4 / 3"`.
    aspect_ratio: Option<String>,
    /// How the image fills its box. Defaults to [`ImgFit::Cover`].
    fit: Option<ImgFit>,
    /// Shown in place of an image that fails to load. It is rendered, hidden,
    /// alongside the image.
    fallback: Option<Element>,
    /// Load immediately rather than when near the viewport.
    eager: Option<bool>,
    /// Extra classes for the wrapper.
    class: Option<String>,
) -> Element {
    use_page_script(IMG_SCRIPT);
    let fit_cls = match fit.unwrap_or_default() {
        ImgFit::Cover => "",
        ImgFit::Contain => "g3-img-contain",
    };
    let cls = merge_classes(classes(["g3-img", fit_cls]), class.as_deref());
    let style = aspect_ratio.map(|ratio| format!("aspect-ratio: {ratio};"));
    let loading = if eager.unwrap_or(false) {
        "eager"
    } else {
        "lazy"
    };
    // Dioxus Native has the image's own events instead of the script: which
    // `src` settled, and how. Never written in a web view, so the markup
    // there stays "loading" for the script to change.
    let mut settled = use_signal(|| None::<(String, bool)>);
    let state = match &*settled.read() {
        Some((settled_src, loaded)) if *settled_src == src => {
            if *loaded {
                "loaded"
            } else {
                "error"
            }
        }
        _ => "loading",
    };

    rsx! {
        // Keyed by `src`, so a new image gets a new wrapper that starts at
        // "loading". The script owns `data-state` after that; Rust renders it
        // once and never rewrites it.
        for src in std::iter::once(src) {
            span {
                key: "{src}",
                class: cls.clone(),
                "data-state": state,
                style: style.clone(),
                img {
                    src: src.clone(),
                    alt: alt.clone(),
                    loading,
                    decoding: "async",
                    ..crate::native::on_image_settled(move |loaded| settled.set(Some((src.clone(), loaded)))),
                }
                if let Some(fallback) = fallback.clone() {
                    span { class: "g3-img-fallback", {fallback} }
                }
            }
        }
    }
}

/// Where a [`Tooltip`] appears.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TooltipPlacement {
    /// Above the trigger.
    #[default]
    Top,
    /// Below the trigger.
    Bottom,
}

/// Points the trigger at its tooltip, unless the caller already did.
const DESCRIBE_SCRIPT: &str = include_str!("tooltip.js");

/// A short label shown while the trigger is hovered or focused.
///
/// A tooltip only supplements a control that is already named. To have it
/// read out, give the trigger `aria_describedby` with the tooltip's `id`.
///
/// ```
/// # use dioxus::prelude::*;
/// # use g3_ui::prelude::*;
/// # fn demo() -> Element {
/// # #[component] fn Download() -> Element { rsx! {} }
/// rsx! {
///     Tooltip { id: "export-tip", label: "Download as CSV",
///         Button { aria_label: "Export", aria_describedby: "export-tip", Download {} }
///     }
/// }
/// # }
/// ```
#[component]
pub fn Tooltip(
    /// The tooltip text.
    label: String,
    /// Where it appears. Defaults to [`TooltipPlacement::Top`].
    placement: Option<TooltipPlacement>,
    /// Element id of the tooltip. Generated when not given. The first
    /// focusable element in `children` is described by it automatically.
    id: Option<String>,
    /// Extra classes for the tooltip.
    class: Option<String>,
    /// The trigger.
    children: Element,
) -> Element {
    let id = use_element_id("tooltip", id);
    // Escape hides the tip until the pointer or focus leaves, as WCAG 1.4.13
    // asks of content that appears on hover or focus.
    let mut dismissed = use_signal(|| false);
    super::script::use_dom_script::<()>(
        crate::native::web_script(|| DESCRIBE_SCRIPT.replace("__ID__", &js_string(&id))),
        |_| {},
    );
    // Dioxus Native links the trigger to the tip in the document itself.
    let dom = crate::native::Dom::use_dom();
    let tip_id = crate::state::use_synced_signal(id.clone());
    use_effect(move || {
        if crate::native::NATIVE && dom.is_ready() {
            dom.describe_by_tooltip(&tip_id(), true);
        }
    });
    use_drop(move || dom.describe_by_tooltip(&tip_id.peek(), false));
    let placement = match placement.unwrap_or_default() {
        TooltipPlacement::Top => "top",
        TooltipPlacement::Bottom => "bottom",
    };

    rsx! {
        span {
            class: "g3-tooltip-anchor",
            "data-dismissed": dismissed().then_some("true"),
            onkeydown: move |event| {
                if event.key() == Key::Named(NamedKey::Escape) && !dismissed() {
                    dismissed.set(true);
                }
            },
            onpointerleave: move |_| dismissed.set(false),
            onfocusout: move |_| dismissed.set(false),
            {children}
            span {
                id,
                class: merge_classes("g3-tooltip", class.as_deref()),
                role: "tooltip",
                "data-placement": placement,
                "{label}"
            }
        }
    }
}

#[cfg(feature = "playground")]
#[component]
fn MediaPlaygroundDemo() -> Element {
    rsx! {
        crate::PlaygroundDemoFrame {
            crate::Stack {
                Img {
                    src: "https://picsum.photos/seed/g3-fairway/640/360",
                    alt: "A fairway at sunrise",
                    aspect_ratio: "16 / 9",
                }
                Img {
                    src: "https://invalid.example/missing.jpg",
                    alt: "Missing image",
                    aspect_ratio: "16 / 9",
                    fallback: rsx! { span { class: "playground-img-fallback", "Image unavailable" } },
                }
                Tooltip { id: "export-tip", label: "Download as CSV",
                    crate::Button { fill: crate::ButtonFill::Outline, aria_describedby: "export-tip", "Export" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn img_script_is_a_page_script() {
        super::super::gesture::assert_gesture_script(super::IMG_SCRIPT);
        // Rust hears nothing from it: the stylesheet follows `data-state`.
        assert!(!super::IMG_SCRIPT.source.contains("dioxus.send"));
    }
}

crate::g3_playground! {
    name: "Img",
    description: "Lazy images with placeholders and fallbacks, and tooltips.",
    components: ["Img", "Tooltip"],
    demo: MediaPlaygroundDemo,
    source: "src/components/media.rs",
}
