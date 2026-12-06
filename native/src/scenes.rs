//! Screens for measuring frame times: the shapes an app is made of, at a
//! size that makes the engine work. The headless `frames` binary steps
//! through them, and the windowed gallery lists them so the same screens can
//! be timed on a device.

use dioxus::prelude::*;
use g3_ui::prelude::*;

/// How many rows [`LongList`] has.
pub const LONG_LIST_ROWS: usize = 300;

/// A page with a header and a long list of rows, each with a label, a
/// detail line and metadata: the commonest screen there is.
#[allow(non_snake_case, reason = "A Dioxus component.")]
pub fn LongList() -> Element {
    rsx! {
        Header { title: "Rounds" }
        Content {
            List { lines: ListLines::Full,
                for row in 0..LONG_LIST_ROWS {
                    Item {
                        key: "{row}",
                        label: format!("Round {}", row + 1),
                        description: format!("Pebble Creek, {} holes", 9 + (row % 2) * 9),
                        metadata: format!("{}", 68 + row % 9),
                        onclick: |_| {},
                    }
                }
            }
        }
    }
}
