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
        // The demo's app is a device preview under the demo's controls: the
        // layer covers the part of it that is in the window, not the window
        // (`layers.js` in a web view).
        let layer = page.layout_rect(".g3-overlay-layer");
        let app = page.layout_rect(".g3-playground-device-app");
        assert!(app.y > 0.0, "the app fills the window: {app:?}");
        assert!(
            layer.y == app.y && layer.width == app.width && layer.y + layer.height == 844.0,
            "the layer is not the app's visible box: {layer:?} in {app:?}"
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
        page.click_at(app.x + 10.0, app.y + 10.0);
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

/// Android's Back dismisses an open sheet, as a web view's back handler does,
/// and does not leave the app while it does.
#[test]
fn back_dismisses_a_bottom_sheet() {
    in_both_modes("bottomsheet", |page, wait| {
        page.click(".g3-content .g3-btn");
        wait(page, 500);
        assert_eq!(attr(page, ".g3-sheet", "data-state"), "open");
        page.press(dioxus::prelude::Key::Named(
            dioxus::prelude::NamedKey::BrowserBack,
        ));
        wait(page, 1000);
        assert_eq!(
            attr(page, ".g3-sheet", "data-state"),
            "closed",
            "Back did not dismiss the sheet"
        );
    });
}

/// On a device the system's Back reaches the app's Back handlers before the
/// page, and the router's handler with them: an open sheet takes Back first
/// (its handler is the newer) and closes, and with it closed Back is not
/// taken, so it falls to the router or the platform.
#[test]
fn a_sheet_takes_the_systems_back_from_the_app_handlers() {
    let runtime = runtime();
    let _entered = runtime.enter();
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let (mut page, handlers) = g3_ui_native::mount_demo_with_back("bottomsheet", mode);
        page.click(".g3-content .g3-btn");
        settle(&mut page, &runtime, 500);
        assert_eq!(attr(&page, ".g3-sheet", "data-state"), "open");
        assert!(handlers.handle(), "the open sheet did not take Back");
        settle(&mut page, &runtime, 1000);
        assert_eq!(
            attr(&page, ".g3-sheet", "data-state"),
            "closed",
            "Back did not dismiss the sheet"
        );
        assert!(!handlers.handle(), "a closed sheet took Back");
    }
}

/// A sheet with a dialog open over it.
fn sheet_under_dialog() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::{Alert, BottomSheet};
    let sheet = use_signal(|| true);
    let dialog = use_signal(|| true);

    rsx! {
        BottomSheet { open: sheet, title: "Sheet", p { "Under the dialog" } }
        Alert { open: dialog, title: "Dialog", buttons: vec![] }
    }
}

/// Only the surface on top acts on the system's Back, as the web view's
/// script does: a dialog over a sheet leaves Back to the app and the sheet
/// beneath keeps it from closing; with the dialog gone, Back closes the sheet.
#[test]
fn a_dialog_keeps_back_from_the_sheet_beneath() {
    let runtime = runtime();
    let _entered = runtime.enter();
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let (mut page, handlers) = g3_ui_native::mount_with_back(sheet_under_dialog, mode);
        settle(&mut page, &runtime, 600);
        assert_eq!(attr(&page, ".g3-sheet", "data-state"), "open");
        assert!(!handlers.handle(), "Back was taken with a dialog on top");
        settle(&mut page, &runtime, 600);
        assert_eq!(
            attr(&page, ".g3-sheet", "data-state"),
            "open",
            "the sheet closed"
        );

        // Escape closes the dialog; then the sheet is on top.
        page.press(dioxus::prelude::Key::Named(
            dioxus::prelude::NamedKey::Escape,
        ));
        settle(&mut page, &runtime, 600);
        assert!(handlers.handle(), "the sheet on top did not take Back");
        settle(&mut page, &runtime, 1000);
        assert_eq!(attr(&page, ".g3-sheet", "data-state"), "closed");
    }
}

/// What `popover.js` does in a web view: a menu opens under its trigger at
/// the trigger's start edge, and the trigger says what it opens.
#[test]
fn menu_opens_beside_its_trigger() {
    in_both_modes("menu", |page, wait| {
        let trigger = ".g3-popover-anchor button";
        assert_eq!(attr(page, trigger, "aria-haspopup"), "menu");
        assert_eq!(attr(page, trigger, "aria-expanded"), "false");
        page.click(trigger);
        wait(page, 400);

        let menu = "[role=menu]";
        assert_eq!(attr(page, trigger, "aria-expanded"), "true");
        assert_eq!(attr(page, trigger, "aria-controls"), attr(page, menu, "id"));
        assert_eq!(attr(page, menu, "data-placement"), "bottom-start");
        let button = page.layout_rect(trigger);
        let panel = page.layout_rect(menu);
        assert!(panel.width >= 12.0 * 16.0, "narrower than 12rem: {panel:?}");
        assert!(
            (panel.y - (button.y + button.height + 6.0)).abs() < 1.0,
            "not 6px under the trigger: {panel:?} under {button:?}"
        );
        assert!(
            (panel.x - button.x).abs() < 1.0,
            "not at the trigger's start edge: {panel:?} under {button:?}"
        );

        // The arrow keys move among its items, and Escape closes it.
        let first = page.focused();
        page.press(dioxus::prelude::Key::Named(
            dioxus::prelude::NamedKey::ArrowDown,
        ));
        assert_ne!(page.focused(), first, "ArrowDown did not move focus");
        page.press(dioxus::prelude::Key::Named(
            dioxus::prelude::NamedKey::Escape,
        ));
        wait(page, 400);
        assert_eq!(attr(page, trigger, "aria-expanded"), "false");
        assert_eq!(attr(page, trigger, "aria-controls"), "");
    });
}

/// A menu whose trigger is low on a tall page, with a plain button that
/// sets no ARIA attributes of its own.
#[allow(non_snake_case, reason = "A Dioxus component.")]
fn LowMenu() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::prelude::*;

    let mut open = use_signal(|| false);

    rsx! {
        div { style: "padding: 500px 24px 0",
            Menu {
                open,
                trigger: rsx! {
                    button { id: "low", onclick: move |_| open.toggle(), "Actions" }
                },
                MenuItem { "Rename" }
                MenuItem { "Duplicate" }
                MenuItem { "Delete" }
            }
        }
    }
}

/// With no room under the trigger the menu opens above it, and it moves
/// there when the window shrinks under an open menu.
#[test]
fn menu_flips_above_a_trigger_with_no_room_below() {
    let runtime = runtime();
    let _entered = runtime.enter();
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let page = &mut g3_ui_native::mount(LowMenu, mode, g3_ui_native::Screen::default());
        let trigger = "#low";
        let menu = "[role=menu]";
        // The trigger is the app's own element: the library describes the
        // menu on it.
        assert_eq!(attr(page, trigger, "aria-haspopup"), "menu");
        assert_eq!(attr(page, trigger, "aria-expanded"), "false");
        page.click(trigger);
        settle(page, &runtime, 400);
        assert_eq!(attr(page, trigger, "aria-expanded"), "true");
        assert_eq!(attr(page, menu, "data-placement"), "bottom-start");

        let button = page.layout_rect(trigger);
        let panel = page.layout_rect(menu);
        // Room for the trigger and half the menu under it.
        let height = (button.y + button.height + panel.height / 2.0) as u32;
        page.set_viewport_size(390, height);
        settle(page, &runtime, 100);

        assert_eq!(attr(page, menu, "data-placement"), "top-start");
        let button = page.layout_rect(trigger);
        let panel = page.layout_rect(menu);
        assert!(
            (panel.y + panel.height - (button.y - 6.0)).abs() < 1.0,
            "not 6px above the trigger: {panel:?} above {button:?}"
        );
    }
}

/// A select's list is a bottom sheet in a phone-width app and a dropdown as
/// wide as its field in a wider one: the stylesheet lays out the first, the
/// placement code the second.
#[test]
fn select_list_is_a_sheet_on_a_phone_and_a_dropdown_on_a_desktop() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let demo = g3_ui::component_playground_demos()
        .into_iter()
        .find(|demo| g3_ui_native::slug(demo.descriptor.name) == "select")
        .expect("the select demo");
    let trigger = ".g3-content [aria-haspopup=listbox]";
    let list = "[role=listbox]";
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let phone = &mut g3_ui_native::mount(demo.render, mode, g3_ui_native::Screen::default());
        page_click(phone, trigger, &runtime);
        assert_eq!(attr(phone, list, "data-g3-sheet-layout"), "sheet");
        let app = phone.layout_rect(".g3-playground-device-app");
        let panel = phone.layout_rect(list);
        // The app runs past the bottom of the window, where its layer ends.
        let bottom = (app.y + app.height).min(844.0);
        assert!(
            (panel.y + panel.height - bottom).abs() < 1.0 && (panel.width - app.width).abs() < 1.0,
            "not a sheet along the app's bottom edge: {panel:?} in {app:?}"
        );

        let desktop = &mut g3_ui_native::mount(
            demo.render,
            mode,
            g3_ui_native::Screen {
                width: 1024,
                height: 700,
                scale: 1.0,
            },
        );
        page_click(desktop, trigger, &runtime);
        assert_eq!(attr(desktop, list, "data-g3-sheet-layout"), "popover");
        assert_eq!(attr(desktop, list, "data-placement"), "bottom-start");
        let field = desktop.layout_rect(".g3-content .g3-popover-anchor");
        let panel = desktop.layout_rect(list);
        assert!(
            (panel.width - field.width).abs() < 1.0 && (panel.x - field.x).abs() < 1.0,
            "not as wide as its field: {panel:?} under {field:?}"
        );
        assert!(
            (panel.y - (field.y + field.height + 6.0)).abs() < 1.0,
            "not 6px under its field: {panel:?} under {field:?}"
        );
    }
}

fn page_click(
    page: &mut Harness<DioxusDocument>,
    selector: &str,
    runtime: &tokio::runtime::Runtime,
) {
    page.click(selector);
    settle(page, runtime, 400);
}

/// What `sheet.js` does in a web view: a sheet without detents follows a
/// drag on its handle and closes when it is let go far enough down.
#[test]
fn bottom_sheet_is_dragged_closed_by_its_handle() {
    in_both_modes("bottomsheet", |page, wait| {
        page.click(".g3-content .g3-btn");
        wait(page, 500);
        let top = page.layout_rect(".g3-sheet").y;
        let (x, y) = page.center_of(".g3-sheet-handle");

        // A short drag moves it with the pointer and lets it back up.
        page.mouse_down_at(x, y);
        page.move_mouse_to(x, y + 40.0);
        assert_eq!(attr(page, ".g3-sheet", "data-dragging"), "true");
        let style = attr(page, ".g3-sheet", "style");
        page.mouse_up_at(x, y + 40.0);
        wait(page, 500);
        assert_eq!(
            attr(page, ".g3-sheet", "data-state"),
            "open",
            "a short drag closed it ({style})"
        );
        assert_eq!(attr(page, ".g3-sheet", "data-dragging"), "");
        assert_eq!(page.layout_rect(".g3-sheet").y, top);

        // A long one closes it.
        page.drag((x, y), (x, y + 150.0), 6);
        assert_eq!(attr(page, ".g3-sheet", "data-state"), "closed");
    });
}

/// A sheet with two detents, opened by a button.
#[allow(non_snake_case, reason = "A Dioxus component.")]
fn DetentSheet() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::prelude::*;

    let mut open = use_signal(|| false);
    let detent = use_signal(|| 0_usize);

    rsx! {
        button { id: "open", onclick: move |_| open.set(true), "Open" }
        BottomSheet {
            open,
            title: "Settings",
            detents: vec![0.4, 0.9],
            detent,
            "Content"
        }
    }
}

/// A sheet with detents is resized by the drag and settles on the nearest
/// one; a tap on the handle steps to the next.
#[test]
fn bottom_sheet_settles_on_the_nearest_detent() {
    let runtime = runtime();
    let _entered = runtime.enter();
    for mode in [ComponentMode::Ios, ComponentMode::Md] {
        let page = &mut g3_ui_native::mount(DetentSheet, mode, g3_ui_native::Screen::default());
        page.click("#open");
        settle(page, &runtime, 600);
        assert_eq!(attr(page, ".g3-sheet", "data-detent"), "0");
        let low = page.layout_rect(".g3-sheet");

        // Dragged up most of the way to the second detent.
        let (x, y) = page.center_of(".g3-sheet-handle");
        page.mouse_down_at(x, y);
        page.move_mouse_to(x, y - 300.0);
        settle(page, &runtime, 0);
        let dragged = page.layout_rect(".g3-sheet");
        assert!(
            (dragged.height - (low.height + 300.0)).abs() < 1.0,
            "the sheet did not follow the drag: {low:?} then {dragged:?}"
        );
        page.mouse_up_at(x, y - 300.0);
        settle(page, &runtime, 600);
        assert_eq!(attr(page, ".g3-sheet", "data-detent"), "1");
        let high = page.layout_rect(".g3-sheet");
        assert!(
            (high.height / low.height - 0.9 / 0.4).abs() < 0.02,
            "the detents are not 0.4 and 0.9 of the same height: {low:?} and {high:?}"
        );

        // A tap steps on, back to the first.
        page.click(".g3-sheet-handle");
        settle(page, &runtime, 600);
        assert_eq!(attr(page, ".g3-sheet", "data-detent"), "0");
        assert_eq!(attr(page, ".g3-sheet", "data-state"), "open");
    }
}

/// A tooltip around a plain button.
#[allow(non_snake_case, reason = "A Dioxus component.")]
fn Tipped() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::prelude::*;

    rsx! {
        Tooltip { id: "tip", label: "Download as CSV",
            button { id: "export", "Export" }
        }
    }
}

/// What `tooltip.js` does in a web view: the control inside a tooltip's
/// anchor is described by the tip.
#[test]
fn tooltip_describes_its_trigger() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page =
        &mut g3_ui_native::mount(Tipped, ComponentMode::Ios, g3_ui_native::Screen::default());
    settle(page, &runtime, 50);
    assert_eq!(attr(page, "#export", "aria-describedby"), "tip");
}

/// Answers `*.png` with a 1x1 PNG and fails everything else.
struct Images;

impl blitz_traits::net::NetProvider for Images {
    fn fetch(
        &self,
        _doc_id: usize,
        request: blitz_traits::net::Request,
        handler: Box<dyn blitz_traits::net::NetHandler>,
    ) {
        const PNG: &[u8] = &[
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 11, 73, 68, 65, 84, 120, 156, 99, 248, 15, 4,
            0, 9, 251, 3, 253, 251, 94, 107, 43, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        let url = request.url.to_string();
        if url.ends_with(".png") {
            handler.bytes(url, PNG.to_vec().into());
        } else {
            handler.error(url, "404".into());
        }
    }
}

/// One image that loads and one that does not.
#[allow(non_snake_case, reason = "A Dioxus component.")]
fn Pictures() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::prelude::*;

    rsx! {
        Img { class: "good", src: "photo.png", alt: "A photo" }
        Img { class: "bad", src: "missing.jpg", alt: "Nothing" }
    }
}

/// What `img.js` does in a web view: the wrapper says whether its image
/// loaded, from the image's own `load` and `error` events.
#[test]
fn img_marks_its_wrapper_loaded_or_failed() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page = &mut g3_ui_native::mount_with_net(
        Pictures,
        ComponentMode::Ios,
        g3_ui_native::Screen::default(),
        Some(std::sync::Arc::new(Images)),
    );
    settle(page, &runtime, 50);
    assert_eq!(attr(page, ".g3-img.good", "data-state"), "loaded");
    assert_eq!(attr(page, ".g3-img.bad", "data-state"), "error");
}

/// Three tabs that a swipe can move between.
#[allow(non_snake_case, reason = "A Dioxus component.")]
fn SwipeTabs() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::prelude::*;

    let value = use_signal(|| 0_u8);

    rsx! {
        Tabs { value, swipe: true,
            TabList {
                Tab { value: 0_u8, "One" }
                Tab { value: 1_u8, "Two" }
                Tab { value: 2_u8, "Three" }
            }
            TabPanel { value: 0_u8, div { style: "height: 300px", "First" } }
            TabPanel { value: 1_u8, div { style: "height: 300px", "Second" } }
            TabPanel { value: 2_u8, div { style: "height: 300px", "Third" } }
        }
    }
}

/// What `tabs.js` does in a web view: a horizontal touch swipe on the panel
/// selects the next tab, a vertical one and a short one do not, and a mouse
/// drag is not a swipe.
#[test]
fn tabs_follow_a_horizontal_swipe() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page = &mut g3_ui_native::mount(
        SwipeTabs,
        ComponentMode::Ios,
        g3_ui_native::Screen::default(),
    );
    let selected = |page: &Harness<DioxusDocument>| {
        (1..=3)
            .find(|index| {
                attr(
                    page,
                    &format!("[role=tab]:nth-child({index})"),
                    "aria-selected",
                ) == "true"
            })
            .expect("a selected tab")
    };
    let swipe = |page: &mut Harness<DioxusDocument>, dx: f32, dy: f32| {
        let (x, y) = (200.0, 250.0);
        page.touch_down(0, x, y);
        for step in 1..=4 {
            let part = step as f32 / 4.0;
            page.touch_move(0, x + dx * part, y + dy * part);
        }
        page.touch_up(0, x + dx, y + dy);
        settle(page, &runtime, 400);
    };
    assert_eq!(selected(page), 1);

    swipe(page, -120.0, 6.0);
    assert_eq!(
        selected(page),
        2,
        "a swipe towards the start selects the next tab"
    );
    swipe(page, -30.0, 0.0);
    assert_eq!(selected(page), 2, "a short swipe selects nothing");
    swipe(page, -40.0, 160.0);
    assert_eq!(selected(page), 2, "a vertical drag selects nothing");
    swipe(page, 120.0, 0.0);
    assert_eq!(
        selected(page),
        1,
        "a swipe towards the end selects the previous tab"
    );
    swipe(page, 120.0, 0.0);
    assert_eq!(selected(page), 1, "there is no tab before the first");

    page.drag((200.0, 250.0), (60.0, 250.0), 4);
    settle(page, &runtime, 400);
    assert_eq!(selected(page), 1, "a mouse drag is not a swipe");
}

/// What `refresher.js` does in a web view: a pull from the top follows the
/// finger, a short one lets go, and one past the threshold refreshes and
/// stays `refreshing` until the app is done.
#[test]
fn refresher_refreshes_after_a_pull_past_the_threshold() {
    in_both_modes("refresher", |page, wait| {
        let root = ".g3-refresher";
        let content = page.layout_rect(".g3-refresher-content");
        let (x, y) = (content.x + 100.0, content.y + 60.0);
        let pull = |page: &mut Harness<DioxusDocument>, distance: f32| {
            page.touch_down(0, x, y);
            for step in 1..=5 {
                page.touch_move(0, x, y + distance * step as f32 / 5.0);
            }
        };

        // A short pull follows the finger and goes back.
        pull(page, 30.0);
        assert_eq!(attr(page, root, "data-state"), "pulling");
        let drawn_top = |page: &Harness<DioxusDocument>| {
            let node = page.node(".g3-refresher-content");
            page.base().get_client_bounding_rect(node).unwrap().y
        };
        assert!(
            (drawn_top(page) - f64::from(content.y) - 30.0).abs() < 0.5,
            "the content is not drawn 30px down: {} from {}",
            drawn_top(page),
            content.y
        );
        page.touch_up(0, x, y + 30.0);
        assert_eq!(attr(page, root, "data-state"), "idle");
        assert_eq!(attr(page, root, "data-refreshing"), "false");

        // A long one refreshes.
        pull(page, 140.0);
        assert_eq!(
            page.text_content(".g3-refresher-label"),
            "Release to refresh"
        );
        page.touch_up(0, x, y + 140.0);
        assert_eq!(attr(page, root, "data-state"), "refreshing");
        wait(page, 50);
        assert_eq!(
            attr(page, root, "data-refreshing"),
            "true",
            "the app was not asked to refresh"
        );
        assert!(
            page.text_content(".g3-item").contains("Pull down"),
            "the list is gone"
        );

        // The demo takes 1.2s; the indicator settles after it.
        wait(page, 1500);
        assert_eq!(attr(page, root, "data-refreshing"), "false");
        assert_eq!(attr(page, root, "data-state"), "idle");
        assert!(
            page.dom_string().contains("1 times"),
            "the refresh did not run once"
        );
    });
}

/// A short scroller of 40px rows that loads ten more at a time, up to 50.
#[allow(non_snake_case, reason = "A Dioxus component.")]
fn Feed() -> dioxus::prelude::Element {
    use dioxus::prelude::*;
    use g3_ui::prelude::*;

    let mut count = use_signal(|| 5_usize);
    let mut loading = use_signal(|| false);

    rsx! {
        div { id: "feed", style: "height: 400px; overflow-y: auto",
            for row in 0..count() {
                div { key: "{row}", class: "row", style: "height: 40px", "Row {row}" }
            }
            InfiniteScroll {
                loading: loading(),
                complete: count() >= 50,
                threshold: 100,
                on_load: move |_| {
                    loading.set(true);
                    spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                        count += 10;
                        loading.set(false);
                    });
                },
            }
        }
    }
}

/// What `infinite_scroll.js` does in a web view: pages are asked for while
/// the end of the list is within the threshold of the view, and not past it.
#[test]
fn infinite_scroll_loads_as_the_end_comes_near() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page = &mut g3_ui_native::mount(Feed, ComponentMode::Ios, g3_ui_native::Screen::default());
    let rows = |page: &Harness<DioxusDocument>| page.query_all(".row").len();

    // Five rows do not fill the scroller: pages arrive until the end is more
    // than the threshold below the view (400px of view, 100px of threshold).
    settle(page, &runtime, 3000);
    assert_eq!(rows(page), 15, "it did not stop once the view was filled");

    // Scrolling near the end asks for one more page each time.
    let mut seen = vec![rows(page)];
    for _ in 0..12 {
        page.wheel_at(100.0, 200.0, 0.0, -2000.0);
        settle(page, &runtime, 1500);
        if seen.last() != Some(&rows(page)) {
            seen.push(rows(page));
        }
    }
    assert_eq!(
        seen,
        [15, 25, 35, 45, 55],
        "pages did not arrive one scroll at a time"
    );
}

/// The gallery as a tablet shows it: the list page scrolls under a finger.
#[test]
fn gallery_list_scrolls_under_a_finger() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page = &mut g3_ui_native::mount_page(
        g3_ui_native::gallery::Gallery,
        g3_ui_native::Screen {
            width: 500,
            height: 800,
            scale: 2.4,
        },
    );
    settle(page, &runtime, 100);
    let top = |page: &Harness<DioxusDocument>| {
        let first = page.node(".g3-item");
        page.base().get_client_bounding_rect(first).unwrap().y
    };
    let before = top(page);
    page.touch_down(0, 340.0, 620.0);
    for step in 1..=10 {
        page.touch_move(0, 340.0, 620.0 - 30.0 * step as f32);
    }
    page.touch_up(0, 340.0, 320.0);
    settle(page, &runtime, 50);
    assert!(
        top(page) < before - 250.0,
        "the list did not follow the finger: its first row went from {before} to {}",
        top(page)
    );
}

#[test]
fn toggle_switches_on_a_tap() {
    in_both_modes("toggle", |page, _wait| {
        let toggle = "[role=switch]";
        assert_eq!(attr(page, toggle, "aria-checked"), "true");
        page.tap(toggle);
        assert_eq!(attr(page, toggle, "aria-checked"), "false");
    });
}

/// Going to another page and back rebuilds the toggle's elements in reused
/// node slots: a tap on the new switch must switch it and restyle it. On the
/// 32-bit tablet it did neither until Blitz's node identities kept the slot
/// version (this 64-bit harness cannot show that, but keeps the scenario).
#[test]
fn gallery_toggle_switches_after_a_round_trip_to_another_page() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page = &mut g3_ui_native::mount_page(
        g3_ui_native::gallery::Gallery,
        g3_ui_native::Screen {
            width: 800,
            height: 1280,
            scale: 1.5,
        },
    );
    settle(page, &runtime, 100);
    let switch = "[role=switch]";
    page.tap("[data-page=Toggle]");
    settle(page, &runtime, 50);
    let first = attr(page, switch, "aria-checked");
    page.tap(switch);
    settle(page, &runtime, 50);
    assert_ne!(attr(page, switch, "aria-checked"), first, "the first visit");
    // Its transitions finish before the page is left, as a person's would.
    settle(page, &runtime, 1000);

    page.tap("[data-page=Spinner]");
    settle(page, &runtime, 1000);
    page.tap("[data-page=Toggle]");
    settle(page, &runtime, 1000);
    let before = attr(page, switch, "aria-checked");
    let drawn = switch_background(page);
    page.tap(switch);
    settle(page, &runtime, 400);
    assert_ne!(
        attr(page, switch, "aria-checked"),
        before,
        "after coming back"
    );
    assert_ne!(
        switch_background(page),
        drawn,
        "after coming back, the switch did not restyle"
    );
}

/// The computed background of the first switch's track.
fn switch_background(page: &Harness<DioxusDocument>) -> String {
    let id = page.node(".g3-switch");
    let base = page.base();
    let node = base.get_node(id).unwrap();
    let styles = node.primary_styles().unwrap();
    format!("{:?}", styles.get_background().background_color)
}

/// A press inside a dialog stays inside it: pressing a number on the clock
/// dial picks it, and the dialog stays open.
#[test]
fn a_press_on_the_clock_dial_keeps_the_dialog_open() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let mut page = mount_demo("timepicker", ComponentMode::Md);
    page.click(".g3-picker-trigger");
    settle(&mut page, &runtime, 500);
    assert_eq!(attr(&page, ".g3-modal-overlay", "data-state"), "open");
    // Where the number is drawn: the dialog is centred by a transform.
    let mark = page.node(".g3-clock-marks button:nth-child(3)");
    let drawn = page
        .base()
        .get_client_bounding_rect(mark)
        .expect("a drawn mark");
    let (x, y) = (
        (drawn.x + drawn.width / 2.0) as f32,
        (drawn.y + drawn.height / 2.0) as f32,
    );
    page.tap_at(x, y);
    settle(&mut page, &runtime, 300);
    assert_eq!(
        attr(&page, ".g3-modal-overlay", "data-state"),
        "open",
        "a press on the dial closed the dialog"
    );
}

#[test]
fn a_press_on_a_dialog_button_keeps_the_dialog_open() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let mut page = mount_demo("timepicker", ComponentMode::Md);
    page.click(".g3-picker-trigger");
    settle(&mut page, &runtime, 500);
    let toggle = page.node(".g3-time-mode-toggle");
    let drawn = page
        .base()
        .get_client_bounding_rect(toggle)
        .expect("a drawn button");
    page.tap_at(
        (drawn.x + drawn.width / 2.0) as f32,
        (drawn.y + drawn.height / 2.0) as f32,
    );
    settle(&mut page, &runtime, 300);
    assert_eq!(
        attr(&page, ".g3-modal-overlay", "data-state"),
        "open",
        "a press on a button in the dialog closed it"
    );
}

static SCRIM_CLICKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[allow(non_snake_case, reason = "A Dioxus component.")]
fn Scrimmed() -> dioxus::prelude::Element {
    use dioxus::prelude::*;

    rsx! {
        div {
            id: "scrim",
            style: "position: fixed; inset: 0; background: gray;",
            onclick: move |_| {
                SCRIM_CLICKS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            },
            div {
                id: "panel",
                style: "position: fixed; left: 40px; top: 40px; width: 200px; height: 200px; background: white;",
                onclick: |event| event.stop_propagation(),
                button { id: "b", style: "margin: 20px; width: 80px; height: 40px;", "B" }
            }
        }
    }
}

/// A finger's tap on a button in a panel that stops clicks does not reach
/// the scrim behind it.
#[test]
fn a_tap_stopped_by_its_panel_does_not_reach_the_scrim() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let mut page = g3_ui_native::mount(Scrimmed, ComponentMode::Md, Default::default());
    settle(&mut page, &runtime, 50);
    let (x, y) = page.center_of("#b");
    page.click_at(x, y);
    settle(&mut page, &runtime, 50);
    assert_eq!(
        SCRIM_CLICKS.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "mouse click reached the scrim"
    );
    page.tap_at(x, y);
    settle(&mut page, &runtime, 50);
    assert_eq!(
        SCRIM_CLICKS.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "tap reached the scrim"
    );
}

#[test]
fn a_swipe_row_follows_every_move_of_the_finger() {
    in_both_modes("list", |page, wait| {
        let row = page.node(".g3-swipe-item");
        let bounds = page.base().get_client_bounding_rect(row).unwrap();
        let (x, y) = (
            bounds.x as f32 + 40.0,
            (bounds.y + bounds.height / 2.0) as f32,
        );
        let content = page.node(".g3-swipe-content");
        let left = |page: &Harness<DioxusDocument>| {
            page.base().get_client_bounding_rect(content).unwrap().x
        };
        let start = left(page);
        let offset = |page: &Harness<DioxusDocument>| (left(page) - start).round();
        page.touch_down(0, x, y);
        let mut seen = vec![];
        for step in 1..=4 {
            page.touch_move(0, x + 15.0 * step as f32, y);
            seen.push(offset(page));
        }
        page.touch_up(0, x + 60.0, y);
        wait(page, 600);
        assert_eq!(
            seen,
            vec![15.0, 30.0, 45.0, 60.0],
            "the offset after each move"
        );
    });
}

#[test]
fn a_reorder_row_is_dragged_into_a_new_place_by_its_handle() {
    in_both_modes("reorder", |page, wait| {
        let rows = |page: &Harness<DioxusDocument>| {
            page.query_all(".g3-reorder-item")
                .into_iter()
                // The name, without the position each row shows under it.
                .map(|row| {
                    let text = page.base().get_node(row).unwrap().text_content();
                    text.split("Position").next().unwrap().trim().to_string()
                })
                .collect::<Vec<_>>()
        };
        let before = rows(page);
        let handles = page.query_all(".g3-reorder-handle");
        let bounds = |node| page.base().get_client_bounding_rect(node).unwrap();
        let (handle, third) = (
            bounds(handles[0]),
            bounds(page.query_all(".g3-reorder-item")[2]),
        );
        let (x, y) = (
            (handle.x + handle.width / 2.0) as f32,
            (handle.y + handle.height / 2.0) as f32,
        );
        let below_third = (third.y + third.height * 0.75) as f32;
        page.touch_down(0, x, y);
        assert_eq!(attr(page, ".g3-reorder", "data-dragging"), "true");
        for step in 1..=6 {
            page.touch_move(0, x, y + (below_third - y) * step as f32 / 6.0);
        }
        page.touch_up(0, x, below_third);
        wait(page, 1000);
        let after = rows(page);
        let mut expected = before.clone();
        let first = expected.remove(0);
        expected.insert(2, first);
        assert_eq!(
            after, expected,
            "the first row should be third ({before:?})"
        );
        assert_eq!(attr(page, ".g3-reorder", "data-dragging"), "");
        assert_eq!(attr(page, ".g3-reorder-item", "style"), "");
    });
}

/// An animated navigation on Dioxus Native runs a View Transition in the
/// engine. Headless, nothing paints, so the old page is never captured: the
/// route still changes once the wait for it runs out, and the navigation
/// leaves nothing on the root element.
#[test]
fn an_animated_navigation_that_is_never_painted_still_navigates() {
    let runtime = runtime();
    let _entered = runtime.enter();
    let page = &mut g3_ui_native::mount_page(
        g3_ui_native::scenes::Transitions,
        g3_ui_native::Screen {
            width: 600,
            height: 800,
            scale: 1.0,
        },
    );
    settle(page, &runtime, 100);
    assert_eq!(page.text_content("h1"), "Home");
    page.click("button");
    settle(page, &runtime, 100);
    assert_eq!(attr(page, "html", "data-route-transition"), "forward");
    settle(page, &runtime, 1500);
    assert_eq!(page.text_content("h1"), "Details 1");
    assert_eq!(page.base().view_transition_phase(), None);
    assert_eq!(attr(page, "html", "data-route-transition"), "");
}
