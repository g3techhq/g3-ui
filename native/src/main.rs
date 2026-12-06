//! The playground demos in a Dioxus Native window.
//!
//! ```sh
//! cargo run --features native
//! ```

use dioxus_native::Config;
use g3_ui_native::gallery::Gallery;

fn main() {
    dioxus_native::launch_cfg(
        Gallery,
        vec![],
        vec![Box::new(Config::new().with_native_svg(true))],
    );
}

/// Android starts a native activity here rather than at `main`.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(android_app: dioxus_native::AndroidApp) {
    dioxus_native::set_android_app(android_app);
    main();
}
