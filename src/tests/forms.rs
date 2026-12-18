//! Markup contracts for form controls and actions.
use super::*;

#[test]
fn inputs_with_the_same_label_get_distinct_linked_ids() {
    fn app() -> Element {
        rsx! {
            Input { label: "Name" }
            Input { label: "Name", helper: "Shown to others", error: "Required", required: true }
        }
    }
    let html = render(app);
    let ids: Vec<_> = ids(&html)
        .into_iter()
        .filter(|id| !id.ends_with("-label") && !id.ends_with("-helper") && !id.ends_with("-error"))
        .collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    assert!(!ids[0].contains(' '));
    for id in &ids {
        assert!(html.contains(&format!("for=\"{id}\"")));
    }
    let second = element_with_id(&html, &ids[1]);
    assert!(second.contains(&format!(
        "aria-describedby=\"{0}-helper {0}-error\"",
        ids[1]
    )));
    assert!(second.contains("aria-invalid=\"true\""));
    assert!(html.contains("g3-field-required"));
}

#[test]
fn inputs_use_typed_kinds() {
    fn app() -> Element {
        rsx! {
            Input { aria_label: "When", input_type: InputType::Tel }
            TextArea { label: "Notes", rows: 4 }
        }
    }
    let html = render(app);
    assert!(html.contains("type=\"tel\""));
    assert!(html.contains("aria-label=\"When\""));
    assert!(html.contains("<textarea"));
}

#[test]
fn typing_limits_count_characters_and_ignore_minimums() {
    use crate::components::field_limits as within;
    assert!(within("é".repeat(3).as_str(), None, Some(3)));
    assert!(!within("é".repeat(4).as_str(), None, Some(3)));
    assert!(within("1", Some(10.0), None));
    assert!(!within("11", Some(10.0), None));
    assert!(within("-", Some(10.0), None));
}

#[test]
fn select_shows_the_chosen_label_not_the_value() {
    fn app() -> Element {
        let value = use_signal(|| "gb".to_string());
        rsx! {
            Select {
                label: "Country",
                value,
                options: vec![
                    SelectOption::new("us".to_string(), "United States"),
                    SelectOption::new("gb".to_string(), "United Kingdom").trigger_label("UK"),
                ],
            }
        }
    }
    let html = render(app);
    assert_eq!(text_of_class(&html, "g3-select-value"), "UK");
    let trigger = element_with_class(&html, "g3-select");
    assert!(trigger.contains("aria-haspopup=\"listbox\""));
    assert!(trigger.contains("aria-expanded=\"false\""));
}

#[test]
fn select_shows_a_placeholder_for_an_unknown_value() {
    fn app() -> Element {
        rsx! {
            Select::<u8> {
                aria_label: "Tee time",
                placeholder: "Choose",
                default_value: 0,
                options: vec![SelectOption::new(8, "8:00")],
            }
        }
    }
    let html = render(app);
    assert!(element_with_class(&html, "g3-select-placeholder").contains("g3-select-value"));
    assert!(html.contains(">Choose</span>"));
}

#[test]
fn a_filter_names_itself_until_it_narrows() {
    fn open() -> Element {
        let status = use_signal(|| 0_u8);
        rsx! {
            FilterSelect {
                label: "Status",
                value: status,
                options: vec![SelectOption::new(0, "All"), SelectOption::new(1, "Not cleared")],
            }
        }
    }
    let html = render(open);
    assert_eq!(text_of_class(&html, "g3-select-value"), "Status");
    assert!(!element_with_class(&html, "g3-filter").contains("data-active"));
    assert!(!html.contains("g3-filter-clear"));

    fn narrowed() -> Element {
        let status = use_signal(|| 1_u8);
        rsx! {
            FilterSelect {
                label: "Status",
                value: status,
                options: vec![SelectOption::new(0, "All"), SelectOption::new(1, "Not cleared")],
            }
        }
    }
    let html = render(narrowed);
    assert_eq!(
        text_of_class(&html, "g3-select-value"),
        "Status: Not cleared"
    );
    assert!(element_with_class(&html, "g3-filter").contains("data-active=\"true\""));
    assert!(element_with_class(&html, "g3-select").contains("aria-label=\"Status: Not cleared\""));
    assert!(element_with_class(&html, "g3-filter-clear").contains("aria-label=\"Clear Status\""));
}

#[test]
fn a_filter_passes_its_id_and_mode_to_the_select() {
    fn app() -> Element {
        let status = use_signal(|| 0_u8);
        rsx! {
            FilterSelect {
                label: "Status",
                value: status,
                id: "status-filter",
                mode: ComponentMode::Ios,
                options: vec![SelectOption::new(0, "All"), SelectOption::new(1, "Not cleared")],
            }
        }
    }
    let html = render(app);
    let select = element_with_class(&html, "g3-select");
    assert!(select.contains("g3-input-ios"), "{select}");
    assert!(html.contains("id=\"status-filter\""));
}

#[test]
fn a_checklist_filter_names_its_choices_in_list_order() {
    fn options() -> Vec<SelectOption<u8>> {
        vec![
            SelectOption::new(1, "Dining"),
            SelectOption::new(2, "Fuel").trigger_label("Gas"),
            SelectOption::new(3, "Groceries"),
        ]
    }
    fn open() -> Element {
        let chosen = use_signal(Vec::<u8>::new);
        rsx! { FilterChecklist { label: "Category", value: chosen, options: options() } }
    }
    let html = render(open);
    assert_eq!(text_of_class(&html, "g3-select-value"), "Category");
    assert!(!element_with_class(&html, "g3-filter").contains("data-active"));
    assert!(!html.contains("g3-filter-clear"));
    assert!(element_with_class(&html, "g3-select").contains("aria-haspopup=\"listbox\""));

    fn one() -> Element {
        let chosen = use_signal(|| vec![2_u8]);
        rsx! { FilterChecklist { label: "Category", value: chosen, options: options() } }
    }
    let html = render(one);
    assert_eq!(text_of_class(&html, "g3-select-value"), "Category: Gas");
    assert!(element_with_class(&html, "g3-filter").contains("data-active=\"true\""));

    // Picked Groceries before Dining; the pill still names Dining first.
    fn several() -> Element {
        let chosen = use_signal(|| vec![3_u8, 1, 2]);
        rsx! { FilterChecklist { label: "Category", value: chosen, options: options() } }
    }
    let html = render(several);
    assert_eq!(
        text_of_class(&html, "g3-select-value"),
        "Category: Dining +2"
    );
    assert!(element_with_class(&html, "g3-select").contains("aria-label=\"Category: Dining +2\""));
    assert!(element_with_class(&html, "g3-filter-clear").contains("aria-label=\"Clear Category\""));
}

#[test]
fn checkbox_reports_mixed_and_bare_states() {
    fn app() -> Element {
        rsx! {
            Checkbox { label: "All", indeterminate: true }
            Checkbox { aria_label: "Row" }
        }
    }
    let html = render(app);
    assert!(html.contains("role=\"checkbox\""));
    assert!(html.contains("aria-checked=\"mixed\""));
    assert!(html.contains("g3-control-bare"));
    assert!(html.contains("aria-label=\"Row\""));
}

#[test]
fn checkbox_draws_ionics_mark_for_each_mode() {
    fn app() -> Element {
        rsx! {
            Checkbox { aria_label: "Md", mode: ComponentMode::Md }
            Checkbox { aria_label: "Md mixed", mode: ComponentMode::Md, indeterminate: true }
            Checkbox { aria_label: "Ios", mode: ComponentMode::Ios }
            Checkbox { aria_label: "Ios mixed", mode: ComponentMode::Ios, indeterminate: true }
        }
    }
    let html = render(app);
    // The md tick spans the box; a fixed-size CSS shape read as a smudge.
    assert!(html.contains("viewBox=\"0 0 24 24\""));
    assert!(html.contains("d=\"M1.73,12.91 8.1,19.28 22.79,4.59\""));
    assert!(html.contains("d=\"M2 12H22\""));
    assert!(html.contains("d=\"M5.9,12.5l3.8,3.8l8.8-8.8\""));
    assert!(html.contains("d=\"M6 12L18 12\""));
    assert!(element_with_class(&html, "g3-checkbox-check").starts_with("<svg"));
}

#[test]
fn toggle_is_a_labelled_switch() {
    fn app() -> Element {
        let on = use_signal(|| true);
        rsx! {
            Toggle { checked: on, label: "Alerts", disabled: true }
        }
    }
    let html = render(app);
    let toggle = element_with_class(&html, "g3-toggle");
    assert!(toggle.contains("role=\"switch\""));
    assert!(toggle.contains("aria-checked=\"true\""));
    assert!(toggle.contains("disabled"));
    assert!(html.contains(">Alerts</span>"));
}

#[test]
fn radios_share_a_name_and_mark_the_selection() {
    fn app() -> Element {
        let value = use_signal(|| Some(2));
        rsx! {
            RadioGroup { value, label: "Holes",
                Radio { value: 1, label: "Nine" }
                Radio { value: 2, label: "Eighteen" }
            }
        }
    }
    let html = render(app);
    let group = element_with_class(&html, "g3-radio-group");
    assert!(group.contains("role=\"radiogroup\""));
    assert!(group.contains("aria-labelledby="));
    let names: Vec<_> = html
        .split("name=\"")
        .skip(1)
        .map(|chunk| chunk.split('"').next().unwrap())
        .collect();
    assert_eq!(names.len(), 2);
    assert_eq!(names[0], names[1]);
    assert_eq!(html.matches(" checked").count(), 1);
    assert!(!html.contains("role=\"radio\""));
}

#[test]
fn stepper_and_range_expose_their_values() {
    fn app() -> Element {
        let count = use_signal(|| 8_i64);
        rsx! {
            Stepper { label: "Players", value: count, min: 1, max: 8 }
            Range { aria_label: "Volume", show_value: true }
        }
    }
    let html = render(app);
    let stepper = element_with_class(&html, "g3-stepper");
    assert!(stepper.contains("role=\"spinbutton\""));
    assert!(stepper.contains("aria-valuenow=\"8\""));
    assert!(stepper.contains("aria-valuemax=\"8\""));
    assert!(html.contains("type=\"range\""));
}

#[test]
fn searchbar_is_a_search_landmark() {
    fn app() -> Element {
        rsx! {
            Searchbar { end: rsx! { button { "Filter" } } }
        }
    }
    let html = render(app);
    assert!(element_with_class(&html, "g3-searchbar").contains("role=\"search\""));
    assert!(html.contains("type=\"search\""));
    assert!(html.contains("aria-label=\"Search\""));
    assert!(!html.contains(">Cancel</button>"));
    assert!(html.contains("g3-searchbar-end"));
    assert!(html.contains(">Filter</button>"));
    assert!(
        html.find("g3-field-control") < html.find("g3-searchbar-end"),
        "the end action is composed inside the input shell"
    );
}

#[test]
fn input_keeps_a_custom_end_control_beside_its_clear_button() {
    fn app() -> Element {
        let value = use_signal(|| "query".to_string());
        rsx! {
            Input {
                value,
                clearable: true,
                end: rsx! { button { "Filter" } },
            }
        }
    }
    let html = render(app);
    assert!(html.contains("g3-field-clear"));
    assert!(html.contains("g3-input-end-slot"));
    assert!(html.contains(">Filter</button>"));
}

#[test]
fn buttons_choose_their_element_and_type() {
    fn app() -> Element {
        rsx! {
            Button { button_type: ButtonType::Submit, "Save" }
            Button { href: "/help", fill: ButtonFill::Clear, color: Color::Danger, "Help" }
            Button { loading: true, aria_label: "Saving", "Save" }
            Button { disabled: true, href: "/x", "Gone" }
        }
    }
    let html = render(app);
    assert!(html.contains("type=\"submit\""));
    let link = element_with_class(&html, "g3-btn-danger");
    assert!(link.starts_with("<a"));
    assert!(link.contains("href=\"/help\""));
    assert!(link.contains("g3-btn-clear"));
    let loading = element_with_class(&html, "g3-btn-loading");
    assert!(loading.contains("aria-busy=\"true\""));
    assert!(loading.contains("disabled"));
    assert!(loading.contains("aria-label=\"Saving\""));
    assert!(html.contains("aria-disabled=\"true\""));
    assert!(!html.contains("href=\"/x\""));
}

#[test]
fn fab_menu_toggles_its_list() {
    fn app() -> Element {
        rsx! {
            FabMenu { aria_label: "Create", icon: rsx! { "+" },
                FabButton { aria_label: "Round", "R" }
            }
        }
    }
    let html = render(app);
    let main = element_with_class(&html, "g3-fab");
    assert!(main.contains("aria-expanded=\"false\""));
    assert!(main.contains("aria-label=\"Create\""));
    let list = element_with_class(&html, "g3-fab-list");
    assert!(list.contains("aria-hidden=\"true\""));
    assert!(list.contains("inert"));
    assert!(element_with_class(&html, "g3-fab-container").contains("g3-fab-vertical-bottom"));
}

#[test]
fn a_calendar_is_a_grid_of_days() {
    fn app() -> Element {
        let day = use_signal(|| CalendarDate::new(2026, 9, 19));
        rsx! {
            Calendar { value: day, min: CalendarDate::new(2026, 9, 10).unwrap() }
        }
    }
    let html = render(app);
    assert!(element_with_class(&html, "g3-calendar-grid").contains("role=\"grid\""));
    assert!(html.contains("September 2026"));
    // Every day of the month, and the leading blanks to its first weekday.
    assert_eq!(html.matches("g3-calendar-day").count(), 30);
    assert!(html.contains("aria-label=\"Saturday, September 19, 2026\""));
    let selected = html
        .split("aria-selected=\"true\"")
        .nth(1)
        .expect("a selected day");
    assert!(selected.contains("tabindex=\"0\""));
    // Days before the minimum cannot be picked.
    assert!(html.contains("aria-label=\"Tuesday, September 1, 2026\" aria-disabled=\"true\""));
}

#[test]
fn pickers_are_fields_that_open_a_dialog() {
    fn app() -> Element {
        let day = use_signal(|| CalendarDate::new(2026, 9, 19));
        let time = use_signal(|| TimeOfDay::new(14, 5));
        rsx! {
            DatePicker { label: "Tee day", value: day }
            TimePicker { label: "Tee time", value: time }
            TimePicker { aria_label: "Round start", hour_cycle: HourCycle::H24 }
        }
    }
    let html = render(app);
    let triggers = html.matches("aria-haspopup=\"dialog\"").count();
    assert_eq!(triggers, 3);
    assert!(html.contains(">Sep 19, 2026</span>"));
    assert!(html.contains(">2:05 PM</span>"));
    // An empty picker shows its placeholder, not a made-up time.
    assert_eq!(text_of_class(&html, "g3-select-placeholder"), "Select time");
    assert!(html.contains("aria-label=\"Round start\""));
}

#[test]
fn a_rating_is_a_slider_and_a_display_is_an_image() {
    fn input() -> Element {
        let stars = use_signal(|| 3.5);
        rsx! { Rating { label: "Your rating", value: stars, half: true } }
    }
    let html = render(input);
    assert!(html.contains(r#"role="slider""#));
    assert!(html.contains(r#"aria-valuemin="0""#));
    assert!(html.contains(r#"aria-valuemax="5""#));
    assert!(html.contains(r#"aria-valuenow="3.5""#));
    assert!(html.contains(r#"aria-valuetext="3.5 of 5 stars""#));
    assert!(html.contains(r#"tabindex="0""#));
    assert!(html.contains("-label\""), "named by its visible label");
    assert_eq!(html.matches("g3-rating-star").count(), 5);

    fn display() -> Element {
        rsx! { Rating { aria_label: "Average", value: use_signal(|| 3.7), readonly: true } }
    }
    let html = render(display);
    assert!(
        html.contains(r#"role="img""#),
        "a display is a picture of a number"
    );
    assert!(!html.contains("role=\"slider\""));
    assert!(!html.contains("tabindex"), "nothing to focus in a display");
    // A display keeps the fraction rather than snapping it to a step.
    assert!(html.contains(r#"aria-label="Average: 3.7 of 5 stars""#));
}

#[test]
fn a_labelled_rating_display_still_says_its_value() {
    // aria-labelledby would replace aria-label, dropping the number, so a
    // display with a visible label folds that label into its own name.
    fn app() -> Element {
        rsx! { Rating { label: "Average of 214 ratings", value: use_signal(|| 3.7), readonly: true } }
    }
    let html = render(app);
    assert!(html.contains(r#"aria-label="Average of 214 ratings: 3.7 of 5 stars""#));
    assert!(!html.contains("aria-labelledby"));
}

#[test]
fn a_labelled_segment_group_is_named_by_its_visible_label() {
    fn labelled() -> Element {
        let theme = use_signal(|| 0_u8);
        rsx! {
            SegmentGroup { value: theme, label: "Theme",
                SegmentButton { value: 0_u8, "Light" }
                SegmentButton { value: 1_u8, "Dark" }
            }
        }
    }
    let html = render(labelled);
    assert!(
        html.contains("g3-field-label"),
        "the label shows like other form labels"
    );
    assert!(html.contains("aria-labelledby="), "and names the group");
    assert!(!html.contains("<label"), "a radio group is not labelable");

    fn toolbar() -> Element {
        let tab = use_signal(|| 0_u8);
        rsx! {
            SegmentGroup { value: tab, aria_label: "Round",
                SegmentButton { value: 0_u8, "Card" }
            }
        }
    }
    let html = render(toolbar);
    assert!(html.contains(r#"aria-label="Round""#));
    assert!(!html.contains("g3-field"), "no wrapper without a label");
}

#[test]
fn toolbar_segments_keep_one_keyboard_stop_per_group_in_both_modes() {
    fn app() -> Element {
        let selected = use_signal(|| 1_u8);
        rsx! {
            for mode in [ComponentMode::Ios, ComponentMode::Md] {
                Header { mode, title: "Preview", toolbar: rsx! {
                    SegmentGroup { mode, value: selected, aria_label: "Platform",
                        SegmentButton { value: 0_u8, "First" }
                        SegmentButton { value: 1_u8, "Second" }
                    }
                } }
            }
        }
    }
    let html = render(app);
    assert_eq!(html.matches(r#"role="radiogroup""#).count(), 2);
    assert_eq!(html.matches(r#"role="radio""#).count(), 4);
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 2);
    assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2);
    assert_eq!(html.matches(r#"aria-checked="true""#).count(), 2);
    assert!(html.contains("g3-segment-ios") && html.contains("g3-segment-md"));
}

/// A group handed a different `value` signal follows it. RadioGroup used to
/// provide its context once, so after the switch its radios went on showing,
/// and writing to, the first signal: in greenside-partee, picking the second
/// game's type changed the first game's.
#[test]
fn a_radio_group_follows_a_new_value_signal() {
    static SECOND: GlobalSignal<bool> = Signal::global(|| false);

    fn app() -> Element {
        let first = use_signal(|| Some(1));
        let second = use_signal(|| Some(2));
        rsx! {
            RadioGroup { value: if SECOND() { second } else { first }, aria_label: "Pick",
                Radio { value: 1, label: "One" }
                Radio { value: 2, label: "Two" }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let checked = |dom: &VirtualDom| {
        let html = dioxus_ssr::render(dom);
        let one = html.find(">One<").expect("one");
        let two = html.find(">Two<").expect("two");
        let at = html.find("checked").expect("a checked radio");
        if at < one {
            1
        } else if at < two {
            2
        } else {
            0
        }
    };
    assert_eq!(checked(&dom), 1);
    dom.in_runtime(|| *SECOND.write() = true);
    // The group re-renders first and updates its context, which marks the
    // radios dirty for the pass after.
    for _ in 0..2 {
        dom.process_events();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
    assert_eq!(checked(&dom), 2);
}

#[test]
fn a_required_select_is_a_combobox_that_says_so() {
    fn app() -> Element {
        rsx! {
            Select::<u8> {
                label: "Tee time",
                required: true,
                default_value: 8,
                options: vec![SelectOption::new(8, "8:00")],
            }
        }
    }
    let html = render(app);
    let trigger = element_with_class(&html, "g3-select");
    assert!(trigger.contains("role=\"combobox\""));
    assert!(trigger.contains("aria-required=\"true\""));
}

#[test]
fn aria_references_name_elements_in_the_markup() {
    fn app() -> Element {
        let tab = use_signal(|| 1_u8);
        let open = use_signal(|| false);
        rsx! {
            Select::<u8> {
                label: "Tee time",
                helper: "Local time",
                default_value: 8,
                options: vec![SelectOption::new(8, "8:00")],
            }
            Tabs { value: tab,
                TabList { aria_label: "Round",
                    Tab { value: 1_u8, "Scores" }
                    Tab { value: 2_u8, "Notes" }
                }
                TabPanel { value: 1_u8, "Score panel" }
                TabPanel { value: 2_u8, "Note panel" }
            }
            Calendar { reference_date: CalendarDate::new(2026, 10, 16).unwrap() }
            AccordionGroup::<u8> {
                AccordionItem { value: 1_u8, label: "Rules", "Play it as it lies." }
            }
            FabMenu { aria_label: "Create", icon: rsx! { "+" }, open,
                FabButton { aria_label: "Round", "R" }
            }
        }
    }
    let html = render(app);
    let present = ids(&html);
    for attribute in ["aria-controls", "aria-labelledby", "aria-describedby"] {
        let needle = format!(" {attribute}=\"");
        for chunk in html.split(&needle).skip(1) {
            let value = chunk.split('"').next().unwrap_or_default();
            for id in value.split_whitespace() {
                assert!(
                    present.iter().any(|present| present == id),
                    "{attribute} names missing element {id}"
                );
            }
        }
    }
}

#[test]
fn form_controls_report_errors_and_requirements() {
    fn app() -> Element {
        let on = use_signal(|| true);
        rsx! {
            Toggle { label: "Alerts", checked: on, error: "Pick one", required: true, name: "alerts" }
            Checkbox { label: "Terms", checked: on, required: true, name: "terms" }
            Checkbox { label: "Off", name: "off" }
            RadioGroup::<u8> { id: "tee", label: "Tee", error: "Choose a tee", required: true,
                Radio { value: 1_u8, label: "Blue" }
            }
            Range { label: "Volume", error: "Too loud" }
            Stepper { label: "Players", error: "At most four" }
            Rating { label: "Course", error: "Rate it" }
        }
    }
    let html = render(app);
    let toggle = element_with_class(&html, "g3-toggle");
    assert!(toggle.contains("aria-invalid=\"true\""));
    assert!(toggle.contains("aria-required=\"true\""));
    assert!(html.contains(">Pick one</span>"));
    // Checked controls submit their name; an unchecked one submits nothing.
    for name in ["alerts", "terms"] {
        let input = element_with_attribute(&html, &format!("name=\"{name}\""));
        assert!(input.contains("type=\"hidden\""), "{input}");
        assert!(input.contains("value=\"on\""), "{input}");
    }
    assert!(!html.contains("name=\"off\""));
    let group = element_with_id(&html, "tee");
    assert!(group.contains("aria-describedby=\"tee-error\""));
    assert!(group.contains("aria-required=\"true\""));
    for text in ["Choose a tee", "Too loud", "At most four", "Rate it"] {
        assert!(html.contains(&format!(">{text}</p>")), "{text} is shown");
    }
    assert_eq!(html.matches("aria-invalid=\"true\"").count(), 5);
}

#[test]
fn icon_only_controls_can_be_named_and_links_can_open_new_tabs() {
    fn app() -> Element {
        let tab = use_signal(|| 1_u8);
        rsx! {
            Tabs { value: tab,
                TabList { aria_label: "Views",
                    Tab { value: 1_u8, aria_label: "Grid view", "▦" }
                }
                TabPanel { value: 1_u8, "Grid" }
            }
            Chip { aria_label: "Remove filter", onclick: |_| {}, "×" }
            Searchbar { id: "course-search" }
            Card { title: "Rules", href: "https://www.usga.org", new_tab: true }
            NavItem { label: "Docs", href: "https://docs.rs", new_tab: true }
            FabButton { aria_label: "Help", href: "https://example.com", new_tab: true, "?" }
        }
    }
    let html = render(app);
    assert!(html.contains("aria-label=\"Grid view\""));
    assert!(html.contains("aria-label=\"Remove filter\""));
    assert!(html.contains("id=\"course-search\""));
    assert_eq!(html.matches("target=\"_blank\"").count(), 3);
}

#[test]
fn an_inline_picker_is_a_group_of_spin_buttons() {
    fn app() -> Element {
        let strokes = use_signal(|| 4_u8);
        rsx! {
            Picker { aria_label: "Score",
                PickerColumn {
                    value: strokes,
                    aria_label: "Strokes",
                    options: (1..=6_u8)
                        .map(|n| {
                            let option = SelectOption::new(n, format!("{n} strokes"));
                            if n == 1 { option.disabled() } else { option }
                        })
                        .collect::<Vec<_>>(),
                }
            }
        }
    }
    let html = render(app);
    assert!(html.contains(r#"role="group""#));
    assert!(html.contains(r#"aria-label="Score""#));
    assert!(html.contains(r#"role="spinbutton""#));
    assert!(html.contains(r#"aria-label="Strokes""#));
    // The chosen value is the fourth option.
    assert!(html.contains(r#"aria-valuenow="3""#));
    assert!(html.contains(r#"aria-valuetext="4 strokes""#));
    assert_eq!(html.matches("g3-wheel-item").count(), 6);
    assert_eq!(html.matches(r#"data-disabled="true""#).count(), 1);
}

#[test]
fn a_select_search_matches_every_word_anywhere_in_an_option() {
    let electric = SelectOption::new(1, "Electric")
        .description("Utilities")
        .keywords("Utilities:Electric 6110")
        .indent(1);
    assert!(electric.matches("elec"));
    assert!(electric.matches("UTIL elec"));
    assert!(electric.matches("6110"));
    assert!(electric.matches("  "));
    assert!(!electric.matches("util gas"));
    assert_eq!(electric.indent, 1);
    assert!(!SelectOption::new(2, "Rent").matches("electric"));
}

#[test]
fn a_select_search_has_translatable_text() {
    let strings = Strings::from_lookup(|id| match id {
        "no_matches" => Some("Sin resultados".into()),
        "use_typed" => Some("Usar «{text}»".into()),
        _ => None,
    });
    assert_eq!(strings.no_matches, "Sin resultados");
    assert_eq!(strings.use_typed.replace("{text}", "Acme"), "Usar «Acme»");
    assert_eq!(
        Strings::default().use_typed.replace("{text}", "Acme"),
        "Use \u{201c}Acme\u{201d}"
    );
}

#[test]
fn field_like_controls_carry_their_size() {
    fn app() -> Element {
        let text = use_signal(String::new);
        let pick = use_signal(|| 0_u8);
        let filter = use_signal(|| 0_u8);
        rsx! {
            Input { id: "small", value: text, size: ControlSize::Sm }
            Input { id: "standard", value: text }
            Select { id: "large", value: pick, size: ControlSize::Lg,
                options: vec![SelectOption::new(0, "Zero")],
            }
            FilterSelect { label: "Status", value: filter, id: "filter",
                options: vec![SelectOption::new(0, "All")],
            }
        }
    }
    let html = render(app);
    assert!(element_with_id(&html, "small").contains("data-size=\"sm\""));
    assert!(!element_with_id(&html, "standard").contains("data-size"));
    assert!(element_with_id(&html, "large").contains("data-size=\"lg\""));
    // A filter pill is chip height unless asked otherwise.
    assert!(element_with_id(&html, "filter").contains("data-size=\"sm\""));
}
