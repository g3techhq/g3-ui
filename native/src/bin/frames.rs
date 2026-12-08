//! Times the frames of scrolling and of animations, headlessly: how long the
//! engine's own work takes per frame, without a GPU or a window.
//!
//! ```sh
//! cargo run --release --bin frames -- [--json out.json] [--filter text]
//!     [--width 390] [--height 844] [--scale 1]
//! ```
//!
//! Each scenario is stepped a frame (1/60 s) at a time. A frame is two
//! measurements: `update` (input, the app's own work, style and layout) and
//! `paint` (building the scene the renderer rasterizes, recorded and thrown
//! away). `moved` is how many of the frames drew something different from
//! the frame before: a scenario that is not moving is not being measured.
//! Paint covers only the frame's damage, as on a window that keeps its last
//! frame: `painted` is the median share of the screen a frame painted, and
//! `shifted` how many frames moved a scroller's pixels instead of painting
//! them (Blitz's `ScrollShift`).
//! Rasterizing is the GPU's work and is not in these numbers; on a
//! device the present times tell (`g3/tools/smoothness.mjs` in the Blitz
//! fork). The binary also runs from `adb shell` on an Android device, where
//! the CPU is the one that matters.

use anyrender::Scene;
use anyrender::recording::RenderCommand;
use blitz_paint::paint_scene_damaged;
use blitz_test_harness::Harness;
use dioxus::prelude::Element;
use dioxus_native_dom::DioxusDocument;
use g3_ui::{ComponentMode, component_playground_demos};
use g3_ui_native::{Screen, gallery, mount, mount_page, runtime, scenes, slug};
use kurbo::Shape as _;
use std::time::{Duration, Instant};

type Page = Harness<DioxusDocument>;

/// What a scenario does before a frame is stepped.
type Step = fn(&mut Page, usize);

struct Scenario {
    name: &'static str,
    /// What it measures, for the report.
    what: &'static str,
    page: PageSource,
    /// Done once, before any frame is timed.
    setup: fn(&mut Page),
    /// Done at the start of each timed frame, with the frame's index.
    step: Step,
    frames: usize,
}

enum PageSource {
    Demo(&'static str),
    Scene(fn() -> Element),
    /// The whole gallery, as the app shows it.
    Gallery,
}

fn nothing(_: &mut Page) {}
fn idle(_: &mut Page, _: usize) {}

/// Clicks `selector` on the first frame: the frames after it are the
/// animation it starts.
macro_rules! click_then_animate {
    ($selector:expr) => {
        |page: &mut Page, frame: usize| {
            if frame == 0 {
                page.click($selector);
            }
        }
    };
}

fn scenarios() -> Vec<Scenario> {
    vec![
        Scenario {
            name: "list-scroll",
            what: "a 300-row list scrolled 30px a frame",
            page: PageSource::Scene(scenes::LongList),
            setup: nothing,
            step: |page, _| page.wheel_at(195.0, 400.0, 0.0, -30.0),
            frames: 180,
        },
        Scenario {
            name: "list-drag",
            what: "the same list dragged by a finger, one move of 12px a frame",
            page: PageSource::Scene(scenes::LongList),
            setup: |page| page.touch_down(0, 195.0, 700.0),
            step: |page, frame| page.touch_move(0, 195.0, 700.0 - 12.0 * (frame + 1) as f32),
            frames: 50,
        },
        Scenario {
            name: "list-drag-3",
            what: "the same drag with three moves a frame, as a busy frame has queued",
            page: PageSource::Scene(scenes::LongList),
            setup: |page| page.touch_down(0, 195.0, 700.0),
            step: |page, frame| {
                for part in 1..=3 {
                    let moved = 12.0 * frame as f32 + 4.0 * part as f32;
                    page.touch_move(0, 195.0, 700.0 - moved);
                }
            },
            frames: 50,
        },
        Scenario {
            name: "list-idle",
            what: "the same list with nothing happening",
            page: PageSource::Scene(scenes::LongList),
            setup: nothing,
            step: idle,
            frames: 60,
        },
        Scenario {
            name: "sheet-open",
            what: "a bottom sheet sliding up",
            page: PageSource::Demo("bottomsheet"),
            setup: nothing,
            step: click_then_animate!(".g3-content .g3-btn"),
            frames: 40,
        },
        Scenario {
            name: "sheet-close",
            what: "the bottom sheet sliding away",
            page: PageSource::Demo("bottomsheet"),
            setup: |page| {
                page.click(".g3-content .g3-btn");
                for _ in 0..60 {
                    page.tick(1.0 / 60.0);
                }
            },
            // The scrim above the sheet: its middle is under the sheet.
            step: |page, frame| {
                if frame == 0 {
                    let scrim = page.layout_rect(".g3-sheet-backdrop");
                    page.click_at(scrim.x + 10.0, scrim.y + 10.0);
                }
            },
            frames: 40,
        },
        Scenario {
            name: "menu-open",
            what: "a menu opening beside its trigger",
            page: PageSource::Demo("menu"),
            setup: nothing,
            step: click_then_animate!(".g3-popover-anchor button"),
            frames: 30,
        },
        Scenario {
            name: "select-open",
            what: "a select's list opening as a sheet",
            page: PageSource::Demo("select"),
            setup: nothing,
            step: click_then_animate!(".g3-content [aria-haspopup=listbox]"),
            frames: 30,
        },
        Scenario {
            name: "tabs-switch",
            what: "the panel animation of a tab change",
            page: PageSource::Demo("tabs"),
            setup: nothing,
            step: click_then_animate!("[role=tablist] [role=tab]:nth-child(2)"),
            frames: 30,
        },
        Scenario {
            name: "accordion-expand",
            what: "an accordion section opening",
            page: PageSource::Demo("accordion"),
            setup: nothing,
            step: click_then_animate!(".g3-accordion-header"),
            frames: 30,
        },
        Scenario {
            name: "gallery-toggle",
            what: "a switch sliding over, in the whole gallery",
            page: PageSource::Gallery,
            setup: |page| {
                page.click("[data-page=Toggle]");
                for _ in 0..30 {
                    page.tick(1.0 / 60.0);
                }
            },
            step: click_then_animate!("[role=switch]"),
            frames: 20,
        },
        Scenario {
            name: "gallery-select-open",
            what: "a select's list opening, in the whole gallery",
            page: PageSource::Gallery,
            setup: |page| {
                page.click("[data-page=Select]");
                for _ in 0..30 {
                    page.tick(1.0 / 60.0);
                }
            },
            step: click_then_animate!(".g3-content [aria-haspopup=listbox]"),
            frames: 60,
        },
        Scenario {
            name: "toggle",
            what: "a switch sliding over",
            page: PageSource::Demo("toggle"),
            setup: nothing,
            step: click_then_animate!("[role=switch]"),
            frames: 20,
        },
    ]
}

struct Options {
    json: Option<String>,
    filter: String,
    screen: Screen,
}

fn options() -> Options {
    let mut options = Options {
        json: None,
        filter: String::new(),
        screen: Screen::default(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .unwrap_or_else(|| panic!("{name} needs a value"))
        };
        match arg.as_str() {
            "--json" => options.json = Some(value("--json")),
            "--filter" => options.filter = value("--filter"),
            "--width" => options.screen.width = value("--width").parse().expect("--width"),
            "--height" => options.screen.height = value("--height").parse().expect("--height"),
            "--scale" => options.screen.scale = value("--scale").parse().expect("--scale"),
            other => panic!("unknown argument {other}"),
        }
    }
    options
}

/// One frame's two measurements, in milliseconds.
#[derive(Clone, Copy)]
struct Frame {
    update: f64,
    paint: f64,
    /// The share of the screen painted
    painted: f64,
}

fn millis(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// The value `fraction` of the way through the sorted values.
fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[index]
}

struct Summary {
    median: f64,
    p95: f64,
    worst: f64,
}

fn summarize(values: impl Iterator<Item = f64>) -> Summary {
    let mut sorted: Vec<f64> = values.collect();
    sorted.sort_by(f64::total_cmp);
    Summary {
        median: percentile(&sorted, 0.5),
        p95: percentile(&sorted, 0.95),
        worst: sorted.last().copied().unwrap_or(0.0),
    }
}

fn main() {
    let options = options();
    let runtime = runtime();
    let _entered = runtime.enter();
    let demos = component_playground_demos();
    let (width, height) = (
        (options.screen.width as f32 * options.screen.scale) as u32,
        (options.screen.height as f32 * options.screen.scale) as u32,
    );

    println!(
        "{}x{} at {}x, {} {}. Milliseconds per frame; a 60 Hz frame has 16.7.",
        options.screen.width,
        options.screen.height,
        options.screen.scale,
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    println!(
        "{:<18} {:>6} {:>6} | {:>20} | {:>20} | {:>20} | {:>6} | {:>13} | {:>7} {:>7}",
        "scenario",
        "frames",
        "moved",
        "update med/p95/max",
        "paint med/p95/max",
        "frame med/p95/max",
        ">16.7",
        "layers n/area",
        "painted",
        "shifted"
    );

    let mut json = String::from("[");
    for scenario in scenarios() {
        if !scenario.name.contains(&options.filter) {
            continue;
        }
        let mut page = match scenario.page {
            PageSource::Scene(render) => mount(render, ComponentMode::Md, options.screen),
            PageSource::Demo(name) => {
                let render = demos
                    .iter()
                    .find(|demo| slug(demo.descriptor.name) == name)
                    .unwrap_or_else(|| panic!("no playground demo called {name}"))
                    .render;
                mount(render, ComponentMode::Md, options.screen)
            }
            PageSource::Gallery => mount_page(gallery::Gallery, options.screen),
        };
        (scenario.setup)(&mut page);
        // A frame that is not timed, so the first timed one is not the first
        // paint of the page.
        let (mut last, ..) = paint(&mut page, options.screen.scale, width, height, true);
        let mut moved = 0;
        let mut shifted = 0;
        // The most offscreen layers in one frame, and the most of the screen they
        // covered (summed): each is drawn twice on the GPU, once into the layer and
        // once onto what is under it.
        let (mut most_layers, mut most_cover) = (0, 0.0_f64);

        let mut frames = Vec::with_capacity(scenario.frames);
        for index in 0..scenario.frames {
            let started = Instant::now();
            (scenario.step)(&mut page, index);
            runtime.block_on(tokio::time::sleep(Duration::from_micros(16_667)));
            page.tick(1.0 / 60.0);
            let updated = Instant::now();
            let (scene, painted, shift) =
                paint(&mut page, options.screen.scale, width, height, false);
            frames.push(Frame {
                update: millis(updated - started),
                paint: millis(updated.elapsed()),
                painted,
            });
            shifted += usize::from(shift);
            if scene != last {
                moved += 1;
            }
            let (layers, cover) = layer_cover(&scene, width, height);
            most_layers = most_layers.max(layers);
            most_cover = most_cover.max(cover);
            last = scene;
        }

        let update = summarize(frames.iter().map(|frame| frame.update));
        let painted = summarize(frames.iter().map(|frame| frame.paint));
        let whole = summarize(frames.iter().map(|frame| frame.update + frame.paint));
        let share = summarize(frames.iter().map(|frame| frame.painted));
        let over = frames
            .iter()
            .filter(|frame| frame.update + frame.paint > 16.7)
            .count();
        let triple = |summary: &Summary| {
            format!(
                "{:.1}/{:.1}/{:.1}",
                summary.median, summary.p95, summary.worst
            )
        };
        println!(
            "{:<18} {:>6} {:>6} | {:>20} | {:>20} | {:>20} | {:>6} | {:>13} | {:>7} {:>7}",
            scenario.name,
            frames.len(),
            moved,
            triple(&update),
            triple(&painted),
            triple(&whole),
            over,
            format!("{most_layers}/{:.0}%", most_cover * 100.0),
            format!("{:.0}%", share.median * 100.0),
            shifted
        );

        if json.len() > 1 {
            json.push(',');
        }
        json.push_str(&format!(
            "\n{{\"scenario\":\"{}\",\"what\":\"{}\",\"moved\":{moved},\"frames\":[{}]}}",
            scenario.name,
            scenario.what,
            frames
                .iter()
                .map(|frame| format!("[{:.3},{:.3}]", frame.update, frame.paint))
                .collect::<Vec<_>>()
                .join(",")
        ));
    }
    json.push_str("\n]\n");
    if let Some(path) = options.json {
        std::fs::write(&path, json).expect("write the JSON");
        println!("frames written to {path}");
    }
}

/// How many offscreen layers a scene pushes, and the share of the screen
/// their clips cover, summed.
fn layer_cover(scene: &Scene, width: u32, height: u32) -> (usize, f64) {
    let screen = kurbo::Rect::new(0.0, 0.0, f64::from(width), f64::from(height));
    let mut count = 0;
    let mut area = 0.0;
    for command in &scene.commands {
        if let RenderCommand::PushLayer(layer) = command {
            count += 1;
            let bounds = layer
                .transform
                .transform_rect_bbox(layer.clip.bounding_box());
            area += bounds.intersect(screen).area();
        }
    }
    (count, area / screen.area())
}

/// Build the scene of the page as it is now: what its damage covers, or all of
/// it when `whole`. Also the share of the screen painted, and whether a scroll
/// moved the last frame's pixels instead.
fn paint(page: &mut Page, scale: f32, width: u32, height: u32, whole: bool) -> (Scene, f64, bool) {
    let mut scene = Scene::new();
    let mut doc = page.base_mut();
    let damage = doc.take_paint_damage();
    let shift = doc.take_scroll_shift().is_some();
    let screen = f64::from(width) * f64::from(height);
    let rects = damage.rects().map(<[kurbo::Rect]>::to_vec);
    let (rects, share) = match (&damage, whole) {
        (blitz_dom::PaintDamage::None, false) => (Some(Vec::new()), 0.0),
        (_, false) if rects.is_some() => {
            let area: f64 = rects.iter().flatten().map(|rect| rect.area()).sum();
            (rects, (area / screen).min(1.0))
        }
        _ => (None, 1.0),
    };
    paint_scene_damaged(
        &mut scene,
        &mut doc,
        f64::from(scale),
        width,
        height,
        0,
        0,
        rects.as_deref(),
    );
    (scene, share, shift && !whole)
}
