//! Reading and writing Blitz's document the way the scripts read and write
//! the DOM: attributes, classes, ancestors, boxes and computed lengths.

use blitz_dom::{BaseDocument, LocalName, NodeId, QualName};

/// A box in CSS pixels from the window's top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub(super) left: f64,
    pub(super) top: f64,
    pub(super) right: f64,
    pub(super) bottom: f64,
}

impl Rect {
    pub(super) fn width(self) -> f64 {
        self.right - self.left
    }

    pub(super) fn height(self) -> f64 {
        self.bottom - self.top
    }
}

fn name(local: &str) -> QualName {
    QualName {
        prefix: None,
        ns: blitz_dom::ns!(),
        local: LocalName::from(local),
    }
}

pub(super) fn attr(document: &BaseDocument, node: NodeId, name: &str) -> Option<String> {
    let attrs = document.get_node(node)?.attrs()?;
    attrs
        .iter()
        .find(|attr| *attr.name.local == *name)
        .map(|attr| attr.value.clone())
}

/// Set the attribute, or remove it with `None`. Leaves the document alone
/// when it already has that value, so nothing is restyled for it.
pub(super) fn set_attr(
    document: &mut BaseDocument,
    node: NodeId,
    local: &str,
    value: Option<&str>,
) {
    if attr(document, node, local).as_deref() == value {
        return;
    }
    match value {
        Some(value) => document.mutate().set_attribute(node, name(local), value),
        None => document.mutate().clear_attribute(node, name(local)),
    }
}

pub(super) fn tag(document: &BaseDocument, node: NodeId) -> Option<String> {
    let element = document.get_node(node)?.element_data()?;
    Some(element.name.local.to_string())
}

pub(super) fn has_class(document: &BaseDocument, node: NodeId, class: &str) -> bool {
    attr(document, node, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|name| name == class))
}

pub(super) fn parent(document: &BaseDocument, node: NodeId) -> Option<NodeId> {
    document.get_node(node)?.parent
}

/// `node.closest("." + class)`.
pub(super) fn closest_class(document: &BaseDocument, node: NodeId, class: &str) -> Option<NodeId> {
    let mut current = Some(node);
    while let Some(id) = current {
        if has_class(document, id, class) {
            return Some(id);
        }
        current = parent(document, id);
    }
    None
}

/// Whether `node` is `ancestor` or inside it.
pub(super) fn contains(document: &BaseDocument, ancestor: NodeId, node: NodeId) -> bool {
    let mut current = Some(node);
    while let Some(id) = current {
        if id == ancestor {
            return true;
        }
        current = parent(document, id);
    }
    false
}

/// `node.getBoundingClientRect()`.
pub(super) fn rect(document: &BaseDocument, node: NodeId) -> Option<Rect> {
    let rect = document.get_client_bounding_rect(node)?;
    Some(Rect {
        left: rect.x,
        top: rect.y,
        right: rect.x + rect.width,
        bottom: rect.y + rect.height,
    })
}

/// The window's size in CSS pixels.
pub(super) fn window(document: &BaseDocument) -> (f64, f64) {
    let viewport = document.viewport();
    let scale = f64::from(viewport.hidpi_scale * viewport.zoom).max(f64::EPSILON);
    (
        f64::from(viewport.window_size.0) / scale,
        f64::from(viewport.window_size.1) / scale,
    )
}

/// `getComputedStyle(node)[property]`.
pub(super) fn computed(document: &BaseDocument, node: NodeId, property: &str) -> String {
    document.resolved_style_value(node, property)
}

/// `parseFloat(getComputedStyle(node)[property])`: the number a length
/// starts with, or `None` for a keyword such as `none`.
pub(super) fn computed_px(document: &BaseDocument, node: NodeId, property: &str) -> Option<f64> {
    let value = computed(document, node, property);
    let value = value.trim();
    let end = value
        .char_indices()
        .find(|(index, c)| !(c.is_ascii_digit() || *c == '.' || (*index == 0 && *c == '-')))
        .map_or(value.len(), |(index, _)| index);
    value[..end].parse().ok()
}

/// The root font size, the `rem` the stylesheet's breakpoints are in.
pub(super) fn rem(document: &BaseDocument) -> f64 {
    let root = document.root_element().id;
    computed_px(document, root, "font-size")
        .filter(|size| *size > 0.0)
        .unwrap_or(16.0)
}

/// Set an inline style property as a pixel length, or remove it with `None`.
pub(super) fn set_px(
    document: &mut BaseDocument,
    node: NodeId,
    property: &str,
    value: Option<f64>,
) {
    match value {
        Some(value) => document.set_style_property(node, property, &format!("{value}px")),
        None => document.remove_style_property(node, property),
    }
}
