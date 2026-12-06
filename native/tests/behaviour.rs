//! What the components do on Dioxus Native, with no browser and no script:
//! each test mounts a playground demo headlessly, acts on it as a user would
//! and reads the DOM.

use blitz_test_harness::Harness;
use dioxus_native_dom::DioxusDocument;
use g3_ui::ComponentMode;
use g3_ui_native::{mount_demo, runtime};

/// Runs `test` on the demo of `name` in both modes.
fn in_both_modes(name: &str, test: impl Fn(&mut Harness<DioxusDocument>)) {
    let runtime = runtime();
    let _entered = runtime.enter();
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let mut page = mount_demo(name, mode);
        test(&mut page);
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
    in_both_modes("segmentgroup", |page| {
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
    in_both_modes("checkbox", |page| {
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
    in_both_modes("toggle", |page| {
        let toggle = "[role=switch]";
        assert_eq!(attr(page, toggle, "aria-checked"), "true");
        page.click(toggle);
        assert_eq!(attr(page, toggle, "aria-checked"), "false");
    });
}

#[test]
fn accordion_expands_and_collapses() {
    in_both_modes("accordion", |page| {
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
    in_both_modes("tabs", |page| {
        let second = "[role=tablist] [role=tab]:nth-child(2)";
        assert_eq!(attr(page, second, "aria-selected"), "false");
        page.click(second);
        assert_eq!(attr(page, second, "aria-selected"), "true");
    });
}

#[test]
fn input_takes_typed_text() {
    in_both_modes("input", |page| {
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
