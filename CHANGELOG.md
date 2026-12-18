# Changelog

All notable changes to `g3-ui` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.9.0] - 2026-12-18

Apps change their requirement to `g3-ui = "0.9"`. The `transitions` feature
needs g3-route-transitions 0.7.1 (`use_route_navigation`), a patch update
for apps already on `"0.7"`.

### Added

- `NavItem { exact }`: mark a `to` destination current only on that exact
  route, not on the pages beneath it.
- `Alerts::confirm_destructive(title, message, confirm_label)`: `confirm`
  with the confirm button drawn as destructive, for deletes and sign-outs that
  lose data. Replaces the apps' own `confirm_destructive` helpers.
- `LoadFailed`: the panel for data that could not load, an `EmptyState` in
  `Color::Danger` with an alert icon, and a retry button when `on_retry` is
  set. Its text comes from the new `Strings` fields `load_failed_title`,
  `load_failed_message` and `retry` (also looked up by
  `Strings::from_lookup`). Replaces the apps' `LoadFailed` components.

### Changed

- **Breaking:** one height scale for every control. `ButtonSize` is
  `ControlSize` (`Sm`, `Md`, `Lg`), and `Input`, `Select`, `DatePicker`,
  `TimePicker`, `Searchbar`, `FilterSelect` and `FilterChecklist` take a
  `size` too, so a button beside a field of the same size lines up. The
  heights are custom properties: `--g3-control-height-sm` (32px),
  `--g3-control-height-ios` (44px) and `--g3-control-height-md` (40px) for
  standard, and `--g3-control-height-lg-ios`/`-lg-md` (52px/48px). On
  Material a standard button grows from 36px to 40px and a standard field
  shrinks from 44px to 40px; iOS is unchanged. Rename `ButtonSize` to
  `ControlSize`. Filter pills default to `ControlSize::Sm`, as before.
- Every button and single-line field in a `Header` slot or `Toolbar` row is
  the header's height, `--g3-header-control-height` (32px), in both modes:
  Material header buttons were 36px, and selects and fields in a header kept
  their 44px field height.
- **Breaking:** `Theme.color_scheme` is a `ColorScheme` (`Light`, `Dark`, or
  `Auto` for the system's choice) instead of a CSS string. Replace
  `color_scheme: "dark".into()` with `color_scheme: ColorScheme::Dark`, and
  `"light dark"` with `ColorScheme::Auto`; `ColorScheme::as_css` gives the CSS
  value. `ColorScheme` is in the prelude, so an app with its own `ColorScheme`
  that glob-imports both names one of them explicitly.
- **Breaking:** `SortHeader`'s `onsort` is `on_sort`, like other component
  events, and `end: true` is `align: ColumnAlign::End` (`end` is a content slot
  everywhere else).
- `FilterSelect` takes `id` and `mode`, as `FilterChecklist` and `Select` do.
- With the `transitions` feature, `to:` destinations animate. A `Button`,
  `Item`, `NavItem`, `Card` or `FabButton` with `to: Route::X {}` navigates
  with `animated_navigate`'s transition, in an app that calls
  `g3_route_transitions::use_browser_history_transitions::<Route>()`. It still
  renders a real `<a href>`, so a modified click, a middle click or `new_tab`
  opens the link as before. Replace
  `onclick: move |_| async move { animated_navigate(Route::X {}).await }` with
  `to: Route::X {}`.
- With the `transitions` feature, `BackButton` animates: it goes back as
  `animated_back_or_navigate(default_to)` does. Wrappers that called it from
  `onclick` reduce to `BackButton { default_to: Route::X {} }`. The fallback is
  now pushed or replaced by the route rules; without the feature it still
  replaces the current entry.
- `NavItem` with `to` is current on its route and on the pages beneath it
  (`/library` while on `/library/42`), so a tab stays selected on its stack.
  It used to be current only on its exact route. Pass `exact: true` for the old
  behaviour, or `selected` to decide yourself. A `to` of `/` still matches only
  `/`.
- With the `transitions` feature, `set_mode` (and `init_auto_mode`) also sets
  g3-route-transitions' `Platform` to match, and so does the outermost
  `AppWrapper`'s `mode`, from an effect so a server render never writes the
  process-wide platform. Apps can drop their own
  `g3_route_transitions::set_platform` calls.

### Fixed

- A `NavItem` with `to` and no `selected` now shows as current in the
  browser. Its `aria-current` was set to nothing, which removed the mark the
  router link gives itself, so only server-rendered markup showed it.
- `Refresher` no longer moves the page under a reader who scrolled on while a
  refresh ran. The content sits an indicator's height lower while refreshing,
  and it used to ease back up when the refresh finished, carrying whatever was
  on screen with it. With that much scrolled, the shift is now exchanged for
  scroll position in one frame instead; near the top it closes as before.

## [0.8.0] - 2026-12-17

Built on g3-route-transitions 0.7, which uses g3-native-plugins 0.7. Apps
change their requirement to `g3-ui = "0.8"`, with g3-route-transitions 0.7 and
g3-native-plugins 0.7: on 0.7, g3-ui pulled route-transitions 0.6, and an app
on 0.7 built both, so a sheet's Back layer registered in the copy the app's
Back hook does not read.

### Changed

- **Breaking:** the `transitions` feature depends on g3-route-transitions 0.7.

## [0.7.0] - 2026-12-14

Built on Dioxus `=0.8.0-alpha.4` and g3-route-transitions 0.6. Apps change
their requirement to `g3-ui = "0.7"`.

### Fixed

- `Refresher` claims a downward drag at the top of its scroll area before the
  finger lands (`touch-action: pan-x pan-down`, only while at the top). It
  used to learn of the pull from the first `touchmove`, and on an Android web
  view whose page was busy at that moment (with a toast showing, for one) the
  browser had already begun its own overscroll and cancelled the pointer: the
  list jumped between the pull and the stretch and could not be pulled fully.
- A sheet popover asks the stylesheet's container query whether it is laid
  out as a bottom sheet, instead of measuring the app against 48rem itself.
  With the system text size raised (an Android web view's text zoom) the two
  disagreed, and a panel laid out as a dropdown but placed as a sheet opened
  below the bottom of the window.

### Added

- `SwipeAction` takes `confirm` (and `confirm_color`): what an activate swipe
  of that action will say. The swipe script shows it as a bottom toast the
  moment the swipe commits, instead of after the bridge round trip to Rust
  (60–110 ms on Android's native renderer); the app's own toast replaces it in
  the frame it opens, and a stand-in nothing replaces leaves within a second.

- `showreel/` regenerates "The G3 Stack": one floating device morphs through portrait phone, landscape phone, tablet and a larger tablet-style desktop, with 60 fps real UI recordings and generated music. Matching Blender morph targets and GPU screen mapping keep the surface flat; uniform crops prevent stretched text during size changes. The export explicitly writes square pixels and a 16:9 display ratio, and checks the finished MP4 in a browser. The 68-second sequence shows Library header/body slides, a landscape navigation rail, and the chart gallery's segmented toolbar and circular theme reveals. Includes capture provenance and regeneration instructions.
- `NativeHead` builds the head of a desktop or mobile app's first page, for Dioxus's `Config::with_custom_head`. Static-head stylesheets only reach a web build, so on desktop and mobile every stylesheet arrived with the first render and the app painted unstyled for a moment, longest on a slow phone. `NativeHead` links `UI_CSS`, the route-transition stylesheet with `transitions`, and the app's own stylesheets (`stylesheet`) and inline CSS (`style`) in the page's head, which blocks first paint until they load. With `theme` it also paints that theme's page background and text color until the `AppWrapper` mounts, so a dark app does not open on a white page.
- `Select` can be `searchable`: a search field tops the list and narrows it as you type (every word, anywhere in the label, description or `keywords`), typing on the closed field opens it with the search begun, and Enter picks the first match. With `on_typed`, what was typed is offered as a choice of its own when no option has that label, for lists that also take new entries. `SelectOption::indent` nests an option under its parent and `SelectOption::keywords` adds text a search matches. New `Strings`: `no_matches`, `use_typed`.
- `Table` handles ledgers and data grids. `sticky_header` keeps the header row in view while the body scrolls inside the table's own rounded frame (with a thin scrollbar), which stays within the height it is given; it layers with `sticky_first_column`. `lines: TableLines::Rows` draws rules between rows only, `align: TableAlign::Start` start-aligns cells and styles the header as column labels, and `density: TableDensity::Compact` tightens padding and type. A cell's `data-align="start" | "center" | "end"` overrides the table's alignment. A row's `data-interactive="true"` gives it a pointer, a hover and pressed tint and a focus ring, and `aria-selected="true"` tints it as selected. The defaults are unchanged.
- `Table` takes a `toolbar`: controls for its rows, such as a search box, filters and a count, in a bar along the table's top edge inside its frame. With `sticky_header` the bar stays in place while the rows scroll.
- `SortHeader` is a `Table` column header that sorts. Its label is a button; an arrow shows the direction (`SortDirection`) and `aria-sort` says it while the table is sorted by that column, and a faint two-way arrow shows on hover while it is not. `end` sets it over a column of amounts. The page sorts its own data in `onsort`.
- `FilterSelect` is a `Select` drawn as a chip, for a row of filters above a table. It reads "Status" while it lets everything through and "Status: Not cleared" once it narrows, tinted, with a button that resets it to `default_value`.
- `FilterChecklist` is `FilterSelect`'s many-choice partner, over a `Signal<Vec<T>>`. It reads "Category" while it lets everything through, "Category: Dining" or "Category: Dining +2" once it narrows (naming choices in the list's order), and its clear button empties it. The list stays open while choices are ticked; `searchable` puts a search at its top, and Enter there ticks the first match. The list is marked `aria-multiselectable`.

- `reveal_theme(origin, apply)` switches the theme or mode with the new look growing over the old in a circle from a click point, inside a view transition, instead of flashing. Without View Transitions, with reduced motion or with no origin it applies the change at once.
- `InfiniteScroll` loads at either end: `edge: InfiniteScrollEdge::Top` sits before the first item, for a list whose newest items are at the bottom such as a ledger or a chat, and keeps the rows in view where they are on screen while earlier ones arrive. With `table_columns` it renders as a table row spanning that many columns, for a table body. It now watches the nearest element that scrolls, so it works inside a `Table` that scrolls in its own frame. Its spinner is centred in the row whatever the table's alignment.
- `NavBar` and `AdaptiveNav` take `bar_style: NavBarStyle::Floating` for a frosted, translucent pill floating above the bottom edge, as in iOS 26's tab bar, in both modes. The page scrolls under it, and the page's last child, a bottom `Fab` and the app's bottom toasts clear it. It is opaque under `prefers-reduced-transparency`, and an `AdaptiveNav`'s rail on a wide shell is unchanged. `NavBarStyle::Docked`, the full-width bar, stays the default. Ionic has no equivalent; this follows the platform.

### Changed

- Timers come from `dioxus-timers` 0.8.0-alpha.4, which replaced `dioxus-sdk-time` when it moved into the Dioxus repository. Apps patch it from the Gateway3B/dioxus fork with the other Dioxus crates and no longer need a `dioxus-sdk-time` patch to the Gateway3B/sdk fork.
- Icons come from `dioxus-icons` 0.2.0-alpha.4 on crates.io instead of the Gateway3B/dioxus-icons fork. Its dependencies `dioxus-core` and `dioxus-vdom` are patched from the Gateway3B/dioxus fork like the other Dioxus crates.
- Pinching no longer zooms the whole app. Web views on Android and iOS magnified the entire interface, headers and toolbars included, on a two-finger spread; the page root and the app shell now set `touch-action: pan-x pan-y`, which keeps scrolling and drops pinch zoom. A surface that should zoom handles the gesture itself, and an app that wants page zoom back sets `touch-action` on `html` (the rule has zero specificity).
- No scrollbars anywhere by default: wide shells no longer draw the thin content scrollbar (added in 0.4.0), and a sticky-header `Table` scrolls without one. The content still scrolls with the wheel, touch and keyboard.
- An expanded navigation rail shows an item's badge at the trailing end of its row, as a Material navigation drawer does, instead of on the icon's corner where it covered the label.
- A `NavRail` or `AdaptiveNav` opened or closed with its toggle animates like a hover rail: the rail widens and narrows, the page beside it gives way, and the labels slide out of and back into their icons, instead of jumping between layouts. An expanded row's icon now sits where the closed rail's icon does (2px further in), and a long label is cut off rather than ending in an ellipsis. `NavItem` renders a hidden copy of its label (`g3-nav-item-tooltip`) for the closed rail's tooltip.
- A raised `Table` reads the card look (`--g3-card-radius`, `--g3-card-border`, `--g3-card-shadow`), so a theme's `Look` restyles tables as it does cards; every table's corners follow `--g3-card-radius`. Without a `Look` nothing changes.
- Several actions in a `Header` slot are spaced apart (4px in iOS, 8px in Material) instead of touching.

### Fixed

- The transition showcase spaces the queue's Done button below its raised list. The reel preserves pale surfaces and the full iOS segmented-control track by converting recordings to explicitly tagged BT.709 video before GPU rendering; its phone demo uses the built-in Light theme.
- A checked md `Checkbox` shows a full checkmark again, not a smudge. The tick was a 6px CSS border shape in the 18px box; it is now Ionic's own SVG mark in both modes, which spans the md box with a heavier stroke and draws itself in, and sits inside the iOS circle. The indeterminate dash follows Ionic too.
- An iOS segment pill in a toolbar no longer cuts its longest label on a phone ("Movi..." among five options on a 375pt iPhone). Once the pill reached the row's width its equal columns all shrank, so the widest label lost out first; on a compact shell its segments now pad 6px a side instead of 13px.
- An expanded `AdaptiveNav` rail opens to 15rem on a wide shell again, its labels showing. The rule that adds the left safe area to the rail's width came after the expanded width and was as specific, so the rail stayed 4rem wide while it reported itself expanded. The expanded width now adds the safe area too.
- Frosted surfaces blur in Chromium and Android web views again: the iOS bottom bar, the translucent `Fab` and the floating bar. dx's CSS minifier keeps only the last of a prefixed and an unprefixed `backdrop-filter`, and the stylesheet put `-webkit-backdrop-filter` last, so only WebKit blurred. The unprefixed one now comes last.
- A popover or wide-shell `Select` list no longer jumps on the first scroll after it opens. It was placed while its opening animation still had it at 96% size, so the first scroll re-placed it at full size: it could flip sides, move, or stop being cut off at the bottom.
- A popover or wide-shell `Select` list too tall for the room above or below its trigger no longer covers the trigger. It opens on the side with more room and scrolls within it, down to a height of 10rem.
- Switching `AppWrapper`'s theme at runtime no longer keeps the previous theme's `Look`. Dioxus puts back any inline style property a new `style` string leaves out, so a property the new theme left unset (a frosted card's `card_backdrop_filter` or `card_sheen`, say) kept the old value. The shell now names every look property: unset ones as `initial`, so the stylesheet's default applies, and on an adaptive theme as a reference to its per-scheme rule. `Theme::to_style_attr` and `Theme::look_css` are unchanged.
- The check mark in a `Checkbox` and a checked `Item` is smaller and centred, with a margin inside the box. It used to run to the box's edges, and past the border in Material.
- An open popover, select or sheet no longer lifts its page over a desktop rail beside it, which hid the rail's collapse handle. The lift stays for browsers without the Popover API.
- Closing a modal, sheet or popover returns focus to what was focused before it opened, even when a field inside it had `autofocus` and took focus first; focus used to fall to the page.
- An open `DatePicker` or `TimePicker` keeps its calendar or clock icon upright; only a `Select`'s chevron turns.
- A `DatePicker` popover's calendar fits its popover: the popover's side padding no longer pushes the grid past the right edge, leaving a margin on the left only.
- `Table` styles only its own rows and cells. A table nested in a cell, such as the calendar of a `DatePicker` opened from a table row, no longer takes the table's padding, rules and backgrounds, and `data-color` and `data-muted` tint cells only, not colored controls inside them.
- `Card`: with `padding: false` the header keeps its inset, so an edge-to-edge list or table under a title no longer pushes the title against the card's edge. A card with no title no longer adds space above its body.
- Background refreshes no longer reveal the pull-to-refresh indicator or shift the content. The indicator appears only after a pull gesture.
- Swipe rows measure their edges once per gesture and paint once per frame, avoiding forced style reads during Android drags. Vertical scrolls keep their pointer, interrupted swipes do not activate, and a fresh tap after a swipe is no longer swallowed by its click guard.

### Playground

- A Charts guide, under Companion crates, shows g3-charts: a live Donut,
  Sunburst, TargetBars, LineChart and Sparkline, each following the
  playground's theme and platform, with its source and how to add the crate.
- The theme picker lists Glass, Ember and Aurora right after Light and Dark.
- On a phone the simulated phone takes the page's width again. Fitting the
  whole frame under the header squeezed it to about 235px, narrower than
  any real phone; the page now scrolls to the frame's bottom instead.
- The transition tour's library segments slide their body again, and its
  pushes stay inside the device. The playground's own body, a `Content`,
  also named itself the route-transition segment: two segments aborted the
  library's slide, and on a push the whole page slid sideways. On a
  scrolled page the header now stays above the moving screens.

### Breaking changes

- g3-ui builds against a fork of Dioxus `main`
  ([Gateway3B/dioxus](https://github.com/Gateway3B/dioxus), version
  `0.8.0-alpha.3` plus the g3 patches) instead of Dioxus 0.7.9, until Dioxus
  0.8.0 is published. Apps depend on `dioxus = "=0.8.0-alpha.3"`, patch the
  fork in under `[patch.crates-io]` (see the README), and build with the
  fork's `dx`. `dioxus-icons` moves to `0.2.0-alpha.3` (from the
  Gateway3B fork) and `dioxus-sdk-time` to `0.8.0-alpha.3` (patched in from
  the [Gateway3B/sdk](https://github.com/Gateway3B/sdk) fork, since the
  published one does not build on the fork); neither changes the components'
  API.
- `dioxus::prelude` now also exports an `InputType` (the `beforeinput`
  event's), so code that glob-imports both it and `g3_ui::prelude` must name
  g3-ui's explicitly (`use g3_ui::prelude::InputType;`).
- Empty slots, conditional content and text no longer leave comment nodes in
  the DOM (Dioxus's markerless placeholders). g3-ui's stylesheet and scripts
  only select elements, so nothing changes for them; app CSS or scripts that
  walked `childNodes` past those comments see fewer nodes.

### Added

- `AppWrapper { dynamic_type: true }` follows the reader's text size on iOS
  (Dynamic Type). The document's root font takes iOS's body size, 17px at the
  default setting, so everything g3-ui sizes in `rem` scales with it, and the
  iOS header title, header buttons, back button and segment labels move from
  px to the same sizes in `rem`. Off by default; at the default setting the
  `rem`-sized parts are a sixteenth larger with it on. Nothing changes on
  other platforms.
- `Picker` and `PickerColumn`, the date and time pickers' spinning wheels
  shown in place for any value, like Ionic's `ion-picker`:
  `Picker { PickerColumn { value, options, aria_label: "Strokes" } }`, with
  `SelectOption`s as the choices.
- Toasts queued with `use_toast()` can carry a button:
  `ToastOptions::new("Added to Watch later").action("View", move || ..)`.
  Pressing it runs the closure and closes the toast, and the default time
  lengthens to `ToastDuration::Long`, as a `Toast` with an `action` does.
  `ToastOptions` gains a public `action: Option<ToastAction>` field, so code
  that builds it as a struct literal must add `action: None`.

### Fixed

- An iOS `Header` keeps its buttons 16px from the screen's sides, as an iOS
  navigation bar does: the row padded 0.5rem, so a text or filled button in
  the `end` slot (an "Add" or "New") sat almost against the right edge. The
  back button's chevron moves in by the same 8px, where the wide layout
  already had it. Material headers are unchanged.
- An open `BottomSheet` stays above the iOS on-screen keyboard. iOS lays the
  keyboard over the page without resizing it, so a sheet pinned to the
  window's bottom sat under it with the field being typed in. The sheet now
  follows the visual viewport: it rests on the keyboard, fits in what is left
  visible, and scrolls the focused field into view. Nothing changes where the
  keyboard resizes the page (Android) or without one.
- With Reduce Motion on, the page beside a push or reveal `SideSheet`, or
  beside a `NavigationDrawer`, moves at once instead of sliding. The sheet's
  shortened duration never reached it, since the page is not inside the
  sheet.
- A `SideSheet` or `NavigationDrawer` against the edge where a sideways
  phone's camera cutout sits keeps its title and content clear of it
  (`safe-area-inset-left`/`-right`), on that side only. Unchanged without a
  cutout.
- Small buttons take a tap at least 44px each way, Apple's minimum, without
  changing how they look or lay out: the toast close button and a field's
  clear button (32px), `SwipeItem`'s keyboard actions button (32px tall),
  `InfoButton` and the calendar's month arrows (36px), calendar days (40px),
  the `ReorderList` handle (24px wide), button `Chip`s (32px), and iOS
  `SegmentButton`s (28px). The iOS segment pill now clips only sideways
  (`overflow: clip visible`, no `contain: paint`) so the taps reach past its
  top and bottom; a scrollable strip still clips both ways, and its buttons
  get 36px. The clock dial was already one 256px target.
- With Reduce Motion on, sheets, side sheets and drawers appear and leave
  without sliding, dialogs close without their zoom-out, tab panels switch
  without sliding, and menus and compact popover sheets open in place. Their
  reduced-motion rules were less specific than the rules that animate them,
  so only some of the motion stopped. Nothing changes with motion allowed.
- The last item in a `SideSheet` or `NavigationDrawer` clears the iPhone
  home indicator and the Android gesture bar, as a `BottomSheet`'s does.
  Unchanged where the bottom inset is under 1.5rem.

- A phone turned sideways no longer gets the desktop header. Under 30rem of
  height, `Header` keeps a phone's compact row (40px in Material, iOS's 32pt
  landscape bar), where the wide layout made it 4rem. In the wide layout, a
  title with no start button starts at the edge instead of after an empty
  button's
  width. `Header`, `Content` and the `AdaptiveNav` rail keep clear of a
  camera cutout at the side (`safe-area-inset-left`/`-right`); the rail
  takes a left one, and the header and page beside it do not add it again.
  Unchanged where there is no cutout.
- System Back closes an open `BottomSheet` or `SideSheet` instead of leaving
  the page under it. On the web an open sheet pushes a history entry at the
  same URL and browser Back closes it, out of the router's sight; a sheet
  closed by its own controls leaves no step for Back to stop on. On Android
  and iOS the top sheet claims `g3nativeback`, and with the `transitions`
  feature native Back stays intercepted at a root route while a sheet is
  open (needs g3-route-transitions' `use_native_back_layer`). A dialog or
  menu on top keeps Back for the app.

- Holding a `SwipeItem` that has `on_long_press` no longer also taps it when
  the finger lifts, so a held card opens its menu without opening what it
  links to. Android's own long-press menu and text selection no longer start
  on such a row; they count as the long press, as does a right click or the
  menu key.
- A Material toolbar strip of five options no longer cuts "Movies" short on
  a 360px phone: its buttons pad 4px a side there, with tighter tracking.
- On Android and iOS, `Img` no longer stays hidden at `loading`, and the
  tab indicator, `SwipeItem`, `ReorderList`, `Rating` drag and clock
  gestures work again. Their page scripts run in a root task, and native
  renderers provide the document below the root, so the scripts were
  evaluated against a no-op document. The document is now resolved in the
  calling component's scope.

- Headers, tab bars, sheets and toasts clear the Android status bar and
  gesture bar. Every safe-area inset reads `--g3-safe-area-*` before
  `env(safe-area-inset-*)`, which Android WebViews before Chrome's
  edge-to-edge support report as 0. g3-native-plugins' `safe-area` feature
  publishes the variables; without it nothing changes.

- The app shell fills the window edge to edge. The page's `html` and `body`
  margins are reset under an `AppWrapper` layout, so an app without a CSS reset
  of its own (no Tailwind preflight) no longer shows an 8px frame around the
  app.

- Pages with images or gesture components no longer stall on Android and
  iOS. On native renderers every Rust event handler is a synchronous request
  that blocks the web view for 3–12ms, and these components fired one per
  element during navigation: a list of images could stall a page transition
  for 50–70ms, and a video page for over 200ms. Now none of them registers a
  Rust `load`, `error` or `mounted` handler:
  - `Img` marks itself `loaded` or `error` from one document-level script,
    and the stylesheet follows its `data-state`. Its `fallback` is rendered,
    hidden, beside the image and shown once the image fails.
  - `SwipeItem`, `ReorderList`, `Tabs`, `Rating` and the time picker's clock
    start their shared gesture script from an effect instead of each
    element's `onmounted`, and `ReorderItem` no longer asks for its mounted
    element.

## [0.6.0] - 2026-10-18

### Breaking changes

- `use_theme()` returns shared, writable `Signal<Theme>` state. Writes update
  the provider's CSS and every reader; an explicit subtree theme stays
  isolated, and a changed `theme` prop replaces the current state. Migration:
  read with `theme.read().field` or `theme()`, and change it with
  `theme.write().field = ...` or `theme.set(...)` in handlers.
- `use_strings()` returns `Signal<Strings>`, and the new `use_mode()` returns
  `Signal<ComponentMode>`; children change mode and labels directly. Provider
  overrides isolate edits, omitted values share the parent's state, and
  changed props replace it. Migration: read labels with
  `strings.read().field` or `strings()`, and call the hooks unconditionally
  before branching.
- `ReorderList`'s `onreorder: (usize, usize)` is now
  `on_reorder: ReorderEvent`, following the rule that a component's own
  events are `on_*` and carry a named struct. `ReorderEvent::apply` makes the
  move in a `Vec`. Migration: `on_reorder: move |moved: ReorderEvent|
  items.with_mut(|items| moved.apply(items))`.
- `heading_level` on `Card`, `EmptyState`, `ListHeader`, `AccordionItem` and
  `Shelf` takes a `HeadingLevel` (`H1` to `H6`) instead of a `u8` that was
  silently clamped. Migration: `heading_level: 3` becomes
  `heading_level: HeadingLevel::H3`.
- `Grid` drops `wide_columns` and `wide_gap`. Use `medium_columns` with the new
  `medium_gap` (from 48rem), and `expanded_columns` with `expanded_gap` (from
  64rem). The `--g3-grid-columns-wide` property and `data-wide-gap` attribute
  are gone.
- `Theme::tokens()` returns a `Vec`, so adding a token is not a breaking change
  again.
- `Strings` has new fields (`rating_unrated`, `rating_value`, `date_long`,
  `date_short`, `date_month_year`). A full struct literal must add them;
  prefer `..Strings::default()`.
- In right-to-left documents, `SwipeState::offset` and `ratio` use logical
  signs: positive uncovers the start actions and negative the end, as in
  left-to-right.
- Off-step wheel times commit the displayed rounded value. An app that needs
  arbitrary minutes uses a one-minute step or the dialog style.
- The `transitions` feature requires g3-route-transitions 0.5, whose region
  classes end in `-region` (`.route-transition-page-region`,
  `-segment-region`, `-persistent-region`). Migration: require
  `g3-route-transitions = "0.5"` and follow its "Migrating from 0.4" table;
  `RouteTransitionPage` is now `RouteTransitionPageRegion`.

### Added

- `Page`, the root of a page beside a `NavigationDrawer` or pushing
  `SideSheet`, like Ionic's `ion-page`: it stacks a `Header` over a `Content`
  that scrolls in the rest of the height. The drawer and side sheet docs use
  it for the page element they narrow or move. A page is a layout scope, so
  `use_layout_size()` and the responsive rules inside it measure the page,
  which beside an open drawer is narrower than the app.
- `Toolbar`, one row of a `Header`'s toolbar, like Ionic's `ion-toolbar`.
  Several in the `toolbar` slot stack as rows, such as a searchbar over a
  segment group; a header with several rows keeps them below the title at
  every width.
- `wrap` on `Table`, for cells of prose such as descriptions: they wrap and
  sit at the start and top of the cell instead of one centred line.
- `color` on `Chip`, `Toggle`, `Checkbox`, `Radio`, `Range`, `Progress`,
  `Spinner`, `SegmentGroup`, `FabButton` and `FabMenu`, as Ionic's controls
  have. `Card` and `Header` take `color` to fill with it, and their content
  (title, icons, buttons, a toolbar segment) switches to the matching
  contrast. The stylesheet exposes the role as `--g3-tint`, `--g3-on-tint`
  and `--g3-tint-ink`.
- `Badge`, `Progress`, `Spinner` and `Range` take `mode` and follow it like
  Ionic: an iOS badge is a pill and a Material one slightly rounded; a
  Material progress bar is square; the iOS spinner is Ionic's eight fading
  lines; the iOS range has a 4px bar and a large knob, the Material one a 2px
  bar and a small tinted knob.
- Form controls report the same states: `Toggle`, `RadioGroup`, `Range`,
  `Stepper` and `Rating` take `error`; `Toggle`, `Checkbox` and `RadioGroup`
  take `required` (`aria-required`); `RadioGroup` takes an `id`. `Toggle` and
  `Checkbox` take `name`: a checked one submits `name=on` with its form, so a
  Dioxus `onsubmit` sees it in the form values.
- `aria_label` on `Tab`, `MenuItem` and pressable `Chip`s, for icon-only
  content; `id` on `Searchbar`; `new_tab` on `Card`, `MenuItem`, `NavItem` and
  `FabButton`, as `Button` and `Item` have.
- Responsive layout: `LayoutSize` (Compact, Medium from 48rem, Expanded from
  64rem) and `use_layout_size`; `LayoutScope`, which measures the width left
  after navigation; `AdaptiveLayout`, which mounts one variant per size; and
  `PageLayout`, with persistent `start` and `end` slots: one aside column
  from 48rem of page width, asides on either side from 80rem, each at least
  18rem wide. `Grid` takes
  `medium_columns` and `expanded_columns`.
- `ThemeSeeds` and `Theme::from_seeds` build a whole theme at runtime from an
  accent, a page background and an optional second accent, such as colors a
  user picks: the background picks light or dark and tints the neutrals, text
  reads at 4.5:1 on every surface, and an accent that falls short is moved
  only as far as it must be. `ThemeSeeds::generate` also returns an
  `Adjustment` for each moved seed. The `g3_ui::palette` module exposes the
  color math (`Rgba`, `contrast`, `TEXT_CONTRAST`).
- `Strings::from_lookup` fills `Strings` from any translation system. It asks
  for each text by a message id (the field name, or `months_1` and the like
  for list entries) and keeps English for any it is not given.
- `NavRailBehavior` and a `behavior` prop on `NavRail` and `AdaptiveNav`.
  `Toggle` (the default) keeps the edge button that expands and collapses the
  rail; `Hover` keeps the rail icons-only and expands it over the page while
  hovered or focused from the keyboard, without moving the page.
- A toggled rail remembers its state across routes and visits, in local
  storage under `g3-ui.nav-expanded`. `remember: false` turns this off; a rail
  given an `expanded` signal leaves it to the signal's owner.
- Bottom toasts rise above the app's bottom bar by themselves: a `NavBar`, or
  an `AdaptiveNav` on a compact shell. Each `AppWrapper` counts only its own
  bars. `--g3-toast-bottom` and `--g3-toast-top` remain for chrome the
  library does not draw, such as a mini player, and override the automatic
  offset.
- `use_overlay_controller()` with `OverlayController::count` and
  `dismiss_top`, for Android Back handling across every kind of overlay.
- `reference_date` on `Calendar` and `DatePicker`, for date markup that the
  server and the client render identically.
- Localized rating speech and date formats in `Strings`.

### Changed

- Modals, alerts, popovers, sheets and toasts share one top-layer
  presentation order, and toasts stay above blocking overlays. Escape and
  focus return follow the active surface.
- Overlays inside an `AppWrapper` that does not fill the window, such as a
  device preview, take the app's box and rounded corners instead of covering
  the whole page, clipped to the visible viewport (`visualViewport` where
  present).
- Only the outermost `AppWrapper` links the stylesheet and viewport tag. A
  nested wrapper (a demo frame, a themed island) no longer adds another copy
  of `g3-ui.css` to the cascade.
- An unlabelled `Toggle`, `Checkbox` or `Radio` takes taps across a 44px
  square around its mark, and a `Range` input box is 44px tall, so both meet
  touch-target guidance without changing the layout.
- The `Select` trigger is a `combobox`, so `required` is announced as
  `aria-required`.
- `set_mode` is process-wide instead of per thread, so a server that sets it in
  `main` renders every request in that mode.
- Wide content padding scales with its container rather than the browser
  window, so embedded previews and narrow app panes keep a usable width.
- A scrollable `SegmentGroup` or `Tabs` strip slides its indicator between
  options again, in both modes, instead of highlighting the selected button.
- `AppWrapper` allows page zoom.
- A pressed nav item's highlight comes in quickly and fades out over 450ms
  after release, instead of vanishing.
- The docs cover server-rendered apps (pass `mode` to `AppWrapper`), `Theme`
  and `Look` values being written as unescaped CSS (build user-chosen themes
  with `Theme::from_seeds`), signal-driven forms, notification timing, browser
  requirements, and Android runtime and performance validation. `Menu`'s docs
  point Ionic users to `NavigationDrawer`, and `ShellSize`'s docs explain when
  to use `use_layout_size` instead.

### Fixed

- A `Header` with a toolbar goes single-row only when the header itself is
  at least `64rem` wide, rather than the shell. Beside an expanded navigation
  rail, a `64rem` shell left the header far narrower, and the single row
  truncated the title and squeezed the end slot (a search box showed a few
  letters). Headers in narrow sheets keep two rows too. The row and toolbar
  now sit in a `g3-header-bar` wrapper, which is `display: contents` except
  in the single-row layout.
- The Material `Searchbar` sits one tonal step above its surface. It had
  the surface's own color with only a shadow for an edge, so in a header on
  a dark theme the field could not be told apart from the bar.
- On a header wide enough for one row, the end slot keeps its controls'
  natural width and the title keeps at least 12rem; when room is short the
  toolbar between them narrows first, down to 16rem. Just over 64rem, the
  toolbar took its full width and left the title a couple of letters. The
  toolbar is only as wide as its content needs (16rem to 30rem), so a long
  title beside a two-option segment group is no longer cut while the
  toolbar holds empty space. A Material toolbar `SegmentGroup` lays its
  buttons out as equal grid columns, as the iOS one does, so its natural
  width fits its longest label in every button. On a compact shell its
  buttons pad 8px a side, as a standalone group's do, so five six-letter
  labels fit a 390px-wide toolbar.
- A header's start and end columns are at least as wide as what they hold.
  A wide end slot (search, links, a picker) on a phone overflowed its half
  of the row and covered the title; the title now moves over and truncates.
- A `SegmentButton` label too long for its button ends in an ellipsis. The
  label now sits in its own `g3-segment-btn-label` box; on the flex button
  `text-overflow` did nothing, and the text was clipped at both ends. An iOS
  segment pill in a toolbar sizes its equal segments to the widest label.
- A `Header` with no title renders no `h1`. Its title column was an empty
  heading, which a screen reader announced as a blank page title; the column
  stays, as a plain element, so the slots keep their places.
- Taps on buttons inside swipeable `Tabs` reach the button: the tab swipe is
  recognized in the web view and takes pointer capture only once the touch
  moves sideways. Leaving panels are inert, a replaced selection signal is
  followed, `Tabs` passes its mode to `TabList`, and the animation direction
  comes from the current DOM order.
- Clearing a debounced input, or changing it from outside, cancels the pending
  notification of the old text. A readonly input has no clear action.
- Native targets use the device's local date and time. `TimeOfDay` parsing
  rejects trailing fields.
- Every `DatePicker` style enforces unavailable dates and bounds at
  confirmation. Calendar navigation can focus an unavailable date without
  selecting it. Wheel times round down to `minute_step` before confirmation.
- Changed alert input defaults, picker bounds, toast durations, sheet drag
  settings, refresher strings and thresholds, and infinite-scroll thresholds
  take effect.
- DOM listeners, observers and timers are disposed on reconfiguration and
  unmount. A cancelled pull gesture no longer refreshes. Script failures are
  reported in development builds only, and images no longer write state
  during rendering.
- A sheet below its backdrop detent no longer traps focus or locks scrolling.
- Horizontal tab lists leave Up and Down to scrolling. Swipe, rating and
  horizontal strips respect logical right-to-left edges.
- Automatic tooltip descriptions follow a replaced trigger, and cleanup removes
  only the descriptions the library added.
- Closing overlay surfaces and backdrops no longer intercept the next click
  while their top-layer wrapper stays for the exit animation.
- Sheets, action sheets and toasts stay on screen in an `AppWrapper` that
  starts below other content and runs past the window.
- `aria-controls` names only elements that exist: a `Select`, `Menu` or
  `Popover` trigger points at its panel only while it is open, a tab only at
  the selected panel, and the calendar title only at the open year grid.
- Nested grids no longer inherit a parent grid's responsive column overrides.
- A labelled `SegmentGroup` no longer adds its standalone top margin inside the
  field.
- A `NavigationDrawer` at the end edge narrows the page instead of covering
  it: the page keeps an `auto` width and only its margin moves. When a drawer
  or a Push side sheet closes, its edge and the page's edge move together,
  with no gap opening between them. A custom `width` on a drawer or side
  sheet now moves the page by that width too.
- A header's title truncates within its own column instead of running under
  the buttons when the header is narrow, such as beside a drawer.
- Closing a `DatePicker` or `TimePicker` dialog keeps the calendar or clock
  in place while the dialog fades out, instead of emptying it first.

### Playground

- The playground is built from the library it shows: its shell is
  `AppWrapper`'s layout with a `Page` and `Content`; its header holds the
  viewport and theme pickers, which drop to a `Toolbar` row of their own on
  a phone; and its menu, links, search, drawer heading,
  demo controls, theme editor, landing cards and props tables are g3-ui
  components. About half of its stylesheet, which restyled or rebuilt them,
  is gone.
- An overview landing page, searchable getting-started, platform, layout and
  hook guides with compiled examples in interactive device viewers, and
  GitHub source links.
- A theme generator for all 17 color tokens and surface styles, with presets,
  generation from seeds, live previews, shared custom themes and Rust export.
  New presets: Light, Dark, Sand, Ocean, Graphite and Aurora; every preset
  reads at 4.5:1, which a test checks.
- Prop references generated from component signatures and rustdoc at build
  time. Demos show color pickers for the new `color` props.
- Tablet, landscape and resizable previews that keep demo state; the Mobile
  preview fits under the header. Pages open scrolled to the top.
- The drawer and side-sheet demos put the menu button on the sheet's side.
- The page sets its language, title and description.

### Tooling

- Rendered-markup regression tests, production-script lifecycle tests in
  `just pre-push`, and a Playwright browser suite covering modes, sizes,
  themes and touch taps.
- `just doc` and a CI job build the docs with warnings as errors.
- CI checks the Rust 1.88 minimum, and publishing waits for the quality gate
  on the selected commit.
- The commit hook rejects staged local shared-library dependencies.

## [0.5.1] - 2026-10-08

### Fixed

- A toast is opaque. It sat on `--g3-color-card`, so a theme with a translucent
  card showed the page through it; it now uses `--g3-color-surface`, the token
  sheets and menus float on.

## [0.5.0] - 2026-10-08

### Added

- `Look`, set on `Theme::look`: a page gradient (`background`), card shape
  (`card_radius`, `card_border`, `card_shadow`, `card_sheen`,
  `card_backdrop_filter`) and the fill of solid accent buttons (`accent_fill`),
  written as `--g3-page-background`, `--g3-card-*` and `--g3-accent-fill`.
  Unset fields keep the platform look. The shell, `TabLayout`, `Content` and
  the route-transition layers all paint the page background, so a gradient
  shows through while pages slide.
- `Theme::accent_secondary` (`--g3-color-accent-secondary`), a second brand
  color for gradients such as `accent_fill`. It defaults to the accent, and
  `Theme::with_accent` moves it too while they are still the same.
- `Theme::adaptive` keeps both looks when they differ (`Theme::look_dark`),
  since a gradient cannot be a `light-dark()` value; `Theme::look_css` writes
  the `prefers-color-scheme` rule.
- A `ThemeProvider`, or an `AppWrapper` inside another, replaces the look of
  its parent instead of inheriting the properties it leaves unset.
- Playground themes **Glass** (light) and **Ember** (dark) show a `Look`.

### Changed

- A plain `List` inside a `Card` no longer repaints the card color on its rows:
  they show the card's own surface. Nothing changes for an opaque card, but a
  translucent or sheened one no longer shows a slab behind the list.
- `Theme` has three new public fields (`accent_secondary`, `look`,
  `look_dark`), and `Theme::tokens` has a seventeenth entry. A `Theme` built
  with a full struct literal, without `..Theme::default_*()`, needs them.
- `Shelf` titles use `Text`'s `Overline` size, weight and tracking, so a shelf
  heading and an overline heading above a list read as one style.

### Added

- `NavRail` and `AdaptiveNav` rails start expanded: a labelled row per
  destination instead of icons alone, with a button at the foot that collapses
  them to icons (and back). `default_expanded` sets the starting state,
  `expanded` takes a `Signal<bool>` for an app that remembers the choice, and
  `collapsible: false` removes the button. `Strings` gains
  `collapse_navigation` and `expand_navigation`. Rails used to be icons only, so
  pass `default_expanded: false` to keep that look.
- `--g3-toast-top` and `--g3-toast-bottom`: where a top or bottom toast sits. An
  app with a tab bar or other chrome along an edge sets one so its toasts clear
  it instead of covering it. Unset, a toast keeps its place: `1rem` in from the
  edge, or the safe area when that is larger.

### Fixed

- A touch swipe on a `SwipeItem` no longer snaps back after its first frame. A
  touch starts out captured by whatever the finger pressed, and the row taking
  capture over fired a `lostpointercapture` that was read as a release. Only the
  row losing its own capture ends a gesture now.
- A `Header` toolbar stays centred on a wide shell. The single-row header used
  `auto` columns for the start and end slots, so a wide end (a search box) pushed
  the segmented control off-centre. The start slot and title now share one
  column, mirrored by the end slot's, via a new `g3-header-lead` wrapper.

## [0.4.4] - 2026-09-28

### Fixed

- A phone's bottom tab bar no longer vanishes while a routed sheet rises
  over it or falls away. `TabLayout` now carries g3-route-transitions'
  `ROUTE_TRANSITION_PAGE_FRAME_CLASS`, so the layout, bar included, is what
  dims under the sheet. The `transitions` feature requires
  g3-route-transitions 0.4.3.

## [0.4.3] - 2026-09-28

### Changed

- The `transitions` feature requires g3-route-transitions 0.4.2, whose
  navigation no longer hangs on a page the browser does not paint.

### Fixed

- A tappable row inside a `SwipeItem` (an `Item` with `onclick`, a `Card`
  with `onclick`) opens again when tapped. The swipe script captured the
  pointer on every press, so the release, and the click after it, landed on
  the row instead of the control under the finger. It now captures once the
  pointer moves past the tap slop.
- `AppWrapper` renders its stylesheet `document::Link` on the web client too.
  Rendering it only on native builds meant a fullstack server wrote one more
  head-element hydration entry than the wasm client read, so every later entry
  was off by one and each page load logged `Error deserializing data: ...
  expected string` for the first `ErrorBoundary` (every `Content`).

## [0.4.2] - 2026-09-24

### Added

- `ReorderList` lays out grid cells as well as rows (`layout:
  ReorderLayout::Grid`): a dragged cell steps into the next slot, which may be
  at the other end of the row above or below.

### Changed

- Swipe rows, reorder lists, star ratings and the clock face now follow the
  pointer in the page itself and report only what the gesture decided. On
  native renderers every Rust event handler is a round trip that blocks the
  WebView, so a drag handled in Rust lagged the finger, badly on Android.
- A dropped reorder item glides from the pointer into its slot, and a
  cancelled drag glides back, instead of jumping.
- A shelf dragged with a mouse coasts to a stop at the speed it was let go,
  and a wheel eases it along; neither snaps to an item. Snapping is now for
  touch alone, where it is mandatory so a fling lands on an item in one
  motion.

### Fixed

- A dragged reorder item trailed behind the pointer: it kept the list's
  transform transition, whose rule outranked its own.
- `AppWrapper` adds `viewport-fit=cover` to the viewport, without which a
  WebView reports every safe-area inset as 0 and Android 15's edge-to-edge
  status bar covers the header.

## [0.4.1] - 2026-09-22

### Fixed

- A dark theme painted a near-white page behind the app and flashed near-white
  through every route transition. The theme is applied inline on the shell,
  but `g3-route-transitions` paints `html, body` from `--route-transition-bg`,
  which g3-ui maps to `--g3-color-bg`, and every `::view-transition-*`
  pseudo-element is a child of `:root` and resolves that variable there too.
  Both therefore took the stylesheet's light default no matter which theme was
  active. `AppWrapper` now mirrors the active theme's page background and
  `color-scheme` onto the document element, so the canvas and every transition
  snapshot match the theme. A nested `AppWrapper`, such as a demo frame inside
  a gallery, leaves the document element to the outermost one.
- A navigation rail is now the persistent route-transition chrome that
  `AdaptiveNav` and `NavRail` always documented it to be. The class was never
  applied, so the rail sat inside the base region: a routed sheet covered it
  and it popped back when the transition ended. `NavRail` is persistent at
  every width and `AdaptiveNav` only on wide shells, so a phone's bottom bar
  still rises under a sheet. Needs the `transitions` feature.

## [0.4.0] - 2026-09-21

0.4 reworks the public API for use as a general-purpose library. Most
components are renamed, several are split, and the stylesheet moves into a
cascade layer. The README has a table of the most common renames.

### Removed

- **Breaking:** the `G3`-prefixed aliases. Use the unprefixed names; import
  one under an alias if it collides with a local name.
- **Breaking:** `g3_ui::prelude` no longer re-exports `dioxus::prelude`.
- **Breaking:** the `*_styles.rs` class-name constants. Class names are
  internal; style components through their `class` prop, `data-state`, and
  ARIA attributes.
- **Breaking:** `SheetButton` (use `InfoButton { sheet, .. }`), `ItemKind`
  (an `Item` now infers its element from its props), `RefresherState`,
  `can_refresh`, and `Card`'s `RightSlot` and `top_margin`.
- **Breaking:** `InputType`'s `Date`, `Time`, `DateTime`, and `Month`. They
  opened the browser's own picker, which ignores the mode and the theme. Use
  `DatePicker` and `TimePicker`, which also carry a typed value instead of a
  string; a date and a time field side by side cover `datetime-local`.

### Fixed

- Every documentation example compiles. They were `rust,ignore`, so nothing
  checked them against the API, and 0.4 renamed half of it. Each now carries
  hidden scaffolding - the imports, a wrapper, and stand-ins for the names it
  invents - so it builds as a doctest while the rendered page shows only the
  example. The one exception is the route-transitions snippet in the README,
  which needs the optional `transitions` feature and its crate.
- Package only the crate's own root files. The `include` patterns were
  unanchored, so `deploy/README.md` shipped in the crate.
- The stylesheet names its layer order (`theme, base, g3, components,
  utilities`), so Tailwind's reset no longer flattens the components.
- `RadioGroup` and `AccordionGroup` follow a new `value` signal passed on a
  later render.
- An `Item` with controls in `end` keeps them out of its own button, so no
  button is nested in another.
- Cards in a `Stack` or `Grid` are spaced by its gap alone; a card's own
  margin no longer adds to it.
- `Rating` stars shrink to fit a narrow column, and a press still lands on
  the star under it.
- A `SwipeItem` holds content of any height and collapses from that height
  when dismissed. A vertical scroll no longer runs on under a sideways drag,
  and with `mouse_swipe: false` its actions button shows on hover.
- Rows in a `ReorderList` are separated like any other list's rows.
- A `Badge` with an `aria_label` keeps an icon beside its text, and `Avatar`
  initials skip leading punctuation, so "@ada" reads "A".
- A `RouteTransitionPage` inside a `TabLayout` fills the space beside the
  navigation.

### Changed

- **Breaking:** `to` and `BackButton`'s `default_to` take a `Destination`
  rather than an `Option<NavigationTarget>`, so a route goes straight in -
  `Item { label: "Profile", to: Route::Profile {} }` - the way Dioxus's own
  `Link` takes one. That form is what the documentation always showed, but it
  did not compile: Dioxus converts into an optional prop only for
  `Option<String>`, so every other caller had to spell out
  `NavigationTarget::from(..)`.
- A dismissed `SwipeItem` leaves by the row's own width instead of a fixed
  430px, so a wide desktop row no longer stops partway across.
- A `Searchbar` in a `Header`'s `toolbar` keeps the room a field needs from
  the header's edges. A segmented strip still sits flush, as it should.
- `BottomSheet`, `SideSheet`, and `NavigationDrawer` take `padding`, the
  same way `Content` does, so a drawer whose rows are its navigation can run
  them to its edges.
- The playground's two showcases are coherent mini apps. `DemoApp` gives each
  tab one job - a feed that refreshes, a booking form, an edge-to-edge inbox,
  and a settings page - and puts the segmented control and the searchbar in
  the header where they belong. `RouteTransitions` is a listening app whose
  every screen says which transition brought it in.
- **Breaking:** renamed components:
  - `Body` → `Content`, with `loading` and `error` fallbacks.
  - `Navbar` → `TabLayout`.
  - `Field` → `Input` and `TextArea`.
  - `Line` → `Divider`.
  - `ItemDivider` → `ListHeader`.
  - `FabContainer` → `FabMenu`.
- **Breaking:** `Sheet` is split by placement. `BottomSheet` rises from the
  bottom and supports `detents`. `SideSheet` takes a logical `SheetEdge`
  and a `SideSheetBehavior` of `Overlay`, `Push`, or `Reveal`.
  `NavigationDrawer` replaces the `Menu` side-sheet type; it is persistent
  navigation, not a dialog.
- **Breaking:** `NavbarTabBar` and `NavbarTab` are replaced by
  `AdaptiveNav`, which is a bottom bar on phones and a rail on wide shells,
  the fixed forms `NavBar` and `NavRail`, and `NavItem`. The old
  `visibility: RailOnly` is `AdaptiveNav { compact: AdaptiveNavCompact::Hidden }`,
  and `desktop_placement: Bottom` is `group: NavItemGroup::Secondary`.
  `NavItem` takes `to` or `href` and marks the current item with
  `aria-current`.
- **Breaking:** `Card`'s `inset: bool` is now `variant: CardVariant`:
  `Raised` (the default, with a shadow), `Flat` (a border and no shadow), or
  `Filled` (a tinted surface, the old `inset`).
- **Breaking:** `List`'s `inset: bool` is now `variant: ListVariant`:
  `EdgeToEdge` (the default) or a rounded group drawn like a card:
  `Raised` (the old `inset: true`), `Flat`, or `Filled`.
- **Breaking:** `SwipeItem`'s `behavior` is split into `start_behavior` and
  `end_behavior`, so each edge can reveal, activate, or dismiss on its own.
  Revealed actions are as wide as their buttons, and pressing one closes
  the row.
- **Breaking:** `Theme::warning` defaults to yellow (`#f5b400`) instead of
  orange, with a new `on_warning` field for text drawn on it. Warning text
  and outline buttons darken it so it stays readable.
- **Breaking:** consistent prop names across components:
  - `is_open` → `open`.
  - `active` and `index` → `value`.
  - `Button`'s `style: ButtonStyle` → `fill: ButtonFill`.
  - `disable_text_selection` → `text_selection`.
  - `FabSize::Normal` → `FabSize::Regular`.
  - `SwipeState::full` → `committed`.
- **Breaking:** color variants share one `Color` enum (`Accent`,
  `Neutral`, `Success`, `Warning`, `Danger`) across `Button`, `Badge`,
  `Toast`, `MenuItem`, `SwipeAction`, and `Text`.
- **Breaking:** `Select`, `RadioGroup`/`Radio`, `SegmentGroup`/`SegmentButton`,
  and `AccordionGroup` are generic over their value type instead of using
  strings or indexes.
- **Breaking:** value signals are optional. Without one, a component keeps
  its own state. Change callbacks receive the new value (`EventHandler<T>`),
  not a DOM event.
- **Breaking:** `Theme` fields are renamed to match their tokens: `focused` →
  `accent`, `card_border` → `border`, and `label_secondary` →
  `text_tertiary`. `label_primary` and `card_inset` are removed. New fields
  are `on_accent`, `surface`, `control`, `success`, `warning`, and `danger`.
  `with_focused` is now `with_accent`.
- **Breaking:** CSS custom properties use a `--g3-` prefix
  (`--g3-color-accent`, `--g3-transition-normal`, `--g3-nav-rail-width`).
- **Breaking:** the stylesheet is in the `g3` cascade layer and no longer uses
  `!important`, so any unlayered app rule overrides it. Component state is
  exposed through `data-state` and ARIA attributes rather than modifier
  classes. Overlays use a shared z-index scale (`--g3-z-*`).
- **Breaking:** `ConfirmModal`'s `on_confirm` is an `EventHandler<()>`, and
  the modal is an `alertdialog`.
- `Card` is a single stretched link or button when it has `onclick`, `to`,
  or `href`, so controls inside it stay separately focusable.
- `Chip` renders a plain `span` unless it is pressable.
- `Button`, `FabButton`, and `Input` pass other HTML attributes through to
  their element.
- Changing `AppWrapper`'s or `ThemeProvider`'s `mode` now updates the
  subtree.
- The `transitions` feature now depends on `g3-route-transitions` 0.4 and
  uses its region vocabulary. `AppWrapper` marks the shell with
  `ROUTE_TRANSITION_OVERLAY_REGION_CLASS` and loads `RouteTransitionStyles`.
  `TabLayout` marks itself with `ROUTE_TRANSITION_BASE_REGION_CLASS`.
- **Breaking:** renamed `AppWrapper`'s `route_transition_root` prop to
  `route_transition_overlay`. "Root" now names a route layer
  (`layer = stack_root`) in `g3-route-transitions`, and this prop controls
  the overlay region.
- The minimum supported Rust version is 1.88.

### Added

- `DatePicker` and `TimePicker`: form fields that open an iOS wheel picker
  or a Material calendar or clock dialog, chosen by `PickerStyle`. Both also
  open in a popover anchored to the field, which becomes a sheet on phones.
  The Material time dialog has a typing mode.
- `Calendar`: a month grid for picking a date, usable on its own. Arrow keys
  move by day, Home and End reach the ends of the week, and Page Up and Page
  Down change month or year; the title opens a year list.
- `CalendarDate` and `TimeOfDay` carry the values, parsing from and printing
  as ISO 8601, with `today()`, `now()`, and calendar arithmetic. `HourCycle`
  picks a 12- or 24-hour clock.
- `Strings` gained month and weekday names, the first day of the week, AM and
  PM, and the picker labels.
- `use_toast`, `use_alert`, and `use_action_sheet` open overlays from code.
  `AppWrapper` hosts them. Alerts and action sheets return a future that
  resolves to the user's answer.
- New components:
  - Overlays: `Alert`, `ActionSheet`, `Popover`, and `Menu`/`MenuItem`.
  - Navigation: `Tabs`/`TabList`/`Tab`/`TabPanel` and a router-aware
    `BackButton`.
  - Forms: `Range`, `Stepper`, and `Searchbar`.
  - Content and layout: `Text`, `Img`, `Tooltip`, `Stack`, and `Grid`.
  - Feedback: `InfiniteScroll`.
- `Theme::system()` and `Theme::adaptive(light, dark)` follow the operating
  system's color scheme through CSS `light-dark()`.
- `Strings` holds every built-in label, for translation.
- `use_theme`, `use_strings`, and `use_component_mode` read the values in
  effect.
- `BottomSheet` takes `backdrop_detent`: below that detent the page stays
  visible and usable. Detents are fractions of the app's height, so `1.0`
  fills it; they were fractions of the browser window. Detents can change
  while the sheet is mounted.
- `Content` takes `width: ContentWidth` (`Full`, `Readable` at 40rem, `Wide`
  at 60rem) to narrow its children on wide shells while the scrollbar stays at the page
  edge, and `on_refresh`/`refreshing` for pull to refresh.
- `Select` takes `width: SelectWidth`: `Fill` (the default), `Fit` to its
  chosen option, or a fixed `Sm`, `Md`, or `Lg`.
- Popovers, menus, and `Select` lists flip to the other side of their
  trigger when they would run past the edge of the app.
- `Grid` takes `wide_columns` and `wide_gap` for shells `48rem` and wider.
- Scrollable `SegmentGroup`s scroll by mouse drag and wheel as well as
  touch, fade the edge that has more buttons, and keep the selected button in
  view.
- `Button` takes `loading`, `button_type`, `to`, `href`, `new_tab`, `start`,
  and `end`.
- `Input` takes `clearable`, `start`, `end`, and `debounce_ms`, and supports
  date and time types.
- `SwipeItem` works with a mouse and the keyboard, and has a "Show actions"
  button for assistive technology.
- `Modal` takes a `role` (`ModalRole`) and `size` (`ModalSize`).
- `Toast` takes an `action`, `closable`, and `ToastDuration::Persistent`.
- Sheets, modals, and popovers trap focus, close on Escape, restore focus
  when they close, and lock page scrolling while open.
- Arrow keys move between radios, segments, and tabs.
- Every public item is documented, and docs.rs builds with the
  `transitions` feature.
- `Table`: a data table in a focusable, scrollable region, with an optional
  sticky first column. Cells take a `Color` and a muted tone.
- `ReorderList`, `ReorderItem`, and `ReorderHandle`: rows reordered by
  dragging the handle, or with the arrow keys, announced to screen readers.
- `Divider` takes a `label`, drawn between two rules, as in "or continue
  with email".
- `Card` takes `start`, content before the title, such as an avatar.
- `Item` takes `wrap`, which lets its label and description wrap instead of
  being cut short.
- `ToastOptions::replace` shows a toast at once, in place of the one showing
  and any waiting.
- `Color::as_str` is public, for styling your own elements by color.

### Fixed

- Sheets animate in and out over 0.5s on a softer curve instead of 0.25s,
  which read as popping in. The side sheet backdrop fades instead of sliding
  in with the sheet.
- A `BottomSheet` with detents slides in instead of appearing at the end
  of its entrance: the rules sizing it also delayed it becoming visible. It
  slides in at its resting height, and later detent changes still animate.
- A popover shown as a bottom sheet on a phone slides and fades on the
  sheet timing.
- An `AppWrapper` with `layout: false` is still the container its wide
  layout rules measure, so a `Select` in such a page opens as a menu on wide
  screens instead of a full-width sheet.
- A swipe released outside its row finishes instead of leaving the row
  stuck mid-drag.
- Accordion panels open without a jump: the padding no longer snaps in
  before the height animates.
- Wide `Content` shows a thin scrollbar without arrow buttons.
- A `Refresher` pull released outside the refresher, or outside the
  window, lets go instead of staying pulled. The refresher fills its scroll
  area, so a pull can start below short content, and it no longer becomes
  the containing block for sheets inside it.
- Neutral outline buttons, such as `ConfirmModal`'s Cancel, use the border
  color instead of a solid text-colored outline.

- The desktop rail no longer dims and scales with the page when a routed
  sheet opens, and the sheet no longer leaves an empty rail-width gap. With
  the `transitions` feature, the rail is route-transition persistent chrome,
  which stays in place above the rising sheet.
- `SideSheet` push and reveal and `NavigationDrawer` resize the page even
  when `AppWrapper` has `layout: false`.
- Generated element ids are unique, so labels, descriptions, and
  accordion panels no longer collide when a component is used twice.

### Accessibility

Every playground demo passes an axe-core audit in both modes.

- Toasts pause their timer while the pointer is over them or focus is
  inside, and a toast with an action defaults to the long duration.
- A loading `Button` stays focusable: it is `aria-disabled` and busy
  rather than `disabled`, so pressing it does not drop focus to the page.
  Its spinner is no longer a second live region.
- Links that open a new tab say so to screen readers.
- A `SwipeItem` inside a `List` is the list item; the row inside it no
  longer claims to be another one.
- `Card`, `AccordionItem`, and `ListHeader` take `heading_level`, and
  default to `h2` instead of `h3` so a page's outline does not skip a
  level.
- `NavItem`s keep their names in a rail, where the visible label is
  hidden.
- `Menu` and `Popover` set `aria-haspopup`, `aria-expanded`, and
  `aria-controls` on their trigger. Menus and `Select` lists jump to the
  next item starting with a typed letter, and `Select` opens with the
  arrow keys.
- `Stepper` supports Home, End, PageUp, and PageDown.
- `Tooltip` describes its trigger automatically, stays up while hovered,
  and hides on Escape.
- `Badge` takes an `aria_label` for counts that need context.
- The pull-to-refresh prompts are no longer announced on every movement;
  only the refresh is.
- `Content`'s scroll area can take keyboard focus, so a page with nothing
  focusable can still be scrolled from the keyboard.
- Fields, checkboxes, radios, and steppers use a new
  `--g3-color-control-border` with at least 3:1 contrast. The dark preset's
  accent and danger colors meet 4.5:1 as text, and its fills carry dark
  text (`on_accent` is `#04162b`).
- Focus rings for ranges, steppers, and chips; Windows High Contrast
  support; reduced motion is respected when segments scroll.

### Documentation

- The README covers the 0.4 API, overlays opened from code, styling, and
  upgrading from 0.3.
- The route-transition section lists the region each component provides,
  where to add `RouteTransitionPage`, and the layout rules for sheet routes,
  segmented screens, and nested wrappers.

## [0.3.0] - 2026-09-13

### Added

- `--g3-sheet-max-height` sets how tall a bottom sheet's content may grow. It
  defaults to the existing cap, `min(50dvh, 26rem)`, or `min(70dvh, 30rem)` on
  wide shells. Set it from the sheet's `class` to size one sheet; overriding
  the cap with a selector had to out-rank g3-ui's own rule, and because
  `g3-ui.css` loads after an app's stylesheet, an equal-weight override lost.
- `Sheet` takes a `backdrop: SheetBackdrop`. `Dismiss`, the default, keeps the
  current dimming scrim that closes the sheet when tapped. `None` renders no
  scrim, for a sheet over a page that is still in use: the page stays visible,
  interactive and scrollable, the sheet is no longer announced as modal, and a
  bottom sheet closes only by dragging its handle.
- Every open dismissible sheet renders a hidden `[data-g3-sheet-dismiss]`
  control, and `open_sheet_count()` reports how many are open. Together they let
  an app close the topmost sheet from Android Back or any other app-level path
  without depending on the backdrop, which a `SheetBackdrop::None` sheet does
  not have. The count is reactive and includes sheets whose `is_open` signal a
  page keeps to itself; persistent `Menu` side sheets are not counted.

### Fixed

- Bottom sheet content taller than the cap now scrolls instead of being cut
  off. The content box is a flex column, so an inset `List` or other child that
  clips its overflow shrank to fit the cap: its last rows were hidden inside it
  and the sheet had nothing to scroll. Direct children of the content box no
  longer shrink.
- Cards nested inside another card or placed on a bottom sheet now receive a
  theme-derived contrasting surface automatically. The tint uses the shared
  text and card color tokens, so it darkens light themes and lightens dark
  themes without consumer-specific selectors.
- The sheet backdrop no longer dismisses on `pointerdown`, only on `click`.
  Closing on the press unmounted the scrim before the press completed, so the
  browser delivered the click to whatever the sheet had been covering: tapping
  the backdrop to dismiss a sheet also activated the control underneath it.

## [0.2.0] - 2026-09-08

### Added

- Every playground demo now has a stable `/components/:slug` URL, and a
  `/transitions` showcase demonstrates route pushes, full-screen covers, fades, segmented
  filmstrips, and morphs with the actual g3-ui app components.
- `AppWrapper::route_transition_root` lets documentation shells and other
  non-navigating outer wrappers opt out of the cover snapshot while a nested
  real app continues to use route transitions.
- `ComponentMode` now derives `Debug`, `Eq`, and `Hash`. Without `Debug` a
  consumer cannot print the mode or use it in `assert_eq!`, which makes an
  app-level setting that stores the mode awkward to test.

### Changed

- **Breaking (CSS):** drop the Tailwind dependency. Components emitted plain
  Tailwind utilities, so `assets/g3-ui.css` alone was never enough - a consumer
  had to run Tailwind over g3-ui's own source to get working components, which
  the README never said, and `fill-gray`/`text-focused` only ever existed in the
  playground's `@theme`, so no consumer could get them at all. Every class is
  now defined in `g3-ui.css` and namespaced `g3-`; the `info-btn*` and
  `selected` classes are renamed `g3-info-btn*` and `g3-card-selected`. Link
  `g3-ui.css` and nothing else.

### Fixed

- Ship the styles the playground asks for. `tailwind_output` wrote a stylesheet
  that `[web.resource] style` linked as a bare `<link>` rather than a bundled
  asset, so `dx bundle` never copied it: the deployed site requested
  `/assets/tailwind.css`, nginx's `try_files` answered with `index.html`, and
  `nosniff` made the browser refuse it. The playground had been running without
  Tailwind the whole time, which is how the gap stayed invisible.
- Restore `Fab` positioning. `fab.rs` hardcoded Tailwind classes instead of the
  `g3-fab-vertical-*`/`g3-fab-horizontal-*` constants beside it, whose rules
  already existed, so with no Tailwind the container got no offsets at all and
  fell wherever flow put it.
- Stop `Spinner` printing its screen-reader label on screen. The label used a
  bare `sr-only` class that nothing defined, so "Loading" rendered as visible
  text next to the spinner. `g3-sr-only` now hides it while keeping it in the
  accessibility tree.
- Keep the `Select` chevron from being squeezed by a long value; `shrink-0` was
  a Tailwind class that never applied.
- Stop the iOS `Header` from swallowing the overlays inside it. `.g3-header-ios`
  carried a `backdrop-filter` over a fully opaque `--color-card` background, so
  the blur was invisible but still made the header the containing block for
  every `position: fixed` descendant. A `Select` in a header slot rendered its
  sheet against the bottom of the header instead of the viewport. The other
  translucent iOS surfaces keep their blur; they pair it with a `color-mix`
  background and hold no fixed children.
- Stop a push or reveal side sheet trapping the app shell's overlays. The
  content beside such a sheet was given `translate: 0 0` whenever the sheet
  merely existed, open or not, which made it the containing block for every
  `Select` sheet, modal, and toast in the app. The closed state now leaves
  `translate` unset; `none` interpolates as zero, so the push animation is
  unchanged.
- Paint a sheet that mounts open as open, instead of painting one closed frame
  and animating it in. `presented_open` waited on a `requestAnimationFrame`
  round trip regardless of the sheet's initial state, so a persistent `Menu`
  rail slid in on every load and shifted the page beside it. A sheet that
  mounts closed is unchanged and still animates when it is opened.
- Open sheets without a round trip to JavaScript. The entrance was a CSS
  transition, which only runs once its start value has been painted - never true
  for a sheet inserted on open - so the component asked JS for a
  `requestAnimationFrame` through `document::eval` and waited for the answer
  before anything moved. That also meant a sheet opened in a background tab or a
  minimised window, where frame callbacks are paused, stayed parked closed. The
  entrance is now a keyframe animation, which needs no painted start value: it
  runs on the frame the class lands. `SHEET_PRESENT_SCRIPT` and the present
  signal are gone, leaving the drag handle as the component's only `eval`. The
  exit is still a transition, which is sound because the open state has been
  painted by then, and `reveal` side sheets - which do not move - are excluded.
- Link the library stylesheet once on the web. `AppWrapper` linked it at runtime
  as well as through `with_static_head(true)`, so a web build requested and
  parsed `g3-ui.css` twice. The runtime link now applies only to desktop and
  mobile, which have no build-time head to write into.
- Keep the playground's sticky header pinned once a demo is taller than the
  window. `.playground-root` set only `min-height`, so the `height: 100%` chain
  below it resolved to `auto`: `.playground-main` never became the scroller,
  the document scrolled instead, and the header - sticky inside the
  `overflow: hidden` page rather than to the viewport - scrolled away with it.
- Open the playground's component drawer with the page on a wide shell, where
  it is a persistent `Menu` rail that reserves its own space. It is read from
  the media query during the first render rather than a round trip later, so
  the rail is laid out rather than animated in, and a phone - where the drawer
  is a dismissible `Overlay` - never flashes it open.

## [0.1.0] - 2026-09-06

Initial release.

- Fix the responsive `Navbar` rail layout when the `transitions` feature is enabled.
- Add `NavbarTabDesktopPlacement` for grouping profile/settings tabs at the bottom of the desktop rail.
- Place header toolbars inline with the title and actions on wide app shells.
- Keep Material header tab indicators flush with the header's bottom edge on wide shells, matching compact ones. The wide-shell bottom inset is iOS-only, whose pill sits deliberately clear of the edge.
- Keep compact desktop headers on the two-row layout so titles remain readable and iOS segments retain bottom spacing.
- Add Mobile and Desktop viewport modes with compact- and wide-shell previews to every playground demo, selected from the header beside the design-language toggle.
- Add typed overlay, push, reveal, and persistent menu side-sheet behaviors for both left and right placements.
- Make sheet backdrops fill and dim the complete app shell, dismiss immediately from mouse/touch input, and keep contained playground demos from locking the outer page scroll.
- Make the site-wide playground drawer a persistent left menu on wide shells, falling back to a dismissible overlay once the playground page itself is phone width, keep that rail open when a demo is picked while still dismissing the phone overlay, and prevent placement classes from constraining backdrop coverage.
- Keep push sheets dimmed and dismissible at every width, add flat menus that resize rather than clip the page, and cast reveal elevation from the moving page onto the sheet.
- Keep pages scrollable beside menus, use square menu edges, and align push and overlay scrim opacity.
- Center desktop demo/source surfaces and flatten the playground component drawer styling.
- Simplify shell labels and use a persistent menu-style playground drawer.
- Give wide app shells compact floating bottom sheets, aligned select menus, centred toasts, and roomier modal dialogs.
- Update the full app demo to show secondary navigation at the bottom of the desktop rail.
- Separate menu side sheets from the page they sit beside with a hairline edge and a soft shadow, so a flush header no longer reads as one surface.
- Put each playground demo's controls above its preview so the case is set up before it is read, and keep a wide control group inside the card instead of spilling out of it.
- Make mode and theme switchable at runtime: `G3Mode` now carries a `Signal<ComponentMode>` and the ambient theme is published as a `Signal<Theme>`, so changing either re-renders components that are already mounted. Previously both were read once per component and never again, and `AppWrapper` read its own published value back instead of an outer one. **Breaking:** `G3Mode.mode` changed type; construct it from a signal.
- Add `use_ambient_theme` for reading the theme an enclosing `AppWrapper` or `G3ThemeProvider` set.
- Replace the JavaScript first-paint guard with `AssetOptions::css().with_static_head(true)`, which puts the stylesheet `<link>` in the document head at build time and lets the browser block first paint on it. The old guard hid the shell behind `visibility: hidden` and `transition: none !important` until a polled round trip reported the stylesheet had applied; when that round trip never completed the guard never lifted, which left every transition in the app dead - swipe rows snapped back instead of animating. `AppWrapper` still links the stylesheet at runtime as well, because desktop and mobile bundles only collect assets something links at runtime - a statically-headed asset alone never reaches them. **Breaking:** `G3PreloadStyle` and the `g3-preload` class are gone.
- Stop the swipe action color bleeding through as a hairline along the bottom of the last swipeable row: the dragged content composites separately from the actions beneath it, and on a fractionally-tall row the two rasterize to different device pixels. Rows above the last were only ever covered by their own divider.
- Hold a swiped row's action color underneath until the row has slid back over it. The row reported itself closed the instant the drag was released, which hid the actions immediately and left the row animating home across bare card.
- Link the playground stylesheet into the head at build time. Loading it at runtime left a window where the library stylesheet had applied but the playground's had not, so the device frame rendered unstyled while the app booted. The page background during that window is white, so it reads as the browser's own blank page rather than a color of its own.
- Drop the compact-shell/wide-shell chips above each playground preview; the header toggle already names the width.
- 25 mobile-first components with iOS and Material Design variants of each.
- Configurable `Theme` of 17 CSS custom-property tokens, with built-in light
  and dark themes.
- Optional `transitions` feature integrating `g3-route-transitions`.
- Safe-area insets and `prefers-reduced-motion` handled in the stylesheet.
