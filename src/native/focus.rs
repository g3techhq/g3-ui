//! `focus.js` in Rust: keyboard focus for an open dialog, sheet, menu or
//! listbox on Dioxus Native.
//!
//! While a surface is open, focus moves into it, Escape dismisses it, the
//! arrow keys and letters move among its roving items, and with a trap Tab
//! cycles inside it. When it closes, focus returns to where it was. Surfaces
//! stack: only the one opened last answers the keyboard.

use blitz_dom::{BaseDocument, NodeId};
use dioxus::prelude::*;

/// What every browser can focus with Tab, as the script selects it.
const FOCUSABLE: &str = "a[href],button,input,select,textarea,[tabindex]";

/// One open surface.
#[derive(Clone)]
pub(crate) struct FocusSession {
    /// Identifies the session to the hook that opened it.
    pub(crate) key: u64,
    /// The surface's element id.
    pub(crate) id: String,
    /// Whether Tab cycles inside the surface.
    pub(crate) trap: bool,
    /// A selector for the items the arrow keys move among.
    pub(crate) roving: Option<&'static str>,
    /// Called on Escape.
    pub(crate) on_escape: Callback<()>,
    /// What had focus before the surface opened.
    pub(crate) previous: Option<NodeId>,
}

fn attr(document: &BaseDocument, node: NodeId, name: &str) -> Option<String> {
    let attrs = document.get_node(node)?.attrs()?;
    attrs
        .iter()
        .find(|attr| *attr.name.local == *name)
        .map(|attr| attr.value.clone())
}

fn tag(document: &BaseDocument, node: NodeId) -> Option<String> {
    let element = document.get_node(node)?.element_data()?;
    Some(element.name.local.to_string())
}

/// Whether `node` is `ancestor` or inside it.
pub(crate) fn contains(document: &BaseDocument, ancestor: NodeId, node: NodeId) -> bool {
    let mut current = Some(node);
    while let Some(id) = current {
        if id == ancestor {
            return true;
        }
        current = document.get_node(id).and_then(|node| node.parent);
    }
    false
}

/// The script's `visible`: enabled, not hidden or inert, and rendered.
fn visible(document: &BaseDocument, node: NodeId) -> bool {
    if attr(document, node, "disabled").is_some() || attr(document, node, "hidden").is_some() {
        return false;
    }
    let mut current = Some(node);
    while let Some(id) = current {
        if attr(document, id, "inert").is_some()
            || attr(document, id, "aria-hidden").as_deref() == Some("true")
        {
            return false;
        }
        current = document.get_node(id).and_then(|node| node.parent);
    }
    document
        .get_client_bounding_rect(node)
        .is_some_and(|rect| rect.width > 0.0 || rect.height > 0.0)
}

fn query(document: &BaseDocument, scope: NodeId, selector: &str) -> Vec<NodeId> {
    document
        .query_selector_all_in(scope, selector)
        .map(|nodes| nodes.into_iter().collect())
        .unwrap_or_default()
}

/// What Tab reaches inside `surface`, in document order.
fn focusables(document: &BaseDocument, surface: NodeId) -> Vec<NodeId> {
    query(document, surface, FOCUSABLE)
        .into_iter()
        .filter(|node| {
            let tab_index = attr(document, *node, "tabindex")
                .and_then(|value| value.trim().parse::<i32>().ok())
                .unwrap_or(0);
            tab_index >= 0 && visible(document, *node)
        })
        .collect()
}

/// The roving items of `surface` that can be moved to.
fn items(document: &BaseDocument, surface: NodeId, roving: &str) -> Vec<NodeId> {
    query(document, surface, roving)
        .into_iter()
        .filter(|node| {
            visible(document, *node)
                && attr(document, *node, "aria-disabled").as_deref() != Some("true")
        })
        .collect()
}

fn focused(document: &BaseDocument) -> Option<NodeId> {
    let node = document.get_focussed_node_id()?;
    // With nothing focused the document answers with its root element.
    (Some(node) != document.try_root_element().map(|root| root.id)).then_some(node)
}

/// Where focus was before a surface opens, to return to when it closes.
pub(crate) fn previous_focus(document: &BaseDocument) -> Option<NodeId> {
    focused(document)
}

/// Move focus into a surface that has just opened: to its `autofocus` field,
/// its selected roving item, its first focusable element, or itself. Returns
/// whether the surface was there to take it.
pub(crate) fn enter(document: &mut BaseDocument, session: &FocusSession) -> bool {
    let Some(surface) = document.get_element_by_id(&session.id) else {
        return false;
    };
    if !visible(document, surface) {
        return false;
    }
    if focused(document).is_some_and(|node| contains(document, surface, node)) {
        return true;
    }
    let all = focusables(document, surface);
    let wanted = all.iter().copied().find(|node| {
        attr(document, *node, "autofocus").is_some()
            || attr(document, *node, "data-g3-autofocus").as_deref() == Some("true")
    });
    let selected = session.roving.and_then(|roving| {
        items(document, surface, roving).into_iter().find(|node| {
            attr(document, *node, "aria-selected").as_deref() == Some("true")
                || attr(document, *node, "aria-checked").as_deref() == Some("true")
        })
    });
    let target = wanted
        .or(selected)
        .or(all.first().copied())
        .unwrap_or(surface);
    document.set_focus_to(target);
    true
}

/// Return focus when a surface closes: to what had it before, or to the
/// surface now on top. `was_top` is whether the closing surface was the last
/// opened, and `below` the surface under it.
pub(crate) fn leave(
    document: &mut BaseDocument,
    session: &FocusSession,
    was_top: bool,
    below: Option<&FocusSession>,
) {
    if !was_top {
        return;
    }
    let surface = document.get_element_by_id(&session.id);
    let current = focused(document);
    let lost = match (current, surface) {
        (None, _) => true,
        (Some(node), Some(surface)) => contains(document, surface, node),
        (Some(node), None) => document
            .get_node(node)
            .is_none_or(|node| !node.flags.is_in_document()),
    };
    if !lost {
        return;
    }
    let previous = session.previous.filter(|node| {
        document
            .get_node(*node)
            .is_some_and(|node| node.flags.is_in_document())
            && visible(document, *node)
    });
    if let Some(previous) = previous {
        document.set_focus_to(previous);
    } else if let Some(below) = below.and_then(|below| document.get_element_by_id(&below.id)) {
        document.set_focus_to(below);
    } else {
        document.clear_focus();
    }
}

/// What a key press did, for the caller to act on outside the document.
pub(crate) enum KeyOutcome {
    /// Not for this surface.
    Ignored,
    /// Handled here: the default action must not run.
    Handled,
    /// Escape: dismiss the surface.
    Escape,
}

/// A key pressed while `session` is the surface on top.
pub(crate) fn key(
    document: &mut BaseDocument,
    session: &FocusSession,
    key: &Key,
    modifiers: Modifiers,
) -> KeyOutcome {
    let Some(surface) = document.get_element_by_id(&session.id) else {
        return KeyOutcome::Ignored;
    };
    let active = focused(document);
    if !active.is_some_and(|node| contains(document, surface, node)) {
        return KeyOutcome::Ignored;
    }
    if *key == Key::Named(NamedKey::Escape) {
        return KeyOutcome::Escape;
    }
    // In a text field keys type and Home and End move the caret; the arrows
    // still step into the list.
    let typing = active
        .and_then(|node| tag(document, node))
        .is_some_and(|tag| tag == "input" || tag == "textarea");
    if typing
        && !matches!(
            key,
            Key::Named(NamedKey::ArrowDown) | Key::Named(NamedKey::ArrowUp)
        )
    {
        return KeyOutcome::Ignored;
    }

    if let Some(roving) = session.roving {
        let chord = modifiers.intersects(Modifiers::CONTROL | Modifiers::META | Modifiers::ALT);
        if let Key::Character(text) = key
            && text.chars().count() == 1
            && !text.trim().is_empty()
            && !chord
        {
            // A list with its own search field takes the letter there.
            let search = query(document, surface, "[data-g3-autofocus=\"true\"]")
                .into_iter()
                .find(|node| visible(document, *node));
            if let Some(search) = search {
                document.set_focus_to(search);
                return KeyOutcome::Ignored;
            }
            let all = items(document, surface, roving);
            let current = active.and_then(|node| all.iter().position(|item| *item == node));
            let start = current.map_or(0, |index| index + 1);
            let letter = text.to_lowercase();
            let matched = all[start.min(all.len())..]
                .iter()
                .chain(&all[..start.min(all.len())])
                .copied()
                .find(|node| {
                    document.get_node(*node).is_some_and(|node| {
                        node.text_content()
                            .trim()
                            .to_lowercase()
                            .starts_with(&letter)
                    })
                });
            if let Some(matched) = matched {
                document.set_focus_to(matched);
                return KeyOutcome::Handled;
            }
            return KeyOutcome::Ignored;
        }
        if matches!(
            key,
            Key::Named(NamedKey::ArrowDown)
                | Key::Named(NamedKey::ArrowUp)
                | Key::Named(NamedKey::Home)
                | Key::Named(NamedKey::End)
        ) {
            let all = items(document, surface, roving);
            if all.is_empty() {
                return KeyOutcome::Ignored;
            }
            let current = active.and_then(|node| all.iter().position(|item| *item == node));
            let next = match key {
                Key::Named(NamedKey::End) => all.len() - 1,
                Key::Named(NamedKey::Home) => 0,
                Key::Named(NamedKey::ArrowDown) => {
                    current.map_or(0, |index| (index + 1) % all.len())
                }
                _ => current.map_or(all.len() - 1, |index| (index + all.len() - 1) % all.len()),
            };
            document.set_focus_to(all[next]);
            return KeyOutcome::Handled;
        }
    }

    if *key != Key::Named(NamedKey::Tab) || !session.trap {
        return KeyOutcome::Ignored;
    }
    let all = focusables(document, surface);
    let current = active.and_then(|node| all.iter().position(|item| *item == node));
    let backwards = modifiers.contains(Modifiers::SHIFT);
    match (all.len(), current, backwards) {
        (0, _, _) => {
            document.set_focus_to(surface);
            KeyOutcome::Handled
        }
        (_, None | Some(0), true) => {
            document.set_focus_to(all[all.len() - 1]);
            KeyOutcome::Handled
        }
        (len, current, false) if current.is_none_or(|index| index == len - 1) => {
            document.set_focus_to(all[0]);
            KeyOutcome::Handled
        }
        _ => KeyOutcome::Ignored,
    }
}
