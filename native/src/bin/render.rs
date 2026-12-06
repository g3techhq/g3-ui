//! Renders every playground demo through Dioxus Native without a window: the
//! real components, mounted in a `VirtualDom`, laid out and painted by Blitz.
//!
//! ```sh
//! cargo run --release --bin render -- target/native-gallery [--width 390]
//!     [--height 844] [--scale 1] [--filter text] [--click selector]
//! ```
//!
//! `--click` clicks the first element matching the selector on each page and
//! lets a second pass before painting, to render an overlay open (repeat it
//! for a sequence of clicks).
//!
//! Writes `<name>.<mode>.png` and `<name>.<mode>.rects.json` (one `[depth,
//! tag, id, class, x, y, width, height, font-size]` per element), the same
//! names and formats as Blitz's `g3_render` example, so the Blitz fork's
//! `g3/tools/parity.mjs --blitz-dir` can compare them with Chrome's rendering
//! of the pages `examples/ssr_gallery.rs` writes.

use anyrender::{AntiAliasing, PaintScene as _, render_to_buffer};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{BaseDocument, local_name, util::Color};
use blitz_paint::paint_scene;
use g3_ui::{ComponentMode, component_playground_demos};
use g3_ui_native::{Screen, mount, runtime, settle, slug};
use peniko::{Fill, kurbo::Rect};
use std::{fs, fs::File, path::PathBuf, time::Instant};

struct Options {
    out: PathBuf,
    width: u32,
    height: u32,
    scale: f32,
    filter: String,
    clicks: Vec<String>,
}

fn options() -> Options {
    let mut options = Options {
        out: PathBuf::from("target/native-gallery"),
        width: 390,
        height: 844,
        scale: 1.0,
        filter: String::new(),
        clicks: Vec::new(),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .unwrap_or_else(|| panic!("{name} needs a value"))
        };
        match arg.as_str() {
            "--width" => options.width = value("--width").parse().expect("--width"),
            "--height" => options.height = value("--height").parse().expect("--height"),
            "--scale" => options.scale = value("--scale").parse().expect("--scale"),
            "--filter" => options.filter = value("--filter"),
            "--click" => options.clicks.push(value("--click")),
            _ => options.out = arg.into(),
        }
    }
    options
}

fn main() {
    let options = options();
    fs::create_dir_all(&options.out).expect("create the output directory");
    let width = (options.width as f32 * options.scale) as u32;
    let height = (options.height as f32 * options.scale) as u32;

    let runtime = runtime();
    let _entered = runtime.enter();

    let mut count = 0;
    for demo in component_playground_demos() {
        for mode in [ComponentMode::Ios, ComponentMode::Md] {
            let name = format!("{}.{}", slug(demo.descriptor.name), mode.as_str());
            if !name.contains(&options.filter) {
                continue;
            }
            let started = Instant::now();
            let mut harness = mount(
                demo.render,
                mode,
                Screen {
                    width: options.width,
                    height: options.height,
                    scale: options.scale,
                },
            );
            for selector in &options.clicks {
                if harness.query(selector).is_some() {
                    harness.click(selector);
                    settle(&mut harness, &runtime, 1000);
                }
            }

            let buffer = render_to_buffer::<VelloCpuImageRenderer, _>(
                |scene| {
                    scene.fill(
                        Fill::NonZero,
                        Default::default(),
                        Color::WHITE,
                        Default::default(),
                        &Rect::new(0.0, 0.0, width as f64, height as f64),
                        AntiAliasing::Enabled,
                    );
                    paint_scene(
                        scene,
                        &mut harness.base_mut(),
                        options.scale as f64,
                        width,
                        height,
                        0,
                        0,
                    );
                },
                width,
                height,
            );
            let mut encoder = png::Encoder::new(
                File::create(options.out.join(format!("{name}.png"))).expect("create the PNG"),
                width,
                height,
            );
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("write the PNG header");
            writer.write_image_data(&buffer).expect("write the PNG");
            writer.finish().expect("finish the PNG");

            fs::write(
                options.out.join(format!("{name}.rects.json")),
                element_rects(&harness.base()),
            )
            .expect("write the rects");
            println!("{name} ({} ms)", started.elapsed().as_millis());
            count += 1;
        }
    }
    println!("{count} pages in {}", options.out.display());
}

/// Every element's border box as a JSON array, in document order.
fn element_rects(doc: &BaseDocument) -> String {
    fn quote(text: &str) -> String {
        let mut out = String::from("\"");
        for c in text.chars() {
            match c {
                '"' | '\\' => {
                    out.push('\\');
                    out.push(c);
                }
                c if c.is_control() => out.push(' '),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }

    let mut rows = Vec::new();
    doc.visit(|node_id, node| {
        let Some(element) = node.element_data() else {
            return;
        };
        let mut depth = 0;
        let mut ancestor = node.parent;
        while let Some(id) = ancestor {
            let parent = doc.get_node(id).expect("a parent node");
            depth += parent.element_data().is_some() as usize;
            ancestor = parent.parent;
        }
        let (x, y, width, height) = doc
            .get_client_bounding_rect(node_id)
            .map_or((0.0, 0.0, 0.0, 0.0), |r| (r.x, r.y, r.width, r.height));
        let font_size = node.primary_styles().map_or(0.0, |styles| {
            styles.slow_clone_font_size().computed_size().px()
        });
        rows.push(format!(
            "[{depth},{},{},{},{x:.2},{y:.2},{width:.2},{height:.2},{font_size:.2}]",
            quote(&element.name.local),
            quote(element.id.as_deref().unwrap_or("")),
            quote(element.attr(local_name!("class")).unwrap_or("")),
        ));
    });
    format!("[\n{}\n]\n", rows.join(",\n"))
}
