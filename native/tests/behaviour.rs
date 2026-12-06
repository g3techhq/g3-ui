//! What the components do on Dioxus Native, with no browser and no script:
//! each test mounts a playground demo headlessly, acts on it as a user would
//! and reads the DOM.

use blitz_test_harness::Harness;
use dioxus_native_dom::DioxusDocument;
use g3_ui::ComponentMode;
use g3_ui_native::{mount_demo, runtime, settle};

/// Runs `test` on the demo of `name` in both modes. Its second argument lets
/// timers pass: `wait(page, millis)`.
fn in_both_modes(
    name: &str,
    test: impl Fn(&mut Harness<DioxusDocument>, &dyn Fn(&mut Harness<DioxusDocument>, u64)),
) {
    let runtime = runtime();
    let _entered = runtime.enter();
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let mut page = mount_demo(name, mode);
        test(&mut page, &|page, millis| settle(page, &runtime, millis));
    }
}

fn attr(page: &Harness<DioxusDocument>, selector: &str, name: &str) -> String {
    page.attr(selector, name).unwrap_or_default()
}

#[test]
fn every_demo_mounts() {
    let runtime = runtime();
    let _entered = runtime.enter();
    for demo in g3_ui::component_playground_demos() {
        for mode in [ComponentMode::Ios, ComponentMode::Md] {
            let page = g3_ui_native::mount(demo.render, mode, Default::default());
            assert!(
                page.query(".g3-app").is_some(),
                "{} did not render",
                demo.descriptor.name
            );
        }
    }
}

#[test]
fn segment_selects_the_clicked_option() {
    in_both_modes("segmentgroup", |page, _wait| {
        let second = "[role=radiogroup] [role=radio]:nth-child(2)";
        assert_eq!(attr(page, second, "aria-checked"), "false");
        page.click(second);
        assert_eq!(attr(page, second, "aria-checked"), "true");
        assert_eq!(
            attr(
                page,
                "[role=radiogroup] [role=radio]:nth-child(1)",
                "aria-checked"
            ),
            "false"
        );
    });
}

#[test]
fn checkbox_toggles() {
    in_both_modes("checkbox", |page, _wait| {
        let checkbox = "[role=checkbox]";
        let before = attr(page, checkbox, "aria-checked");
        page.click(checkbox);
        assert_ne!(attr(page, checkbox, "aria-checked"), before);
        page.click(checkbox);
        assert_eq!(attr(page, checkbox, "aria-checked"), before);
    });
}

#[test]
fn toggle_switches() {
    in_both_modes("toggle", |page, _wait| {
        let toggle = "[role=switch]";
        assert_eq!(attr(page, toggle, "aria-checked"), "true");
        page.click(toggle);
        assert_eq!(attr(page, toggle, "aria-checked"), "false");
    });
}

#[test]
fn accordion_expands_and_collapses() {
    in_both_modes("accordion", |page, _wait| {
        let header = ".g3-accordion-header";
        assert_eq!(attr(page, header, "aria-expanded"), "false");
        page.click(header);
        assert_eq!(attr(page, header, "aria-expanded"), "true");
        page.click(header);
        assert_eq!(attr(page, header, "aria-expanded"), "false");
    });
}

#[test]
fn tabs_select_the_clicked_tab() {
    in_both_modes("tabs", |page, _wait| {
        let second = "[role=tablist] [role=tab]:nth-child(2)";
        assert_eq!(attr(page, second, "aria-selected"), "false");
        page.click(second);
        assert_eq!(attr(page, second, "aria-selected"), "true");
    });
}

#[test]
fn input_takes_typed_text() {
    in_both_modes("input", |page, _wait| {
        let input = "input.g3-input";
        page.click(input);
        assert_eq!(page.focused(), page.query(input));
        page.type_text("x");
        let doc = page.base();
        let node = doc.get_node(page.node(input)).unwrap();
        let value = node
            .element_data()
            .unwrap()
            .text_input_data()
            .unwrap()
            .value();
        assert!(value.contains('x'), "value is {value:?}");
    });
}

/// The app shell reports its width class from the renderer's resize event,
/// which a script does in a web view.
#[test]
fn layout_size_follows_the_shell_width() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let demo = g3_ui::component_playground_demos()
        .into_iter()
        .find(|demo| demo.descriptor.name == "Responsive")
        .expect("the Responsive demo");
    // The demo's layout scope is the page less its padding: 48rem is 768px.
    for (width, size) in [
        (390, "compact"),
        (800, "compact"),
        (860, "medium"),
        (1200, "expanded"),
    ] {
        let screen = g3_ui_native::Screen {
            width,
            height: 844,
            scale: 1.0,
        };
        let page = g3_ui_native::mount(demo.render, ComponentMode::Md, screen);
        assert_eq!(
            attr(&page, ".g3-adaptive-layout", "data-size"),
            size,
            "at {width}px"
        );
    }
}

/// The root element takes the theme's page color and scheme, which a script
/// sets in a web view.
#[test]
fn root_element_takes_the_theme_colors() {
    in_both_modes("button", |page, _wait| {
        let document = page.base();
        let root = document.root_element().element_data().unwrap();
        assert!(
            root.style_attribute.is_some(),
            "the root element has no inline style"
        );
    });
}

/// Overlays live in a `popover="manual"` layer that a script opens with
/// `showPopover()` in a web view. On native the document's own
/// `show_popover` puts the layer in the top layer.
#[test]
fn bottom_sheet_opens_in_the_top_layer_and_closes() {
    in_both_modes("bottomsheet", |page, wait| {
        assert!(
            page.query(".g3-sheet").is_none(),
            "the sheet is mounted before it opens"
        );
        page.click(".g3-content .g3-btn");
        // The open animation, then the layer settles.
        wait(page, 500);
        let layer = page.layout_rect(".g3-overlay-layer");
        assert!(
            layer.width > 0.0 && layer.height > 0.0,
            "the layer has no box: {layer:?}"
        );
        let sheet = page.layout_rect(".g3-sheet");
        assert!(sheet.height > 100.0, "the sheet has no box: {sheet:?}");
        // The sheet is on top: a point inside it hits the sheet, not the page.
        let (x, y) = sheet.center();
        let hit = page.hit_node(x, y);
        let sheet_id = page.node(".g3-sheet");
        let document = page.base();
        let mut node = document.get_node(hit);
        let mut inside = false;
        while let Some(current) = node {
            if current.id == sheet_id {
                inside = true;
                break;
            }
            node = current.parent.and_then(|parent| document.get_node(parent));
        }
        drop(document);
        assert!(inside, "a point in the sheet hits something else");

        // The backdrop dismisses it, and after the exit the layer is closed:
        // it has no box, and the same point reaches the page again.
        page.click_at(10.0, 10.0);
        assert_eq!(attr(page, ".g3-sheet", "data-state"), "closed");
        wait(page, 1000);
        let layer = page.layout_rect(".g3-overlay-layer");
        assert!(
            layer.width == 0.0 && layer.height == 0.0,
            "the closed layer has a box: {layer:?}"
        );
        assert_ne!(
            page.hit_node(x, y),
            hit,
            "the closed sheet still takes the pointer"
        );
    });
}

/// What `focus.js` does in a web view: focus moves into an open sheet, Tab
/// stays inside it, Escape dismisses it and focus returns to the opener.
#[test]
fn bottom_sheet_takes_and_returns_keyboard_focus() {
    use blitz_dom::NodeId;

    fn inside(page: &Harness<DioxusDocument>, node: Option<NodeId>, selector: &str) -> bool {
        let Some(ancestor) = page.query(selector) else {
            return false;
        };
        let document = page.base();
        let mut current = node;
        while let Some(id) = current {
            if id == ancestor {
                return true;
            }
            current = document.get_node(id).and_then(|node| node.parent);
        }
        false
    }

    in_both_modes("bottomsheet", |page, wait| {
        let opener = page.node(".g3-content .g3-btn");
        page.click(".g3-content .g3-btn");
        wait(page, 500);
        assert!(
            inside(page, page.focused(), ".g3-sheet"),
            "focus did not move into the sheet"
        );

        // Tab many times: focus never leaves the sheet.
        for _ in 0..12 {
            page.press(dioxus::prelude::Key::Named(dioxus::prelude::NamedKey::Tab));
            assert!(
                inside(page, page.focused(), ".g3-sheet"),
                "Tab left the sheet"
            );
        }

        page.press(dioxus::prelude::Key::Named(
            dioxus::prelude::NamedKey::Escape,
        ));
        wait(page, 1000);
        assert_eq!(
            attr(page, ".g3-sheet", "data-state"),
            "closed",
            "Escape did not dismiss the sheet"
        );
        assert_eq!(
            page.focused(),
            Some(opener),
            "focus did not return to the opener"
        );
    });
}
