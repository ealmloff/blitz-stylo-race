//! Minimal reproducer for the Stylo `StyleThread` race in Blitz.
//!
//! Symptom: `thread 'StyleThread#N' panicked: already mutably borrowed`
//!
//! `stylo::global_style_data::STYLE_THREAD_POOL` is a process-wide `LazyLock` built
//! on the first `BaseDocument::new()` (which sets `layout.threads = -1`). When two
//! `BaseDocument`s resolve concurrently on different OS threads, workers in that shared
//! pool re-enter the same `AtomicRefCell`-guarded style data → panic.

use blitz_dom::{Document as _, DocumentConfig};
use blitz_html::HtmlDocument;
use std::thread;

fn main() {
    let html = "<div></div>".repeat(64);
    let handles: Vec<_> = (0..16)
        .map(|_| {
            let html = html.clone();
            thread::spawn(move || {
                for _ in 0..1000 {
                    HtmlDocument::from_html(&html, DocumentConfig::default())
                        .inner_mut()
                        .resolve(0.0);
                }
            })
        })
        .collect();

    for h in handles {
        h.join().expect("a worker thread panicked");
    }
}
