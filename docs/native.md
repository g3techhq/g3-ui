# g3-ui on Dioxus Native

The `native-blitz` branch works towards g3-ui rendering on Dioxus Native
(the Blitz engine) from the same RSX and the same `g3-ui.css` that drive the
web and web view builds. The web view stays the default renderer; native
becomes a `native` cargo feature. The engine side lives in the
[Gateway3B/blitz](https://github.com/Gateway3B/blitz) fork, branch `g3`: its
`G3-ROADMAP.md` is the plan for the whole effort, and its rule is that valid
CSS a browser renders gets fixed in the engine, not worked around here.

## Where it stands (2026-12-05)

- **First paint.** `examples/ssr_gallery.rs` writes each playground demo as a
  standalone page per mode, 100 pages in all. Rendered at 390x844 in Chrome
  and in Blitz, 86 pages match (under 0.5% of 4px cells differ), 7 are close
  (under 2%) and 7 are off (under 10%); the mean difference is 0.5%. That is
  at a scale factor of 1. At 2x the mean is higher because the two engines
  round `line-height: normal` differently (tracked in the Blitz roadmap).
- **What was needed in the engine to get there:** container queries, `:has()`,
  CSS-styled inline SVG, `text-overflow`, border-box buttons and the 13.33px
  control font in the UA stylesheet, and baselines for text inputs.
- **Known differences left:** a block inside a flex item that holds an
  inline button or stepper is 4px too tall (shelf header, tabs panel, stepper
  field: the fix is being carried from upstream), table header cells are 1.5px
  taller, and transformed elements report untransformed boxes.
- **Not started:** behaviour. The pages above run no script, and nothing has
  been built with a `native` feature yet.

## Comparing against Chrome

```sh
cargo run --example ssr_gallery --features playground -- target/gallery
# In the Blitz checkout (Projects/blitz, branch g3):
cargo +1.99.1 build --release --example g3_render
node g3/tools/parity.mjs ../g3-ui/target/gallery --out ../g3-ui/target/parity --scale 1 --sheets
```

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

Order of work: the ones every page uses (`layers`, `focus`, `popover`,
`responsive`), then gestures, then the pickers.
