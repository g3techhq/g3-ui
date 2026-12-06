//! Writes every playground demo as a standalone HTML page, one per component
//! and mode, for comparing renderers: the same file is rendered by a browser
//! and by Blitz (Dioxus Native's engine) and the images are diffed. See
//! `docs/native.md`.
//!
//! ```bash
//! cargo run --example ssr_gallery --features playground -- target/gallery
//! ```
//!
//! The pages are the server-rendered markup with `g3-ui.css` inlined, so they
//! show each component's first paint with no script running.

use dioxus::prelude::*;
use g3_ui::{
    AppWrapper, ComponentMode, ComponentPlaygroundDemo, Theme, component_playground_demos,
};
use std::{fs, path::PathBuf};

const STYLESHEET: &str = include_str!("../assets/g3-ui.css");

#[derive(Clone, Props)]
struct PageProps {
    render: fn() -> Element,
    mode: ComponentMode,
}

impl PartialEq for PageProps {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.render, other.render) && self.mode == other.mode
    }
}

#[allow(non_snake_case, reason = "A Dioxus component.")]
fn Page(props: PageProps) -> Element {
    rsx! {
        AppWrapper { mode: props.mode, theme: Theme::default_light(), {(props.render)()} }
    }
}

fn slug(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn render(demo: &ComponentPlaygroundDemo, mode: ComponentMode) -> String {
    let mut dom = VirtualDom::new_with_props(
        Page,
        PageProps {
            render: demo.render,
            mode,
        },
    );
    dom.rebuild_in_place();
    let body = dioxus_ssr::render(&dom);
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{name} ({mode})</title>\n<style>\nhtml, body {{ margin: 0; }}\n{STYLESHEET}\n</style>\n\
         </head>\n<body>\n{body}\n</body>\n</html>\n",
        name = demo.descriptor.name,
        mode = mode.as_str(),
    )
}

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "target/gallery".into()),
    );
    fs::create_dir_all(&out).expect("create the output directory");
    let mut index = Vec::new();
    for demo in component_playground_demos() {
        for mode in [ComponentMode::Ios, ComponentMode::Md] {
            let file = format!("{}.{}.html", slug(demo.descriptor.name), mode.as_str());
            fs::write(out.join(&file), render(&demo, mode)).expect("write a gallery page");
            index.push(format!(
                "  {{\"component\": {:?}, \"mode\": {:?}, \"file\": {:?}}}",
                demo.descriptor.name,
                mode.as_str(),
                file
            ));
        }
    }
    fs::write(
        out.join("index.json"),
        format!("[\n{}\n]\n", index.join(",\n")),
    )
    .expect("write the index");
    println!("{} pages in {}", index.len(), out.display());
}
