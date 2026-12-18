//! Stylesheet contracts.
use super::STYLESHEET;
use crate::theme::LOOK_PROPERTIES;
use crate::{Look, Theme};

/// The body of the first rule whose selector is exactly `selector`.
fn rule_body(selector: &str) -> &'static str {
    let needle = format!("\n{selector} {{");
    let start = STYLESHEET
        .find(&needle)
        .unwrap_or_else(|| panic!("no `{selector}` rule"))
        + needle.len();
    let end = start + STYLESHEET[start..].find("\n}").expect("rule end");
    &STYLESHEET[start..end]
}

#[test]
fn top_layer_pointer_input_is_limited_to_open_surfaces() {
    let selector = ".g3-overlay-layer > :is(.g3-popover, .g3-popover-backdrop, .g3-sheet, .g3-sheet-backdrop, .g3-modal-overlay)";
    assert!(!STYLESHEET.contains(&format!("{selector} {{")));
    assert!(
        rule_body(&format!("{selector}:not([data-state=\"closed\"])"))
            .contains("pointer-events: auto;")
    );
    for selector in [
        ".g3-sheet-backdrop[data-state=\"closed\"]",
        ".g3-modal-overlay[data-state=\"closed\"]",
        ".g3-popover-backdrop[data-state=\"closed\"]",
    ] {
        assert!(rule_body(selector).contains("pointer-events: none;"));
    }
}

/// The stylesheet without comments.
fn code() -> String {
    STYLESHEET
        .split("/*")
        .map(|chunk| chunk.split_once("*/").map_or(chunk, |(_, rest)| rest))
        .collect()
}

#[test]
fn root_tokens_match_the_default_light_theme() {
    let root = rule_body(":root");
    for (name, value) in Theme::default_light().tokens() {
        let declaration = format!("{name}: {value};");
        assert!(
            root.contains(&declaration),
            "`:root` should declare `{declaration}`"
        );
    }
}

#[test]
fn theme_style_attr_declares_every_token() {
    let style = Theme::default_dark().to_style_attr();
    for (name, value) in Theme::default_dark().tokens() {
        assert!(style.contains(&format!("{name}: {value};")));
    }
    assert!(style.ends_with("color-scheme: dark;"));
}

#[test]
fn adaptive_themes_use_light_dark_only_where_presets_differ() {
    let theme = Theme::system();
    assert_eq!(theme.warning, "light-dark(#f5b400, #ffd60a)");
    assert_eq!(theme.on_warning, "#1f1a00");
    assert_eq!(theme.accent, "light-dark(#0066d6, #4ea3ff)");
}

#[test]
fn an_unset_look_writes_nothing_and_a_set_one_writes_its_tokens() {
    assert!(Theme::default_light().look.tokens().is_empty());
    assert!(!Theme::default_light().to_style_attr().contains("--g3-card"));

    let theme = Theme {
        look: Look {
            background: Some("linear-gradient(red, blue)".into()),
            card_radius: Some("18px".into()),
            ..Look::default()
        },
        ..Theme::default_light()
    };
    let style = theme.to_style_attr();
    // The page color closes the background, so the gradient is not see-through.
    assert!(
        style.contains("--g3-page-background: linear-gradient(red, blue), var(--g3-color-bg);")
    );
    assert!(style.contains("--g3-card-radius: 18px;"));
    assert!(theme.look_css("x").is_none());
}

#[test]
fn adaptive_themes_keep_both_looks_in_a_scheme_rule_not_inline() {
    let with = |radius: &str, base: Theme| Theme {
        look: Look {
            card_radius: Some(radius.into()),
            ..Look::default()
        },
        ..base
    };
    let theme = Theme::adaptive(
        with("4px", Theme::default_light()),
        with("20px", Theme::default_dark()),
    );
    // Inline declarations would beat the media rule, so none are written.
    assert!(!theme.to_style_attr().contains("--g3-card-radius"));
    let css = theme.look_css("shell").expect("a scheme rule");
    assert!(css.contains("#shell { --g3-card-radius: 4px; }"));
    assert!(css.contains("prefers-color-scheme: dark"));
    assert!(css.contains("--g3-card-radius: 20px;"));

    let same = Theme::adaptive(
        with("4px", Theme::default_light()),
        with("4px", Theme::default_dark()),
    );
    assert!(same.look_dark.is_none());
    assert!(same.to_style_attr().contains("--g3-card-radius: 4px;"));
}

/// dx minifies the stylesheet with lightningcss, which merges a prefixed and
/// an unprefixed `backdrop-filter` into whichever comes last. With the
/// `-webkit-` one last, Chromium (and so Android web views) got no blur.
#[test]
fn every_blur_ends_on_the_unprefixed_backdrop_filter() {
    let css = code();
    let lines: Vec<&str> = css.lines().map(str::trim).collect();
    for pair in lines.windows(2) {
        assert!(
            !(pair[0].starts_with("backdrop-filter:")
                && pair[1].starts_with("-webkit-backdrop-filter:")),
            "put `{}` before `{}`",
            pair[1],
            pair[0],
        );
    }
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("-webkit-backdrop-filter:") {
            assert!(
                lines
                    .get(i + 1)
                    .is_some_and(|next| next.starts_with("backdrop-filter:")),
                "`{line}` needs an unprefixed `backdrop-filter` right after it",
            );
        }
    }
}

#[test]
fn cards_and_page_layers_read_the_look_tokens() {
    let css = code();
    for token in [
        "--g3-page-background",
        "--g3-card-radius",
        "--g3-card-border",
        "--g3-card-shadow",
        "--g3-card-sheen",
        "--g3-card-backdrop-filter",
        "--g3-accent-fill",
    ] {
        assert!(css.contains(&format!("var({token}")), "{token} is unused");
    }
    // The route-transition layers paint `--route-transition-bg`.
    assert!(css.contains("--route-transition-bg: var(--g3-page-background"));
}

#[test]
fn a_nested_theme_clears_the_look_it_does_not_set() {
    let theme = Theme {
        look: Look {
            card_radius: Some("18px".into()),
            ..Look::default()
        },
        ..Theme::default_light()
    };
    let nested = theme.shell_style_attr();
    assert!(nested.contains("--g3-card-radius: 18px;"));
    // `initial` is the guaranteed-invalid value, so `var(--x, fallback)` falls back.
    assert!(nested.contains("--g3-page-background: initial;"));
    assert!(nested.contains("--g3-accent-fill: initial;"));
    assert!(!nested.contains("--g3-card-radius: initial;"));
    assert!(!theme.to_style_attr().contains("initial"));
}

/// A `style` string's declarations, as `(property, value)` pairs.
fn declarations(style: &str) -> Vec<(String, String)> {
    style
        .split(';')
        .filter_map(|declaration| declaration.split_once(':'))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect()
}

/// The inline style Dioxus leaves after `next` replaces `previous`: its
/// interpreter puts back every old property the new string does not name.
fn dioxus_style_update(previous: &str, next: &str) -> Vec<(String, String)> {
    let mut merged = declarations(next);
    for (name, value) in declarations(previous) {
        if !merged.iter().any(|(merged_name, _)| *merged_name == name) {
            merged.push((name, value));
        }
    }
    merged
}

fn full_look() -> Look {
    Look {
        background: Some("linear-gradient(red, blue)".into()),
        card_radius: Some("18px".into()),
        accent_fill: Some("linear-gradient(green, teal)".into()),
        card_border: Some("1px solid red".into()),
        card_shadow: Some("0 1px 2px rgba(0,0,0,0.2)".into()),
        card_sheen: Some("linear-gradient(white, transparent)".into()),
        card_backdrop_filter: Some("blur(20px)".into()),
    }
}

#[test]
fn a_full_look_sets_every_look_property() {
    let names: Vec<_> = full_look()
        .tokens()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names.len(), LOOK_PROPERTIES.len());
    for name in LOOK_PROPERTIES {
        assert!(names.contains(&name), "{name} has no Look field");
    }
}

#[test]
fn the_shell_style_names_every_look_property_for_any_theme() {
    let full = Theme {
        look: full_look(),
        ..Theme::default_dark()
    };
    let adaptive = Theme::adaptive(
        Theme {
            look: full_look(),
            ..Theme::default_light()
        },
        Theme::default_dark(),
    );
    assert!(adaptive.look_dark.is_some());
    for theme in [Theme::default_light(), Theme::system(), full, adaptive] {
        let style = declarations(&theme.shell_style_attr());
        for name in LOOK_PROPERTIES {
            assert!(
                style.iter().any(|(declared, _)| declared == name),
                "{name} is missing from {style:?}"
            );
        }
    }
}

#[test]
fn switching_to_an_empty_look_clears_the_previous_one() {
    let full = Theme {
        look: full_look(),
        ..Theme::default_dark()
    };
    let empty = Theme::default_dark();
    let after = dioxus_style_update(&full.shell_style_attr(), &empty.shell_style_attr());
    assert_eq!(after, declarations(&empty.shell_style_attr()));
    for name in LOOK_PROPERTIES {
        assert!(
            after.contains(&(name.to_owned(), "initial".to_owned())),
            "{name} kept a value after the switch: {after:?}"
        );
    }

    // And back: the full look's values replace every `initial`.
    let back = dioxus_style_update(&empty.shell_style_attr(), &full.shell_style_attr());
    assert!(!back.iter().any(|(_, value)| value == "initial"));
}

#[test]
fn switching_to_an_adaptive_theme_leaves_no_inline_look_behind() {
    let full = Theme {
        look: full_look(),
        ..Theme::default_light()
    };
    let adaptive = Theme::adaptive(
        Theme {
            look: Look {
                card_radius: Some("4px".into()),
                ..Look::default()
            },
            ..Theme::default_light()
        },
        Theme::default_dark(),
    );
    let after = dioxus_style_update(&full.shell_style_attr(), &adaptive.shell_style_attr());
    // Inline values would beat the scheme rule, so each look property only
    // points at its scheme name.
    for name in LOOK_PROPERTIES {
        let scheme = format!("--g3-scheme-{}", name.trim_start_matches("--g3-"));
        assert!(after.contains(&(name.to_owned(), format!("var({scheme})"))));
    }
    let css = adaptive.shell_look_css("shell").expect("a scheme rule");
    assert!(css.starts_with("#shell { --g3-scheme-page-background: initial;"));
    assert!(css.contains("--g3-scheme-card-radius: 4px;"));
    // Both schemes name every property, so an outer adaptive shell's scheme
    // values never reach a nested one.
    for name in LOOK_PROPERTIES {
        let scheme = format!("--g3-scheme-{}", name.trim_start_matches("--g3-"));
        assert_eq!(css.matches(&format!("{scheme}:")).count(), 2, "{scheme}");
    }
    // The public pair keeps writing the look under its own names.
    assert!(!adaptive.to_style_attr().contains("--g3-card-radius"));
    assert!(
        adaptive
            .look_css("shell")
            .expect("a scheme rule")
            .contains("#shell { --g3-card-radius: 4px; }")
    );
}

#[test]
fn every_look_property_read_has_a_fallback() {
    // A shell clears an unset look property to `initial`, which only shows
    // the stylesheet's default where the read names one.
    for name in LOOK_PROPERTIES {
        let bare = format!("var({name})");
        assert!(!STYLESHEET.contains(&bare), "{bare} has no fallback");
        assert!(
            STYLESHEET.contains(&format!("var({name},")),
            "{name} is unused"
        );
    }
}

#[test]
fn a_plain_list_in_a_card_paints_no_row_fill_of_its_own() {
    let css = code();
    assert!(css.contains("background: var(--g3-list-row-surface, var(--g3-list-surface));"));
    assert!(
        rule_body(".g3-card .g3-list:not(.g3-list-grouped)")
            .contains("--g3-list-row-surface: transparent;")
    );
    // A swipe row slides over its actions, so it keeps an opaque fill.
    assert!(css.contains("background: var(--g3-list-surface, var(--g3-color-card));"));
}

#[test]
fn the_accent_fill_reaches_only_the_accent_button() {
    let css = code();
    assert!(css.contains("--g3-btn-fill: var(--g3-accent-fill, var(--g3-btn-color));"));
    for color in ["neutral", "success", "warning", "danger"] {
        let body = rule_body(&format!(".g3-btn-{color}"));
        assert!(
            body.contains("--g3-btn-fill: var(--g3-btn-color);"),
            ".g3-btn-{color} keeps its own fill"
        );
    }
    assert!(rule_body(".g3-btn-solid").contains("background: var(--g3-btn-fill);"));
}

#[test]
fn the_second_accent_follows_the_accent_until_set() {
    let theme = Theme::default_light().with_accent("#1f7a4d");
    assert_eq!(theme.accent_secondary, "#1f7a4d");
    let split = Theme {
        accent_secondary: "#ff8800".into(),
        ..Theme::default_light()
    }
    .with_accent("#1f7a4d");
    assert_eq!(split.accent_secondary, "#ff8800");
}

#[test]
fn component_rules_live_in_the_g3_layer() {
    let layer = STYLESHEET.find("@layer g3 {").expect("g3 layer");
    let first_rule = STYLESHEET.find(":root {").expect(":root rule");
    assert!(layer < first_rule, "rules must start inside the layer");
    // Inside a layer `!important` would beat an app's own overrides.
    assert!(!code().contains("!important"));
}

/// The sheet names the layer order before anything else can. Tailwind's
/// preflight lives in `base`; were `g3` ranked below it, the reset would
/// strip every component's padding, margins and borders.
#[test]
fn the_g3_layer_ranks_above_a_css_reset_and_below_utilities() {
    let order = STYLESHEET
        .find("@layer theme, base, g3, components, utilities;")
        .expect("layer order statement");
    let layer = STYLESHEET.find("@layer g3 {").expect("g3 layer");
    assert!(order < layer, "the order is named before the layer opens");
}

#[test]
fn the_stylesheet_does_not_style_the_host_page() {
    for global in [
        "\n* {",
        "\n*::-webkit-scrollbar",
        "\nhtml {",
        "\nbody {",
        "@font-face",
    ] {
        assert!(!STYLESHEET.contains(global), "unscoped `{global}` rule");
    }
}

#[test]
fn custom_properties_are_namespaced() {
    let code = code();
    for chunk in code.split("--").skip(1) {
        let name: String = chunk
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect();
        assert!(
            name.starts_with("g3-") || name.starts_with("route-transition-") || name.is_empty(),
            "custom property `--{name}` is not namespaced"
        );
    }
}

#[test]
fn colors_come_from_theme_tokens() {
    let root_end = STYLESHEET.find(":root {").unwrap() + rule_body(":root").len();
    let rest = &STYLESHEET[root_end..];
    for line in rest.lines() {
        let line = line.trim();
        if line.starts_with("/*") || line.starts_with('*') {
            continue;
        }
        assert!(!line.contains('#'), "literal color: {line}");
        assert!(!line.contains(" white"), "literal color: {line}");
        assert!(
            !line.contains("rgba(") || line.contains("rgba(0, 0, 0"),
            "only neutral shadows may use rgba: {line}"
        );
    }
}

#[test]
fn only_g3_classes_are_styled() {
    let code = code();
    for chunk in code.split('.').skip(1) {
        let name: String = chunk
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if name.is_empty() || name.chars().next().unwrap().is_ascii_digit() {
            continue;
        }
        assert!(
            name.starts_with("g3-") || name.starts_with("route-transition-"),
            "selector uses non-g3 class `.{name}`"
        );
    }
}

#[test]
fn overlays_use_the_z_index_scale() {
    for token in ["fab", "sheet-backdrop", "sheet", "modal", "toast"] {
        assert!(STYLESHEET.contains(&format!("z-index: var(--g3-z-{token})")));
    }
}

#[test]
fn motion_respects_reduced_motion() {
    assert!(STYLESHEET.contains("@media (prefers-reduced-motion: reduce)"));
}

#[test]
fn reduced_motion_reaches_overlay_and_tab_animations() {
    // The entering, closing and detent rules are more specific than a bare
    // `.g3-sheet` or `.g3-tab-panel`, so a reduced-motion rule on those alone
    // never applied. Sheets, dialogs and popovers shorten the duration
    // tokens those rules read; tab panels match their specificity.
    let reduced: String = STYLESHEET
        .split("@media (prefers-reduced-motion: reduce) {")
        .skip(1)
        .map(|block| block.split("\n}\n").next().unwrap_or(block))
        .collect();
    for rule in [
        "--g3-sheet-duration: 1ms;",
        "--g3-backdrop-duration: 1ms;",
        "--g3-modal-duration: 0s;",
        ".g3-tabs[data-animated=\"true\"][data-direction] > .g3-tab-panel[data-state] {",
        ".g3-popover[data-state=\"open\"] {",
    ] {
        assert!(reduced.contains(rule), "no reduced-motion `{rule}`");
    }
}

#[test]
fn overlays_enter_on_a_keyframe_rather_than_a_transition() {
    // An overlay is rendered only once its top-layer wrapper opens, and by
    // then it already carries its open state: a transition has nothing left
    // to animate, so the panel appears at rest. Every opening surface needs a
    // keyframe entrance, which starts when the panel first renders.
    for animation in [
        "g3-popover-enter",
        "g3-popover-sheet-enter",
        "g3-sheet-enter-bottom",
        "g3-sheet-enter-side",
    ] {
        assert!(
            STYLESHEET.contains(&format!("@keyframes {animation}")),
            "stylesheet should define @keyframes {animation}"
        );
        assert!(
            STYLESHEET.contains(&format!("animation: {animation}")),
            "stylesheet should run {animation} on an opening overlay"
        );
    }
}

#[test]
fn a_dragged_reorder_item_follows_the_pointer_without_a_transition() {
    // The list gives every item a transition while dragging, so the dragged
    // item's own rule has to outrank it or it trails behind the pointer.
    assert!(
        rule_body(".g3-reorder[data-dragging=\"true\"] .g3-reorder-item").contains("transition")
    );
    assert!(
        rule_body(".g3-reorder .g3-reorder-item[data-dragging=\"true\"]")
            .contains("transition: none;")
    );
}

#[test]
fn a_header_goes_single_row_by_its_own_width() {
    // Measuring the shell let a rail beside the header leave it too narrow
    // for one row; the header is its own container now.
    assert!(rule_body(".g3-header-with-toolbar").contains("container: g3-header / inline-size;"));
    assert!(rule_body(".g3-header-bar").contains("display: contents;"));
    assert!(STYLESHEET.contains("@container g3-header (min-width: 64rem)"));
    assert!(
        !STYLESHEET.contains("@container g3-app-shell (min-width: 64rem) {\n    /* Equal side")
    );
}

#[test]
fn a_one_row_header_sizes_its_toolbar_to_equal_segments() {
    // A fixed 30rem toolbar track grew before the title's and cut a title
    // that had room; a track sized to the sum of the labels cut the longer
    // ones in an equal-width strip. The track follows its content, and the
    // strip's content is its widest label times the count.
    assert!(STYLESHEET.contains(
        "grid-template-columns: minmax(12rem, 1fr) minmax(16rem, max-content) minmax(max-content, 1fr);"
    ));
    let strip = rule_body(
        ":is(.g3-segment-toolbar, .g3-header-toolbar .g3-segment-standalone).g3-segment-md:not(.g3-segment-scrollable)",
    );
    assert!(strip.contains("display: grid;") && strip.contains("grid-auto-columns: 1fr;"));
}

#[test]
fn a_toolbar_strip_grows_to_its_labels() {
    // A 30rem cap split three tabs into 160px columns and cut "INCOME &
    // EXPENSE" in a header with room to spare. Labels end in an ellipsis
    // only when the header has run out of room. These rules sit inside a
    // query, indented one level.
    let nested = |selector: &str| {
        let needle = format!("\n    {selector} {{");
        let start = STYLESHEET
            .find(&needle)
            .unwrap_or_else(|| panic!("no `{selector}` rule"))
            + needle.len();
        let end = start + STYLESHEET[start..].find("\n    }").expect("rule end");
        &STYLESHEET[start..end]
    };
    let strip = ".g3-header-toolbar :is(.g3-segment-toolbar, .g3-segment-standalone)";
    let md = nested(&format!("{strip}.g3-segment-md"));
    assert!(md.contains("width: max-content;") && md.contains("max-width: 100%;"));
    let ios = nested(&format!("{strip}.g3-segment-ios"));
    assert!(ios.contains("max-width: 100%;") && !ios.contains("30rem"));
    let cell = nested(".g3-header-with-toolbar > :where(.g3-header-bar) > .g3-header-toolbar");
    assert!(!cell.contains("max-width"));
}

#[test]
fn a_material_toolbar_strip_pads_tighter_on_a_phone() {
    // At 16px a side, five options in a 390px row cut "Movies" and "Books";
    // at 8px and 0.06em tracking, a 360px row still cut "Movies".
    let compact = "@container g3-app-shell (max-width: 47.999rem) {\n    :is(.g3-segment-toolbar, .g3-header-toolbar .g3-segment-standalone).g3-segment-md .g3-segment-btn-md {\n        padding-inline: 4px;\n        letter-spacing: 0.03em;";
    assert!(STYLESHEET.contains(compact));
}

#[test]
fn an_ios_toolbar_pill_pads_tighter_on_a_phone() {
    // At 13px a side, five options cut "Movies" on a 375pt iPhone: the pill
    // capped at the row's width and shrank every column alike.
    let compact = "@container g3-app-shell (max-width: 47.999rem) {\n    :is(.g3-segment-toolbar, .g3-header-toolbar .g3-segment-standalone).g3-segment-md .g3-segment-btn-md {";
    let start = STYLESHEET.find(compact).expect("compact toolbar query");
    let query = &STYLESHEET[start..start + STYLESHEET[start..].find("\n}").expect("query end")];
    assert!(query.contains(
        "    :is(.g3-segment-toolbar, .g3-header-toolbar .g3-segment-standalone).g3-segment-ios .g3-segment-btn-ios {\n        padding-inline: 6px;"
    ));
}

#[test]
fn a_material_searchbar_has_its_own_tone() {
    assert!(rule_body(".g3-searchbar-md .g3-input").contains("background: color-mix("));
}

#[test]
fn page_layout_asides_are_wide_enough_for_a_list_row() {
    // 12rem clipped even short names in an aside's rows.
    assert!(STYLESHEET.contains("grid-template-columns: minmax(18rem, 25%) minmax(0, 1fr);"));
    assert!(
        STYLESHEET.contains(
            "grid-template-columns: minmax(18rem, 20%) minmax(0, 1fr) minmax(18rem, 20%);"
        )
    );
    assert!(!STYLESHEET.contains("minmax(12rem, 25%)"));
    assert!(!STYLESHEET.contains("minmax(12rem, 20%)"));
    // Two 18rem asides beside the main column only once it keeps ~42rem.
    let split = STYLESHEET
        .find("@container g3-app-shell (min-width: 80rem) {\n        .g3-page-asides { display: contents; }")
        .expect("asides split at 80rem");
    assert!(split > STYLESHEET.find(".g3-page-layout {").expect("page layout"));
}

#[test]
fn small_buttons_take_a_44px_tap() {
    // Each is drawn smaller than Apple's 44pt minimum; an invisible
    // `::after` takes the tap without changing the drawn size.
    let start = STYLESHEET
        .find(":is(.g3-info-btn, .g3-field-clear")
        .expect("tap-area rule");
    let selector = &STYLESHEET[start..start + STYLESHEET[start..].find('{').expect("body")];
    for class in [
        ".g3-info-btn",
        ".g3-field-clear",
        ".g3-toast-close",
        "button.g3-chip",
        ".g3-calendar-step",
        ".g3-calendar-day",
        ".g3-reorder-handle",
        ".g3-swipe-toggle",
        ".g3-segment-btn-ios",
    ] {
        assert!(selector.contains(class), "no tap area for `{class}`");
    }
    assert!(selector.trim_end().ends_with(")::after"));
    let body = &STYLESHEET[start..start + STYLESHEET[start..].find("\n}").expect("end")];
    assert!(body.contains("width: max(100%, 44px);"));
    assert!(body.contains("height: max(100%, 44px);"));
    // The iOS pill would clip the taps at its own 36px height.
    let pill = rule_body(".g3-segment-ios");
    assert!(pill.contains("overflow: clip visible;"));
    assert!(!pill.contains("contain: paint;"));
    assert!(rule_body(".g3-segment-btn-ios").contains("overflow: visible;"));
}

#[test]
fn reduced_motion_stops_the_page_beside_a_side_sheet() {
    // The page is the sheet's sibling, so the sheet's shortened duration
    // token never reaches it; it needs its own reduced-motion rule.
    let block = STYLESHEET
        .split("@media (prefers-reduced-motion: reduce) {")
        .find(|block| block.contains("--g3-sheet-duration: 1ms;"))
        .expect("sheet reduced-motion block");
    let block = block.split("\n}\n").next().unwrap_or(block);
    let page =
        ".g3-app:has(> .g3-sheet-side:is(.g3-sheet-push, .g3-sheet-reveal))\n        > :not(";
    let start = block.find(page).expect("page rule");
    assert!(block[start..].contains(".g3-app:has(> .g3-drawer)"));
    assert!(block[start..].contains("transition: none;"));
}

#[test]
fn side_sheets_pad_only_their_screen_edge_for_a_cutout() {
    let code = code();
    for (edge, inset) in [
        ("left", "safe-area-inset-left"),
        ("right", "safe-area-inset-right"),
    ] {
        let declaration = format!(
            "padding-{edge}: max(var(--g3-sheet-edge-padding, 1.5rem), var(--g3-safe-area-{edge}, env({inset})));"
        );
        assert!(code.contains(&declaration), "no `{declaration}`");
    }
    assert!(code.contains(
        ":is(.g3-sheet-side.g3-sheet-start, .g3-drawer-start):not(:dir(rtl)) > :is(.g3-sheet-header, .g3-sheet-content),\n:is(.g3-sheet-side.g3-sheet-end, .g3-drawer-end):dir(rtl) > :is(.g3-sheet-header, .g3-sheet-content) {\n    padding-left:"
    ));
}

#[test]
fn dynamic_type_is_an_ios_opt_in() {
    let start = STYLESHEET
        .find("@supports (font: -apple-system-body) and (-webkit-touch-callout: none) {")
        .expect("Dynamic Type block");
    let block = &STYLESHEET[start..];
    assert!(block.contains(
        ":root:has(.g3-app[data-g3-dynamic-type=\"true\"]) {\n            font: -apple-system-body;"
    ));
    for part in [
        ".g3-header-ios .g3-header-title",
        ".g3-back-button-ios",
        ".g3-segment-ios > .g3-segment-btn-ios",
    ] {
        assert!(
            block.contains(&format!(".g3-app[data-g3-dynamic-type=\"true\"] {part} {{")),
            "no `{part}`"
        );
    }
    // Nowhere else sets the root font from the system.
    assert_eq!(STYLESHEET.matches("-apple-system-body").count(), 2);
}

#[test]
fn an_ios_header_keeps_its_buttons_16pt_from_the_screen_edge() {
    let code = code();
    assert!(code.contains(
        ".g3-header-ios .g3-header-row {\n        padding-left: max(1rem, var(--g3-safe-area-left, env(safe-area-inset-left)));\n        padding-right: max(1rem, var(--g3-safe-area-right, env(safe-area-inset-right)));"
    ));
    // It must come after the shared rule, which has lower weight but would
    // otherwise be the only side padding a phone header gets.
    let shared = code
        .find(".g3-header-row {\n        padding-left: max(0.5rem,")
        .expect("shared header padding");
    let ios = code
        .find(".g3-header-ios .g3-header-row {\n        padding-left: max(1rem,")
        .expect("iOS header padding");
    assert!(ios > shared);
}

#[test]
fn an_expanded_rail_outranks_every_collapsed_width() {
    // The collapsed and expanded widths are equally specific and every one
    // of them applies to a wide shell, so the last expanded rule must come
    // after the last collapsed one, or the rail never opens.
    let code = code();
    for nav in [".g3-nav-adaptive", ".g3-nav-rail"] {
        let collapsed = code
            .match_indices(&format!(".g3-tab-layout:has(> {nav}) {{"))
            .filter(|(at, _)| {
                let body = &code[*at..];
                body[..body.find('}').expect("rule end")].contains("--g3-nav-rail-width:")
            })
            .map(|(at, _)| at)
            .max()
            .unwrap_or_else(|| panic!("no collapsed width for `{nav}`"));
        let expanded = code
            .rfind(&format!(".g3-tab-layout:has(> {nav}.g3-nav-expanded) {{"))
            .unwrap_or_else(|| panic!("no expanded width for `{nav}`"));
        assert!(
            expanded > collapsed,
            "a collapsed `{nav}` width comes after the expanded one"
        );
    }
    // Beside a cutout, the expanded rail keeps the safe area it pads by.
    assert!(code.contains(
        ".g3-tab-layout:has(> .g3-nav-adaptive.g3-nav-expanded) {\n            --g3-nav-rail-width: calc(15rem + var(--g3-safe-area-left, env(safe-area-inset-left)));"
    ));
}

#[test]
fn buttons_and_fields_of_one_size_share_a_height_token() {
    for (selector, token) in [
        (".g3-btn-ios.g3-btn-sm", "--g3-control-height-sm"),
        (".g3-btn-md.g3-btn-sm", "--g3-control-height-sm"),
        (".g3-input[data-size=\"sm\"]", "--g3-control-height-sm"),
        (".g3-btn-ios.g3-btn-md-size", "--g3-control-height-ios"),
        (".g3-btn-md.g3-btn-md-size", "--g3-control-height-md"),
        (".g3-input-md:not(textarea)", "--g3-control-height-md"),
        (".g3-btn-ios.g3-btn-lg", "--g3-control-height-lg-ios"),
        (
            ".g3-input-ios[data-size=\"lg\"]",
            "--g3-control-height-lg-ios",
        ),
        (".g3-btn-md.g3-btn-lg", "--g3-control-height-lg-md"),
        (
            ".g3-input-md[data-size=\"lg\"]",
            "--g3-control-height-lg-md",
        ),
    ] {
        assert!(
            rule_body(selector).contains(&format!("min-height: var({token});")),
            "{selector} uses {token}"
        );
    }
    assert!(rule_body(".g3-input").contains("min-height: var(--g3-control-height-ios);"));
    let root = rule_body(":root");
    for token in [
        "--g3-control-height-sm: 32px;",
        "--g3-control-height-ios: 44px;",
        "--g3-control-height-md: 40px;",
        "--g3-header-control-height: 32px;",
    ] {
        assert!(root.contains(token), "{token}");
    }
}

#[test]
fn every_control_in_a_header_is_the_header_height() {
    let rule = ".g3-header :is(.g3-header-slot, .g3-header-toolbar-row) .g3-btn,\n.g3-header :is(.g3-header-slot, .g3-header-toolbar-row) .g3-input:not(textarea)";
    let body = rule_body(rule);
    assert!(body.contains("height: var(--g3-header-control-height);"));
    assert!(body.contains("min-height: var(--g3-header-control-height);"));
}
