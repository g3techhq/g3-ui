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
adb shell "chmod 755 /data/local/tmp/g3-frames && /data/local/tmp/g3-frames --width 500 --height 800 --scale 2.4"
```

`moved` in its table is how many frames drew something different from the
one before: a scenario that does not move is not being measured.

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

### On screen, Galaxy Tab A

Not recorded yet: the tablet was locked. The gallery APK installs and starts
there; the recorder is ready.
