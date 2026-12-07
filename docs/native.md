# g3-ui on Dioxus Native

The `native-blitz` branch works towards g3-ui rendering on Dioxus Native
(the Blitz engine) from the same RSX and the same `g3-ui.css` that drive the
web and web view builds. The web view stays the default renderer; native
becomes a `native` cargo feature. The engine side lives in the
[Gateway3B/blitz](https://github.com/Gateway3B/blitz) fork, branch `g3`: its
`G3-ROADMAP.md` is the plan for the whole effort, and its rule is that valid
CSS a browser renders gets fixed in the engine, not worked around here.

## Where it stands (2026-12-06)

![The gallery in a Dioxus Native window on Windows](media/native-gallery-windows.png)

- **It runs.** `native/` is a small crate with the playground demos in a
  Dioxus Native window (`cargo run --release --features native` there; the
  picture above) and the same demos mounted headlessly for tests and for
  rendering to images. Nothing in the library had to change for that.
- **First paint.** Each of the 50 demos in both modes, 100 pages, rendered at
  390x844 by Chrome (from the static pages `examples/ssr_gallery.rs` writes)
  and by Dioxus Native (the mounted components): 92 pages match (under 0.5%
  of 4px cells differ), 6 are close (under 2%) and 2 are off (under 10%); the
  mean difference is 0.2%. That is at a scale factor of 1. At 2x the mean is
  higher because the two engines round `line-height: normal` differently
  (tracked in the Blitz roadmap).
- **What was needed in the engine to get there:** container queries, `:has()`,
  CSS-styled inline SVG, `text-overflow`, border-box buttons and the 13.33px
  control font in the UA stylesheet, baselines for text inputs and for inline
  boxes inside flex items, and transforms in client rects.
- **Behaviour without script.** `native/tests/behaviour.rs` mounts demos and
  acts on them: every demo mounts, and segments, checkboxes, toggles,
  accordions, tabs and typing in an input work as they are, because their
  handlers are Rust.
- **Overlays.** A bottom sheet opens in the top layer over the page with its
  backdrop, takes the pointer, takes keyboard focus and keeps Tab inside,
  closes on Escape or a tap on the backdrop, and gives focus back to the
  button that opened it. That is `layers.js` and `focus.js` in Rust
  (`src/native/`), on the popover top layer the Blitz fork now has.
  The layer stays inside an app that does not fill the window, as the
  gallery's device previews do not.
  `cargo run --release --bin render -- out --filter bottomsheet --click
  ".g3-content .g3-btn"` in `native/` paints a page after a click.
- **Menus, popovers and selects.** The panel opens under its trigger at the
  trigger's start edge, flips above or to the other edge when there is no
  room, is capped to the room there is, and follows its trigger when the
  window resizes or the page scrolls; a select's list is a bottom sheet in a
  phone-width app and a dropdown as wide as its field in a wider one. The
  trigger gets `aria-haspopup`, `aria-expanded` and `aria-controls`. That is
  `popover.js` in Rust (`src/native/place.rs`).
- **Known differences left:** a table narrower than its columns reports its
  container's width, and SVG shapes report no client rect.
- **Gestures.** A bottom sheet follows a drag on its handle, settles on the
  nearest detent or closes, and a tap on the handle steps through the
  detents: `sheet.js` in Rust (`src/native/sheet.rs`), the first gesture and
  the pattern for the rest. A horizontal touch swipe across `Tabs` selects
  the adjacent tab (`tabs.js`, `src/native/tabs.rs`), and a pull from the
  top of a page follows the finger and refreshes past the threshold
  (`refresher.js`, `src/native/refresher.rs`).
- **Images and tooltips.** `Img` marks its wrapper loaded or failed from the
  image's own `load` and `error` events, which the Blitz fork now fires, and
  a tooltip is linked to its trigger with `aria-describedby`. An app that
  disables the renderer's default features needs `image-formats` to decode
  PNG, JPEG, GIF and WebP.
- **The `native` feature** does this so far: `AppWrapper` inlines the
  stylesheet (there is no asset server to link it from), sets the theme's
  page color and scheme on the root element, and gives the library a handle
  on the document; the shell's and `LayoutScope`'s width class comes from the
  renderer's resize event instead of `responsive.js`; overlays use the top
  layer, the focus rules and the placement above; and the three one-line `eval` calls
  (calendar focus, year list scrolling, restoring a refused keystroke) go to
  the document directly.
- **Android.** `native/` builds as a NativeActivity with
  `dx build --android --renderer native --target armv7-linux-androideabi`
  (its `Dioxus.toml` and `MainActivity.kt.hbs`) and runs on a Galaxy Tab A
  (Android 11, Mali-G71): the gallery draws, lists scroll and fling under a
  finger, sheets, selects and toggles animate, without flicker (list
  separators used to vanish and shimmer; fixed in the engine). Lists scroll
  at 60 frames a second there and toggle and sheet transitions at about 50;
  the numbers and what is in the way are in
  [native-performance.md](native-performance.md).
- **Not compared with Chrome yet:** open overlays. The parity pages are
  static, so the comparison stops at first paint; the pictures of open
  sheets, menus and selects were checked by eye.
- **Infinite scroll.** The sentinel is stretched by its threshold towards
  the list and its `onvisible`, which the Blitz fork now fires, asks for the
  next page (`infinite_scroll.js`, `src/native/infinite.rs`).
- **Android, as a platform (checked on the emulator, 2026-12-06).** Every
  gallery page draws and works on an Android 15 emulator shaped like the
  tablet. What Android's `NativeActivity` leaves out, Blitz now supplies
  through its activity (`blitz-shell/android/MainActivity.kt` in the fork,
  copied here as `native/MainActivity.kt.hbs`):
  - The app draws edge to edge. A page with `viewport-fit=cover`, which
    `AppWrapper` asks for, is told where the system's bars are through
    `env(safe-area-inset-*)`; any other page is kept clear of them.
  - The soft keyboard types: the activity gives it an input connection, so
    composing, suggestions and corrections work, not only key events. While
    the keyboard is open the page fits above it, and a focused field is
    scrolled into view above it.
  - Android's Back closes the open sheet, dialog or menu. With none open, the
    app goes to the background.
  - Rotation relays the page out and keeps its state.
- **Since found on the emulator and fixed in the engine:**
  - Range sliders draw and drag. Their track, fill and thumb are styled by
    the slider pseudo-elements pages already write.
  - A box with a `z-index` stays inside the scroll box or `overflow: hidden`
    box it is in: the sticky first column of a table used to hang out below
    it.
  - An image served through a redirect loads.
  - Images load over HTTPS on Android (rustls instead of OpenSSL).
  - A slider or checkbox pressed with a finger shows no focus ring
    (`:focus-visible`).
- **Picker wheels.** The rows tilt away from the middle and fade, from the
  stylesheet's scroll-driven animation (`animation-timeline: view()`) and 3D
  transforms, which the engine now runs. A flick or drag comes to rest on a
  row: the engine follows `scroll-snap-type` and `scroll-snap-align`, gliding
  from the finger's speed onto the row nearest where the fling would have
  stopped. A column opens on its value, scrolls to a value the app sets, and
  reports the row it settles on, skipping disabled rows (`wheel.js`,
  `src/native/wheel.rs`). Dragging a column with a mouse, as the script lets
  a desktop browser do, is not ported.
- **Swipe rows.** A row follows a sideways finger past a 10px slop, then
  rests open on its buttons, activates, or leaves and collapses, with the
  script's widths, thresholds and elastic pull; a held row reports a long
  press after 500ms, and the keyboard and the actions button open and close
  it (`swipe.js`, `src/native/swipe.rs`). Right-to-left rows and the stand-in
  toast an activate swipe shows ahead of the app's own are not ported.
- **Horizontal strips.** A finger pans and snaps a scrollable segment, tab
  list or shelf natively; the port marks the ends with more past them (which
  the stylesheet fades), slides a scrollable segment's indicator under its
  selected button, and keeps the selected item in view (`hscroll.js`,
  `src/native/strip.rs`). A mouse drag and a vertical wheel over a strip are
  not ported.
- **Rating and clock.** A press picks the star or the dial value under the
  finger and a drag follows it, by whole or half stars, or by hours (on a
  24-hour dial the inner ring for 13 to 23 and 0) and minutes (`rating.js` and `clock.js`,
  `src/native/rating.rs` and `src/native/clock.rs`).
- **Reorder.** A press on a handle lifts its item, which follows the finger
  while the others step aside (rows by its height, grid cells into the next
  slot, across a wrap); on release it glides into its slot and the list
  holds every item until the app's reorder lands (`reorder.js`,
  `src/native/reorder.rs`). The glide ignores `prefers-reduced-motion`,
  which the engine does not report.
- **The keyboard over a sheet** needs no port on Android: the shell fits
  the window above the keyboard, as an Android web view resizes, and
  scrolls the focused field into view, which is the case `sheet_keyboard.js`
  leaves alone. A field at the bottom of an open sheet rises with the sheet
  and stays in view (tried on the emulator with the BottomSheet demo's notes
  field). On iOS the shell has to report the keyboard's height the same way;
  that is part of the iOS port.
- **Not started:** iOS.

## Smoothness

A frame paints only what changed since the last one (Blitz's paint damage,
over a frame vello_gpu kept): a turning picker wheel repaints the wheel, a
toggle the toggle. See [native-performance.md](native-performance.md).

How smooth scrolling and animations are is measured and recorded in
[native-performance.md](native-performance.md): the engine's work per frame
(`native/src/bin/frames.rs`, also on a device's own CPU) and the frames
that reach the screen (`g3/tools/smoothness.mjs` in the Blitz fork).

## Comparing against Chrome

```sh
# The reference pages, for Chrome.
cargo run --example ssr_gallery --features playground -- target/gallery
# The same demos through Dioxus Native, headlessly.
cargo run --release --manifest-path native/Cargo.toml --bin render -- native/target/native-gallery
# In the Blitz checkout (Projects/blitz, branch g3): compare.
node g3/tools/parity.mjs ../g3-ui/target/gallery --out ../g3-ui/target/parity     --scale 1 --blitz-dir ../g3-ui/native/target/native-gallery --root .g3-app --sheets
```

Without `--blitz-dir` the tool renders the static pages with Blitz's own
`g3_render` example instead (build it first), which tests the engine alone.

`target/parity/report.html` shows Chrome, Blitz and the difference for every
page, worst first, and the command prints the elements whose size differs
from Chrome's. `--filter button` limits it to pages whose name contains the
text; `--sheets` writes the three images side by side under `sheet/`.

A difference is an engine bug unless the CSS relies on something outside CSS
(a browser's own control styling, say). The one case found so far was ours:
controls that did not inherit the app's font (see the changelog).

## Scripts to replace

Behaviour that needs the DOM runs as JavaScript in the web view today: 18
scripts, about 2,100 lines, started from 30 `document::eval` or
`use_dom_script` call sites. Dioxus Native has no JavaScript engine, so under
`native` each needs a Rust implementation on Dioxus's renderer-neutral events
(`onmounted` and `MountedData`, `onresize`, `onscroll`, pointer and keyboard
events). The web view keeps the scripts where a Rust handler per pointer move
would be too slow (see `AGENTS.md`).

| Script | Lines | What it does |
| --- | --- | --- |
| `swipe.js` | 418 | Swipeable list rows: tracks the finger, reports how the swipe ended |
| `reorder.js` | 228 | Dragging an item of a reorder list (rows or grid cells) |
| `hscroll.js` | 203 | Horizontally scrolling strips |
| `refresher.js` | 144 | Pull to refresh |
| `back.js` | 143 | System Back closes the surface on top (history entries on the web) |
| `layers.js` | 133 | Top-layer ordering of sheets, toasts and other surfaces |
| `popover.js` | 113 | Popover placement |
| `sheet.js` | 98 | Dragging a bottom sheet by its handle |
| `focus.js` | 86 | Moving focus into a surface and back when it closes |
| `clock.js` | 86 | Dragging the hand of a clock dial |
| `rating.js` | 85 | Dragging across the stars of a rating |
| `infinite_scroll.js` | 76 | Noticing the end of the nearest scroller |
| `wheel.js` | 71 | Picker wheels |
| `sheet_keyboard.js` | 62 | Keeping a bottom sheet above the on-screen keyboard |
| `tabs.js` | 58 | Telling a tap from a horizontal swipe on tabs |
| `img.js` | 35 | Loaded and failed states of images |
| `tooltip.js` | 32 | Tooltips on their anchor |
| `responsive.js` | 18 | Reports the app shell's width |

Order of work: the ones every page uses (`responsive`, `layers`, `focus`,
`popover` and `tooltip` are done), then gestures, then the pickers (`wheel`
is done).

A gesture script becomes pointer listeners in Rust, spread into the element
only on native (`native::listener`): there a handler per pointer move costs
nothing, where in a web view it is a round trip per move. They write the
same attributes and custom properties the script writes, so the stylesheet
does not know the difference, and report the outcome through the callback
the script's messages go to. A gesture that ends by activating an element
calls the document's `click`, as a script calls `element.click()`.

Scripts that run once for the whole page (`use_page_script`: tabs, images,
swipe rows) are not started on native; each component attaches its own
listeners instead.

A script that follows the page (`layers.js` and `popover.js` listen for
every scroll and resize) becomes a task that runs once a frame while the
overlay is open and returns at once when nothing it measures has moved.
Where a script reads a size it has just changed, the Rust calls the
document's `flush_layout` first.

### How a script is replaced

`src/native/` holds the native side. A component keeps one body for every
renderer:

- its script is started with `native::web_script(|| ...)`, which is `None`
  under `native`, so `use_dom_script` starts nothing there;
- listeners that only native needs are spread into the element
  (`..native::on_width(...)`), because in a web view every Rust event handler
  is a round trip that holds up painting, and the list is empty there;
- anything that needs the document itself goes through `native::Dom`, which
  `AppWrapper` provides: it holds the shell element's `NodeHandle`
  (`dioxus-native-dom`) and through it reaches Blitz's document for client
  rects, focus, scroll offsets, pointer capture, and the popover top layer.
  Its methods do nothing in a web view, so a component calls them behind
  `if native::NATIVE` and keeps its script in the other branch.

Every sheet, popover and toast sits in a `popover="manual"` layer that
`layers.js` opens with `showPopover()`; on native `use_top_layer` calls the
document's `show_popover` and hides the layer after the exit delay.

Each replacement gets a test in `native/tests/behaviour.rs` that mounts the
component and acts on it.
