# How smooth g3-ui is on Dioxus Native

Looking right is half of it: scrolling and animations have to be smooth on
the devices the apps run on. This page records how that is measured and what
was measured, so a change that makes it worse shows. Add a dated row when
you measure; do not overwrite old ones.

## How it is measured

Two tools, for two halves of a frame.

**The engine's own work per frame**, headlessly: `native/src/bin/frames.rs`.
It steps scenarios (a long list scrolling, a sheet opening, a menu, a tab
change) a frame at a time and times `update` (input, the app's code, style
and layout) and `paint` (building the scene the renderer rasterizes). It
needs no window, so it runs anywhere, including on a phone's own CPU:

```sh
# On this machine.
cargo run --release --bin frames                      # in native/
# On an Android device, from adb (the screen can be off).
cargo build --release --bin frames --target armv7-linux-androideabi   # NDK linker set, as dx sets it
adb push target/armv7-linux-androideabi/release/frames /data/local/tmp/g3-frames
adb shell "chmod 755 /data/local/tmp/g3-frames && /data/local/tmp/g3-frames --width 800 --height 1280 --scale 1.5"
```

`moved` in its table is how many frames drew something different from the
one before: a scenario that does not move is not being measured. `layers`
is the most offscreen layers one frame pushed and the share of the screen
they covered: each is drawn twice on the GPU, which a phone feels (the
Galaxy Tab A's GPU took 28 ms a frame with one the size of the screen, 14
without).

**What reaches the screen**, on a device: `g3/tools/smoothness.mjs` in the
Blitz fork. It performs a gesture with `adb` and reads from the compositor
(`dumpsys SurfaceFlinger --latency`) when each frame was shown, which
includes the GPU. It reports the frame rate while the app was drawing, the
share of display refreshes that got no new frame, and how long the longest
frames stayed up. `--video` also saves a screen recording of each run.

```sh
node g3/tools/smoothness.mjs --package com.example.G3UiNative --repeat 3 \
    --run "list scroll: swipe 700 1500 700 500 300; wait 1200" \
    --run "sheet open: tap 700 420; wait 900"
```

The gallery (`native/src/main.rs`) lists the same screens the headless timer
uses (`native/src/scenes.rs`), "Long list" first.

## Budgets

A frame at 60 Hz has 16.7 ms for everything. The engine's `update` and
`paint` together should stay under 8 ms on the slowest device we target, to
leave the rest for the GPU. An idle frame should cost nothing.

## Measurements

### Engine work per frame, Galaxy Tab A (SM-T510, Exynos 7904, Android 11)

500x800 CSS pixels at 2.4x, as the tablet is. Milliseconds: median / 95th
percentile / worst. `frames` binary over `adb shell`.

| Date | Build | Scenario | update | paint | whole frame | frames over 16.7 |
| --- | --- | --- | --- | --- | --- | --- |
| 2026-12-06 | Blitz `f1b323efc` (before the fix below) | 300-row list, scrolling 30px a frame | 8.8 / 9.0 / 9.3 | 1.8 / 1.8 / 1.9 | 10.6 / 10.8 / 11.1 | 0 of 180 |
| | | the same list, idle | 2.6 / 2.6 / 2.6 | 1.7 / 1.8 / 1.9 | 4.3 / 4.4 / 4.4 | 0 of 60 |
| | | bottom sheet opening | 0.9 / 1.1 / 8.9 | 1.2 / 1.2 / 1.3 | 2.0 / 2.2 / 9.4 | 0 of 40 |
| | | menu opening | 0.1 / 0.7 / 9.8 | 0.4 / 0.5 / 0.6 | 0.5 / 1.2 / 10.4 | 0 of 30 |
| | | select list opening | 2.8 / 3.2 / 11.4 | 0.9 / 0.9 / 1.0 | 3.7 / 4.1 / 12.4 | 0 of 30 |
| 2026-12-06 | Blitz `fba7cf8cd` (no construction or rounding without damage) | 300-row list, scrolling 30px a frame | 2.0 / 2.1 / 2.5 | 1.7 / 1.8 / 1.9 | 3.7 / 3.9 / 4.2 | 0 of 180 |
| | | the same list, idle | 0.3 / 0.4 / 0.4 | 1.8 / 1.8 / 1.8 | 2.1 / 2.1 / 2.1 | 0 of 60 |
| | | bottom sheet opening | 0.9 / 1.1 / 8.8 | 1.2 / 1.3 / 1.3 | 2.0 / 2.2 / 9.4 | 0 of 40 |
| | | bottom sheet closing | 0.9 / 1.6 / 4.4 | 0.5 / 1.0 / 1.3 | 1.4 / 2.2 / 5.7 | 0 of 40 |
| | | menu opening | 0.1 / 2.2 / 6.4 | 0.4 / 0.5 / 0.5 | 0.4 / 2.7 / 6.8 | 0 of 30 |
| | | select list opening | 2.7 / 3.1 / 11.2 | 0.9 / 1.0 / 1.0 | 3.5 / 4.0 / 12.2 | 0 of 30 |
| | | tab change | 0.7 / 1.5 / 5.1 | 0.3 / 0.5 / 0.5 | 1.1 / 1.8 / 5.6 | 0 of 30 |
| | | accordion opening | 0.7 / 0.9 / 2.8 | 0.5 / 0.6 / 0.7 | 1.2 / 1.5 / 3.4 | 0 of 30 |
| | | toggle | 0.9 / 1.0 / 2.6 | 0.5 / 0.6 / 0.6 | 1.5 / 1.6 / 3.3 | 0 of 20 |

What the first row found: every style and layout pass walked the whole tree
twice even when nothing had changed (to look for boxes to rebuild, and to
round every box's geometry again). A scrolled frame of the list spent 6 of
its 8.8 ms there. Fixed in the engine.

What is left to look at: the worst frame of each animation is its first (the
click, the restyle it causes and the first layout: 9 to 12 ms on the tablet
for a sheet or a select), and 2 ms of a scrolled frame's update is the wheel
event's own handling.

### Engine work per frame, desktop (Windows, x86-64)

390x844 at 1x. The same scenarios are all under 0.5 ms a frame after the fix
(the list scroll went from 0.6 to 0.2 ms), with a worst first frame of 1.3
ms. Not the interesting machine.

### On screen, Galaxy Tab A (SM-T510, Mali-G71, Android 11, 60 Hz, 1200x1920)

![The gallery on the tablet, the timed list selected](media/native-gallery-tab-a.png)

The gallery APK (`dx build --android --renderer native --release`, the
hybrid `vello-gpu` renderer), measured with `smoothness.mjs`. `fps` is the
rate while the app was drawing, `missed` the share of display refreshes
that got no new frame, then how long frames stayed up (median / 95th
percentile / longest, ms). Three passes each unless noted; the worst pass
is shown.

| Date | Build | What | fps | missed | frame ms |
| --- | --- | --- | --- | --- | --- |
| 2026-12-06 | g3-ui `4b4d207`, Blitz `42166c42a` | starting the app | — | — | panics: the renderer asks the GPU for 8 color attachments, it has 4 |
| | + limits the GPU has | a frame of the list page (see the note) | 8.5 | 86% | 117 / 134 / 134 |
| | + no wait on the GPU after presenting | the same | 26 | 56% | 34 / 51 / 51 |
| | + glyph atlas | the same | 34 | 43% | 33 / 35 / 35 |
| 2026-12-06 | g3-ui `07bc805`, Blitz `d5e4db339`, AnyRender fork `e24d576` | 300-row list, fling up (1000px in 250ms, then it coasts for 1.6s) | 33.4 | 44% | 33.0 / 34.1 / 49.8 |
| | | fling down | 33.4 | 44% | 33.0 / 34.1 / 34.7 |
| | | slow drag up (800px in 1.5s) | 33.9 | 44% | 32.6 / 33.5 / 50.0 |
| | | slow drag down | 33.9 | 44% | 32.9 / 33.4 / 34.6 |
| | | spinner turning (2 passes) | 32.1 | 46% | 33.3 / 33.4 / 34.4 |
| | | toggle switching (2 passes) | 30.0 | 50% | 33.3 / 49.6 / 49.6 |
| | | select list opening as a sheet (2 passes) | 29.9 | 50% | 33.3 / 34.4 / 34.4 |
| | | select list closing (1 pass) | 30.1 | 50% | 33.3 / 34.9 / 34.9 |
| 2026-12-06 | g3-ui `native-blitz` after this table, Blitz `7db1e86fe`, AnyRender fork `a848b63` | 300-row list, fling up | 58.8 | 2% | 16.7 / 17.8 / 36.3 |
| | | fling down | 58.2 | 3% | 16.6 / 18.3 / 52.5 |
| | | slow drag up | 58.7 | 2% | 16.7 / 17.9 / 51.2 |
| | | slow drag down | 59.1 | 2% | 16.7 / 17.8 / 35.0 |
| | | spinner turning (2 passes) | 60.1 | 0% | 16.7 / 17.3 / 18.5 |
| | | toggle switching (2 passes; now animated, 15 frames, was 3) | 49.5 | 18% | 16.7 / 33.7 / 51.2 |
| | | select list opening as a sheet (2 passes; now animated) | 49.1 | 18% | 16.8 / 33.6 / 67.5 |
| | | select list closing (1 pass) | 52.8 | 12% | 16.7 / 33.8 / 37.1 |

Note on the first three rows: the swipes used for them did not scroll the
list. `adb shell input swipe` reached the app as a mouse drag (see below),
so those frames were redraws of a pressed row. Their cost per frame was the
real cost of drawing that page; the fix that made the list scroll came
with the fourth row.

**Where it stands:** scrolling and the spinner run at 60 frames a second,
with 1 to 3% of refreshes missed while a list scrolls. Toggles and sheets
animate at about 50: the first frames of a transition are slower than the
rest. Before the fixes below, every frame was shown for two refreshes, 30
to 34 frames a second.

**Where a scrolling frame's time goes now** (`--features log-times`, which
prints the phases, the GPU's own time and `paint`, the time of each kind of
drawing command): on the CPU, style and layout under 0.2 ms, building the
scene 8.5 ms (of which glyphs 2.7, label clips 0.7, the chevron icons 0.7,
and Blitz walking the tree about 4), submitting 3 ms; on the GPU, 14 ms.
Two frames are in flight, so the CPU builds one while the GPU draws the
other.

**What got it from nothing to here, all found by measuring on the device:**

1. The renderer asked for more than the GPU has and the app died before its
   first frame (AnyRender fork: limits clamped to the adapter).
2. The renderer waited for the GPU to go idle after every frame: 50 to 70
   ms, whatever was drawn (AnyRender fork).
3. Glyphs were rasterized again every frame (Blitz fork: glyph atlas on).
4. Injected touches arrived as a mouse, so nothing scrolled (Blitz fork).
5. Every style and layout pass walked the whole tree twice (Blitz fork;
   found by the headless timer, 6 ms a frame on this CPU).
6. A component's first timer panicked: the Tokio runtime came only with
   the networking feature, which the Android build leaves out (Blitz fork).
7. Blitz's user-agent stylesheet gave `<button>` a 1px radius (browsers
   compute 0), so every list row's background and border were rasterized
   as paths: building the scene went from 15.3 to 11.6 ms (Blitz fork).
8. The SVG pass looked at every icon on the page each frame, scrolled or
   not: 0.25 ms of each resolve, twice a frame (Blitz fork).
9. With the CPU at 14 ms the frame still took 27: the GPU did, 28 ms by its
   own timestamps (AnyRender fork: `gpu:` in the log). Switching kinds of
   drawing off one at a time on the running app found it: `.g3-app` has
   `isolation: isolate`, which Blitz drew as an offscreen layer the size of
   the screen, a second copy of every pixel. A browser only does that when
   something inside blends; Blitz now does the same, and the GPU's frame
   went from 28 to 14 ms (Blitz fork).
10. Two frames in flight instead of one: 5 to 6% of refreshes missed
    became 1 to 2% (Blitz fork).
11. On this 32-bit device every CSS transition and animation was dropped as
    it started (a toggle snapped, a sheet jumped open), and after leaving
    a page and coming back its toggle no longer switched. Stylo's node
    identity is a `usize`, which on 32-bit lost the version in Blitz's node
    ids (Blitz fork).

Tried and left out: NEON for the armv7 build (no change to the scene
build, 11.6 against 11.7 ms); presenting from a second thread (present
blocks until the GPU is done on this driver, but with the GPU under 16 ms
it gained a percent of missed refreshes at most).

**What is left:** the transitions' first frames; and every frame is still
the whole screen (8.5 ms on the CPU and 14 on the GPU for the list), so
there is little room for a heavier page. Not redrawing what did not change
(a compositor with layers or tiles) is the large one; glyphs are next.

**Other renderers on this tablet:** the full-GPU Vello renderer loses the
device at startup ("Parent device is lost"). The Skia renderer does not
build for `armv7-linux-androideabi` here (its `bindgen` fails to compile,
and there are no prebuilt binaries for the target).

**Also seen on the device, not fixed:**

- The page is drawn under the status bar and the navigation bar
  (`env(safe-area-inset-*)` is on the Blitz roadmap).
- After `adb install`, the first `am start` leaves the previous app in
  front; the second brings the gallery up. Not looked into.
- A mouse drag on the list selects text (correct for a mouse).

### Android emulator (when the tablet is not at hand)

An AVD shaped like the Galaxy Tab A, `G3_Native_TabA` (the installed API 35
x86_64 image, 1200x1920 at 240 dpi). The image runs 64-bit apps only, so the
APK is built for `x86_64-linux-android`; the pinned 1.99.1 toolchain lacks
that target and the installed nightly builds it:

```sh
RUSTUP_TOOLCHAIN=nightly dx build --android --renderer native --target x86_64-linux-android --release
```

What it can show: whether things work, how many frames an animation draws,
the CPU phases, and `smoothness.mjs` (`--serial emulator-5554`). What it
cannot: anything about the tablet's speed. It runs on the PC's CPU and GPU
(the `gpu:` timestamps read 0.1 ms), it is 64-bit (the 32-bit bugs above do
not appear), and scrolling, toggles and sheets all run at 60 there.

| Date | Build | What | fps | missed | frame ms |
| --- | --- | --- | --- | --- | --- |
| 2026-12-06 | Blitz `735886d0c` | toggle switching (3 passes) | 59.8 | 0% | 17.0 / 22.1 / 22.1 |
| | | select list opening as a sheet (2 passes) | 60.0 | 0% | 17.1 / 18.8 / 20.5 |
| | | select list closing (1 pass) | 60.0 | 0% | 16.8 / 19.0 / 19.7 |
| 2026-12-06 | Blitz `9a2f43e97` (edge to edge) | toggle switching (3 passes) | 59.9–60.2 | 0% | 16.7–17.2 / 18.6–20.8 / 22.0 |
| | | select sheet opened, then closed with Back (3 passes) | 60.0–60.2 | 0% | 16.6 / 20.0–20.4 / 22.1–24.2 |
| | | long list, fast swipe down and up (2 passes each) | 59.4–60.1 | 0–2% | 16.6–16.9 / 18.6–20.3 / 20.1–35.8 |
| | | long list, slow drag with no fling (2 passes) | 58.6–59.5 | 3% | 16.7 / 19.6–21.8 / 36.6–49.5 |
| | | range slider dragged across (`step: 5`) | 20.8 | 65% | 49.5 / 65 / 72 |
| 2026-12-06 | Blitz `48558e4a5` (scroll snap) | picker wheel flicked up then down (3 passes) | 57.9–58.0 | 4% | 16.7–16.8 / 19.4–20.6 / 32.4–35.4 |
| | | picker wheel dragged two rows down then up, slowly (3 passes) | 50.0–58.7 | 2–17% | 16.7 / 19.7–20.4 / 66–246 |

The wheel's slow drags are not slower than its flicks: the 233–246 ms
"frames" are the pause between one drag's snap ending and the next drag
starting, which is under the quarter second that ends a burst. The frame log
of the same gestures (`--features log-times`) has no frame over 25 ms. What
it did show was a slow release gliding for over a second onto its row, now
capped (Blitz `3d9aec985`).

The slider's 20.8 is not slowness: its demo steps by 5, so the thumb moves
on every third finger move (they arrive at 60 Hz), and a frame is drawn
only when it does, as in a browser. Each of those frames takes 4–6 ms.

The tablet's transitions at about 50 frames a second are therefore its own:
the engine's work for a toggle is small even on its CPU (0.4 ms of style for
the click on this PC, 0.13 ms a frame after), so the long frames are the
whole-screen scene and the GPU, or their clocks rising from idle. A sheet's
fading scrim no longer draws an offscreen layer (Blitz `735886d0c`), which
was most of the screen twice on its GPU; that has not been measured on the
tablet yet.

### Painting only what changed (2026-12-07)

Blitz now paints only what changed since the last frame (its paint damage,
Blitz `dce8317d7` and `705848482`), and vello_gpu keeps each frame to draw
over (AnyRender `2237f0c2`). A frame with no damage is not drawn at all. The
emulator, same gestures, `--features log-times` (which also prints each
frame's damage), medians per frame:

| Gesture | Window painted | Glyph runs | Blitz paint | vello_gpu commands | vello_gpu render |
| --- | --- | --- | --- | --- | --- |
| picker wheel flick, before | all | 53 | 2.3 ms | 2.4 ms | 5.2 ms |
| picker wheel flick, after | 7% (the column) | 6 | 0.9 ms | 1.0 ms | 3.1–3.8 ms |
| toggle switching, before | all | 47 | 2.0 ms | 2.1 ms | 1.0 ms |
| toggle switching, after | 1% (the switch) | 2 | 0.7 ms | 0.7 ms | 1.0 ms |
| long list swipe, after | 69% (the list) | 52 | 4.1 ms | 4.2 ms | 1.4 ms |

On screen nothing changed on the emulator, which was already at 60: wheel
flicks 57.7–58.0 fps (3–5% missed), toggles 57.5–60.2, the long list
55.5–59.6. What it saves is the CPU's work for small changes and, on a
device, the GPU's: the tablet spent most of a frame filling the whole screen
for a toggle's few pixels. That is still to be measured there.

Every kind of change is checked headlessly (Blitz's
`tests/blitz-tests/tests/paint_damage.rs`): the damaged repaint drawn over
the last frame must equal a full repaint pixel for pixel. Two things the
emulator caught that those tests could not: dioxus-native's renderer did not
pass the damage on (every frame was still painted whole), and with empty
frames skipped a fling pushing against the end of the list ran the frame
loop hundreds of times a second unpaced. Both are fixed (`705848482`).
`BLITZ_FULL_REDRAW=1`, or dioxus-native's `full-redraw` feature, paints whole
frames again.

### Scrolling the long list, Galaxy Tab A (2026-12-08)

A scroll now moves the last frame's pixels and paints only the strip it
uncovers (Blitz `91d04bac3`, `scroll_shift.rs`). Measured on the long list
with `smoothness.mjs` (swipes of 1000 px in 300 ms, both ways, and 100 ms
flings), and the GPU's own time per frame from timestamps (`log-times`,
which also splits it into the move and the drawing):

| State | fps | missed | GPU a frame (move + draw) |
| --- | --- | --- | --- |
| move only (dioxus-native forwarding fixed, Blitz `4c338f2f0`), `log-times` | – | – | 12.8 ms (3.4 + 9.3) |
| + damage drawn in small patches (AnyRender `a8184b2`), `log-times` | 47–56 | 7–22% | 11.3 ms (3.7 + 7.6) |
| + only the strip damaged (Blitz `319f912bc`), `log-times` | 56–58 | 3–5% | 7.8 ms (5.4 + 2.5) |
| same, release build | 57.5–59.7 | 1–4% | – |
| + the move copied once, into a spare texture (AnyRender `f96fbb4`), `log-times` | 57.5–59.0 | 2–4% | 5.3 ms (2.7 + 2.7) |
| same, release build | 58.3–59.3 | 1–3% | – |

Before the spare texture one fling of nine measured lower (55.4 fps, 8%
missed); with it every run of nine was at 58.3 or above. Each run still
had one frame of about 35 ms, at the start of the gesture.

That frame was the finger's press. The row under it matched `:active` at
once (it scales slightly) and was released when the touch became a
scroll: each change relaid out the whole list (12 ms on the tablet), and
the release refused the scroll's pixel move, so the list was painted whole
(16 ms of painting, 27 ms in vello). Blitz now shows a touch's press only
after the tap timeout (100 ms, as Chrome on Android), skips the relayout
when a transform appears with nothing positioned inside, and moves the
pixels past a change inside the scroller. Release build, same runs:

| Gesture | fps | missed |
| --- | --- | --- |
| swipes, both ways (6 runs) | 57.5–59.2 | 1–4% |
| flings (3 runs) | 59.7–60.1 | 0–1% |

A swipe still loses one frame at its start: the first frame's scene takes
11–15 ms to build against 4 ms a frame once the swipe runs. With a busy
loop keeping the big cores' clock up the same swipes ran at 59.0–60.0 fps
(0–2% missed), so that is the CPU waking from its idle clock; a real
finger also gets Samsung's input booster, which `adb shell input` does
not.

The page that scrolled 60 px past the end of the list was the native
gallery's frame: its app shell was the screen's height (`100dvh`) inside a
page the system's bars make shorter. It now fills the page.

Where the time went, and what changed:

- **Drawing into the whole kept frame.** A render pass over the kept
  1200×1920 target loads and stores all of it on this tiled GPU, however
  little it draws. The damage is now drawn into small textures and copied
  into place. Nothing changed on screen until the next two were fixed too:
  the patches covered columns as tall as the list.
- **Damage much bigger than the strip.** The overlay scrollbar's whole
  strip was damaged on every frame it was shown (now only when its opacity
  or hover changes; a scroll damages the thumb). And geometry summed in
  `f32` put the list's edges at 325.00001: a column of pixels down each
  side was painted again on every frame. Paint now snaps a scroll
  container's clip to whole device pixels, as browsers do.
- **Clipping to the damage.** Several damage rectangles made a path clip,
  under which vello_gpu masks every fill: half of the CPU's 6.8 ms of
  vello commands. The patches keep the drawing to the damage instead.
- **A bug found on the way:** the header's shadow, drawn over the top of
  the list, was carried down the list by the move when scrolling up
  (lines across the rows). Where the move takes what is drawn over a
  scroller is now painted again; a pixel test covers it.

The move copied the list's pixels twice, through a scratch texture (a
texture cannot be copied onto an overlapping part of itself). The renderer
now keeps a spare texture: the move copies the region into it once, with
whatever the spare lacks outside the list, and the two swap. The GPU's
clock also falls as its load does, so a smaller frame does not take
proportionally less time.

### Flicker while scrolling, Galaxy Tab A (fixed 2026-12-06)

Seen by eye while scrolling the long list; found and checked with screen
recordings (`adb shell screenrecord`) and lossless captures taken during a
slow drag (`adb exec-out screencap -p`), analysed frame by frame with
`g3/tools/scroll-flicker.py` in the Blitz fork:

```sh
python g3/tools/scroll-flicker.py scroll.mp4 --region 340,100,1180,1850 --lines 900,1000 --period 105
```

| | Frames with change a scroll does not explain | Separators missing | Separators faint | How separators are drawn |
| --- | --- | --- | --- | --- |
| Before, recording (95 frames) | 28 | 156 | 274 | 1 to 3 pixel rows, darkness 5 to 45 |
| After, recording (98 frames) | 0 | 0 | 4 (the codec) | 1 or 2 rows at 45 (the codec blurs some) |
| After, lossless captures mid-drag (6) | 0 | 0 | 0 | all 102: 1 row at 45 |

What it was, all in the engine:

1. **Separators missing on some rows.** A row's separator is a 1px border,
   which the style engine makes one device pixel: 2/3 of a CSS pixel at
   1.5×. Layout was rounded to whole CSS pixels, so each border came out 0
   or 1 depending on where its row fell. Layout is now rounded to device
   pixels.
2. **Lines shimmering.** Rounded to whole CSS pixels, edges sat on half
   device pixels; and scroll offsets were applied at fractions of a device
   pixel. Every line was antialiased across two pixel rows at a strength
   that changed from frame to frame. Scrolled content is now drawn at whole
   device pixels.
3. **The pressed row stayed pressed while scrolling.** `.g3-item-button`
   scales slightly on `:active`, so the row under the finger was drawn off
   the pixel grid for the whole drag. A touch that becomes a scroll now
   releases `:active`, as in a browser.

The frame rate did not change: the same flings and drags measured 33 to 34
frames a second after the fix.

### Injected touches

Up to Android 11, `adb shell input swipe` sends touchscreen events with no
tool type. They used to reach the app as a mouse drag, which selects text
instead of scrolling, so a "scroll" measurement drew frames without moving
anything. The Blitz shell now takes them for touches, and the recorder
reports for every run whether the screen changed (`moved`). Raw touch
events cannot be written from the shell on this tablet (SELinux), so
`input swipe` is the gesture source.
